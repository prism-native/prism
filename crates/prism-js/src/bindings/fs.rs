use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use rquickjs::{Ctx, Function};

use crate::async_state::FsWatchEvent;
use crate::SharedState;

fn home_dir() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    }
}

fn app_data_dir() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home_dir)
    } else if cfg!(target_os = "macos") {
        home_dir().join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home_dir().join(".local/share"))
    }
}

fn b64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn b64_decode(s: &str) -> Result<Vec<u8>, String> {
    let mut vals = Vec::with_capacity(s.len());
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return Err("Invalid base64 character".to_string()),
        };
        vals.push(v);
    }
    let mut out = Vec::with_capacity(vals.len() * 3 / 4);
    for chunk in vals.chunks(4) {
        if chunk.len() < 2 {
            break;
        }
        out.push((chunk[0] << 2) | (chunk[1] >> 4));
        if chunk.len() > 2 {
            out.push((chunk[1] << 4) | (chunk[2] >> 2));
        }
        if chunk.len() > 3 {
            out.push((chunk[2] << 6) | chunk[3]);
        }
    }
    Ok(out)
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    // Standard OS paths
    bind!("__prism_path_get", move |kind: String| -> String {
        let p = match kind.as_str() {
            "home" => home_dir(),
            "desktop" => home_dir().join("Desktop"),
            "documents" => home_dir().join("Documents"),
            "downloads" => home_dir().join("Downloads"),
            "appData" => app_data_dir(),
            "temp" => std::env::temp_dir(),
            _ => PathBuf::from("."),
        };
        p.display().to_string()
    });

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_read_text", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::read_to_string(&path) {
                Ok(content) => content,
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_write_text", move |path: String, content: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::write(&path, content) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_read_bytes", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::read(&path) {
                Ok(bytes) => b64_encode(&bytes),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_write_bytes", move |path: String, b64: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match b64_decode(&b64).and_then(|bytes| std::fs::write(&path, bytes).map_err(|e| e.to_string())) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_exists", move |path: String| -> bool {
            if !s.lock().unwrap().permissions.fs {
                return false;
            }
            Path::new(&path).exists()
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_mkdir", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::create_dir_all(&path) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_remove", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            let p = Path::new(&path);
            let res = if p.is_dir() {
                std::fs::remove_dir_all(p)
            } else {
                std::fs::remove_file(p)
            };
            match res {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_rename", move |from: String, to: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::rename(&from, &to) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_copy", move |from: String, to: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::copy(&from, &to) {
                Ok(_) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_stat", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::metadata(&path) {
                Ok(m) => {
                    let modified_ms = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .map(|d| d.as_millis() as u64)
                        .unwrap_or(0);
                    serde_json::json!({
                        "size": m.len(),
                        "isDir": m.is_dir(),
                        "isFile": m.is_file(),
                        "modifiedMs": modified_ms,
                    })
                    .to_string()
                }
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_read_dir", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json".into();
            }
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    let names: Vec<String> = entries
                        .flatten()
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect();
                    serde_json::to_string(&names).unwrap_or_else(|_| "[]".into())
                }
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_watch", move |watch_id: f64, path: String| -> bool {
            let (allowed, async_q) = {
                let g = s.lock().unwrap();
                (g.permissions.fs, Arc::clone(&g.async_queue))
            };
            if !allowed {
                return false;
            }
            let id = watch_id as u64;
            std::thread::spawn(move || {
                let mut last: Option<SystemTime> = std::fs::metadata(&path)
                    .ok()
                    .and_then(|m| m.modified().ok());
                loop {
                    std::thread::sleep(Duration::from_millis(500));
                    let curr = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok());
                    if curr.is_some() && curr != last {
                        last = curr;
                        async_q.lock().unwrap().push_fs_event(FsWatchEvent {
                            id,
                            path: path.clone(),
                        });
                    }
                }
            });
            true
        });
    }

    Ok(())
}
