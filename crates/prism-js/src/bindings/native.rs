use std::borrow::Cow;
#[cfg(all(unix, not(target_os = "macos")))]
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
};

use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use prism_core::ElementId;
use rquickjs::Ctx;
use sha2::{Digest, Sha256};

use crate::{SharedState, WindowAction, WindowSpawnRequest};

const MAX_UPDATE_DOWNLOAD_BYTES: u64 = 512 * 1024 * 1024;

#[derive(serde::Deserialize, Default)]
struct DialogOptions {
    #[serde(default)]
    default_path: Option<String>,
    #[serde(default)]
    filters: Vec<DialogFilter>,
}

#[derive(serde::Deserialize)]
struct DialogFilter {
    name: String,
    extensions: Vec<String>,
}

fn configure_dialog(mut dialog: rfd::FileDialog, options_json: &str) -> rfd::FileDialog {
    let options = serde_json::from_str::<DialogOptions>(options_json).unwrap_or_default();
    if let Some(path) = options.default_path {
        dialog = dialog.set_directory(path);
    }
    for filter in options.filters {
        dialog = dialog.add_filter(filter.name, &filter.extensions);
    }
    dialog
}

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
            current.display()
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
    // Native OS Dialogs
    bind!(ctx, "__prism_sha256", move |value: String| -> String {
        let mut hasher = Sha256::new();
        hasher.update(value.as_bytes());
        format!("{:x}", hasher.finalize())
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
            let actual = format!("{:x}", hasher.finalize());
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

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_open_file_dialog_ex",
            move |title: String, options_json: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return String::new();
                }
                configure_dialog(rfd::FileDialog::new().set_title(&title), &options_json)
                    .pick_file()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_open_files_dialog",
            move |title: String, options_json: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return "[]".to_string();
                }
                let paths =
                    configure_dialog(rfd::FileDialog::new().set_title(&title), &options_json)
                        .pick_files()
                        .unwrap_or_default();
                serde_json::to_string(
                    &paths
                        .iter()
                        .map(|path| path.display().to_string())
                        .collect::<Vec<_>>(),
                )
                .unwrap_or_else(|_| "[]".to_string())
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_save_file_dialog_ex",
            move |title: String, options_json: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return String::new();
                }
                configure_dialog(rfd::FileDialog::new().set_title(&title), &options_json)
                    .save_file()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_confirm", move |title: String,
                                            body: String|
              -> bool {
            if !s.lock().unwrap().permissions.dialog {
                return false;
            }
            matches!(
                rfd::MessageDialog::new()
                    .set_title(&title)
                    .set_description(&body)
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show(),
                rfd::MessageDialogResult::Yes
            )
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_open_folder_dialog",
            move |title: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return String::new();
                }
                rfd::FileDialog::new()
                    .set_title(&title)
                    .pick_folder()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_show_message",
            move |title: String, body: String| {
                if !s.lock().unwrap().permissions.dialog {
                    return;
                }
                rfd::MessageDialog::new()
                    .set_title(&title)
                    .set_description(&body)
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
            }
        );
    }

    // Environment, Clipboard, Window, App & Logging
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_os", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::OS.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_get", move |name: String| -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::var(name).unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_args", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return "[]".to_string();
            }
            serde_json::to_string(&std::env::args().collect::<Vec<_>>())
                .unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_cwd", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::current_dir()
                .map(|path| path.display().to_string())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_arch", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::ARCH.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_hostname", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::var("COMPUTERNAME")
                .or_else(|_| std::env::var("HOSTNAME"))
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_family", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return String::new();
            }
            std::env::consts::FAMILY.to_string()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_locale", move || -> String {
            if !s.lock().unwrap().permissions.env {
                return "en-US".to_string();
            }
            std::env::var("LC_ALL")
                .or_else(|_| std::env::var("LANG"))
                .map(|v| v.split('.').next().unwrap_or("en-US").replace('_', "-"))
                .unwrap_or_else(|_| "en-US".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_env_cpus", move || -> f64 {
            if !s.lock().unwrap().permissions.env {
                return 1.0;
            }
            std::thread::available_parallelism()
                .map(|n| n.get() as f64)
                .unwrap_or(1.0)
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_app_version", move || -> String {
            s.lock().unwrap().app_version.clone()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_permissions", move || -> String {
            serde_json::to_string(&s.lock().unwrap().permissions)
                .unwrap_or_else(|_| "{}".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_read", move || -> String {
            if !s.lock().unwrap().permissions.clipboard {
                return String::new();
            }
            arboard::Clipboard::new()
                .and_then(|mut cb| cb.get_text())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_clipboard_write",
            move |text: String| -> bool {
                if !s.lock().unwrap().permissions.clipboard {
                    return false;
                }
                arboard::Clipboard::new()
                    .and_then(|mut cb| cb.set_text(text))
                    .is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_clear", move || -> bool {
            if !s.lock().unwrap().permissions.clipboard {
                return false;
            }
            arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.clear())
                .is_ok()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_clipboard_read_image", move || -> String {
            if !s.lock().unwrap().permissions.clipboard {
                return String::new();
            }
            let Ok(mut clipboard) = arboard::Clipboard::new() else {
                return String::new();
            };
            let Ok(image) = clipboard.get_image() else {
                return String::new();
            };
            let mut png = Vec::new();
            let encoder = image::codecs::png::PngEncoder::new(&mut png);
            if image::ImageEncoder::write_image(
                encoder,
                &image.bytes,
                image.width as u32,
                image.height as u32,
                image::ExtendedColorType::Rgba8,
            )
            .is_err()
            {
                return String::new();
            }
            super::fs::encode_bytes(&png)
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_clipboard_write_image",
            move |png_b64: String| -> bool {
                if !s.lock().unwrap().permissions.clipboard {
                    return false;
                }
                let Ok(bytes) = super::fs::decode_bytes(&png_b64) else {
                    return false;
                };
                let Ok(decoded) = image::load_from_memory(&bytes) else {
                    return false;
                };
                let rgba = decoded.to_rgba8();
                arboard::Clipboard::new()
                    .and_then(|mut clipboard| {
                        clipboard.set_image(arboard::ImageData {
                            width: rgba.width() as usize,
                            height: rgba.height() as usize,
                            bytes: Cow::Owned(rgba.into_raw()),
                        })
                    })
                    .is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_set_window_title", move |title: String| {
            let mut g = s.lock().unwrap();
            g.pending_window_actions.push(WindowAction::SetTitle(title));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_theme_current", move || -> String {
            s.lock().unwrap().theme.clone()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_window_action",
            move |action: String, a: f64, b: f64| {
                let act = match action.as_str() {
                    "minimize" => WindowAction::Minimize,
                    "maximize" => WindowAction::Maximize,
                    "unmaximize" => WindowAction::Unmaximize,
                    "fullscreen" => WindowAction::SetFullscreen(a != 0.0),
                    "alwaysOnTop" => WindowAction::SetAlwaysOnTop(a != 0.0),
                    "decorations" => WindowAction::SetDecorations(a != 0.0),
                    "resizable" => WindowAction::SetResizable(a != 0.0),
                    "size" => WindowAction::SetSize(a, b),
                    "position" => WindowAction::SetPosition(a, b),
                    "center" => WindowAction::Center,
                    "show" => WindowAction::Show,
                    "hide" => WindowAction::Hide,
                    "focus" => WindowAction::Focus,
                    _ => return,
                };
                let mut g = s.lock().unwrap();
                g.pending_window_actions.push(act);
                g.async_queue.lock().unwrap().wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_menu_popup", move |items_json: String| {
            #[derive(serde::Deserialize)]
            struct Item {
                id: String,
                label: String,
            }
            let parsed: Vec<Item> = serde_json::from_str(&items_json).unwrap_or_default();
            let pairs = parsed.into_iter().map(|i| (i.id, i.label)).collect();
            let mut g = s.lock().unwrap();
            g.pending_window_actions
                .push(WindowAction::PopupContextMenu(pairs));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_menu_set_bar", move |menus_json: String| {
            let menus: Vec<prism_core::MenuBarItemConfig> =
                serde_json::from_str(&menus_json).unwrap_or_default();
            let mut g = s.lock().unwrap();
            g.pending_window_actions
                .push(WindowAction::SetMenuBar(menus));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_window_create",
            move |id: String, title: String, width: f64, height: f64, root_id: f64| {
                let mut guard = s.lock().unwrap();
                guard.pending_windows.push(WindowSpawnRequest {
                    id,
                    title,
                    width: width.max(200.0),
                    height: height.max(150.0),
                    root_id: root_id as ElementId,
                });
                guard.async_queue.lock().unwrap().wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_window_close", move |id: String| {
            let mut guard = s.lock().unwrap();
            guard.pending_close_windows.push(id);
            guard.async_queue.lock().unwrap().wake();
        });
    }

    bind!(ctx, "__prism_open_url", move |url: String| -> bool {
        #[cfg(target_os = "windows")]
        let status = super::no_window_command("cmd")
            .args(["/C", "start", "", &url])
            .spawn();
        #[cfg(target_os = "macos")]
        let status = super::no_window_command("open").arg(&url).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let status = super::no_window_command("xdg-open").arg(&url).spawn();
        status.is_ok()
    });

    // Permission-gated native shell helpers. These invoke the platform shell directly;
    // they never evaluate user input through a command interpreter.
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_shell_open_path",
            move |path: String| -> bool {
                if !s.lock().unwrap().permissions.shell {
                    return false;
                }
                #[cfg(target_os = "windows")]
                let result = super::no_window_command("explorer.exe").arg(&path).spawn();
                #[cfg(target_os = "macos")]
                let result = super::no_window_command("open").arg(&path).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = super::no_window_command("xdg-open").arg(&path).spawn();
                result.is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_shell_show_in_folder",
            move |path: String| -> bool {
                if !s.lock().unwrap().permissions.shell {
                    return false;
                }
                #[cfg(target_os = "windows")]
                let result = super::no_window_command("explorer.exe")
                    .args(["/select,", &path])
                    .spawn();
                #[cfg(target_os = "macos")]
                let result = super::no_window_command("open").args(["-R", &path]).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = super::no_window_command("xdg-open")
                    .arg(Path::new(&path).parent().unwrap_or_else(|| Path::new(".")))
                    .spawn();
                result.is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_shell_trash", move |path: String| -> bool {
            if !s.lock().unwrap().permissions.shell {
                return false;
            }
            let target = std::path::Path::new(&path);
            if !target.exists() {
                return false;
            }
            #[cfg(target_os = "windows")]
            {
                let escaped = path.replace('\'', "''");
                let ps = if target.is_dir() {
                    format!(
                        "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
                    )
                } else {
                    format!(
                        "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
                    )
                };
                super::no_window_command("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
                    .status()
                    .map(|st| st.success())
                    .unwrap_or(false)
            }
            #[cfg(target_os = "macos")]
            {
                let Some(home) = std::env::var_os("HOME") else {
                    return false;
                };
                let Some(name) = target.file_name() else {
                    return false;
                };
                let trash_dest = PathBuf::from(home).join(".Trash").join(name);
                std::fs::rename(target, trash_dest).is_ok()
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let Some(home) = std::env::var_os("HOME") else {
                    return false;
                };
                let Some(name) = target.file_name() else {
                    return false;
                };
                let trash_dir = PathBuf::from(home).join(".local/share/Trash/files");
                let _ = std::fs::create_dir_all(&trash_dir);
                std::fs::rename(target, trash_dir.join(name)).is_ok()
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_quit", move || {
            s.lock().unwrap().should_quit = true;
        });
    }

    bind!(ctx, "__prism_log", move |msg: String| {
        println!("[JS] {msg}");
    });

    Ok(())
}
