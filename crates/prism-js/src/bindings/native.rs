use std::process::Command;
use std::sync::{Arc, Mutex};

use prism_core::ElementId;
use rquickjs::Ctx;

use crate::{SharedState, WindowAction, WindowSpawnRequest};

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
    bind!(ctx, "__prism_env_os", move || -> String {
        std::env::consts::OS.to_string()
    });

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_app_version", move || -> String {
            s.lock().unwrap().app_version.clone()
        });
    }

    bind!(ctx, "__prism_clipboard_read", move || -> String {
        arboard::Clipboard::new()
            .and_then(|mut cb| cb.get_text())
            .unwrap_or_default()
    });

    bind!(
        ctx,
        "__prism_clipboard_write",
        move |text: String| -> bool {
            arboard::Clipboard::new()
                .and_then(|mut cb| cb.set_text(text))
                .is_ok()
        }
    );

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
