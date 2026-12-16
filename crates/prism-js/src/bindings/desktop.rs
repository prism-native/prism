use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::{GlobalShortcutAction, NotificationEvent, SharedState, TrayAction};

fn notification_app_id(app_name: &str) -> String {
    let slug: String = app_name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    format!("com.prism.{}", slug.trim_matches('-'))
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    // Native OS Notifications
    let notification_app_id = notification_app_id(&state.lock().unwrap().app_name);
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_notify", move |title: String,
                                           body: String|
              -> bool {
            if !s.lock().unwrap().permissions.notifications {
                return false;
            }
            let mut notification = notify_rust::Notification::new();
            #[cfg(target_os = "windows")]
            // TODO(windows-notifications): verify that the packaged Start Menu
            // shortcut carries this AppUserModelID. Toasts can display while
            // activation is still dropped by Windows when the AUMID is not
            // registered against a shortcut.
            notification.app_id(&notification_app_id);
            let queue = Arc::clone(&s.lock().unwrap().async_queue);
            match notification
                .summary(&title)
                .body(&body)
                .action("default", "Open")
                .show()
            {
                Ok(handle) => {
                    std::thread::spawn(move || {
                        handle.wait_for_action(|action| {
                            queue.lock().unwrap().push_notification_event(NotificationEvent {
                                title,
                                body,
                                action: action.to_string(),
                            });
                        });
                    });
                    true
                }
                Err(_) => false,
            }
        });
    }

    // OS Keychain / Secrets
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_secret_set", move |service: String,
                                               key: String,
                                               secret: String|
              -> String {
            if !s.lock().unwrap().permissions.secrets {
                return "__ERR__:Permission denied".into();
            }
            match keyring::Entry::new(&service, &key).and_then(|e| e.set_password(&secret)) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_secret_get", move |service: String,
                                               key: String|
              -> String {
            if !s.lock().unwrap().permissions.secrets {
                return "__ERR__:Permission denied".into();
            }
            match keyring::Entry::new(&service, &key).and_then(|e| e.get_password()) {
                Ok(pw) => format!("__VAL__:{pw}"),
                Err(_) => String::new(),
            }
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_secret_delete", move |service: String,
                                                  key: String|
              -> bool {
            if !s.lock().unwrap().permissions.secrets {
                return false;
            }
            keyring::Entry::new(&service, &key)
                .and_then(|e| e.delete_credential())
                .is_ok()
        });
    }

    // System Tray
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_tray_create",
            move |tooltip: String, items_json: String| {
                #[derive(serde::Deserialize)]
                struct Item {
                    id: String,
                    label: String,
                }
                let items: Vec<(String, String)> = serde_json::from_str::<Vec<Item>>(&items_json)
                    .unwrap_or_default()
                    .into_iter()
                    .map(|i| (i.id, i.label))
                    .collect();
                let mut g = s.lock().unwrap();
                g.pending_tray_actions
                    .push(TrayAction::Create { tooltip, items });
                g.async_queue.lock().unwrap().wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_tray_set_tooltip", move |tooltip: String| {
            let mut g = s.lock().unwrap();
            g.pending_tray_actions.push(TrayAction::SetTooltip(tooltip));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_tray_destroy", move || {
            let mut g = s.lock().unwrap();
            g.pending_tray_actions.push(TrayAction::Destroy);
            g.async_queue.lock().unwrap().wake();
        });
    }

    // OS-Wide Global Shortcuts
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_global_shortcut_register",
            move |combo: String| {
                let mut g = s.lock().unwrap();
                g.pending_global_shortcuts
                    .push(GlobalShortcutAction::Register(combo));
                g.async_queue.lock().unwrap().wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_global_shortcut_clear", move || {
            let mut g = s.lock().unwrap();
            g.pending_global_shortcuts
                .push(GlobalShortcutAction::UnregisterAll);
            g.async_queue.lock().unwrap().wake();
        });
    }

    Ok(())
}
