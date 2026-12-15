pub mod async_state;
mod bindings;
pub mod builtin_plugins;
pub mod ts;

use std::sync::{Arc, Mutex};

use prism_core::{ElementId, PermissionsConfig, PluginRegistry, UiTree};
use rquickjs::{Context, Runtime};

pub use async_state::{AsyncQueue, HttpResult, WakeCallback};
pub use ts::transpile_ts;

const PRISM_SDK_MODULES: &[(&str, &str)] = &[
    ("sdk/core.ts", include_str!("sdk/core.ts")),
    ("sdk/signals.ts", include_str!("sdk/signals.ts")),
    ("sdk/ui.ts", include_str!("sdk/ui.ts")),
    ("sdk/jsx.ts", include_str!("sdk/jsx.ts")),
    ("sdk/os.ts", include_str!("sdk/os.ts")),
    ("sdk/test.ts", include_str!("sdk/test.ts")),
];

#[derive(Debug, Clone)]
pub struct WindowSpawnRequest {
    pub id: String,
    pub title: String,
    pub width: f64,
    pub height: f64,
    pub root_id: ElementId,
}

pub struct SharedState {
    pub app_name: String,
    pub app_version: String,
    pub tree: UiTree,
    pub pending_title: Option<String>,
    pub pending_windows: Vec<WindowSpawnRequest>,
    pub pending_close_windows: Vec<String>,
    pub should_quit: bool,
    pub permissions: PermissionsConfig,
    pub plugins: PluginRegistry,
    pub async_queue: AsyncQueue,
}

impl Default for SharedState {
    fn default() -> Self {
        let mut plugins = PluginRegistry::new();
        builtin_plugins::register_builtin_plugins(&mut plugins);
        Self {
            app_name: "prism-app".to_string(),
            app_version: "0.1.0".to_string(),
            tree: UiTree::new(),
            pending_title: None,
            pending_windows: Vec::new(),
            pending_close_windows: Vec::new(),
            should_quit: false,
            permissions: PermissionsConfig::default(),
            plugins,
            async_queue: AsyncQueue::default(),
        }
    }
}

pub struct JsEngine {
    runtime: Runtime,
    context: Context,
    state: Arc<Mutex<SharedState>>,
}

impl JsEngine {
    pub fn new(state: Arc<Mutex<SharedState>>) -> Result<Self, String> {
        let runtime = Runtime::new().map_err(|e| format!("QuickJS runtime error: {e}"))?;
        let context = Context::full(&runtime).map_err(|e| format!("QuickJS context error: {e}"))?;

        context.with(|ctx| -> Result<(), String> {
            bindings::register_all(&ctx, &state)?;
            for (name, src) in PRISM_SDK_MODULES {
                let js = transpile_ts(name, src)?;
                ctx.eval::<(), _>(js.as_str())
                    .map_err(|e| format!("SDK bootstrap error ({name}): {e}"))?;
            }
            Ok(())
        })?;

        Ok(Self {
            runtime,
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

    pub fn run_pending_jobs(&self) {
        while self.runtime.is_job_pending() {
            if let Err(err) = self.runtime.execute_pending_job() {
                eprintln!("[JS Async Job Error] {err}");
                break;
            }
        }
    }

    pub fn dispatch_click(&self, id: ElementId) {
        self.eval_and_log(&format!("prism._dispatchClick({id});"));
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

    pub fn dispatch_file_drop(&self, path: &str) {
        let escaped = serde_json::to_string(path).unwrap_or_else(|_| "\"\"".to_string());
        self.eval_and_log(&format!("prism._dispatchFileDrop({escaped});"));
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

    fn eval_and_log(&self, script: &str) {
        if let Err(err) = self.eval_script(script) {
            eprintln!("{err}");
        }
    }
}
