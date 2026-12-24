(function () {
  const { ui } = globalThis.prism;
  const { bindReactive } = globalThis.__prismInternal;
  const Fragment = Symbol("prism.Fragment");

  function h(tag, props, ...rawChildren) {
    const p = props || {};
    const children = rawChildren
      .flat(Infinity)
      .filter((c) => c !== null && c !== undefined && c !== false);

    if (tag === Fragment) return children;
    if (typeof tag === "function") return tag(Object.assign({}, p, { children }));

    const textChild =
      children.length === 1 &&
      (typeof children[0] === "string" ||
        typeof children[0] === "number" ||
        typeof children[0] === "function")
        ? children[0]
        : children
            .map((c) => (typeof c === "string" || typeof c === "number" ? String(c) : ""))
            .join("");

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
      case "canvas":
        el = ui.canvas(p);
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

    if (p.visible !== undefined) bindReactive(p.visible, (v) => el.setVisible(Boolean(v)));
    if (p.ariaLabel) el.setAriaLabel(p.ariaLabel);
    if (p.role) el.setRole(p.role);
    if (typeof p.onClick === "function" && tag !== "button") el.onClick(p.onClick);
    if (typeof p.onContextMenu === "function") el.onContextMenu(p.onContextMenu);
    return el;
  }

  globalThis.prism.h = h;
  globalThis.prism.Fragment = Fragment;
})();
