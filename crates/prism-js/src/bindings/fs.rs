use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};

use crate::SharedState;

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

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

    Ok(())
}
