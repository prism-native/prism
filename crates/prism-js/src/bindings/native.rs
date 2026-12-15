use std::process::Command;
use std::sync::{Arc, Mutex};

use prism_core::ElementId;
use rquickjs::{Ctx, Function};

use crate::{SharedState, WindowSpawnRequest};

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    // Native OS Dialogs
    {
        let s = Arc::clone(state);
        bind!("__prism_open_file_dialog", move |title: String| -> String {
            if !s.lock().unwrap().permissions.dialog {
                return String::new();
            }
            rfd::FileDialog::new()
                .set_title(&title)
                .pick_file()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_save_file_dialog", move |title: String| -> String {
            if !s.lock().unwrap().permissions.dialog {
                return String::new();
            }
            rfd::FileDialog::new()
                .set_title(&title)
                .save_file()
                .map(|p| p.display().to_string())
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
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
        bind!("__prism_show_message", move |title: String, body: String| {
            if !s.lock().unwrap().permissions.dialog {
                return;
            }
            rfd::MessageDialog::new()
                .set_title(&title)
                .set_description(&body)
                .set_buttons(rfd::MessageButtons::Ok)
                .show();
        });
    }

    // Permission-gated Filesystem
    {
        let s = Arc::clone(state);
        bind!("__prism_fs_read_text", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json"
                    .to_string();
            }
            match std::fs::read_to_string(&path) {
                Ok(content) => content,
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            "__prism_fs_write_text",
            move |path: String, content: String| -> String {
                if !s.lock().unwrap().permissions.fs {
                    return "__ERR__:Permission denied: enable permissions.fs in prism.config.json"
                        .to_string();
                }
                match std::fs::write(&path, content) {
                    Ok(()) => "OK".to_string(),
                    Err(e) => format!("__ERR__:{e}"),
                }
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_exists", move |path: String| -> bool {
            if !s.lock().unwrap().permissions.fs {
                return false;
            }
            std::path::Path::new(&path).exists()
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_fs_read_dir", move |path: String| -> String {
            if !s.lock().unwrap().permissions.fs {
                return "__ERR__:Permission denied: enable permissions.fs in prism.config.json"
                    .to_string();
            }
            match std::fs::read_dir(&path) {
                Ok(entries) => {
                    let names: Vec<String> = entries
                        .flatten()
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect();
                    serde_json::to_string(&names).unwrap_or_else(|_| "[]".to_string())
                }
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    // Environment, Clipboard, Window, App & Logging
    bind!("__prism_env_os", move || -> String {
        std::env::consts::OS.to_string()
    });

    {
        let s = Arc::clone(state);
        bind!("__prism_app_version", move || -> String {
            s.lock().unwrap().app_version.clone()
        });
    }

    bind!("__prism_clipboard_read", move || -> String {
        arboard::Clipboard::new()
            .and_then(|mut cb| cb.get_text())
            .unwrap_or_default()
    });

    bind!("__prism_clipboard_write", move |text: String| -> bool {
        arboard::Clipboard::new()
            .and_then(|mut cb| cb.set_text(text))
            .is_ok()
    });

    {
        let s = Arc::clone(state);
        bind!("__prism_set_window_title", move |title: String| {
            s.lock().unwrap().pending_title = Some(title);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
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
                guard.async_queue.wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_window_close", move |id: String| {
            let mut guard = s.lock().unwrap();
            guard.pending_close_windows.push(id);
            guard.async_queue.wake();
        });
    }

    bind!("__prism_open_url", move |url: String| -> bool {
        #[cfg(target_os = "windows")]
        let status = Command::new("cmd").args(["/C", "start", "", &url]).spawn();
        #[cfg(target_os = "macos")]
        let status = Command::new("open").arg(&url).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let status = Command::new("xdg-open").arg(&url).spawn();
        status.is_ok()
    });

    // Headless test helpers
    {
        let s = Arc::clone(state);
        bind!("__prism_test_layout", move |w: f64, h: f64| {
            s.lock().unwrap().tree.compute_layout(w as f32, h as f32);
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_test_get_rect", move |id: f64| -> String {
            match s.lock().unwrap().tree.get_computed_rect(id as ElementId) {
                Some([x, y, w, h]) => serde_json::json!({
                    "x": x, "y": y, "width": w, "height": h
                })
                .to_string(),
                None => "null".to_string(),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_test_snapshot", move || -> String {
            let guard = s.lock().unwrap();
            let items: Vec<serde_json::Value> = guard
                .tree
                .paint_items()
                .iter()
                .map(|p| {
                    serde_json::json!({
                        "id": p.id,
                        "kind": format!("{:?}", p.kind),
                        "x": p.x,
                        "y": p.y,
                        "width": p.width,
                        "height": p.height,
                        "text": p.text,
                    })
                })
                .collect();
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_test_a11y_tree", move || -> String {
            let guard = s.lock().unwrap();
            let nodes = prism_core::build_a11y_tree(&guard.tree);
            serde_json::to_string(&nodes).unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_test_type", move |id: f64, text: String| -> String {
            let mut guard = s.lock().unwrap();
            guard.tree.set_focused(Some(id as ElementId));
            guard
                .tree
                .input_insert_text(&text)
                .map(|(_, v)| v)
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_quit", move || {
            s.lock().unwrap().should_quit = true;
        });
    }

    bind!("__prism_log", move |msg: String| {
        println!("[JS] {msg}");
    });

    Ok(())
}
