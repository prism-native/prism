use std::net::{TcpStream, ToSocketAddrs, UdpSocket};
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rquickjs::Ctx;
use sha2::{Digest, Sha256};

use crate::SharedState;

#[cfg(target_os = "windows")]
#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptGenRandom(
        h_algorithm: *mut core::ffi::c_void,
        pb_buffer: *mut u8,
        cb_buffer: u32,
        dw_flags: u32,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(psz_sound: *const u16, hmod: *mut core::ffi::c_void, fdw_sound: u32) -> i32;
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn MessageBeep(utype: u32) -> i32;
}

fn fill_csprng(buf: &mut [u8]) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        const BCRYPT_USE_SYSTEM_PREFERRED_RNG: u32 = 0x00000002;
        let status = unsafe {
            BCryptGenRandom(
                core::ptr::null_mut(),
                buf.as_mut_ptr(),
                buf.len() as u32,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status == 0 {
            Ok(())
        } else {
            Err(format!("BCryptGenRandom failed: {status:#x}"))
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::io::Read;
        let mut f = std::fs::File::open("/dev/urandom").map_err(|e| e.to_string())?;
        f.read_exact(buf).map_err(|e| e.to_string())
    }
}

fn to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    const BLOCK_LEN: usize = 64;
    let mut key_block = [0u8; BLOCK_LEN];
    if key.len() > BLOCK_LEN {
        let hashed = Sha256::digest(key);
        key_block[..32].copy_from_slice(&hashed);
    } else {
        key_block[..key.len()].copy_from_slice(key);
    }

    let mut ipad = [0x36u8; BLOCK_LEN];
    let mut opad = [0x5cu8; BLOCK_LEN];
    for i in 0..BLOCK_LEN {
        ipad[i] ^= key_block[i];
        opad[i] ^= key_block[i];
    }

    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_hash = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_hash);
    outer.finalize().into()
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    // Screen & Multi-Monitor Info
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_screen_displays", move || -> String {
            let guard = s.lock().unwrap();
            serde_json::to_string(&guard.displays).unwrap_or_else(|_| "[]".to_string())
        });
    }

    // Custom Bundled Fonts
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_fonts_load", move |path: String| -> String {
            let p = Path::new(&path);
            if !p.is_file() {
                return format!("__ERR__:Font file not found: {path}");
            }
            let mut g = s.lock().unwrap();
            g.pending_fonts.push(path);
            g.async_queue.lock().unwrap().wake();
            "OK".to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_fonts_families", move || -> String {
            let g = s.lock().unwrap();
            serde_json::to_string(&g.loaded_font_families).unwrap_or_else(|_| "[]".to_string())
        });
    }

    // Standard Cryptography (`prism.crypto`)
    bind!(
        ctx,
        "__prism_crypto_sha256_bytes",
        move |b64: String| -> String {
            match super::fs::decode_bytes(&b64) {
                Ok(bytes) => to_hex(&Sha256::digest(&bytes)),
                Err(e) => format!("__ERR__:{e}"),
            }
        }
    );

    bind!(
        ctx,
        "__prism_crypto_hmac_sha256",
        move |key: String, data: String| -> String {
            to_hex(&hmac_sha256(key.as_bytes(), data.as_bytes()))
        }
    );

    bind!(
        ctx,
        "__prism_crypto_random_bytes",
        move |len: f64| -> String {
            let n = (len.max(0.0) as usize).min(65536);
            let mut buf = vec![0u8; n];
            match fill_csprng(&mut buf) {
                Ok(()) => to_hex(&buf),
                Err(e) => format!("__ERR__:{e}"),
            }
        }
    );

    bind!(ctx, "__prism_crypto_uuid", move || -> String {
        let mut b = [0u8; 16];
        if fill_csprng(&mut b).is_err() {
            return String::new();
        }
        b[6] = (b[6] & 0x0f) | 0x40; // RFC 4122 version 4
        b[8] = (b[8] & 0x3f) | 0x80; // RFC 4122 variant 1
        format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
            b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]
        )
    });

    // Network & Connectivity (`prism.network`)
    bind!(ctx, "__prism_network_is_online", move || -> bool {
        UdpSocket::bind("0.0.0.0:0")
            .and_then(|sock| sock.connect("1.1.1.1:80"))
            .is_ok()
    });

    bind!(ctx, "__prism_network_local_ip", move || -> String {
        let Ok(sock) = UdpSocket::bind("0.0.0.0:0") else {
            return String::new();
        };
        if sock.connect("1.1.1.1:80").is_err() {
            return String::new();
        }
        sock.local_addr()
            .map(|a| a.ip().to_string())
            .unwrap_or_default()
    });

    bind!(
        ctx,
        "__prism_network_check_port",
        move |host: String, port: f64, timeout_ms: f64| -> bool {
            let addr_str = format!("{}:{}", host, port.max(1.0) as u16);
            let Ok(mut addrs) = addr_str.to_socket_addrs() else {
                return false;
            };
            let Some(target) = addrs.next() else {
                return false;
            };
            let timeout = Duration::from_millis((timeout_ms.max(50.0) as u64).min(30_000));
            TcpStream::connect_timeout(&target, timeout).is_ok()
        }
    );

    // ZIP Archives (`prism.archive` — gated by `permissions.fs`)
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_archive_zip",
            move |src_path: String, dest_zip: String| -> String {
                if !s.lock().unwrap().permissions.fs {
                    return "__ERR__:Permission denied: enable permissions.fs in prism.config.json"
                        .into();
                }
                let src = Path::new(&src_path);
                if !src.exists() {
                    return format!("__ERR__:Source path does not exist: {src_path}");
                }
                let parent = src.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
                let Some(name) = src.file_name().and_then(|n| n.to_str()) else {
                    return "__ERR__:Invalid source path".into();
                };
                if let Some(out_parent) = Path::new(&dest_zip).parent()
                    && !out_parent.as_os_str().is_empty()
                {
                    let _ = std::fs::create_dir_all(out_parent);
                }
                let mut cmd = Command::new("tar");
                cmd.args(["-a", "-c", "-f", &dest_zip, "-C", &parent.display().to_string(), name]);
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x08000000);
                }
                match cmd.output() {
                    Ok(out) if out.status.success() => "OK".into(),
                    Ok(out) => format!("__ERR__:{}", String::from_utf8_lossy(&out.stderr).trim()),
                    Err(e) => format!("__ERR__:{e}"),
                }
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_archive_unzip",
            move |zip_path: String, dest_dir: String| -> String {
                if !s.lock().unwrap().permissions.fs {
                    return "__ERR__:Permission denied: enable permissions.fs in prism.config.json"
                        .into();
                }
                if !Path::new(&zip_path).is_file() {
                    return format!("__ERR__:Archive not found: {zip_path}");
                }
                if let Err(e) = std::fs::create_dir_all(&dest_dir) {
                    return format!("__ERR__:{e}");
                }
                let mut cmd = Command::new("tar");
                cmd.args(["-x", "-f", &zip_path, "-C", &dest_dir]);
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(0x08000000);
                }
                match cmd.output() {
                    Ok(out) if out.status.success() => "OK".into(),
                    Ok(out) => format!("__ERR__:{}", String::from_utf8_lossy(&out.stderr).trim()),
                    Err(e) => format!("__ERR__:{e}"),
                }
            }
        );
    }

    // Native Audio (`prism.audio`)
    bind!(ctx, "__prism_audio_beep", move || -> bool {
        #[cfg(target_os = "windows")]
        {
            unsafe { MessageBeep(0xFFFFFFFF) != 0 }
        }
        #[cfg(not(target_os = "windows"))]
        {
            print!("\x07");
            true
        }
    });

    bind!(
        ctx,
        "__prism_audio_play",
        move |path: String, loop_play: bool| -> bool {
            if !Path::new(&path).is_file() {
                return false;
            }
            #[cfg(target_os = "windows")]
            {
                const SND_ASYNC: u32 = 0x0001;
                const SND_NODEFAULT: u32 = 0x0002;
                const SND_LOOP: u32 = 0x0008;
                const SND_FILENAME: u32 = 0x00020000;
                let mut wide: Vec<u16> = path.encode_utf16().collect();
                wide.push(0);
                let flags = SND_FILENAME
                    | SND_ASYNC
                    | SND_NODEFAULT
                    | if loop_play { SND_LOOP } else { 0 };
                unsafe { PlaySoundW(wide.as_ptr(), core::ptr::null_mut(), flags) != 0 }
            }
            #[cfg(target_os = "macos")]
            {
                let _ = loop_play;
                Command::new("afplay").arg(&path).spawn().is_ok()
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let _ = loop_play;
                Command::new("paplay")
                    .arg(&path)
                    .spawn()
                    .or_else(|_| Command::new("aplay").arg(&path).spawn())
                    .is_ok()
            }
        }
    );

    bind!(ctx, "__prism_audio_stop", move || -> bool {
        #[cfg(target_os = "windows")]
        {
            unsafe { PlaySoundW(core::ptr::null(), core::ptr::null_mut(), 0) != 0 }
        }
        #[cfg(not(target_os = "windows"))]
        {
            true
        }
    });

    Ok(())
}
