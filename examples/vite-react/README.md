# Vite + React WebView example

This is a normal Vite React application. Prism supplies the native desktop window, WebView host, and a browser-side `prism.storage` bridge. Todos persist between launches in Prism's per-app storage.

## Development

From this directory, run the Vite server:

```powershell
npm install
npm run dev
```

In another terminal, start Prism from the repository root:

```powershell
prism dev examples/vite-react
```

## Production

```powershell
npm run build
prism build examples/vite-react --single-file
```

The generated executable contains the Vite `dist/` assets and does not require the Vite server.
