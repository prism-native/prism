# Prism — The Tiny TypeScript Desktop Runtime

**GPU-native by default. WebView when you already have a web app.**

Built in **Rust**, Prism ships desktop apps with an **~11.6 MB** runtime (**~4.5 MB** NSIS installer / **~5.6 MB** UPX-packed) and zero bundled Chromium or Node.js.

## Why Prism?

| Mode | Renderer | Best For | Key Capabilities |
| :--- | :--- | :--- | :--- |
| **`native`** *(default)* | **wgpu 29** + **Taffy 0.16** + **glyphon 0.11** | Fast tools, dashboards, utilities, low-RAM apps | Zero WebView, 17 UI primitives, 120fps springs, built-in OXC TypeScript + QuickJS 0.15 |
| **`webview`** | System WebView (`wry` / WebView2 / WKWebView / WebKitGTK) | Existing Vite, React, Vue, Svelte, Next.js, or Angular apps | Auto-starts your dev server on `prism dev` (with stdout port detection), permission-gated OS bridge (`prism.storage`, `prism.events`, `prism.window`, `prism.menu`, `prism.clipboard`, `prism.dialog`, `prism.fs`, `prism.shell`, `prism.notify`) |

## Core Highlights

- **Zero-Config TypeScript & Hot Reload:** Built-in pure-Rust **OXC** transpiler + **QuickJS**, recursive hot reload, tailored `prism.d.ts` generation during `prism dev`, and remote JSON Schema validation for `prism.config.json`.
- **Complete Native OS Bridge:** Native menus (`muda`), system tray, global hotkeys, OS notifications, keychain (`prism.secrets`), SQLite (`prism.db`), WebSockets, SHA-256 / HMAC / Ed25519 / CSPRNG (`prism.crypto`), network probes, ZIP archives, native audio, streaming processes, dialogs (`rfd`), clipboard (`arboard`), `fetch()` (`ureq`), signed auto-updater, multi-window support, and `prism test` headless CI testing.
- **Production Packaging Out of the Box:** Single-file executables (`--single-file`), UPX compression (`--compress`), and native Windows NSIS installers (`--installer`) supporting both `perUser` (`%LOCALAPPDATA%\Programs`) and `perMachine` (`C:\Program Files`) modes, custom `.ico` icons, file associations, URL protocols, `EstimatedSize`, safe in-place upgrades, and WebView2 detection.

## Quick Start

### New GPU-Native App (Zero WebView)

```powershell
# 1. Build the slim native runtime (~11.6 MB)
cargo build --release -p prism-cli

# 2. Scaffold & run with live hot reload
.\target\release\prism.exe init my-app
.\target\release\prism.exe dev my-app

# 3. Package a single-file app + native installer
.\target\release\prism.exe build my-app --single-file --installer
```

### Existing Vite / React / Vue / Next.js App (WebView Mode)

```powershell
cd my-web-app
prism setup --webview
prism dev .
prism build . --single-file --installer
```

`prism dev` automatically detects whether your frontend dev server is running, starts it using the port from `prism.config.json` if needed, adapts if the server picks another port, and cleans up the process tree on exit.

### Via npm (Node 22+)

```bash
npx @prism-native/cli dev my-app
```

## Reproducing Footprint Measurements

```powershell
# Build slim native runtime and inspect binary size
cargo build --release -p prism-cli
Get-Item target\release\prism.exe | Select-Object Name, @{N='MB';E={[math]::Round($_.Length / 1MB, 2)}}

# Build an example single-file installer
.\target\release\prism.exe build examples\api-showcase --single-file --installer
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
