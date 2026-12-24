# Prism — Zero-WebView TypeScript Application Runtime

A lightweight, GPU-rendered TypeScript desktop application runtime written in **Rust**:

- **Zero WebView by Default (~11.6 MB release / ~4.5 MB NSIS installer / ~5.6 MB UPX):** UI is laid out in Rust via **Taffy 0.16** (Flexbox + RTL) and rendered on the GPU via **wgpu 29** (instanced SDF rounded-rect shader with shadows, gradients, scissor clipping, 2D vector canvas, and PNG/JPEG/WebP textures) + **glyphon 0.11** (`cosmic-text` system & custom font shaping).
- **Built-In TypeScript, ES Modules & Reactivity:** Embedded **QuickJS 0.15** + pure-Rust **OXC 0.163** TypeScript/JSX transpiler (zero Node.js or `esbuild` required), native multi-file ES module imports (`@prism-native/plugins`), fine-grained Signals, `prism.h()` JSX factory, recursive hot reload, and in-window GPU error overlay.
- **Automatic `native` vs `webview` Mode:** Set `"frontend": { "mode": "webview" }` in `prism.config.json` and Prism auto-builds your frontend (`frontend.buildCommand` or `package.json` `scripts.build`) and selects/caches the `wry` runtime (`target/webview`). Otherwise it uses the slim zero-WebView runtime (`no wry`, `no WebView2Loader.dll`).
- **17 UI Primitives & 120fps Motion:** `box`, `scroll`, `text`, `button`, `input`, `textarea`, `checkbox`, `switch`, `slider`, `progress`, `select`, `tabs`, `badge`, `divider`, `image`, `canvas`, and `webview` escape hatch, plus native Rust spring/layout animations and full keyboard navigation.
- **Complete Native OS Bridge:** Native menus (`muda`), system tray, global hotkeys, OS notifications, keychain (`prism.secrets`), embedded SQLite (`prism.db`), WebSockets, FIPS SHA-256 / HMAC-SHA256 / Ed25519 / OS CSPRNG (`prism.crypto`), network probes (`prism.network`), ZIP archives (`prism.archive`), native audio (`prism.audio`), streaming processes (`prism.process.spawn`), multi-monitor info (`prism.screen`), dialogs (`rfd`), clipboard (`arboard`), `fetch()` (`ureq`), signed `prism.updater`, multi-window support, plugins, and `prism test` headless CI testing.

## Quick Start

```powershell
# 1. Build the slim native runtime (~11.6 MB)
cargo build --release -p prism-cli

# 2. Scaffold & run a TypeScript desktop app with hot reload
.\target\release\prism.exe init my-app
.\target\release\prism.exe dev my-app

# 3. Run headless UI tests
.\target\release\prism.exe test examples\pulse-studio

# 4. Package a self-contained single-file executable + native NSIS installer
.\target\release\prism.exe build examples\pulse-studio --single-file --installer

# 5. Or use via npm (Node 22+, lazy-downloads matching native or webview runtime)
npx @prism-native/cli dev my-app
```

## Full Documentation

Complete VitePress documentation is in [`docs/`](./docs):

```bash
cd docs
npm install
npm run dev
```

Or browse directly:
- [Guide Overview](./docs/guide/index.md)
- [Architecture](./docs/guide/architecture.md)
- [API Reference](./docs/api/index.md)
- [CLI & Packaging](./docs/cli/index.md)
