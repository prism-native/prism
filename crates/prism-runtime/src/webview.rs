use std::sync::{Arc, Mutex};

use prism_js::SharedState;
use winit::window::Window;

use crate::app::PrismAppConfig;

#[cfg(feature = "webview")]
pub(crate) type WebViewHandle = wry::WebView;

#[cfg(not(feature = "webview"))]
pub(crate) type WebViewHandle = ();

#[cfg(feature = "webview")]
fn webview_url(app_config: &PrismAppConfig) -> Result<String, String> {
    let frontend = &app_config.config.frontend;
    if app_config.hot_reload {
        if let Ok(override_url) = std::env::var("PRISM_DEV_URL") {
            let trimmed = override_url.trim();
            if !trimmed.is_empty() {
                return Ok(trimmed.to_string());
            }
        }
        if let Some(url) = &frontend.dev_url {
            return Ok(url.clone());
        }
    }
    let root = app_config
        .app_dir
        .as_ref()
        .ok_or("WebView production mode requires an app directory")?;
    let index = root.join(&frontend.build_dir).join("index.html");
    if !index.is_file() {
        return Err(format!(
            "WebView frontend entry not found: {} (run your frontend build first)",
            index.display()
        ));
    }
    let path = index.to_string_lossy().replace('\\', "/");
    Ok(if path.starts_with('/') {
        format!("file://{path}")
    } else {
        format!("file:///{path}")
    })
}

#[cfg(feature = "webview")]
fn embedded_frontend_url(app_config: &PrismAppConfig) -> Option<String> {
    app_config
        .frontend_assets
        .contains_key("index.html")
        .then(|| "prism://frontend/index.html".to_string())
}

#[cfg(feature = "webview")]
fn frontend_content_type(path: &str) -> &'static str {
    match path.rsplit('.').next().unwrap_or_default() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "woff" | "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

#[cfg(feature = "webview")]
fn webview_data_dir(app_id: &str) -> std::path::PathBuf {
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join("Library/Application Support"))
        .unwrap_or_else(std::env::temp_dir);

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
        })
        .unwrap_or_else(std::env::temp_dir);

    let dir = base.join(app_id).join("WebView2");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[cfg(feature = "webview")]
static PENDING_HTTP_RESPONSES: std::sync::OnceLock<Mutex<Vec<(u64, String)>>> =
    std::sync::OnceLock::new();

#[cfg(feature = "webview")]
fn pending_http_responses() -> &'static Mutex<Vec<(u64, String)>> {
    PENDING_HTTP_RESPONSES.get_or_init(|| Mutex::new(Vec::new()))
}

#[cfg(feature = "webview")]
pub(crate) fn drain_http_responses(webview: &WebViewHandle) {
    let items: Vec<(u64, String)> = {
        let mut guard = pending_http_responses().lock().unwrap();
        std::mem::take(&mut *guard)
    };
    for (id, payload_json) in items {
        let script = format!("globalThis.__PRISM_DISPATCH_HTTP?.({id}, {payload_json});");
        dispatch_event(webview, &script);
    }
}

#[cfg(not(feature = "webview"))]
pub(crate) fn drain_http_responses(_webview: &WebViewHandle) {}

