use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};

use crate::async_state::HttpResult;
use crate::SharedState;

fn storage_file_path(app_name: &str) -> PathBuf {
    let slug: String = app_name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() { "default" } else { slug };

    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"))
            .unwrap_or_else(|| PathBuf::from("."))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."))
    };

    base.join("Prism").join(slug).join("storage.json")
}

fn load_kv(path: &PathBuf) -> HashMap<String, String> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_kv(path: &PathBuf, map: &HashMap<String, String>) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(map) {
        let _ = std::fs::write(path, json);
    }
}

fn is_url_allowed(url: &str, allowlist: &[String]) -> bool {
    if allowlist.is_empty() {
        return true;
    }
    let host = url
        .split("://")
        .nth(1)
        .unwrap_or(url)
        .split('/')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();

    allowlist.iter().any(|allowed| {
        let a = allowed.to_ascii_lowercase();
        host == a || host.ends_with(&format!(".{a}"))
    })
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    // Timers
    {
        let s = Arc::clone(state);
        bind!(
            "__prism_schedule_timer",
            move |id: f64, delay_ms: f64, repeat: bool| {
                s.lock()
                    .unwrap()
                    .async_queue
                    .lock()
                    .unwrap()
                    .schedule_timer(id as u64, delay_ms.max(1.0) as u64, repeat);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_cancel_timer", move |id: f64| {
            s.lock()
                .unwrap()
                .async_queue
                .lock()
                .unwrap()
                .cancel_timer(id as u64);
        });
    }

    // Non-blocking HTTP fetch
    {
        let s = Arc::clone(state);
        bind!(
            "__prism_http_request",
            move |req_id: f64, url: String, method: String, headers_json: String, body: String| {
                let id = req_id as u64;
                let (allowed, allowlist, async_q) = {
                    let guard = s.lock().unwrap();
                    (
                        guard.permissions.http,
                        guard.permissions.http_allowlist.clone(),
                        Arc::clone(&guard.async_queue),
                    )
                };

                if !allowed {
                    async_q.lock().unwrap().push_http_result(HttpResult {
                        id,
                        status: 0,
                        body: String::new(),
                        error: Some(
                            "Permission denied: enable permissions.http in prism.config.json"
                                .to_string(),
                        ),
                    });
                    return;
                }

                if !is_url_allowed(&url, &allowlist) {
                    async_q.lock().unwrap().push_http_result(HttpResult {
                        id,
                        status: 0,
                        body: String::new(),
                        error: Some(format!(
                            "Blocked by permissions.httpAllowlist: {url}"
                        )),
                    });
                    return;
                }

                std::thread::spawn(move || {
                    let headers: HashMap<String, String> =
                        serde_json::from_str(&headers_json).unwrap_or_default();
                    let upper = method.to_ascii_uppercase();

                    let res = match upper.as_str() {
                        "POST" => {
                            let mut req = ureq::post(&url);
                            for (k, v) in &headers {
                                req = req.header(k, v);
                            }
                            req.send(body.as_bytes())
                        }
                        "PUT" => {
                            let mut req = ureq::put(&url);
                            for (k, v) in &headers {
                                req = req.header(k, v);
                            }
                            req.send(body.as_bytes())
                        }
                        "DELETE" => {
                            let mut req = ureq::delete(&url);
                            for (k, v) in &headers {
                                req = req.header(k, v);
                            }
                            req.call()
                        }
                        _ => {
                            let mut req = ureq::get(&url);
                            for (k, v) in &headers {
                                req = req.header(k, v);
                            }
                            req.call()
                        }
                    };

                    let result = match res {
                        Ok(mut resp) => {
                            let status = resp.status().as_u16();
                            let text = resp.body_mut().read_to_string().unwrap_or_default();
                            HttpResult {
                                id,
                                status,
                                body: text,
                                error: None,
                            }
                        }
                        Err(e) => HttpResult {
                            id,
                            status: 0,
                            body: String::new(),
                            error: Some(e.to_string()),
                        },
                    };

                    async_q.lock().unwrap().push_http_result(result);
                });
            }
        );
    }

    // Persistent Local Storage
    {
        let s = Arc::clone(state);
        bind!("__prism_storage_get", move |key: String| -> String {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let kv = load_kv(&path);
            kv.get(&key)
                .map(|v| format!("__VAL__:{v}"))
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_storage_set", move |key: String, value: String| {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let mut kv = load_kv(&path);
            kv.insert(key, value);
            save_kv(&path, &kv);
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_storage_remove", move |key: String| {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let mut kv = load_kv(&path);
            kv.remove(&key);
            save_kv(&path, &kv);
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_storage_clear", move || {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            save_kv(&path, &HashMap::new());
        });
    }

    {
        let s = Arc::clone(state);
        bind!("__prism_storage_keys", move || -> String {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let keys: Vec<String> = load_kv(&path).into_keys().collect();
            serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string())
        });
    }

    // Permission-gated Process Execution
    {
        let s = Arc::clone(state);
        bind!(
            "__prism_process_run",
            move |cmd: String, args_json: String| -> String {
                if !s.lock().unwrap().permissions.process {
                    return "__ERR__:Permission denied: enable permissions.process in prism.config.json"
                        .to_string();
                }
                let args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
                match Command::new(&cmd).args(&args).output() {
                    Ok(out) => serde_json::json!({
                        "status": out.status.code().unwrap_or(-1),
                        "stdout": String::from_utf8_lossy(&out.stdout),
                        "stderr": String::from_utf8_lossy(&out.stderr),
                    })
                    .to_string(),
                    Err(e) => format!("__ERR__:{e}"),
                }
            }
        );
    }

    Ok(())
}
