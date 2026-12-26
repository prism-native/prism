use std::sync::{Arc, Mutex};

use prism_core::ElementId;
use rquickjs::Ctx;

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

    // Window, Menu, Theme, Quit & Logging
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
