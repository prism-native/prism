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

On Windows, `prism build` also places `WebView2Loader.dll` beside the generated executable. The target machine must have the Microsoft Edge WebView2 Runtime installed. If an older build reports that `WebView2Loader.dll` is missing, rebuild the Prism CLI and package the app again.

Build the frontend before packaging it:

```powershell
npm run build
prism build .
```

Prism validates that `frontend.buildDir/index.html` exists and copies that output into the generated desktop bundle.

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

See the complete working example in [`examples/vite-react`](https://github.com/prism-native/prism/tree/main/examples/vite-react).
