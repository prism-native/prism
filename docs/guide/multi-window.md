# Multi-Window & WebView Escape Hatch

## Spawning Secondary Windows

Prism manages multiple native GPU windows (`HashMap<WindowId, ManagedWindow>`) backed by the **same QuickJS runtime and reactive Signals**. Updating a Signal in one window immediately updates every other open window.

```ts
const count = prism.signal(0);

function openInspector() {
  const root = prism.h(
    "box",
    { style: { width: "100%", height: "100%", padding: 20, gap: 12, backgroundColor: "#0b1120" } },
    prism.h("text", { style: { height: 28, fontSize: 18, color: "#38bdf8" } }, () => `Live count: ${count()}`),
    prism.h(
      "button",
      {
        style: { width: 120, height: 36, backgroundColor: "#2563eb", borderRadius: 8 },
        onClick: () => count.update((c) => c + 1),
      },
      "+1 from popup"
    )
  );

  const win = prism.window.create({
    id: "inspector",
    title: "Live Inspector",
    width: 420,
    height: 260,
    root,
  });

  // Later: win.close() or prism.window.close("inspector")
}
```

Closing a secondary window closes only that window; closing the main window exits the application.

## Optional WebView Escape Hatch

Prism excludes `wry` / WebView2 by default so native apps stay slim (~11.6 MB release / ~5.6 MB with `--compress`). When an app occasionally needs an external web page (e.g., OAuth login, payment checkout, or documentation), use `prism.ui.webview` or `prism.openUrl`:

```ts
prism.ui.webview({
  url: "https://example.com/oauth/login",
  style: { width: "100%", height: 120 },
});

// Or launch directly from any click handler:
prism.openUrl("https://example.com");
```

If you want to host a Vite/React/Vue app inside an embedded WebView (`frontend.mode: "webview"`), Prism automatically selects and builds the `wry`-enabled runtime (`target/webview`) during `prism dev`, `prism run`, and `prism build`. Native apps remain slim and zero-WebView by default.
