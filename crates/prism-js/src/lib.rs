pub mod async_state;
mod bindings;
pub mod builtin_plugins;
mod module_loader;
pub mod ts;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock};

use prism_core::{ElementId, PermissionsConfig, PluginRegistry, UiTree};
use rquickjs::{Context, Module, Runtime};

pub use async_state::{
    AsyncQueue, FsWatchEvent, HttpResult, NotificationEvent, ProcessResult, ProcessStreamEvent,
    ProcessStreamKind, WakeCallback, WsEvent, WsEventKind,
};
pub use bindings::{apply_webview_storage_message, webview_storage_snapshot};
pub use module_loader::normalize_virtual_path;
pub use ts::transpile_ts;

const PRISM_SDK_MODULES: &[(&str, &str)] = &[
    ("sdk/core.ts", include_str!("sdk/core.ts")),
    ("sdk/signals.ts", include_str!("sdk/signals.ts")),
    ("sdk/ui.ts", include_str!("sdk/ui.ts")),
    ("sdk/jsx.ts", include_str!("sdk/jsx.ts")),
    ("sdk/os.ts", include_str!("sdk/os.ts")),
    ("sdk/test.ts", include_str!("sdk/test.ts")),
];

fn compiled_sdk_modules() -> &'static [(&'static str, String)] {
    static CACHE: OnceLock<Vec<(&'static str, String)>> = OnceLock::new();
    CACHE.get_or_init(|| {
        PRISM_SDK_MODULES
            .iter()
            .map(|(name, src)| {
                let js = transpile_ts(name, src).expect("built-in Prism SDK must transpile");
                (*name, js)
            })
            .collect()
    })
}

/// Adds opt-in compatibility modules for framework-shaped application code.
/// These are deliberately small adapters over Prism primitives; they are not
/// the browser DOM versions of React or Vue.
pub fn frontend_modules(adapters: &[String], enabled: bool) -> HashMap<String, String> {
    if !enabled {
        return HashMap::new();
    }
    let mut modules = HashMap::new();
    for adapter in adapters {
        match adapter.to_ascii_lowercase().as_str() {
            "react" => {
                let source = transpile_ts("react.ts", include_str!("sdk/frameworks/react.ts"))
                    .expect("built-in React adapter must transpile");
                modules.insert("react".to_string(), source);
            }
            "vue" => {
                let source = transpile_ts("vue.ts", include_str!("sdk/frameworks/vue.ts"))
                    .expect("built-in Vue adapter must transpile");
                modules.insert("vue".to_string(), source);
            }
            _ => {}
        }
    }
    modules
}

#[derive(Debug, Clone)]
pub struct WindowSpawnRequest {
    pub id: String,
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub root_id: ElementId,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub x: i32,
    pub y: i32,
    pub is_primary: bool,
}

#[derive(Debug, Clone)]
pub enum WindowAction {
    SetTitle(String),
    Minimize,
    Maximize,
    Unmaximize,
    SetFullscreen(bool),
    SetAlwaysOnTop(bool),
    SetDecorations(bool),
    SetResizable(bool),
    SetSize(f64, f64),
    SetPosition(f64, f64),
    Center,
    Show,
    Hide,
    Focus,
    PopupContextMenu(Vec<(String, String)>),
    SetMenuBar(Vec<prism_core::MenuBarItemConfig>),
}

#[derive(Debug, Clone)]
pub enum TrayAction {
    Create {
        tooltip: String,
        items: Vec<(String, String)>,
    },
    SetTooltip(String),
    Destroy,
}

#[derive(Debug, Clone)]
pub enum GlobalShortcutAction {
    Register(String),
    UnregisterAll,
}

pub struct SharedState {
    pub app_id: String,
    pub app_name: String,
    pub app_version: String,
    pub theme: String,
    pub tree: UiTree,
    pub pending_window_actions: Vec<WindowAction>,
    pub pending_tray_actions: Vec<TrayAction>,
    pub pending_global_shortcuts: Vec<GlobalShortcutAction>,
    pub pending_windows: Vec<WindowSpawnRequest>,
    pub pending_close_windows: Vec<String>,
    pub should_quit: bool,
    pub permissions: PermissionsConfig,
    pub plugins: PluginRegistry,
    pub displays: Vec<DisplayInfo>,
    pub pending_fonts: Vec<String>,
    pub loaded_font_families: Vec<String>,
    pub async_queue: Arc<Mutex<AsyncQueue>>,
    pub fs_watchers: Arc<Mutex<HashSet<u64>>>,
}

impl Default for SharedState {
    fn default() -> Self {
        let mut plugins = PluginRegistry::new();
        builtin_plugins::register_builtin_plugins(&mut plugins);
        Self {
            app_id: "com.prism.app".to_string(),
            app_name: "prism-app".to_string(),
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            theme: "dark".to_string(),
            tree: UiTree::new(),
            pending_window_actions: Vec::new(),
            pending_tray_actions: Vec::new(),
            pending_global_shortcuts: Vec::new(),
            pending_windows: Vec::new(),
            pending_close_windows: Vec::new(),
            should_quit: false,
            permissions: PermissionsConfig::default(),
            plugins,
            displays: Vec::new(),
            pending_fonts: Vec::new(),
            loaded_font_families: Vec::new(),
            async_queue: Arc::new(Mutex::new(AsyncQueue::default())),
            fs_watchers: Arc::new(Mutex::new(HashSet::new())),
        }
    }
}

pub struct JsEngine {
    _runtime: Runtime,
    context: Context,
    state: Arc<Mutex<SharedState>>,
}

impl JsEngine {
    pub fn new(state: Arc<Mutex<SharedState>>) -> Result<Self, String> {
        Self::with_base_dir(state, None)
    }

    pub fn with_base_dir(
        state: Arc<Mutex<SharedState>>,
        base_dir: Option<PathBuf>,
    ) -> Result<Self, String> {
        Self::with_virtual_modules(state, base_dir, HashMap::new())
    }

    pub fn with_virtual_modules(
        state: Arc<Mutex<SharedState>>,
        base_dir: Option<PathBuf>,
        virtual_modules: HashMap<String, String>,
    ) -> Result<Self, String> {
        let vmods = Arc::new(virtual_modules);
        let runtime = Runtime::new().map_err(|e| format!("QuickJS runtime error: {e}"))?;
        // Keep QuickJS heap compact by triggering GC after ~2 MB of allocations.
        runtime.set_gc_threshold(2 * 1024 * 1024);
        runtime.set_loader(
            module_loader::PrismResolver::new(base_dir, Arc::clone(&vmods)),
            module_loader::PrismLoader::new(vmods),
        );
        let context = Context::full(&runtime).map_err(|e| format!("QuickJS context error: {e}"))?;

        context.with(|ctx| -> Result<(), String> {
            bindings::register_all(&ctx, &state)?;
            for (name, js) in compiled_sdk_modules() {
                ctx.eval::<(), _>(js.as_str())
                    .map_err(|e| format!("SDK bootstrap error ({name}): {e}"))?;
            }
            Ok(())
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
            state,
        })
    }

    pub fn eval_script(&self, source: &str) -> Result<(), String> {
        let res = self.context.with(|ctx| {
            ctx.eval::<(), _>(source).map_err(|e| {
                let caught = ctx.catch();
                if let Some(exc) = caught.as_exception() {
                    let msg = exc.message().unwrap_or_else(|| e.to_string());
                    if let Some(stack) = exc.stack() {
                        return format!("{msg}\n{stack}");
                    }
                    return msg;
                }
                format!("JS error: {e}")
            })
        });
        self.run_pending_jobs();
        res
    }

    /// Evaluates an entry file as an ES module, supporting multi-file `import`/`export`.
    pub fn eval_module(&self, name: &str, source: &str) -> Result<(), String> {
        let res = self.context.with(|ctx| {
            let format_err = |e: rquickjs::Error| {
                let caught = ctx.catch();
                if let Some(exc) = caught.as_exception() {
                    let msg = exc.message().unwrap_or_else(|| e.to_string());
                    if let Some(stack) = exc.stack() {
                        return format!("{msg}\n{stack}");
                    }
                    return msg;
                }
                format!("JS module error: {e}")
            };

            let declared = Module::declare(ctx.clone(), name, source).map_err(format_err)?;
            let (_evaluated, promise) = declared.eval().map_err(format_err)?;
            let _ = ctx.drain_jobs();
            promise.finish::<()>().map_err(format_err)
        });
        self.run_pending_jobs();
        res
    }

    pub fn run_pending_jobs(&self) {
        self.context.with(|ctx| {
            if let Err(err) = ctx.drain_jobs() {
                eprintln!("[JS Async Job Error] {err:?}");
            }
        });
    }

    pub fn dispatch_click(&self, id: ElementId) {
        self.eval_and_log(&format!("prism._dispatchClick({id});"));
    }

    pub fn dispatch_context_menu(&self, id: ElementId, x: f32, y: f32) -> bool {
        let script = format!("prism._dispatchContextMenu({id}, {x}, {y})");
        let handled = self
            .context
            .with(|ctx| ctx.eval::<bool, _>(script.as_str()).unwrap_or(false));
        self.run_pending_jobs();
        handled
    }

    pub fn dispatch_change_str(&self, id: ElementId, val: &str) {
        let escaped = serde_json::to_string(val).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchChange({id}, {escaped});"));
    }

    pub fn dispatch_change_bool(&self, id: ElementId, val: bool) {
        self.eval_and_log(&format!("prism._dispatchChange({id}, {val});"));
    }

    pub fn dispatch_change_num(&self, id: ElementId, val: f32) {
        self.eval_and_log(&format!("prism._dispatchChange({id}, {val});"));
    }

    pub fn dispatch_submit(&self, id: ElementId, val: &str) {
        let escaped = serde_json::to_string(val).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchSubmit({id}, {escaped});"));
    }

    pub fn dispatch_menu(&self, menu_id: &str) {
        let escaped = serde_json::to_string(menu_id).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchMenu({escaped});"));
    }

    pub fn dispatch_timer(&self, timer_id: u64) {
        self.eval_and_log(&format!("prism._dispatchTimer({timer_id});"));
    }

    pub fn dispatch_http_result(&self, res: &HttpResult) {
        let body_json = serde_json::to_string(&res.body).unwrap_or_else(|_| "\"\"".to_string());
        let err_json = match &res.error {
            Some(e) => serde_json::to_string(e).unwrap_or_else(|_| "\"error\"".to_string()),
            None => "null".to_string(),
        };
        self.eval_and_log(&format!(
            "prism._dispatchHttp({}, {}, {}, {});",
            res.id, res.status, body_json, err_json
        ));
    }

    pub fn dispatch_process_result(&self, res: &ProcessResult) {
        let stdout = serde_json::to_string(&res.stdout).unwrap_or_else(|_| "\"\"".to_string());
        let stderr = serde_json::to_string(&res.stderr).unwrap_or_else(|_| "\"\"".to_string());
        let error = match &res.error {
            Some(e) => serde_json::to_string(e).unwrap_or_else(|_| "\"error\"".to_string()),
            None => "null".to_string(),
        };
        self.eval_and_log(&format!(
            "prism._dispatchProcess({}, {}, {}, {}, {});",
            res.id, res.status, stdout, stderr, error
        ));
    }

    pub fn dispatch_process_stream(&self, ev: &ProcessStreamEvent) {
        let (kind, text, code) = match &ev.kind {
            ProcessStreamKind::Stdout(s) => ("stdout", s.as_str(), 0),
            ProcessStreamKind::Stderr(s) => ("stderr", s.as_str(), 0),
            ProcessStreamKind::Exit(c) => ("exit", "", *c),
            ProcessStreamKind::Error(e) => ("error", e.as_str(), -1),
        };
        let text_json = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!(
            "prism._dispatchProcessStream({}, \"{}\", {}, {});",
            ev.id, kind, text_json, code
        ));
    }

    pub fn dispatch_file_drop(&self, path: &str) {
        let escaped = serde_json::to_string(path).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchFileDrop({escaped});"));
    }

    pub fn dispatch_theme_change(&self, theme: &str) {
        let escaped = serde_json::to_string(theme).unwrap_or_else(|_| "\"dark\"".to_string());
        self.eval_and_log(&format!("prism._dispatchTheme({escaped});"));
    }

    pub fn dispatch_resize(&self, width: f32, height: f32) {
        self.eval_and_log(&format!("prism._dispatchResize({width}, {height});"));
    }

    pub fn dispatch_fs_watch(&self, watch_id: u64, path: &str) {
        let escaped = serde_json::to_string(path).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchFsWatch({watch_id}, {escaped});"));
    }

    pub fn dispatch_ws_event(&self, ev: &WsEvent) {
        let (kind, data) = match &ev.kind {
            WsEventKind::Open => ("open", ""),
            WsEventKind::Message(m) => ("message", m.as_str()),
            WsEventKind::Close => ("close", ""),
            WsEventKind::Error(e) => ("error", e.as_str()),
        };
        let data_json = serde_json::to_string(data).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!(
            "prism._dispatchWs({}, \"{}\", {});",
            ev.id, kind, data_json
        ));
    }

    pub fn dispatch_global_shortcut(&self, combo: &str) {
        let escaped = serde_json::to_string(combo).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchGlobalShortcut({escaped});"));
    }

    pub fn dispatch_deep_link(&self, url: &str) {
        let escaped = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchDeepLink({escaped});"));
    }

    pub fn dispatch_event<T: serde::Serialize>(&self, name: &str, payload: &T) {
        let name = serde_json::to_string(name).unwrap_or_else(|_| "\"\"".to_string());
        let payload = serde_json::to_string(payload).unwrap_or_else(|_| "null".to_string());
        self.eval_and_log(&format!(
            "globalThis.prism?.events?.emit({name}, {payload})"
        ));
    }

    pub fn dispatch_shortcut(&self, combo: &str) -> bool {
        let escaped = serde_json::to_string(combo).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!("prism._dispatchShortcut({escaped})");
        let handled = self
            .context
            .with(|ctx| ctx.eval::<bool, _>(script.as_str()).unwrap_or(false));
        self.run_pending_jobs();
        handled
    }

    pub fn eval_string(&self, script: &str) -> Result<String, String> {
        let res = self.context.with(|ctx| {
            ctx.eval::<String, _>(script).map_err(|e| {
                let caught = ctx.catch();
                if let Some(exc) = caught.as_exception() {
                    return exc.message().unwrap_or_else(|| e.to_string());
                }
                e.to_string()
            })
        });
        self.run_pending_jobs();
        res
    }

    pub fn state(&self) -> &Arc<Mutex<SharedState>> {
        &self.state
    }

    pub fn run_gc(&self) {
        self._runtime.run_gc();
    }

    pub fn memory_usage_bytes(&self) -> usize {
        self._runtime.memory_usage().memory_used_size as usize
    }

    fn eval_and_log(&self, script: &str) {
        if let Err(err) = self.eval_script(script) {
            eprintln!("{err}");
        }
    }
}