#[cfg(feature = "webview")]
pub(crate) fn create_webview(
    app_config: &PrismAppConfig,
    state: &Arc<Mutex<SharedState>>,
    window: &Window,
) -> Option<WebViewHandle> {
    use prism_js::{apply_webview_storage_message, webview_storage_snapshot};
    use std::borrow::Cow;
    use wry::http::Response;
    use wry::{WebContext, WebViewBuilder};

    let frontend = &app_config.config.frontend;
    let packaged_frontend_root = if !app_config.hot_reload && app_config.frontend_assets.is_empty()
    {
        app_config
            .app_dir
            .as_ref()
            .map(|dir| dir.join(&frontend.build_dir))
    } else {
        None
    };
    let url = embedded_frontend_url(app_config)
        .or_else(|| {
            packaged_frontend_root
                .as_ref()
                .map(|_| "prism://frontend/index.html".to_string())
        })
        .or_else(|| webview_url(app_config).ok())
        .unwrap_or_else(|| "about:blank".to_string());

    let storage = webview_storage_snapshot(state);
    let app_version = serde_json::to_string(&app_config.config.version)
        .unwrap_or_else(|_| "\"1.0.0\"".to_string());
    let storage_script = format!(
        r#"(() => {{
            const values = {storage};
            const appVersion = {app_version};
            const post = (msg) => window.ipc.postMessage(JSON.stringify(msg));
            globalThis.__PRISM_STORAGE = values;
            globalThis.prism = globalThis.prism || {{}};
            globalThis.prism.storage = {{
              get: (key) => Object.prototype.hasOwnProperty.call(values, key) ? values[key] : null,
              set: (key, value) => {{ values[key] = String(value); post({{ op: 'set', key, value: String(value) }}); }},
              remove: (key) => {{ delete values[key]; post({{ op: 'remove', key }}); }},
              clear: () => {{ for (const key of Object.keys(values)) delete values[key]; post({{ op: 'clear' }}); }},
              keys: () => Object.keys(values),
            }};
            const eventHandlers = new Map();
            globalThis.prism.events = {{
              on(name, handler) {{
                if (typeof handler !== 'function') return () => {{}};
                const key = String(name);
                let handlers = eventHandlers.get(key);
                if (!handlers) {{ handlers = new Set(); eventHandlers.set(key, handlers); }}
                handlers.add(handler);
                return () => {{ handlers.delete(handler); }};
              }},
              off(name, handler) {{ eventHandlers.get(String(name))?.delete(handler); }},
              once(name, handler) {{
                const off = globalThis.prism.events.on(name, (payload) => {{ off(); handler(payload); }});
                return off;
              }},
              emit(name, payload = null) {{
                for (const handler of eventHandlers.get(String(name)) || []) handler(payload);
              }},
            }};
            const menuHandlers = new Set();
            const menuItemHandlers = new Map();
            let nextMenuId = 1;
            globalThis.__PRISM_DISPATCH_MENU = (id) => {{
              const itemHandler = menuItemHandlers.get(id);
              if (typeof itemHandler === 'function') itemHandler();
              for (const handler of menuHandlers) handler(id);
            }};
            globalThis.prism.window = {{
              setTitle: (title) => post({{ op: 'window', action: 'setTitle', title: String(title) }}),
              minimize: () => post({{ op: 'window', action: 'minimize' }}),
              maximize: () => post({{ op: 'window', action: 'maximize' }}),
              unmaximize: () => post({{ op: 'window', action: 'unmaximize' }}),
              setFullscreen: (on) => post({{ op: 'window', action: 'fullscreen', a: on ? 1 : 0 }}),
              setAlwaysOnTop: (on) => post({{ op: 'window', action: 'alwaysOnTop', a: on ? 1 : 0 }}),
              setDecorations: (on) => post({{ op: 'window', action: 'decorations', a: on ? 1 : 0 }}),
              setResizable: (on) => post({{ op: 'window', action: 'resizable', a: on ? 1 : 0 }}),
              setSize: (w, h) => post({{ op: 'window', action: 'size', a: Number(w) || 0, b: Number(h) || 0 }}),
              setPosition: (x, y) => post({{ op: 'window', action: 'position', a: Number(x) || 0, b: Number(y) || 0 }}),
              center: () => post({{ op: 'window', action: 'center' }}),
              show: () => post({{ op: 'window', action: 'show' }}),
              hide: () => post({{ op: 'window', action: 'hide' }}),
              focus: () => post({{ op: 'window', action: 'focus' }}),
              setTheme: (theme) => post({{ op: 'window', action: 'setTheme', theme: String(theme || 'system') }}),
            }};
            globalThis.prism.app = {{
              version: () => appVersion,
              quit: () => post({{ op: 'quit' }}),
              onMenu(fn) {{
                if (typeof fn === 'function') menuHandlers.add(fn);
              }},
            }};
            globalThis.prism.menu = {{
              setBar(menus = []) {{
                const normalized = (Array.isArray(menus) ? menus : []).map((top) => ({{
                  label: String(top?.label || ''),
                  items: (Array.isArray(top?.items) ? top.items : []).map((entry) => {{
                    if (entry === '---' || entry?.separator) {{
                      return {{ id: '', label: '', separator: true }};
                    }}
                    const id = entry?.id ? String(entry.id) : `__menu_bar_${{nextMenuId++}}`;
                    if (typeof entry?.onClick === 'function') {{
                      menuItemHandlers.set(id, entry.onClick);
                    }}
                    return {{ id, label: String(entry?.label || ''), separator: false }};
                  }}),
                }}));
                post({{ op: 'menu_set_bar', menus: normalized }});
              }},
            }};
            const httpPending = new Map();
            let nextHttpId = 1;
            globalThis.__PRISM_DISPATCH_HTTP = (id, res) => {{
              const pending = httpPending.get(id);
              if (!pending) return;
              httpPending.delete(id);
              if (res && res.error) pending.reject(new Error(res.error));
              else pending.resolve(res);
            }};
            globalThis.prism.http = {{
              request(opts) {{
                const id = nextHttpId++;
                return new Promise((resolve, reject) => {{
                  httpPending.set(id, {{ resolve, reject }});
                  post({{
                    op: 'http_request',
                    id,
                    url: String(opts?.url || ''),
                    method: String(opts?.method || 'GET'),
                    headers: opts?.headers || {{}},
                    body: opts?.body != null ? String(opts.body) : null,
                  }});
                }});
              }},
            }};
            const pendingRpc = new Map();
            let nextRpcId = 1;
            globalThis.__PRISM_RESOLVE_IPC = (id, ok, value) => {{
              const entry = pendingRpc.get(id);
              if (!entry) return;
              pendingRpc.delete(id);
              if (ok) entry.resolve(value);
              else entry.reject(new Error(String(value)));
            }};
            const invoke = (method, args = {{}}) => new Promise((resolve, reject) => {{
              const id = nextRpcId++;
              pendingRpc.set(id, {{ resolve, reject }});
              post({{ op: 'rpc', id, method, args }});
            }});
            globalThis.prism.clipboard = {{
              readText: () => invoke('clipboard.readText'),
              writeText: (text) => invoke('clipboard.writeText', {{ text: String(text ?? '') }}),
            }};
            globalThis.prism.dialog = {{
              openFile: (opts = {{}}) => invoke('dialog.openFile', opts),
              openFolder: (opts = {{}}) => invoke('dialog.openFolder', opts),
              saveFile: (opts = {{}}) => invoke('dialog.saveFile', opts),
              message: (message, title = '') => invoke('dialog.message', {{ message: String(message ?? ''), title: String(title ?? '') }}),
              confirm: (message, title = '') => invoke('dialog.confirm', {{ message: String(message ?? ''), title: String(title ?? '') }}),
            }};
            globalThis.prism.fs = {{
              readText: (path) => invoke('fs.readText', {{ path: String(path) }}),
              writeText: (path, content) => invoke('fs.writeText', {{ path: String(path), content: String(content ?? '') }}),
              exists: (path) => invoke('fs.exists', {{ path: String(path) }}),
              listDir: (path) => invoke('fs.listDir', {{ path: String(path) }}),
              mkdir: (path) => invoke('fs.mkdir', {{ path: String(path) }}),
              remove: (path) => invoke('fs.remove', {{ path: String(path) }}),
            }};
            globalThis.prism.shell = {{
              openUrl: (url) => invoke('shell.openUrl', {{ url: String(url) }}),
              openPath: (path) => invoke('shell.openPath', {{ path: String(path) }}),
            }};
            globalThis.prism.notify = {{
              send: (title, body = '') => invoke('notify.send', {{ title: String(title ?? ''), body: String(body ?? '') }}),
            }};
        }})();"#
    );

    let mut web_context = WebContext::new(Some(webview_data_dir(&app_config.config.app_id)));
    let mut builder = WebViewBuilder::new_with_web_context(&mut web_context)
        .with_initialization_script(
            r#"document.addEventListener('contextmenu', (event) => event.preventDefault());"#,
        )
        .with_initialization_script(&storage_script)
        .with_ipc_handler({
            let state = Arc::clone(state);
            move |request| {
                let body = request.body();
                if let Ok(msg) = serde_json::from_str::<serde_json::Value>(body) {
                    match msg.get("op").and_then(|v| v.as_str()) {
                        Some("window") => {
                            use prism_js::WindowAction;
                            let action = msg.get("action").and_then(|v| v.as_str()).unwrap_or("");
                            let a = msg.get("a").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let b = msg.get("b").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let act = match action {
                                "setTitle" => Some(WindowAction::SetTitle(
                                    msg.get("title")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .to_string(),
                                )),
                                "minimize" => Some(WindowAction::Minimize),
                                "maximize" => Some(WindowAction::Maximize),
                                "unmaximize" => Some(WindowAction::Unmaximize),
                                "fullscreen" => Some(WindowAction::SetFullscreen(a != 0.0)),
                                "alwaysOnTop" => Some(WindowAction::SetAlwaysOnTop(a != 0.0)),
                                "decorations" => Some(WindowAction::SetDecorations(a != 0.0)),
                                "resizable" => Some(WindowAction::SetResizable(a != 0.0)),
                                "size" => Some(WindowAction::SetSize(a, b)),
                                "position" => Some(WindowAction::SetPosition(a, b)),
                                "center" => Some(WindowAction::Center),
                                "show" => Some(WindowAction::Show),
                                "hide" => Some(WindowAction::Hide),
                                "focus" => Some(WindowAction::Focus),
                                "setTheme" => {
                                    let t = msg
                                        .get("theme")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("system");
                                    let mapped = match t {
                                        "dark" | "light" => Some(t.to_string()),
                                        _ => None,
                                    };
                                    Some(WindowAction::SetTheme(mapped))
                                }
                                _ => None,
                            };
                            if let Some(act) = act {
                                let mut g = state.lock().unwrap();
                                g.pending_window_actions.push(act);
                                g.async_queue.lock().unwrap().wake();
                            }
                            return;
                        }
                        Some("quit") => {
                            let mut g = state.lock().unwrap();
                            g.should_quit = true;
                            g.async_queue.lock().unwrap().wake();
                            return;
                        }
                        Some("menu_set_bar") => {
                            if let Some(menus_val) = msg.get("menus")
                                && let Ok(menus) =
                                    serde_json::from_value::<Vec<prism_core::MenuBarItemConfig>>(
                                        menus_val.clone(),
                                    )
                            {
                                let mut g = state.lock().unwrap();
                                g.pending_window_actions
                                    .push(prism_js::WindowAction::SetMenuBar(menus));
                                g.async_queue.lock().unwrap().wake();
                            }
                            return;
                        }
                        Some("rpc") => {
                            let id = msg.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                            let method = msg
                                .get("method")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string();
                            let args = msg.get("args").cloned().unwrap_or(serde_json::Value::Null);
                            let (permissions, app_name, scripts, async_queue) = {
                                let g = state.lock().unwrap();
                                (
                                    g.permissions.clone(),
                                    g.app_name.clone(),
                                    Arc::clone(&g.pending_webview_scripts),
                                    Arc::clone(&g.async_queue),
                                )
                            };
                            std::thread::spawn(move || {
                                let (ok, payload_json) = match prism_js::handle_webview_rpc(
                                    &permissions,
                                    &app_name,
                                    &method,
                                    &args,
                                ) {
                                    Ok(val) => (
                                        true,
                                        serde_json::to_string(&val)
                                            .unwrap_or_else(|_| "null".to_string()),
                                    ),
                                    Err(err) => (
                                        false,
                                        serde_json::to_string(&err)
                                            .unwrap_or_else(|_| "\"RPC error\"".to_string()),
                                    ),
                                };
                                let script = format!(
                                    "globalThis.__PRISM_RESOLVE_IPC?.({id}, {ok}, {payload_json});"
                                );
                                scripts.lock().unwrap().push(script);
                                async_queue.lock().unwrap().wake();
                            });
                            return;
                        }
                        Some("http_request") => {
                            let id = msg.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                            let url = msg.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string();
                            let method = msg.get("method").and_then(|v| v.as_str()).unwrap_or("GET").to_ascii_uppercase();
                            let body_str = msg.get("body").and_then(|v| v.as_str()).map(|s| s.to_string());
                            let headers: Vec<(String, String)> = msg
                                .get("headers")
                                .and_then(|v| v.as_object())
                                .map(|obj| {
                                    obj.iter()
                                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                                        .collect()
                                })
                                .unwrap_or_default();
                            let (allowed, async_q) = {
                                let g = state.lock().unwrap();
                                (g.permissions.http, Arc::clone(&g.async_queue))
                            };
                            if !allowed {
                                let payload = serde_json::json!({
                                    "error": "Permission denied: enable permissions.http in prism.config.json"
                                }).to_string();
                                pending_http_responses().lock().unwrap().push((id, payload));
                                async_q.lock().unwrap().wake();
                                return;
                            }
                            std::thread::spawn(move || {
                                let agent = ureq::Agent::config_builder()
                                    .http_status_as_error(false)
                                    .build()
                                    .new_agent();
                                let res = match method.as_str() {
                                    "POST" => {
                                        let mut r = agent.post(&url);
                                        for (k, v) in &headers { r = r.header(k, v); }
                                        r.send(body_str.unwrap_or_default().as_bytes())
                                    }
                                    "PUT" => {
                                        let mut r = agent.put(&url);
                                        for (k, v) in &headers { r = r.header(k, v); }
                                        r.send(body_str.unwrap_or_default().as_bytes())
                                    }
                                    "PATCH" => {
                                        let mut r = agent.patch(&url);
                                        for (k, v) in &headers { r = r.header(k, v); }
                                        r.send(body_str.unwrap_or_default().as_bytes())
                                    }
                                    "DELETE" => {
                                        let mut r = agent.delete(&url);
                                        for (k, v) in &headers { r = r.header(k, v); }
                                        r.call()
                                    }
                                    _ => {
                                        let mut r = agent.get(&url);
                                        for (k, v) in &headers { r = r.header(k, v); }
                                        r.call()
                                    }
                                };
                                let payload = match res {
                                    Ok(mut resp) => {
                                        let status = resp.status().as_u16();
                                        let ok = (200..300).contains(&status);
                                        let text = resp.body_mut().read_to_string().unwrap_or_default();
                                        serde_json::json!({ "ok": ok, "status": status, "text": text }).to_string()
                                    }
                                    Err(err) => serde_json::json!({ "error": err.to_string() }).to_string(),
                                };
                                pending_http_responses().lock().unwrap().push((id, payload));
                                async_q.lock().unwrap().wake();
                            });
                            return;
                        }
                        _ => {}
                    }
                }
                apply_webview_storage_message(&state, body);
            }
        });

    if !app_config.frontend_assets.is_empty() {
        let assets = app_config.frontend_assets.clone();
        builder = builder.with_custom_protocol("prism".to_string(), move |_id, request| {
            let key = request.uri().path().trim_start_matches('/');
            let Some(bytes) = assets.get(key) else {
                return Response::builder()
                    .status(404)
                    .body(Cow::Owned(b"Not found".to_vec()))
                    .unwrap();
            };
            Response::builder()
                .header("Content-Type", frontend_content_type(key))
                .body(Cow::Owned(bytes.clone()))
                .unwrap()
        });
    } else if let Some(frontend_root) = packaged_frontend_root {
        builder = builder.with_custom_protocol("prism".to_string(), move |_id, request| {
            let key = request.uri().path().trim_start_matches('/');
            if key.is_empty() || key.contains("..") {
                return Response::builder()
                    .status(400)
                    .body(Cow::Owned(b"Invalid frontend path".to_vec()))
                    .unwrap();
            }
            let path = frontend_root.join(key);
            let Ok(bytes) = std::fs::read(&path) else {
                return Response::builder()
                    .status(404)
                    .body(Cow::Owned(b"Not found".to_vec()))
                    .unwrap();
            };
            Response::builder()
                .header("Content-Type", frontend_content_type(key))
                .body(Cow::Owned(bytes))
                .unwrap()
        });
    }

    match builder
        .with_url(&url)
        .with_devtools(frontend.devtools)
        .build(window)
    {
        Ok(view) => Some(view),
        Err(err) => {
            eprintln!("[Prism] Failed to create WebView: {err}");
            None
        }
    }
}

