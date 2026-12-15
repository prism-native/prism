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
      textarea(opts = {}) {
        const style = opts.style || {};
        const value = opts.value != null ? String(opts.value) : "";
        const id = __prism_create_node("textarea", JSON.stringify(style), value);
        const el = makeElement(id);
        if (opts.placeholder) __prism_set_placeholder(id, String(opts.placeholder));
        if (typeof opts.onChange === "function") el.onChange(opts.onChange);
        return el;
      },
      image(opts = {}) {
        const style = opts.style || {};
        const id = __prism_create_node("image", JSON.stringify(style), "");
        const el = makeElement(id);
        if (opts.src) __prism_set_image_src(id, String(opts.src));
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
    clipboard: {
      readText() {
        return __prism_clipboard_read();
      },
      writeText(text) {
        return __prism_clipboard_write(String(text));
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
