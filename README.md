# Prism — Standalone Zero-WebView JS Desktop Runtime

A lightweight, hybrid desktop application runtime written in **Rust**:

- **No WebView / No Chromium**: UI is laid out in Rust via **Taffy** (Flexbox) and rendered directly on the GPU via **wgpu** (custom SDF rounded-rectangle shader with scissor clipping) + **glyphon** (`cosmic-text` system font shaping).
- **Standalone JS Runtime (`prism.exe`)**: Developers build desktop apps with just `prism.config.json` + `app.js`—no Rust toolchain required.
- **Rich UI Primitives**: `box`, `scroll`, `text`, `button`, `input` (normal + password), `checkbox`, `switch`, `slider`, `progress`, `divider`, `badge`, and `tabs`.
- **Native OS Chrome & APIs**: Config-driven native menu bar (`muda`), native open/save/folder/alert dialogs (`rfd`), and permission-gated `prism.fs`.

## Quick Start for App Developers

1. Build the standalone runtime once:
   ```powershell
   cargo build --release -p prism-cli
   ```
   This produces `target/release/prism.exe`.

2. Scaffold a new pure-JS desktop app anywhere (no Rust required):
   ```powershell
   .\target\release\prism.exe init C:\path\to\my-app
   ```

3. Run with live hot-reload:
   ```powershell
   .\target\release\prism.exe dev C:\path\to\my-app
   ```

4. Run the built-in showcase app:
   ```powershell
   .\target\release\prism.exe dev examples\demo-app
   ```

## Workspace Layout

- `crates/prism-core` — Platform-agnostic retained UI tree, Flexbox styles, Taffy layout, config schema, and hit-testing.
- `crates/prism-js` — Embedded QuickJS engine, `prism.ui` / `prism.dialog` / `prism.fs` / `prism.app` SDK.
- `crates/prism-runtime` — Native window loop, GPU SDF quad + clipped text renderer, keyboard/scroll/slider input, dynamic menus, and hot reload.
- `crates/prism-cli` — Standalone `prism` binary (`init`, `run`, `dev`).
- `examples/demo-app` — Standalone JS showcase app (`prism.config.json` + `app.js`).