#[cfg(not(feature = "webview"))]
pub(crate) fn create_webview(
    _app_config: &PrismAppConfig,
    _state: &Arc<Mutex<SharedState>>,
    _window: &Window,
) -> Option<WebViewHandle> {
    eprintln!(
        "[Prism] This runtime was built without WebView support. Rebuild with: cargo build --release -p prism-cli --features webview"
    );
    None
}

#[cfg(feature = "webview")]
pub(crate) fn dispatch_event(webview: &WebViewHandle, script: &str) {
    if let Err(error) = webview.evaluate_script(script) {
        eprintln!("[Prism] lifecycle event dispatch failed: {error}");
    }
}

#[cfg(not(feature = "webview"))]
pub(crate) fn dispatch_event(_webview: &WebViewHandle, _script: &str) {}

#[cfg(all(test, feature = "webview"))]
mod tests {
    use super::{frontend_content_type, webview_data_dir};

    #[test]
    fn resolves_frontend_mime_types_and_creates_data_dir() {
        assert_eq!(
            frontend_content_type("index.html"),
            "text/html; charset=utf-8"
        );
        assert_eq!(
            frontend_content_type("assets/app.mjs"),
            "text/javascript; charset=utf-8"
        );
        assert_eq!(
            frontend_content_type("styles.css"),
            "text/css; charset=utf-8"
        );
        assert_eq!(frontend_content_type("logo.svg"), "image/svg+xml");
        assert_eq!(
            frontend_content_type("data.bin"),
            "application/octet-stream"
        );

        let app_id = format!("com.prism.test-{}", std::process::id());
        let dir = webview_data_dir(&app_id);
        assert!(dir.is_dir());
        let _ = std::fs::remove_dir_all(dir.parent().unwrap_or(&dir));
    }
}
