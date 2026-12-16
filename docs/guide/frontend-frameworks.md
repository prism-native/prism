# Frontend framework compatibility

Prism's native SDK is always available and remains the default. Framework compatibility is an explicit opt-in for applications that want React-shaped or Vue-shaped imports.

```json
{
  "frontend": {
    "enabled": true,
    "adapters": ["react"]
  }
}
```

Use `"vue"` for Vue-shaped imports, or list both adapters. JSX still compiles to Prism's native `prism.h` factory. The adapters provide native-element rendering and Prism signals, not a browser DOM or a WebView.

When omitted, the option is disabled: existing applications do not load framework modules and continue using only the main SDK. Browser-specific APIs, React DOM, Vue SFC compilation, and third-party packages that require a browser remain outside this compatibility layer.
