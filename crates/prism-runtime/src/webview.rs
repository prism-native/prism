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
    let storage_script = format!(
        r#"(() => {{
            const values = {storage};
            globalThis.__PRISM_STORAGE = values;
            globalThis.prism = globalThis.prism || {{}};
            globalThis.prism.storage = {{
              get: (key) => Object.prototype.hasOwnProperty.call(values, key) ? values[key] : null,
              set: (key, value) => {{ values[key] = String(value); window.ipc.postMessage(JSON.stringify({{ op: 'set', key, value: String(value) }})); }},
              remove: (key) => {{ delete values[key]; window.ipc.postMessage(JSON.stringify({{ op: 'remove', key }})); }},
              clear: () => {{ for (const key of Object.keys(values)) delete values[key]; window.ipc.postMessage(JSON.stringify({{ op: 'clear' }})); }},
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
              emit(name, payload = null) {{
                for (const handler of eventHandlers.get(String(name)) || []) handler(payload);
              }},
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
            move |request| apply_webview_storage_message(&state, request.body())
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
