---
layout: home

hero:
  name: Prism
  text: Zero-WebView TypeScript desktop apps.
  tagline: GPU-rendered UI over DX12, Metal, and Vulkan, Taffy Flexbox layout, embedded QuickJS + OXC TypeScript transpilation, SQLite, WebSockets, 2D Canvas, and ~11.6 MB (~5.6 MB compressed) standalone binaries.
  actions:
    - theme: brand
      text: Get Started
      link: /guide/getting-started
    - theme: alt
      text: API Reference
      link: /api/
    - theme: alt
      text: CLI & Packaging
      link: /cli/

features:
  - title: Zero WebView, Pure GPU
    details: Instanced SDF rounded-rect shaders with shadows, gradients, scissor clipping, GPU image textures, 2D vector canvas, and native system font shaping via wgpu + glyphon.
    link: /guide/architecture
  - title: Built-In TypeScript & Signals
    details: Write multi-file .ts and .tsx directly with embedded OXC transpilation, native ES modules, fine-grained Signals, JSX prism.h(), recursive hot reload, and an in-window GPU error overlay.
    link: /guide/reactivity-and-jsx
  - title: 17 Interactive Primitives
    details: box, scroll, text, button, input, textarea, checkbox, switch, slider, progress, select, tabs, badge, divider, image, canvas, and an optional webview escape hatch.
    link: /api/ui-primitives
  - title: Complete Native OS Bridge
    details: Native menus, tray, global hotkeys, notifications, keychain, SQLite, WebSockets, crypto, ZIP archives, audio, streaming processes, multi-monitor info, and auto-updater.
    link: /api/native-os
  - title: 120fps Motion & Accessibility
    details: Rust-side spring and layout bounds animations at VSync, full Tab/Shift+Tab focus rings, global keyboard shortcuts, RTL mirroring, custom fonts, and a11y tree inspection.
    link: /guide/animations
  - title: Slim Standalone Binaries
    details: Ship ~11.6 MB (~5.6 MB UPX --compress) single-file GUI executables with no console window, standalone Windows setup installers, macOS .app/.dmg, Linux AppDir/.deb, and headless UI tests.
    link: /cli/packaging
---
