use std::borrow::Cow;
#[cfg(all(unix, not(target_os = "macos")))]
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use base64::Engine;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};
use prism_core::ElementId;
use rquickjs::Ctx;
use sha2::{Digest, Sha256};

use crate::{SharedState, WindowAction, WindowSpawnRequest};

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

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    // Native OS Dialogs
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_open_file_dialog",
            move |title: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return String::new();
                }
                rfd::FileDialog::new()
                    .set_title(&title)
                    .pick_file()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            }
        );
    }

    bind!(ctx, "__prism_sha256", move |value: String| -> String {
        let mut hasher = Sha256::new();
        hasher.update(value.as_bytes());
        format!("{:x}", hasher.finalize())
    });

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
            "__prism_save_file_dialog",
            move |title: String| -> String {
                if !s.lock().unwrap().permissions.dialog {
                    return String::new();
                }
                rfd::FileDialog::new()
                    .set_title(&title)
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
        let status = {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let mut c = Command::new("cmd");
            c.args(["/C", "start", "", &url]);
            c.creation_flags(CREATE_NO_WINDOW);
            c.spawn()
        };
        #[cfg(target_os = "macos")]
        let status = Command::new("open").arg(&url).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let status = Command::new("xdg-open").arg(&url).spawn();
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
                let result = Command::new("explorer.exe").arg(&path).spawn();
                #[cfg(target_os = "macos")]
                let result = Command::new("open").arg(&path).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = Command::new("xdg-open").arg(&path).spawn();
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
                let result = Command::new("explorer.exe")
                    .args(["/select,", &path])
                    .spawn();
                #[cfg(target_os = "macos")]
                let result = Command::new("open").args(["-R", &path]).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = Command::new("xdg-open")
                    .arg(Path::new(&path).parent().unwrap_or_else(|| Path::new(".")))
                    .spawn();
                result.is_ok()
            }
        );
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
