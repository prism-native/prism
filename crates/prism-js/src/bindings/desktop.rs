use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};

use crate::{GlobalShortcutAction, SharedState, TrayAction};

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    // Native OS Notifications
    bind!(
        "__prism_notify",
        move |title: String, body: String| -> bool {
            notify_rust::Notification::new()
                .summary(&title)
                .body(&body)
                .show()
                .is_ok()
        }
    );

    // OS Keychain / Secrets
    bind!(
        "__prism_secret_set",
        move |service: String, key: String, secret: String| -> String {
            match keyring::Entry::new(&service, &key).and_then(|e| e.set_password(&secret)) {
                Ok(()) => "OK".into(),
                Err(e) => format!("__ERR__:{e}"),
            }
        }
    );

    bind!(
        "__prism_secret_get",
        move |service: String, key: String| -> String {
            match keyring::Entry::new(&service, &key).and_then(|e| e.get_password()) {
                Ok(pw) => format!("__VAL__:{pw}"),
                Err(_) => String::new(),
            }
        }
    );

    bind!(
        "__prism_secret_delete",
        move |service: String, key: String| -> bool {
            keyring::Entry::new(&service, &key)
                .and_then(|e| e.delete_credential())
                .is_ok()
        }
    );

    // System Tray
    {
        let s = Arc::clone(state);
        bind!(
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
                g.pending_tray_actions.push(TrayAction::Create { tooltip, items });
                g.async_queue.lock().unwrap().wake();
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_tray_set_tooltip", move |tooltip: String| {
            let mut g = s.lock().unwrap();
            g.pending_tray_actions.push(TrayAction::SetTooltip(tooltip));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_tray_destroy", move || {
            let mut g = s.lock().unwrap();
            g.pending_tray_actions.push(TrayAction::Destroy);
            g.async_queue.lock().unwrap().wake();
        });
    }

    // OS-Wide Global Shortcuts
    {
        let s = Arc::clone(state);
        bind!("__prism_global_shortcut_register", move |combo: String| {
            let mut g = s.lock().unwrap();
            g.pending_global_shortcuts
                .push(GlobalShortcutAction::Register(combo));
            g.async_queue.lock().unwrap().wake();
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_global_shortcut_clear", move || {
            let mut g = s.lock().unwrap();
            g.pending_global_shortcuts
                .push(GlobalShortcutAction::UnregisterAll);
            g.async_queue.lock().unwrap().wake();
        });
    }

    Ok(())
}
