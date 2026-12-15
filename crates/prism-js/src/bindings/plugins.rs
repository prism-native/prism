use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};
use serde_json::Value;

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
        bind!("__prism_plugin_list", move || -> String {
            let guard = s.lock().unwrap();
            serde_json::to_string(&guard.plugins.list()).unwrap_or_else(|_| "[]".to_string())
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            "__prism_plugin_invoke",
            move |plugin_name: String, command: String, payload_json: String| -> String {
                let payload: Value =
                    serde_json::from_str(&payload_json).unwrap_or(Value::Null);
                let guard = s.lock().unwrap();
                match guard.plugins.invoke(&plugin_name, &command, payload) {
                    Ok(val) => serde_json::json!({ "ok": true, "value": val }).to_string(),
                    Err(err) => serde_json::json!({ "ok": false, "error": err }).to_string(),
                }
            }
        );
    }

    Ok(())
}
