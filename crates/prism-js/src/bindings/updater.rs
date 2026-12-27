use std::fs;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use rquickjs::Ctx;
use sha2::{Digest, Sha256};

use crate::SharedState;

const MAX_UPDATE_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;

fn schedule_update_replacement(staged: &std::path::Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let current_dir = current.parent().ok_or("runtime has no parent directory")?;
    let backup = current.with_extension("prism-backup");
    let script_path = super::fs::app_data_dir()
        .join("Prism")
        .join("update-replace");
    fs::create_dir_all(&script_path).map_err(|e| e.to_string())?;
    let marker = script_path.join(format!("healthy-{}", std::process::id()));
    fs::write(&marker, b"pending").map_err(|e| e.to_string())?;
    #[cfg(target_os = "windows")]
    {
        let script = script_path.join(format!("replace-{}.cmd", std::process::id()));
        let body = format!(
            "@echo off\r\ntimeout /t 2 /nobreak >nul\r\ncopy /y \"{}\" \"{}\" >nul\r\nmove /y \"{}\" \"{}\" >nul\r\nset PRISM_UPDATE_HEALTH_MARKER={}\r\nstart \"\" \"{}\"\r\ntimeout /t 15 /nobreak >nul\r\nif exist \"{}\" (\r\n  copy /y \"{}\" \"{}\" >nul\r\n  del /f /q \"{}\" >nul 2>&1\r\n  start \"\" \"{}\"\r\n) else (\r\n  del /f /q \"{}\" >nul 2>&1\r\n)\r\ndel /f /q \"%~f0\" >nul 2>&1\r\n",
            current.display(),
            backup.display(),
            staged.display(),
            current.display(),
            marker.display(),
            current.display(),
            marker.display(),
            backup.display(),
            current.display(),
            marker.display(),
            current.display(),
            marker.display()
        );
        fs::write(&script, body).map_err(|e| e.to_string())?;
        super::no_window_command("cmd")
            .args(["/C", "start", "", "/b", &script.display().to_string()])
            .current_dir(current_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(target_os = "windows"))]
    {
        use std::os::unix::fs::PermissionsExt;
        let script = script_path.join(format!("replace-{}", std::process::id()));
        let body = format!(
            "#!/bin/sh\nsleep 2\ncp \"{}\" \"{}\"\ncp \"{}\" \"{}\"\nchmod --reference=\"{}\" \"{}\" 2>/dev/null || true\nPRISM_UPDATE_HEALTH_MARKER=\"{}\" \"{}\" &\nsleep 15\nif [ -f \"{}\" ]; then cp \"{}\" \"{}\"; rm -f \"{}\"; \"{}\" & else rm -f \"{}\"; fi\nrm -f \"$0\"\n",
            current.display(),
            backup.display(),
            staged.display(),
            current.display(),
            backup.display(),
            current.display(),
            marker.display(),
            current.display(),
            marker.display(),
            backup.display(),
            current.display(),
            marker.display(),
            current.display(),
            marker.display()
        );
        fs::write(&script, body).map_err(|e| e.to_string())?;
        fs::set_permissions(&script, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
        super::no_window_command(&script.display().to_string())
            .current_dir(current_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    bind!(ctx, "__prism_sha256", move |value: String| -> String {
        let mut hasher = Sha256::new();
        hasher.update(value.as_bytes());
        hasher
            .finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    });

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_updater_stage", move |url: String,
                                                  expected: String|
              -> String {
            let allowed = {
                let guard = s.lock().unwrap();
                guard.permissions.http
                    && super::async_os::is_url_allowed(&url, &guard.permissions.http_allowlist)
            };
            if !allowed {
                return "__ERR__:Permission denied: enable permissions.http".to_string();
            }
            let root = super::fs::app_data_dir().join("Prism").join("updates");
            if let Err(error) = fs::create_dir_all(&root) {
                return format!("__ERR__:{error}");
            }
            let temp = root.join(format!("download-{}.part", std::process::id()));
            let final_path = root.join(format!("update-{}.bin", std::process::id()));
            let mut response = match ureq::get(&url).call() {
                Ok(response) => response,
                Err(error) => return format!("__ERR__:{error}"),
            };
            let mut reader = response
                .body_mut()
                .with_config()
                .limit(MAX_UPDATE_DOWNLOAD_BYTES)
                .reader();
            let mut output = match fs::File::create(&temp) {
                Ok(output) => output,
                Err(error) => return format!("__ERR__:{error}"),
            };
            let mut hasher = Sha256::new();
            let mut buffer = [0_u8; 64 * 1024];
            loop {
                let read = match reader.read(&mut buffer) {
                    Ok(read) => read,
                    Err(error) => {
                        let _ = fs::remove_file(&temp);
                        return format!("__ERR__:{error}");
                    }
                };
                if read == 0 {
                    break;
                }
                hasher.update(&buffer[..read]);
                if let Err(error) = output.write_all(&buffer[..read]) {
                    let _ = fs::remove_file(&temp);
                    return format!("__ERR__:{error}");
                }
            }
            if let Err(error) = output.flush() {
                let _ = fs::remove_file(&temp);
                return format!("__ERR__:{error}");
            }
            let actual: String = hasher
                .finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            if !expected.trim().is_empty() && !actual.eq_ignore_ascii_case(expected.trim()) {
                let _ = fs::remove_file(&temp);
                return format!(
                    "__ERR__:checksum mismatch: expected {}, got {actual}",
                    expected.trim()
                );
            }
            if let Err(error) = fs::rename(&temp, &final_path) {
                let _ = fs::remove_file(&temp);
                return format!("__ERR__:{error}");
            }
            final_path.display().to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_updater_relaunch",
            move |staged: String| -> bool {
                let root = super::fs::app_data_dir().join("Prism").join("updates");
                let Ok(staged_path) = std::fs::canonicalize(PathBuf::from(staged)) else {
                    return false;
                };
                if !staged_path.starts_with(&root) {
                    return false;
                }
                if schedule_update_replacement(&staged_path).is_err() {
                    return false;
                }
                s.lock().unwrap().should_quit = true;
                true
            }
        );
    }

    bind!(
        ctx,
        "__prism_verify_update_signature",
        move |payload: String, signature_b64: String, public_key_b64: String| -> bool {
            let decode =
                |value: String| base64::engine::general_purpose::STANDARD.decode(value.trim());
            let Ok(key_bytes) = decode(public_key_b64) else {
                return false;
            };
            let Ok(signature_bytes) = decode(signature_b64) else {
                return false;
            };
            let Ok(key_bytes): Result<[u8; 32], _> = key_bytes.try_into() else {
                return false;
            };
            let Ok(signature_bytes): Result<[u8; 64], _> = signature_bytes.try_into() else {
                return false;
            };
            let Ok(key) = VerifyingKey::from_bytes(&key_bytes) else {
                return false;
            };
            let signature = Signature::from_bytes(&signature_bytes);
            key.verify(payload.as_bytes(), &signature).is_ok()
        }
    );

    Ok(())
}
