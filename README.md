# Prism — Zero-WebView JS Desktop Runtime (Milestone 1)

A lightweight, hybrid desktop application runtime written in **Rust**:

- **No WebView / No Chromium**: UI is laid out in Rust via **Taffy** (Flexbox) and rendered directly on the GPU via **wgpu** (custom SDF rounded-rectangle shader) + **glyphon** (`cosmic-text` system font shaping).
- **JavaScript App Layer**: Embedded **QuickJS** (`rquickjs`) drives a retained UI tree in Rust and handles click/menu events.
- **Native OS Chrome**: Native windowing (`winit`), native OS menu bar (`muda`), and native file/alert dialogs (`rfd`).

## Workspace Layout

- `crates/prism-core` — Platform-agnostic retained UI tree, Flexbox styles, Taffy layout, and hit-testing (reusable for mobile later).
- `crates/prism-js` — Embedded QuickJS engine, host bindings, and the `prism.*` JS SDK.
- `crates/prism-runtime` — Native window loop, GPU SDF quad + text renderer, and native OS menu bar.
- `examples/demo` — Interactive JS desktop app demonstrating Flexbox cards, reactive counter, hover states, native dialogs, and native menus.

## Running the Demo

```powershell
cargo run -p prism-demo
```
