(function () {
  const internal = globalThis.__prismInternal;
  const { effect } = globalThis.prism;
  const { bindReactive } = internal;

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
      setCommands(commands = []) {
        __prism_set_canvas_commands(id, JSON.stringify(commands || []));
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
        internal.clickHandlers.set(id, fn);
        __prism_set_clickable(id, true);
        return this;
      },
      onContextMenu(fn) {
        internal.contextMenuHandlers.set(id, fn);
        return this;
      },
      onChange(fn) {
        internal.changeHandlers.set(id, fn);
        return this;
      },
      onSubmit(fn) {
        internal.submitHandlers.set(id, fn);
        return this;
      },
    };
  }

  const ui = {
    box(style: any = {}, children: any = []) {
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("box", JSON.stringify(initialStyle), "");
      const el = makeElement(id);
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (Array.isArray(children)) el.append(...children);
      return el;
    },
    scroll(style: any = {}, children: any = []) {
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("scroll", JSON.stringify(initialStyle), "");
      const el = makeElement(id);
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (Array.isArray(children)) el.append(...children);
      return el;
    },
    text(content: any = "", style: any = {}) {
      const initialText = typeof content === "function" ? "" : String(content);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("text", JSON.stringify(initialStyle), initialText);
      const el = makeElement(id);
      if (typeof content === "function") effect(() => el.setText(content()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      return el;
    },
    button(label: any = "", style: any = {}, onClick: any = null) {
      const initialLabel = typeof label === "function" ? "" : String(label);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("button", JSON.stringify(initialStyle), initialLabel);
      const el = makeElement(id);
      if (typeof label === "function") effect(() => el.setText(label()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      if (typeof onClick === "function") el.onClick(onClick);
      return el;
    },
    input(opts: any = {}) {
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
    textarea(opts: any = {}) {
      const style = opts.style || {};
      const value = opts.value != null && typeof opts.value !== "function" ? String(opts.value) : "";
      const id = __prism_create_node("textarea", JSON.stringify(style), value);
      const el = makeElement(id);
      if (opts.placeholder) __prism_set_placeholder(id, String(opts.placeholder));
      if (typeof opts.value === "function") effect(() => el.setValue(opts.value()));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    image(opts: any = {}) {
      const style = opts.style || {};
      const id = __prism_create_node("image", JSON.stringify(style), "");
      const el = makeElement(id);
      bindReactive(opts.src, (s) => el.setSrc(s));
      return el;
    },
    canvas(opts: any = {}) {
      const style = opts.style || {};
      const id = __prism_create_node("canvas", JSON.stringify(style), "");
      const el = makeElement(id);
      bindReactive(opts.commands, (cmds) => el.setCommands(cmds));
      return el;
    },
    webview(opts: any = {}) {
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
    select(opts: any = {}) {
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
    checkbox(opts: any = {}) {
      const style = opts.style || {};
      const label = opts.label != null ? String(opts.label) : "";
      const id = __prism_create_node("checkbox", JSON.stringify(style), label);
      const el = makeElement(id);
      bindReactive(opts.checked, (v) => el.setChecked(Boolean(v)));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    switch(opts: any = {}) {
      const style = opts.style || {};
      const label = opts.label != null ? String(opts.label) : "";
      const id = __prism_create_node("switch", JSON.stringify(style), label);
      const el = makeElement(id);
      bindReactive(opts.checked, (v) => el.setChecked(Boolean(v)));
      if (typeof opts.onChange === "function") el.onChange(opts.onChange);
      return el;
    },
    slider(opts: any = {}) {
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
    progress(opts: any = {}) {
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
    badge(label: any = "", style: any = {}) {
      const initialLabel = typeof label === "function" ? "" : String(label);
      const initialStyle = typeof style === "function" ? {} : style;
      const id = __prism_create_node("badge", JSON.stringify(initialStyle), initialLabel);
      const el = makeElement(id);
      if (typeof label === "function") effect(() => el.setText(label()));
      if (typeof style === "function") effect(() => el.setStyle(style()));
      return el;
    },
    tabs(opts: any = {}) {
      const items = opts.items || [];
      let activeId = opts.activeId || (items[0] && items[0].id);
      const buttons = new Map();
      const container: any = ui.box(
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

  globalThis.prism.ui = ui;
})();
