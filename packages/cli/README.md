# `@prism-native/cli`

Zero-dependency npm wrapper for the **Prism** standalone desktop runtime (Node.js 22+).

## Usage

```bash
npx @prism-native/cli init my-app
npx @prism-native/cli setup .                   # Add prism.config.json to existing Vite/React/Vue app
npx @prism-native/cli dev my-app
npx @prism-native/cli build my-app --single-file --installer
npx @prism-native/cli upgrade --webview         # Pull latest Prism builds (native + optional WebView)
```

The CLI automatically reads `prism.config.json` and lazily downloads & caches only the matching runtime (verified against `SHA256SUMS`):
- **Native apps** (default): `prism-<os>-<arch>` (zero-WebView, cached as `prism-native`)
- **WebView apps** (`"frontend": { "mode": "webview" }`): `prism-webview-<os>-<arch>` (+ `WebView2Loader.dll` on Windows, cached as `prism-webview`)

## Local Testing

When run inside the Prism monorepo, `bin/prism.mjs` automatically detects `target/release/prism(.exe)` (and `target/webview/release/prism(.exe)` for WebView apps) without downloading from GitHub:

```bash
node packages/cli/bin/prism.mjs --help
node packages/cli/bin/prism.mjs dev examples/pulse-studio
```

## Versioning & Release

The workspace version in the root `Cargo.toml` is the single source of truth. Bump it and synchronize package, docs, Homebrew, and Scoop metadata with:

```bash
cd packages/cli
npm run version:bump -- patch   # or minor / major
```

Pushing a matching `v*` Git tag triggers `.github/workflows/release.yml`, which builds both native and WebView binaries for Windows, macOS (arm64/x64), and Linux, publishes signed `manifest.json` + `SHA256SUMS`, and publishes `@prism-native/cli` to npm.

