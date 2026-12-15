(function () {
  const clickHandlers = new Map();
  const changeHandlers = new Map();
  const submitHandlers = new Map();
  const menuHandlers = [];
  const fileDropHandlers = [];
  const shortcutHandlers = new Map();
  const jsPlugins = new Map();
  const timerCallbacks = new Map();
  const httpPending = new Map();
  let nextTimerId = 1;
  let nextHttpId = 1;

  globalThis.setTimeout = (fn, ms = 0) => {
    const id = nextTimerId++;
    timerCallbacks.set(id, { fn, repeat: false });
    __prism_schedule_timer(id, Number(ms) || 1, false);
    return id;
  };
  globalThis.clearTimeout = (id) => {
    timerCallbacks.delete(id);
    __prism_cancel_timer(Number(id) || 0);
  };
  globalThis.setInterval = (fn, ms = 16) => {
    const id = nextTimerId++;
    timerCallbacks.set(id, { fn, repeat: true });
    __prism_schedule_timer(id, Math.max(1, Number(ms) || 16), true);
    return id;
  };
  globalThis.clearInterval = globalThis.clearTimeout;
  globalThis.queueMicrotask = (fn) => Promise.resolve().then(fn);

  globalThis.fetch = (url, opts = {}) => {
    const id = nextHttpId++;
    const method = (opts.method || "GET").toUpperCase();
    const headers = JSON.stringify(opts.headers || {});
    const body = opts.body != null ? String(opts.body) : "";
    return new Promise((resolve, reject) => {
      httpPending.set(id, { resolve, reject });
      __prism_http_request(id, String(url), method, headers, body);
    });
  };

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

  // ============================================================================
  // Fine-Grained Reactive Signals (Solid/Preact-style, zero dependencies)
  // ============================================================================
  let currentEffect = null;

  function effect(fn) {
    const runner = () => {
      const prev = currentEffect;
      currentEffect = runner;
      try {
        fn();
      } finally {
        currentEffect = prev;
      }
    };
    runner();
    return runner;
  }

  function signal(initialValue) {
    let value = initialValue;
    const subscribers = new Set();

    function read() {
      if (currentEffect) subscribers.add(currentEffect);
      return value;
    }

    read.get = read;
    read.peek = () => value;
    read.set = (next) => {
      const resolved = typeof next === "function" ? next(value) : next;
      if (!Object.is(value, resolved)) {
        value = resolved;
        for (const sub of Array.from(subscribers)) sub();
      }
      return value;
    };
    read.update = (fn) => read.set(fn(value));
    read.subscribe = (fn) => {
      subscribers.add(fn);
      return () => subscribers.delete(fn);
    };
    return read;
  }

  function computed(fn) {
    const out = signal(undefined);
    effect(() => out.set(fn()));
    return out;
  }

  function bindReactive(valOrFn, apply) {
    if (typeof valOrFn === "function") {
      effect(() => apply(valOrFn()));
    } else if (valOrFn !== undefined) {
      apply(valOrFn);
    }
  }

  // ============================================================================
  // Element Handle Wrapper
  // ============================================================================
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
      setSrc(src) {
        __prism_set_image_src(id, String(src));
        return this;
      },
      setOptions(options) {
        __prism_set_options(id, JSON.stringify(options || []));
        return this;
      },
      setSelectedIndex(index) {
        __prism_set_selected_index(id, Number(index) || 0);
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
      setAriaLabel(label) {
        __prism_set_aria_label(id, String(label));
        return this;
      },
      setRole(role) {
        __prism_set_role(id, String(role));
        return this;
      },
      animate(spec = {}) {
        __prism_animate(id, JSON.stringify(spec || {}));
        return this;
      },
      append(...children) {
        for (const child of children.flat(Infinity)) {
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

  // ============================================================================
  // UI Primitives (supports static values OR reactive getter functions)
  // ============================================================================
  const ui = {
    box(style = {}, children = []) {
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("box", JSON.stringify(initialStyle), "");
      const el = makeElement(id);
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (Array.isArray(children)) el.append(...children);
      return el;
    },
    scroll(style = {}, children = []) {
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("scroll", JSON.stringify(initialStyle), "");
      const el = makeElement(id);
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (Array.isArray(children)) el.append(...children);
      return el;
    },
    text(content = "", style = {}) {
      const initialText = typeof content === "function" ? "" : String(content);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("text", JSON.stringify(initialStyle), initialText);
      const el = makeElement(id);
      if (typeof content === "function") effect(() => el.setText(content()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      return el;
    },
    button(label = "", style = {}, onClick = null) {
      const initialLabel = typeof label === "function" ? "" : String(label);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("button", JSON.stringify(initialStyle), initialLabel);
      const el = makeElement(id);
      if (typeof label === "function") effect(() => el.setText(label()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (typeof onClick === "function") el.onClick(onClick);
      return el;
    },
    input(opts = {}) {
      const style = opts.style || {};
      const value = opts.value != null && typeof opts.value !== "function" ? String(opts.value) : "";
      const id = __prism_create_node("input", JSON.stringify(style), value);
      const el = makeElement(id);
      if (opts.placeholder) __prism_set_placeholder(id, String(opts.placeholder));
      if (opts.secure) __prism_set_secure(id, true);
      if (typeof opts.value === "function") effect(() => el.setValue(opts.value()));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      if (typeof opts.onSubmit === "function") el.onSubmit(opts.onSubmit);
      return el;
    },
    textarea(opts = {}) {
      const style = opts.style || {};
      const value = opts.value != null && typeof opts.value !== "function" ? String(opts.value) : "";
      const id = __prism_create_node("textarea", JSON.stringify(style), value);
      const el = makeElement(id);
      if (opts.placeholder) __prism_set_placeholder(id, String(opts.placeholder));
      if (typeof opts.value === "function") effect(() => el.setValue(opts.value()));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    image(opts = {}) {
      const style = opts.style || {};
      const id = __prism_create_node("image", JSON.stringify(style), "");
      const el = makeElement(id);
      bindReactive(opts.src, (s) => el.setSrc(s));
      return el;
    },
    webview(opts = {}) {
      const style = opts.style || {};
      const url = opts.url ? String(opts.url) : "about:blank";
      const id = __prism_create_node("webview", JSON.stringify(style), url);
      const el = makeElement(id);
      el.onClick(() => {
        if (typeof opts.onClick === "function") opts.onClick(url);
        else __prism_open_url(url);
      });
      return el;
    },
    select(opts = {}) {
      const style = opts.style || {};
      const id = __prism_create_node("select", JSON.stringify(style), "");
      const el = makeElement(id);
      if (Array.isArray(opts.options)) {
        __prism_set_options(id, JSON.stringify(opts.options.map(String)));
      }
      if (opts.selectedIndex != null) {
        __prism_set_selected_index(id, Number(opts.selectedIndex));
      }
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    checkbox(opts = {}) {
      const style = opts.style || {};
      const label = opts.label != null ? String(opts.label) : "";
      const id = __prism_create_node("checkbox", JSON.stringify(style), label);
      const el = makeElement(id);
      bindReactive(opts.checked, (v) => el.setChecked(Boolean(v)));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    switch(opts = {}) {
      const style = opts.style || {};
      const label = opts.label != null ? String(opts.label) : "";
      const id = __prism_create_node("switch", JSON.stringify(style), label);
      const el = makeElement(id);
      bindReactive(opts.checked, (v) => el.setChecked(Boolean(v)));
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
      __prism_set_range(id, min, max, step);
      bindReactive(opts.value != null ? opts.value : min, (v) => el.setValue(Number(v)));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    progress(opts = {}) {
      const style = opts.style || {};
      const id = __prism_create_node("progress", JSON.stringify(style), "");
      const el = makeElement(id);
      const max = opts.max != null ? Number(opts.max) : 100;
      __prism_set_range(id, 0, max, 1);
      bindReactive(opts.value != null ? opts.value : 0, (v) => el.setValue(Number(v)));
      return el;
    },
    divider(style = {}) {
      const id = __prism_create_node("divider", JSON.stringify(style), "");
      return makeElement(id);
    },
    badge(label = "", style = {}) {
      const initialLabel = typeof label === "function" ? "" : String(label);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("badge", JSON.stringify(initialStyle), initialLabel);
      const el = makeElement(id);
      if (typeof label === "function") effect(() => el.setText(label()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      return el;
    },
    tabs(opts = {}) {
      const items = opts.items || [];
      let activeId = opts.activeId || (items[0] && items[0].id);
      const buttons = new Map();
      const container = ui.box(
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
        const btn = ui.button(
          item.label,
          { height: 32, paddingX: 14, borderRadius: 7, fontSize: 13 },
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
    each(listSignal, container, renderItem) {
      effect(() => {
        const items = typeof listSignal === "function" ? listSignal() : listSignal;
        container.clear();
        if (Array.isArray(items)) {
          for (let i = 0; i < items.length; i++) {
            const child = renderItem(items[i], i);
            if (child) container.append(child);
          }
        }
      });
      return container;
    },
    mount(rootElement) {
      if (rootElement && typeof rootElement.id === "number") {
        __prism_set_root(rootElement.id);
      }
    },
  };

  // ============================================================================
  // Declarative JSX / Hyperscript Factory: prism.h(tag, props, ...children)
  // ============================================================================
  const Fragment = Symbol("prism.Fragment");

  function h(tag, props, ...rawChildren) {
    const p = props || {};
    const children = rawChildren.flat(Infinity).filter((c) => c !== null && c !== undefined && c !== false);

    if (tag === Fragment) {
      return children;
    }
    if (typeof tag === "function") {
      return tag(Object.assign({}, p, { children }));
    }

    const textChild = children.length === 1 && (typeof children[0] === "string" || typeof children[0] === "number" || typeof children[0] === "function")
      ? children[0]
      : children.map((c) => (typeof c === "string" || typeof c === "number" ? String(c) : "")).join("");

    let el;
    switch (tag) {
      case "box":
        el = ui.box(p.style || {}, children);
        break;
      case "scroll":
        el = ui.scroll(p.style || {}, children);
        break;
      case "text":
        el = ui.text(p.text !== undefined ? p.text : textChild, p.style || {});
        break;
      case "button":
        el = ui.button(p.label !== undefined ? p.label : textChild, p.style || {}, p.onClick);
        break;
      case "badge":
        el = ui.badge(p.label !== undefined ? p.label : textChild, p.style || {});
        break;
      case "input":
        el = ui.input(p);
        break;
      case "textarea":
        el = ui.textarea(p);
        break;
      case "image":
        el = ui.image(p);
        break;
      case "webview":
        el = ui.webview(p);
        break;
      case "select":
        el = ui.select(p);
        break;
      case "checkbox":
        el = ui.checkbox(p);
        break;
      case "switch":
        el = ui.switch(p);
        break;
      case "slider":
        el = ui.slider(p);
        break;
      case "progress":
        el = ui.progress(p);
        break;
      case "divider":
        el = ui.divider(p.style || {});
        break;
      case "tabs":
        el = ui.tabs(p);
        break;
      default:
        el = ui.box(p.style || {}, children);
        break;
    }

    if (p.visible !== undefined) {
      bindReactive(p.visible, (v) => el.setVisible(Boolean(v)));
    }
    if (p.ariaLabel) el.setAriaLabel(p.ariaLabel);
    if (p.role) el.setRole(p.role);
    if (typeof p.onClick === "function" && tag !== "button") {
      el.onClick(p.onClick);
    }
    return el;
  }

  globalThis.prism = {
    signal,
    computed,
    effect,
    h,
    Fragment,
    ui,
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
    clipboard: {
      readText() {
        return __prism_clipboard_read();
      },
      writeText(text) {
        return __prism_clipboard_write(String(text));
      },
    },
    storage: {
      get(key) {
        const res = __prism_storage_get(String(key));
        return res.startsWith("__VAL__:") ? res.slice(8) : null;
      },
      set(key, value) {
        __prism_storage_set(String(key), String(value));
      },
      remove(key) {
        __prism_storage_remove(String(key));
      },
      clear() {
        __prism_storage_clear();
      },
      keys() {
        return JSON.parse(__prism_storage_keys());
      },
    },
    process: {
      run(cmd, args = []) {
        const res = __prism_process_run(String(cmd), JSON.stringify(args.map(String)));
        if (res.startsWith("__ERR__:")) throw new Error(res.slice(8));
        return JSON.parse(res);
      },
    },
    openUrl(url) {
      return __prism_open_url(String(url));
    },
    window: {
      setTitle(title) {
        __prism_set_window_title(String(title));
      },
      create(opts = {}) {
        const id = String(opts.id || "win-" + Math.floor(Math.random() * 1e9));
        const title = String(opts.title || "Prism Window");
        const width = Number(opts.width || 560);
        const height = Number(opts.height || 420);
        const rootId = opts.root && typeof opts.root.id === "number" ? opts.root.id : 0;
        __prism_window_create(id, title, width, height, rootId);
        return {
          id,
          close() {
            __prism_window_close(id);
          },
        };
      },
      close(id) {
        __prism_window_close(String(id));
      },
      onFileDrop(fn) {
        if (typeof fn === "function") fileDropHandlers.push(fn);
      },
    },
    test: (function () {
      const suite = [];
      return {
        run(name, fn) {
          suite.push({ name: String(name), fn });
        },
        assert(cond, msg = "Assertion failed") {
          if (!cond) throw new Error(msg);
        },
        assertEqual(actual, expected, msg = "") {
          if (!Object.is(actual, expected)) {
            throw new Error((msg ? msg + ": " : "") + `expected ${JSON.stringify(expected)}, got ${JSON.stringify(actual)}`);
          }
        },
        layout(w = 960, h = 640) {
          __prism_test_layout(Number(w), Number(h));
        },
        click(el) {
          if (el && typeof el.id === "number") {
            const fn = clickHandlers.get(el.id);
            if (fn) fn();
          }
        },
        type(el, text) {
          if (el && typeof el.id === "number") {
            const val = __prism_test_type(el.id, String(text));
            const fn = changeHandlers.get(el.id);
            if (fn) fn(val);
            return val;
          }
          return "";
        },
        getRect(el) {
          if (!el || typeof el.id !== "number") return null;
          return JSON.parse(__prism_test_get_rect(el.id));
        },
        snapshot() {
          return JSON.parse(__prism_test_snapshot());
        },
        a11yTree() {
          return JSON.parse(__prism_test_a11y_tree());
        },
        _runAll() {
          const results = [];
          for (const t of suite) {
            try {
              t.fn();
              results.push({ name: t.name, pass: true });
            } catch (err) {
              results.push({ name: t.name, pass: false, error: err && err.message ? err.message : String(err) });
            }
          }
          return JSON.stringify(results);
        },
      };
    })(),
    app: {
      version() {
        return __prism_app_version();
      },
      quit() {
        __prism_quit();
      },
      onMenu(fn) {
        if (typeof fn === "function") menuHandlers.push(fn);
      },
      onShortcut(combo, fn) {
        if (typeof fn === "function") {
          shortcutHandlers.set(String(combo).toLowerCase(), fn);
        }
      },
    },
    updater: {
      async check(manifestUrl) {
        const current = __prism_app_version();
        const res = await fetch(String(manifestUrl));
        if (!res.ok) throw new Error("Update check failed: HTTP " + res.status);
        const data = await res.json();
        const latest = String(data.version || current);
        const parse = (v) => v.replace(/^v/, "").split(".").map((n) => parseInt(n, 10) || 0);
        const c = parse(current);
        const l = parse(latest);
        const available =
          l[0] > c[0] || (l[0] === c[0] && l[1] > c[1]) || (l[0] === c[0] && l[1] === c[1] && l[2] > c[2]);
        return {
          available,
          currentVersion: current,
          latestVersion: latest,
          notes: data.notes || "",
          url: data.url || "",
        };
      },
    },
    plugins: {
      register(name, handlers = {}, version = "1.0.0") {
        jsPlugins.set(String(name), { version: String(version), handlers });
      },
      list() {
        const nativeList = JSON.parse(__prism_plugin_list());
        const scriptList = [];
        for (const [name, p] of jsPlugins.entries()) {
          scriptList.push({
            name,
            version: p.version,
            kind: "js",
            commands: Object.keys(p.handlers),
          });
        }
        return nativeList.concat(scriptList);
      },
      invoke(pluginName, command, payload = null) {
        const jsP = jsPlugins.get(String(pluginName));
        if (jsP) {
          const fn = jsP.handlers[command];
          if (typeof fn !== "function") {
            throw new Error(`Unknown command '${command}' in JS plugin '${pluginName}'`);
          }
          return fn(payload);
        }
        const raw = __prism_plugin_invoke(String(pluginName), String(command), JSON.stringify(payload));
        const res = JSON.parse(raw);
        if (!res.ok) throw new Error(res.error || "Plugin invoke failed");
        return res.value;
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
    _dispatchTimer(id) {
      const entry = timerCallbacks.get(id);
      if (!entry) return;
      if (!entry.repeat) timerCallbacks.delete(id);
      entry.fn();
    },
    _dispatchHttp(id, status, body, error) {
      const pending = httpPending.get(id);
      if (!pending) return;
      httpPending.delete(id);
      if (error) {
        pending.reject(new Error(error));
      } else {
        pending.resolve({
          ok: status >= 200 && status < 300,
          status,
          text: () => Promise.resolve(body),
          json: () => Promise.resolve(JSON.parse(body)),
        });
      }
    },
    _dispatchFileDrop(path) {
      for (const fn of fileDropHandlers) fn(path);
    },
    _dispatchShortcut(combo) {
      const fn = shortcutHandlers.get(String(combo).toLowerCase());
      if (fn) {
        fn();
        return true;
      }
      return false;
    },
  };
})();
