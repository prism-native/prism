mod bindings;

use std::sync::{Arc, Mutex};

use prism_core::{ElementId, PermissionsConfig, UiTree};
use rquickjs::{Context, Runtime};

const PRISM_SDK_JS: &str = include_str!("sdk.js");

#[derive(Default)]
pub struct SharedState {
    pub tree: UiTree,
    pub pending_title: Option<String>,
    pub should_quit: bool,
    pub permissions: PermissionsConfig,
}

pub struct JsEngine {
    _runtime: Runtime,
    context: Context,
    state: Arc<Mutex<SharedState>>,
}

impl JsEngine {
    pub fn new(state: Arc<Mutex<SharedState>>) -> Result<Self, String> {
        let runtime = Runtime::new().map_err(|e| format!("QuickJS runtime error: {e}"))?;
        let context = Context::full(&runtime).map_err(|e| format!("QuickJS context error: {e}"))?;

        context.with(|ctx| -> Result<(), String> {
            bindings::register_all(&ctx, &state)?;
            ctx.eval::<(), _>(PRISM_SDK_JS)
                .map_err(|e| format!("SDK bootstrap error: {e}"))?;
            Ok(())
        })?;

        Ok(Self {
            _runtime: runtime,
            context,
            state,
        })
    }

    pub fn eval_script(&self, source: &str) -> Result<(), String> {
        self.context.with(|ctx| {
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
        })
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

    pub fn state(&self) -> &Arc<Mutex<SharedState>> {
        &self.state
    }

    fn eval_and_log(&self, script: &str) {
        if let Err(err) = self.eval_script(script) {
            eprintln!("{err}");
        }
    }
}
