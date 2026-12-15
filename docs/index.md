---
layout: home

hero:
  name: Prism
  text: Zero-WebView TypeScript desktop apps.
  tagline: GPU-rendered UI over DX12, Metal, and Vulkan, Taffy Flexbox layout, embedded QuickJS + OXC TypeScript transpilation, and ~8 MB standalone single-file binaries.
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
    details: Instanced SDF rounded-rect shaders with shadows, gradients, scissor clipping, GPU image textures, and native system font shaping via wgpu + glyphon.
    link: /guide/architecture
  - title: Built-In TypeScript & Signals
    details: Write .ts and .tsx directly with embedded OXC transpilation, fine-grained Signals, JSX prism.h(), hot reload, and an in-window GPU error overlay.
    link: /guide/reactivity-and-jsx
  - title: 15+ Interactive Primitives
    details: box, scroll, text, button, input, textarea, checkbox, switch, slider, progress, select, tabs, badge, divider, image, and an optional webview escape hatch.
    link: /api/ui-primitives
  - title: Native OS Chrome & Async APIs
    details: Native menus, file/folder/alert dialogs, clipboard, persistent storage, non-blocking fetch() with domain allowlists, timers, file drag-and-drop, and auto-updater.
    link: /api/native-os
  - title: 120fps Motion & Accessibility
    details: Rust-side spring and layout bounds animations at VSync, full Tab/Shift+Tab focus rings, global keyboard shortcuts, RTL mirroring, and a11y tree inspection.
    link: /guide/animations
  - title: ~8 MB Standalone Binaries
    details: Ship self-contained single-file executables (PRISMAPP footer), macOS .app bundles, Windows NSIS installers, Linux AppDir/.deb packages, and run headless UI tests.
    link: /cli/packaging
---