#[cfg(test)]
#[allow(clippy::arc_with_non_send_sync)]
mod tests {
    use super::*;

    #[test]
    fn transpiles_typescript_and_jsx() {
        let src = r#"
            interface Props { label: string }
            const view = (p: Props) => <box><text>{p.label}</text></box>;
        "#;
        let out = transpile_ts("app.tsx", src).expect("TSX should transpile");
        assert!(out.contains("prism.h("));
        assert!(!out.contains("interface Props"));
    }

    #[test]
    fn js_engine_builds_reactive_ui_tree() {
        let state = Arc::new(Mutex::new(SharedState::default()));
        let js = JsEngine::new(Arc::clone(&state)).expect("JsEngine should initialize");
        js.eval_script(
            r#"
            const count = prism.signal(1);
            const label = prism.ui.text(() => "Count: " + count());
            const root = prism.ui.box({}, [label]);
            prism.ui.mount(root);
            count.set(2);
            "#,
        )
        .expect("script should execute");

        let mut guard = state.lock().unwrap();
        guard.tree.compute_layout(800.0, 600.0);
        let items = guard.tree.paint_items();
        assert_eq!(items.len(), 2);
        assert_eq!(items[1].text.as_deref(), Some("Count: 2"));
    }

    #[test]
    fn fs_permission_denies_by_default() {
        let state = Arc::new(Mutex::new(SharedState::default()));
        let js = JsEngine::new(state).expect("JsEngine should initialize");
        let err = js
            .eval_string(r#"prism.fs.readText("Cargo.toml")"#)
            .expect_err("fs access should be denied when permissions.fs = false");
        assert!(err.to_lowercase().contains("permission"));
    }

    #[test]
    fn prism_dts_declares_core_sdk_surface() {
        let dts = include_str!("../../../prism.d.ts");
        for expected in [
            "interface PrismStyle",
            "interface PrismElement",
            "interface PrismSignal",
            "declare const prism:",
            "ui:",
            "fs:",
            "dialog:",
            "clipboard:",
            "updater:",
            "db:",
            "secrets:",
            "crypto:",
            "events:",
        ] {
            assert!(
                dts.contains(expected),
                "prism.d.ts is missing expected declaration: {expected}"
            );
        }
        // Ensure removed legacy aliases stay removed
        assert!(!dts.contains("\"flex-start\""));
        assert!(!dts.contains("\"flex-end\""));
        assert!(!dts.contains("getValue():"));
    }

    #[test]
    fn js_engine_gc_and_memory_usage() {
        let state = Arc::new(Mutex::new(SharedState::default()));
        let js = JsEngine::new(state).expect("JsEngine should initialize");
        assert!(js.memory_usage_bytes() > 0);
        js.eval_script("let tmp = Array.from({ length: 1000 }, (_, i) => i); tmp = null;")
            .expect("script should execute");
        js.run_gc();
        assert!(js.memory_usage_bytes() > 0);
    }
}
