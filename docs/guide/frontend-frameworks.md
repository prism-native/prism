# Frontend framework compatibility

Prism's native SDK is always available and remains the default. Existing React/Vue applications can run with their normal browser APIs in the opt-in WebView mode:

```json
{
  "frontend": {
    "mode": "webview",
    "devUrl": "http://localhost:5173",
    "buildDir": "dist",
    "devtools": true
  }
}
```

`prism dev` loads `devUrl`; packaged builds load `buildDir/index.html`. Production frontend assets are embedded for single-file builds and served through Prism's internal `prism://frontend` protocol.

The native compatibility adapters remain available separately for applications that want React-shaped or Vue-shaped imports without a browser.

```json
{
  "frontend": {
    "enabled": true,
    "adapters": ["react"]
  }
}
```

Use `"vue"` for Vue-shaped imports, or list both adapters. JSX still compiles to Prism's native `prism.h` factory in native mode.

When omitted, the mode is native and existing applications continue using only the main SDK.

See the complete working example in [`examples/vite-react`](https://github.com/georgechitechi/prism/tree/main/examples/vite-react).
