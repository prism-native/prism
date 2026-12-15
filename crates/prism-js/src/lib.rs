use std::sync::{Arc, Mutex};

use prism_core::{ElementId, NodeKind, NodeStyle, UiTree};
use rquickjs::{Context, Function, Runtime};

#[derive(Default)]
pub struct SharedState {
    pub tree: UiTree,
    pub pending_title: Option<String>,
    pub should_quit: bool,
}

pub struct JsEngine {
    _runtime: Runtime,
    context: Context,
    state: Arc<Mutex<SharedState>>,
}

const PRISM_BOOTSTRAP_JS: &str = r#"
(function () {
  const clickHandlers = new Map();
  const menuHandlers = [];

  globalThis.console = {
    log: (...args) => __prism_log(args.map((a) => (typeof a === "object" ? JSON.stringify(a) : String(a))).join(" ")),
    error: (...args) => __prism_log("[ERROR] " + args.map(String).join(" ")),
  };

  function makeElement(id) {
    return {
      id,
      setText(text) {
        __prism_set_text(id, String(text));
        return this;
      },
      setStyle(style) {
        __prism_set_style(id, JSON.stringify(style || {}));
        return this;
      },
      append(...children) {
        for (const child of children.flat()) {
          if (child && typeof child.id === "number") {
            __prism_append_child(id, child.id);
          }
        }
        return this;
      },
      onClick(fn) {
        clickHandlers.set(id, fn);
        __prism_set_clickable(id, true);
        return this;
      },
    };
  }

  globalThis.prism = {
    ui: {
      box(style = {}, children = []) {
        const id = __prism_create_node("box", JSON.stringify(style), "");
        const el = makeElement(id);
        if (Array.isArray(children)) {
          el.append(...children);
        }
        return el;
      },
      text(content = "", style = {}) {
        const id = __prism_create_node("text", JSON.stringify(style), String(content));
        return makeElement(id);
      },
      button(label = "", style = {}, onClick = null) {
        const id = __prism_create_node("button", JSON.stringify(style), String(label));
        const el = makeElement(id);
        if (typeof onClick === "function") {
          el.onClick(onClick);
        }
        return el;
      },
      mount(rootElement) {
        if (rootElement && typeof rootElement.id === "number") {
          __prism_set_root(rootElement.id);
        }
      },
    },
    dialog: {
      openFile(title = "Select a file") {
        const result = __prism_open_file_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      alert(title = "Prism", message = "") {
        __prism_show_message(String(title), String(message));
      },
    },
    window: {
      setTitle(title) {
        __prism_set_window_title(String(title));
      },
    },
    app: {
      quit() {
        __prism_quit();
      },
      onMenu(fn) {
        if (typeof fn === "function") {
          menuHandlers.push(fn);
        }
      },
    },
    _dispatchClick(id) {
      const fn = clickHandlers.get(id);
      if (fn) fn();
    },
    _dispatchMenu(menuId) {
      for (const fn of menuHandlers) {
        fn(menuId);
      }
    },
  };
})();
"#;

impl JsEngine {
    pub fn new(state: Arc<Mutex<SharedState>>) -> Result<Self, String> {
        let runtime = Runtime::new().map_err(|e| format!("QuickJS runtime error: {e}"))?;
        let context = Context::full(&runtime).map_err(|e| format!("QuickJS context error: {e}"))?;

        context.with(|ctx| -> Result<(), String> {
            let globals = ctx.globals();

            {
                let s = Arc::clone(&state);
                let f = Function::new(
                    ctx.clone(),
                    move |kind: String, style_json: String, text: String| -> f64 {
                        let node_kind = match kind.as_str() {
                            "text" => NodeKind::Text,
                            "button" => NodeKind::Button,
                            _ => NodeKind::Box,
                        };
                        let style: NodeStyle =
                            serde_json::from_str(&style_json).unwrap_or_default();
                        let text_opt = if text.is_empty() { None } else { Some(text) };
                        let mut guard = s.lock().unwrap();
                        guard.tree.create_node(node_kind, style, text_opt) as f64
                    },
                )
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_create_node", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |id: f64| {
                    let mut guard = s.lock().unwrap();
                    guard.tree.set_root(id as ElementId);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_set_root", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |parent: f64, child: f64| {
                    let mut guard = s.lock().unwrap();
                    guard
                        .tree
                        .append_child(parent as ElementId, child as ElementId);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_append_child", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |id: f64, text: String| {
                    let mut guard = s.lock().unwrap();
                    guard.tree.set_text(id as ElementId, text);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_set_text", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |id: f64, style_json: String| {
                    let style: NodeStyle = serde_json::from_str(&style_json).unwrap_or_default();
                    let mut guard = s.lock().unwrap();
                    guard.tree.update_style(id as ElementId, style);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_set_style", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |id: f64, clickable: bool| {
                    let mut guard = s.lock().unwrap();
                    guard.tree.set_clickable(id as ElementId, clickable);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_set_clickable", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let f = Function::new(ctx.clone(), move |title: String| -> String {
                    rfd::FileDialog::new()
                        .set_title(&title)
                        .pick_file()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_open_file_dialog", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let f = Function::new(ctx.clone(), move |title: String, body: String| {
                    rfd::MessageDialog::new()
                        .set_title(&title)
                        .set_description(&body)
                        .set_buttons(rfd::MessageButtons::Ok)
                        .show();
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_show_message", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move |title: String| {
                    let mut guard = s.lock().unwrap();
                    guard.pending_title = Some(title);
                })
                .map_err(|e| e.to_string())?;
                globals
                    .set("__prism_set_window_title", f)
                    .map_err(|e| e.to_string())?;
            }

            {
                let s = Arc::clone(&state);
                let f = Function::new(ctx.clone(), move || {
                    let mut guard = s.lock().unwrap();
                    guard.should_quit = true;
                })
                .map_err(|e| e.to_string())?;
                globals.set("__prism_quit", f).map_err(|e| e.to_string())?;
            }

            {
                let f = Function::new(ctx.clone(), move |msg: String| {
                    println!("[JS] {msg}");
                })
                .map_err(|e| e.to_string())?;
                globals.set("__prism_log", f).map_err(|e| e.to_string())?;
            }

            ctx.eval::<(), _>(PRISM_BOOTSTRAP_JS)
                .map_err(|e| format!("Bootstrap eval error: {e}"))?;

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
                let catch = ctx.catch();
                format!("JS error: {e} ({catch:?})")
            })
        })
    }

    pub fn dispatch_click(&self, id: ElementId) {
        let script = format!("prism._dispatchClick({id});");
        if let Err(err) = self.eval_script(&script) {
            eprintln!("{err}");
        }
    }

    pub fn dispatch_menu(&self, menu_id: &str) {
        let escaped = serde_json::to_string(menu_id).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!("prism._dispatchMenu({escaped});");
        if let Err(err) = self.eval_script(&script) {
            eprintln!("{err}");
        }
    }

    pub fn state(&self) -> &Arc<Mutex<SharedState>> {
        &self.state
    }
}
