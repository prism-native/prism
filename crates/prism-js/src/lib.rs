use std::sync::{Arc, Mutex};

use prism_core::{ElementId, NodeKind, NodeStyle, PermissionsConfig, UiTree};
use rquickjs::{Context, Function, Runtime};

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

const PRISM_BOOTSTRAP_JS: &str = r##"
(function () {
  const clickHandlers = new Map();
  const changeHandlers = new Map();
  const submitHandlers = new Map();
  const menuHandlers = [];

  globalThis.console = {
    log: (...args) =>
      __prism_log(
        args
          .map((a) => (typeof a === "object" && a !== null ? JSON.stringify(a) : String(a)))
          .join(" ")
      ),
    warn: (...args) => __prism_log("[WARN] " + args.map(String).join(" ")),
    error: (...args) => __prism_log("[ERROR] " + args.map(String).join(" ")),
  };

  function makeElement(id) {
    return {
      id,
      setText(text) {
        __prism_set_text(id, String(text));
        return this;
      },
      getText() {
        return __prism_get_text(id);
      },
      setValue(val) {
        if (typeof val === "number") {
          __prism_set_value(id, val);
        } else {
          __prism_set_text(id, String(val));
        }
        return this;
      },
      getValue() {
        return __prism_get_text(id);
      },
      setChecked(checked) {
        __prism_set_checked(id, Boolean(checked));
        return this;
      },
      setPlaceholder(text) {
        __prism_set_placeholder(id, String(text));
        return this;
      },
      setStyle(style) {
        __prism_set_style(id, JSON.stringify(style || {}));
        return this;
      },
      setVisible(visible) {
        __prism_set_style(id, JSON.stringify({ display: visible ? "flex" : "none" }));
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
      remove(child) {
        if (child && typeof child.id === "number") {
          __prism_remove_child(id, child.id);
        }
        return this;
      },
      clear() {
        __prism_clear_children(id);
        return this;
      },
      onClick(fn) {
        clickHandlers.set(id, fn);
        __prism_set_clickable(id, true);
        return this;
      },
      onChange(fn) {
        changeHandlers.set(id, fn);
        return this;
      },
      onSubmit(fn) {
        submitHandlers.set(id, fn);
        return this;
      },
    };
  }

  globalThis.prism = {
    ui: {
      box(style = {}, children = []) {
        const id = __prism_create_node("box", JSON.stringify(style), "");
        const el = makeElement(id);
        if (Array.isArray(children)) el.append(...children);
        return el;
      },
      scroll(style = {}, children = []) {
        const id = __prism_create_node("scroll", JSON.stringify(style), "");
        const el = makeElement(id);
        if (Array.isArray(children)) el.append(...children);
        return el;
      },
      text(content = "", style = {}) {
        const id = __prism_create_node("text", JSON.stringify(style), String(content));
        return makeElement(id);
      },
      button(label = "", style = {}, onClick = null) {
        const id = __prism_create_node("button", JSON.stringify(style), String(label));
        const el = makeElement(id);
        if (typeof onClick === "function") el.onClick(onClick);
        return el;
      },
      input(opts = {}) {
        const style = opts.style || {};
        const value = opts.value != null ? String(opts.value) : "";
        const id = __prism_create_node("input", JSON.stringify(style), value);
        const el = makeElement(id);
        if (opts.placeholder) __prism_set_placeholder(id, String(opts.placeholder));
        if (opts.secure) __prism_set_secure(id, true);
        if (typeof opts.onChange === "function") el.onChange(opts.onChange);
        if (typeof opts.onSubmit === "function") el.onSubmit(opts.onSubmit);
        return el;
      },
      checkbox(opts = {}) {
        const style = opts.style || {};
        const label = opts.label != null ? String(opts.label) : "";
        const id = __prism_create_node("checkbox", JSON.stringify(style), label);
        const el = makeElement(id);
        if (opts.checked) __prism_set_checked(id, true);
        if (typeof opts.onChange === "function") el.onChange(opts.onChange);
        return el;
      },
      switch(opts = {}) {
        const style = opts.style || {};
        const label = opts.label != null ? String(opts.label) : "";
        const id = __prism_create_node("switch", JSON.stringify(style), label);
        const el = makeElement(id);
        if (opts.checked) __prism_set_checked(id, true);
        if (typeof opts.onChange === "function") el.onChange(opts.onChange);
        return el;
      },
      slider(opts = {}) {
        const style = opts.style || {};
        const id = __prism_create_node("slider", JSON.stringify(style), "");
        const el = makeElement(id);
        const min = opts.min != null ? Number(opts.min) : 0;
        const max = opts.max != null ? Number(opts.max) : 100;
        const step = opts.step != null ? Number(opts.step) : 1;
        const val = opts.value != null ? Number(opts.value) : min;
        __prism_set_range(id, min, max, step);
        __prism_set_value(id, val);
        if (typeof opts.onChange === "function") el.onChange(opts.onChange);
        return el;
      },
      progress(opts = {}) {
        const style = opts.style || {};
        const id = __prism_create_node("progress", JSON.stringify(style), "");
        const el = makeElement(id);
        const max = opts.max != null ? Number(opts.max) : 100;
        const val = opts.value != null ? Number(opts.value) : 0;
        __prism_set_range(id, 0, max, 1);
        __prism_set_value(id, val);
        return el;
      },
      divider(style = {}) {
        const id = __prism_create_node("divider", JSON.stringify(style), "");
        return makeElement(id);
      },
      badge(label = "", style = {}) {
        const id = __prism_create_node("badge", JSON.stringify(style), String(label));
        return makeElement(id);
      },
      tabs(opts = {}) {
        const items = opts.items || [];
        let activeId = opts.activeId || (items[0] && items[0].id);
        const buttons = new Map();
        const container = prism.ui.box(
          Object.assign(
            {
              flexDirection: "row",
              gap: 6,
              padding: 4,
              backgroundColor: "#0f172a",
              borderColor: "#1e293b",
              borderWidth: 1,
              borderRadius: 10,
            },
            opts.style || {}
          )
        );
        function refresh() {
          for (const item of items) {
            const btn = buttons.get(item.id);
            const isActive = item.id === activeId;
            btn.setStyle({
              backgroundColor: isActive ? "#2563eb" : "#00000000",
              hoverBackgroundColor: isActive ? "#3b82f6" : "#1e293b",
              color: isActive ? "#ffffff" : "#94a3b8",
            });
          }
        }
        for (const item of items) {
          const btn = prism.ui.button(
            item.label,
            {
              height: 32,
              paddingX: 14,
              borderRadius: 7,
              fontSize: 13,
            },
            () => {
              activeId = item.id;
              refresh();
              if (typeof opts.onChange === "function") opts.onChange(activeId);
            }
          );
          buttons.set(item.id, btn);
          container.append(btn);
        }
        refresh();
        container.setActive = (id) => {
          activeId = id;
          refresh();
        };
        return container;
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
      saveFile(title = "Save file") {
        const result = __prism_save_file_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      openFolder(title = "Select a folder") {
        const result = __prism_open_folder_dialog(String(title));
        return result.length > 0 ? result : null;
      },
      alert(title = "Prism", message = "") {
        __prism_show_message(String(title), String(message));
      },
    },
    fs: {
      readText(path) {
        const res = __prism_fs_read_text(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return res;
      },
      writeText(path, content) {
        const res = __prism_fs_write_text(String(path), String(content));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return true;
      },
      exists(path) {
        return __prism_fs_exists(String(path));
      },
      readDir(path) {
        const res = __prism_fs_read_dir(String(path));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
      },
    },
    env: {
      os() {
        return __prism_env_os();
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
        if (typeof fn === "function") menuHandlers.push(fn);
      },
    },
    _dispatchClick(id) {
      const fn = clickHandlers.get(id);
      if (fn) fn();
    },
    _dispatchChange(id, value) {
      const fn = changeHandlers.get(id);
      if (fn) fn(value);
    },
    _dispatchSubmit(id, value) {
      const fn = submitHandlers.get(id);
      if (fn) fn(value);
    },
    _dispatchMenu(menuId) {
      for (const fn of menuHandlers) fn(menuId);
    },
  };
})();
"##;

impl JsEngine {
    pub fn new(state: Arc<Mutex<SharedState>>) -> Result<Self, String> {
        let runtime = Runtime::new().map_err(|e| format!("QuickJS runtime error: {e}"))?;
        let context = Context::full(&runtime).map_err(|e| format!("QuickJS context error: {e}"))?;

        context.with(|ctx| -> Result<(), String> {
            let globals = ctx.globals();

            macro_rules! bind {
                ($name:expr, $closure:expr) => {
                    let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
                    globals.set($name, f).map_err(|e| e.to_string())?;
                };
            }

            {
                let s = Arc::clone(&state);
                bind!(
                    "__prism_create_node",
                    move |kind: String, style_json: String, text: String| -> f64 {
                        let node_kind = match kind.as_str() {
                            "scroll" => NodeKind::Scroll,
                            "text" => NodeKind::Text,
                            "button" => NodeKind::Button,
                            "input" => NodeKind::Input,
                            "checkbox" => NodeKind::Checkbox,
                            "switch" => NodeKind::Switch,
                            "slider" => NodeKind::Slider,
                            "progress" => NodeKind::Progress,
                            "divider" => NodeKind::Divider,
                            "badge" => NodeKind::Badge,
                            _ => NodeKind::Box,
                        };
                        let style: NodeStyle =
                            serde_json::from_str(&style_json).unwrap_or_default();
                        let text_opt = if text.is_empty() && node_kind != NodeKind::Input {
                            None
                        } else {
                            Some(text)
                        };
                        let mut guard = s.lock().unwrap();
                        guard.tree.create_node(node_kind, style, text_opt) as f64
                    }
                );
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_root", move |id: f64| {
                    s.lock().unwrap().tree.set_root(id as ElementId);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_append_child", move |parent: f64, child: f64| {
                    s.lock()
                        .unwrap()
                        .tree
                        .append_child(parent as ElementId, child as ElementId);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_remove_child", move |parent: f64, child: f64| {
                    s.lock()
                        .unwrap()
                        .tree
                        .remove_child(parent as ElementId, child as ElementId);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_clear_children", move |parent: f64| {
                    s.lock().unwrap().tree.clear_children(parent as ElementId);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_text", move |id: f64, text: String| {
                    s.lock().unwrap().tree.set_text(id as ElementId, text);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_get_text", move |id: f64| -> String {
                    s.lock().unwrap().tree.get_text(id as ElementId)
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_placeholder", move |id: f64, text: String| {
                    s.lock()
                        .unwrap()
                        .tree
                        .set_placeholder(id as ElementId, text);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_checked", move |id: f64, checked: bool| {
                    s.lock().unwrap().tree.set_checked(id as ElementId, checked);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_value", move |id: f64, value: f64| {
                    s.lock()
                        .unwrap()
                        .tree
                        .set_value(id as ElementId, value as f32);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!(
                    "__prism_set_range",
                    move |id: f64, min: f64, max: f64, step: f64| {
                        s.lock().unwrap().tree.set_range(
                            id as ElementId,
                            min as f32,
                            max as f32,
                            step as f32,
                        );
                    }
                );
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_secure", move |id: f64, secure: bool| {
                    s.lock().unwrap().tree.set_secure(id as ElementId, secure);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_style", move |id: f64, style_json: String| {
                    let style: NodeStyle = serde_json::from_str(&style_json).unwrap_or_default();
                    s.lock().unwrap().tree.update_style(id as ElementId, style);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_clickable", move |id: f64, clickable: bool| {
                    s.lock()
                        .unwrap()
                        .tree
                        .set_clickable(id as ElementId, clickable);
                });
            }

            // Dialogs
            {
                let s = Arc::clone(&state);
                bind!("__prism_open_file_dialog", move |title: String| -> String {
                    if !s.lock().unwrap().permissions.dialog {
                        return String::new();
                    }
                    rfd::FileDialog::new()
                        .set_title(&title)
                        .pick_file()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_save_file_dialog", move |title: String| -> String {
                    if !s.lock().unwrap().permissions.dialog {
                        return String::new();
                    }
                    rfd::FileDialog::new()
                        .set_title(&title)
                        .save_file()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default()
                });
            }

            {
                let s = Arc::clone(&state);
                bind!(
                    "__prism_open_folder_dialog",
                    move |title: String| -> String {
                        if !s.lock().unwrap().permissions.dialog {
                            return String::new();
                        }
                        rfd::FileDialog::new()
                            .set_title(&title)
                            .pick_folder()
                            .map(|p| p.display().to_string())
                            .unwrap_or_default()
                    }
                );
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_show_message", move |title: String, body: String| {
                    if !s.lock().unwrap().permissions.dialog {
                        return;
                    }
                    rfd::MessageDialog::new()
                        .set_title(&title)
                        .set_description(&body)
                        .set_buttons(rfd::MessageButtons::Ok)
                        .show();
                });
            }

            // Filesystem (permission-gated)
            {
                let s = Arc::clone(&state);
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
                let s = Arc::clone(&state);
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
                let s = Arc::clone(&state);
                bind!("__prism_fs_exists", move |path: String| -> bool {
                    if !s.lock().unwrap().permissions.fs {
                        return false;
                    }
                    std::path::Path::new(&path).exists()
                });
            }

            {
                let s = Arc::clone(&state);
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

            bind!("__prism_env_os", move || -> String {
                std::env::consts::OS.to_string()
            });

            {
                let s = Arc::clone(&state);
                bind!("__prism_set_window_title", move |title: String| {
                    s.lock().unwrap().pending_title = Some(title);
                });
            }

            {
                let s = Arc::clone(&state);
                bind!("__prism_quit", move || {
                    s.lock().unwrap().should_quit = true;
                });
            }

            bind!("__prism_log", move |msg: String| {
                println!("[JS] {msg}");
            });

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

    pub fn dispatch_change_str(&self, id: ElementId, val: &str) {
        let escaped = serde_json::to_string(val).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!("prism._dispatchChange({id}, {escaped});");
        if let Err(err) = self.eval_script(&script) {
            eprintln!("{err}");
        }
    }

    pub fn dispatch_change_bool(&self, id: ElementId, val: bool) {
        let script = format!("prism._dispatchChange({id}, {val});");
        if let Err(err) = self.eval_script(&script) {
            eprintln!("{err}");
        }
    }

    pub fn dispatch_change_num(&self, id: ElementId, val: f32) {
        let script = format!("prism._dispatchChange({id}, {val});");
        if let Err(err) = self.eval_script(&script) {
            eprintln!("{err}");
        }
    }

    pub fn dispatch_submit(&self, id: ElementId, val: &str) {
        let escaped = serde_json::to_string(val).unwrap_or_else(|_| "\"\"".to_string());
        let script = format!("prism._dispatchSubmit({id}, {escaped});");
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
