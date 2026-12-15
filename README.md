# Prism — Zero-WebView TypeScript Desktop Runtime

A lightweight, GPU-rendered TypeScript desktop application runtime written in **Rust**:

- **Zero WebView / Zero Chromium (~8 MB release binary):** UI is laid out in Rust via **Taffy 0.16** (Flexbox + RTL) and rendered on the GPU via **wgpu 29** (instanced SDF rounded-rect shader with shadows, gradients, scissor clipping, and PNG/JPEG/WebP textures) + **glyphon 0.11** (`cosmic-text` system font shaping).
- **Built-In TypeScript & Reactivity:** Embedded **QuickJS 0.15** + pure-Rust **OXC 0.163** TypeScript/JSX transpiler (zero Node.js or `esbuild` required), fine-grained Signals, `prism.h()` JSX factory, hot reload, and in-window GPU error overlay.
- **15+ UI Primitives & 120fps Motion:** `box`, `scroll`, `text`, `button`, `input`, `textarea`, `checkbox`, `switch`, `slider`, `progress`, `select`, `tabs`, `badge`, `divider`, `image`, `webview` escape hatch, plus native Rust spring/layout animations and full keyboard navigation.
- **Native OS APIs & Plugins:** Config-driven menus (`muda`), dialogs (`rfd`), clipboard (`arboard`), persistent `prism.storage`, non-blocking `fetch()` (`ureq`) with domain allowlists, `prism.updater`, multi-window support, native + JS plugins, and `prism test` headless CI testing.

## Quick Start

```powershell
# 1. Build the ~8 MB standalone runtime
cargo build --release -p prism-cli

# 2. Scaffold & run a TypeScript desktop app with hot reload
.\target\release\prism.exe init my-app
.\target\release\prism.exe dev my-app

# 3. Run headless UI tests
.\target\release\prism.exe test examples\signals-app

# 4. Package a self-contained single-file executable
.\target\release\prism.exe build examples\signals-app --single-file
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
