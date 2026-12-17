use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use super::fs::app_data_dir;
use crate::SharedState;
use crate::async_state::{HttpResult, ProcessResult};

fn storage_file_path(app_name: &str) -> PathBuf {
    app_data_dir()
        .join("Prism")
        .join(prism_core::slugify(app_name, "default"))
        .join("storage.json")
}

fn http_error(id: u64, msg: String) -> HttpResult {
    HttpResult {
        id,
        status: 0,
        body: String::new(),
        error: Some(msg),
    }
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

/// Returns the app's persistent key/value store for the browser WebView bridge.
pub fn webview_storage_snapshot(state: &Arc<Mutex<SharedState>>) -> String {
    let path = storage_file_path(&state.lock().unwrap().app_name);
    serde_json::to_string(&load_kv(&path)).unwrap_or_else(|_| "{}".to_string())
}

/// Applies a fire-and-forget storage operation received from a WebView.
pub fn apply_webview_storage_message(state: &Arc<Mutex<SharedState>>, message: &str) {
    #[derive(serde::Deserialize)]
    struct StorageMessage {
        op: String,
        key: Option<String>,
        value: Option<String>,
    }
    let Ok(message) = serde_json::from_str::<StorageMessage>(message) else {
        return;
    };
    let path = storage_file_path(&state.lock().unwrap().app_name);
    let mut kv = load_kv(&path);
    match message.op.as_str() {
        "set" => {
            if let (Some(key), Some(value)) = (message.key, message.value) {
                kv.insert(key, value);
            }
        }
        "remove" => {
            if let Some(key) = message.key {
                kv.remove(&key);
            }
        }
        "clear" => kv.clear(),
        _ => return,
    }
    save_kv(&path, &kv);
}

pub(crate) fn is_url_allowed(url: &str, allowlist: &[String]) -> bool {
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
    // Timers
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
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
        bind!(ctx, "__prism_cancel_timer", move |id: f64| {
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
            ctx,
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
                    async_q.lock().unwrap().push_http_result(http_error(
                        id,
                        "Permission denied: enable permissions.http in prism.config.json".into(),
                    ));
                    return;
                }

                if !is_url_allowed(&url, &allowlist) {
                    async_q.lock().unwrap().push_http_result(http_error(
                        id,
                        format!("Blocked by permissions.httpAllowlist: {url}"),
                    ));
                    return;
                }

                std::thread::spawn(move || {
                    let headers: HashMap<String, String> =
                        serde_json::from_str(&headers_json).unwrap_or_default();

                    macro_rules! with_headers {
                        ($req:expr) => {{
                            let mut r = $req;
                            for (k, v) in &headers {
                                r = r.header(k, v);
                            }
                            r
                        }};
                    }

                    let res = match method.to_ascii_uppercase().as_str() {
                        "POST" => with_headers!(ureq::post(&url)).send(body.as_bytes()),
                        "PUT" => with_headers!(ureq::put(&url)).send(body.as_bytes()),
                        "DELETE" => with_headers!(ureq::delete(&url)).call(),
                        _ => with_headers!(ureq::get(&url)).call(),
                    };

                    let result = match res {
                        Ok(mut resp) => HttpResult {
                            id,
                            status: resp.status().as_u16(),
                            body: resp.body_mut().read_to_string().unwrap_or_default(),
                            error: None,
                        },
                        Err(e) => http_error(id, e.to_string()),
                    };

                    async_q.lock().unwrap().push_http_result(result);
                });
            }
        );
    }

    // Persistent Local Storage
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_storage_get", move |key: String| -> String {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let kv = load_kv(&path);
            kv.get(&key)
                .map(|v| format!("__VAL__:{v}"))
                .unwrap_or_default()
        });
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_storage_set",
            move |key: String, value: String| {
                let path = storage_file_path(&s.lock().unwrap().app_name);
                let mut kv = load_kv(&path);
                kv.insert(key, value);
                save_kv(&path, &kv);
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_storage_remove", move |key: String| {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let mut kv = load_kv(&path);
            kv.remove(&key);
            save_kv(&path, &kv);
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_storage_clear", move || {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            save_kv(&path, &HashMap::new());
        });
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_storage_keys", move || -> String {
            let path = storage_file_path(&s.lock().unwrap().app_name);
            let keys: Vec<String> = load_kv(&path).into_keys().collect();
            serde_json::to_string(&keys).unwrap_or_else(|_| "[]".to_string())
        });
    }

    // Permission-gated Process Execution
    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_process_run", move |cmd: String,
                                                args_json: String|
              -> String {
            let policy = {
                let guard = s.lock().unwrap();
                (
                    guard.permissions.process,
                    guard.permissions.process_allowlist.clone(),
                )
            };
            let allowed =
                policy.0 && (policy.1.is_empty() || policy.1.iter().any(|allowed| allowed == &cmd));
            if !allowed {
                let reason = if policy.0 {
                    format!("executable '{cmd}' is not in permissions.processAllowlist")
                } else {
                    "enable permissions.process in prism.config.json".to_string()
                };
                return format!("__ERR__:Permission denied: {reason}");
            }
            let args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
            let mut command = Command::new(&cmd);
            command.args(&args);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                const CREATE_NO_WINDOW: u32 = 0x08000000;
                command.creation_flags(CREATE_NO_WINDOW);
            }
            match command.output() {
                Ok(out) => serde_json::json!({
                    "status": out.status.code().unwrap_or(-1),
                    "stdout": String::from_utf8_lossy(&out.stdout),
                    "stderr": String::from_utf8_lossy(&out.stderr),
                })
                .to_string(),
                Err(e) => format!("__ERR__:{e}"),
            }
        });
    }

    // Non-blocking permission-gated process execution
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_process_run_async",
            move |id: f64, cmd: String, args_json: String| {
                let request_id = id as u64;
                let (allowed, allowlist, async_q) = {
                    let guard = s.lock().unwrap();
                    (
                        guard.permissions.process,
                        guard.permissions.process_allowlist.clone(),
                        Arc::clone(&guard.async_queue),
                    )
                };
                let allowed = allowed
                    && (allowlist.is_empty() || allowlist.iter().any(|entry| entry == &cmd));
                if !allowed {
                    let reason = if allowlist.is_empty() {
                        "enable permissions.process in prism.config.json".to_string()
                    } else {
                        format!("executable '{cmd}' is not in permissions.processAllowlist")
                    };
                    async_q.lock().unwrap().push_process_result(ProcessResult {
                        id: request_id,
                        status: -1,
                        stdout: String::new(),
                        stderr: String::new(),
                        error: Some(format!("Permission denied: {reason}")),
                    });
                    return;
                }

                let args: Vec<String> = serde_json::from_str(&args_json).unwrap_or_default();
                std::thread::spawn(move || {
                    let mut command = Command::new(&cmd);
                    command.args(&args);
                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        const CREATE_NO_WINDOW: u32 = 0x08000000;
                        command.creation_flags(CREATE_NO_WINDOW);
                    }
                    let result = match command.output() {
                        Ok(out) => ProcessResult {
                            id: request_id,
                            status: out.status.code().unwrap_or(-1),
                            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                            error: None,
                        },
                        Err(error) => ProcessResult {
                            id: request_id,
                            status: -1,
                            stdout: String::new(),
                            stderr: String::new(),
                            error: Some(error.to_string()),
                        },
                    };
                    async_q.lock().unwrap().push_process_result(result);
                });
            }
        );
    }

    Ok(())
}
