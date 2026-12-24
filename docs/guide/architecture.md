# Architecture

Prism separates platform-agnostic UI logic, JavaScript/TypeScript execution, GPU rendering, CLI packaging, and the standalone Windows installer into five cleanly layered Rust crates with zero circular dependencies.

```mermaid
flowchart TD
    CLI["prism-cli\ninit • dev • run • build • clean • test\nPRISMAPP single-file + UPX + installers"]
    INST["prism-installer\nStandalone Windows GUI setup host"]
    RT["prism-runtime\nwinit multi-window • wgpu 29 SDF, canvas & images\nglyphon 0.11 • muda/tray/hotkeys • optional wry"]
    JS["prism-js\nrquickjs 0.15 • OXC 0.163 • ES module loader\nsdk/*.ts • ureq • ws • rusqlite • crypto"]
    CORE["prism-core (Platform-Agnostic)\nTaffy 0.16 Flexbox • UiTree • Animator\nA11y tree • PluginRegistry • PRISMAPP bundle"]

    CLI --> RT
    CLI --> JS
    CLI --> CORE
    INST --> CORE
    RT --> JS
    RT --> CORE
    JS --> CORE
```

## Retained UI Tree Model

TypeScript code never issues per-frame GPU draw calls. Instead:
1. TypeScript mutates a **retained `UiTree` in Rust** (`createNode`, `setStyle`, `setText`, `appendChild`, `setCommands`).
2. Rust computes Flexbox layout via **Taffy 0.16** (with intrinsic text measurement) only when `dirty` is set.
3. Rust runs native 60–120fps animations (`Animator`) and emits instanced GPU primitives.
4. Rust dispatches discrete events (`onClick`, `onContextMenu`, `onChange`, `onSubmit`, `onMenu`, `onShortcut`, `onFileDrop`) back into QuickJS.

## GPU Rendering Pipeline (`prism-runtime`)

Each frame executes in a single `wgpu` render pass:
1. **SDF Quads (`quad.wgsl`)**: Instanced draw calls (batched by scissor clip rect) render solid fills, vertical linear gradients, crisp anti-aliased rounded borders, focus rings, soft SDF box shadows, and `prism.ui.canvas` vector primitives (`rect`, `circle`, `line`).
2. **Textured Images (`image.wgsl`)**: Cached PNG/JPEG/WebP GPU textures with rounded-corner SDF masking, opacity, and scissor clipping.
3. **Text (`glyphon` + `cosmic-text`)**: Native system font discovery, runtime custom `.ttf`/`.otf` loading (`prism.fonts.load`), Unicode BiDi shaping, and glyph atlas rendering clipped to ancestor scroll containers.
4. **Overlay Pass**: Floating `select` dropdown menus and shadows render above all normal content.

## Modular Crate Map

| Crate | Modules | Role |
| :--- | :--- | :--- |
| **`prism-core`** | `config`, `style`, `node`, `tree/{mod,focus,text_edit,layout}`, `animation`, `a11y`, `plugin`, `bundle` | Pure Rust UI engine, layout, animations, a11y, plugins, single-file format. |
| **`prism-js`** | `lib`, `ts`, `module_loader`, `async_state`, `builtin_plugins`, `bindings/{mod,ui,native,fs,async_os,stream_proc,extra_apis,desktop,db,ws,system_os,plugins,test}`, `sdk/{core,signals,ui,jsx,os,test}.ts` | Embedded QuickJS runtime, OXC TypeScript compiler, native ES modules, host bindings, and JS SDK. |
| **`prism-runtime`** | `app`, `webview` (feature-gated `wry`), `window_ops`, `menu`, `tray`, `hotkeys`, `instance`, `watcher`, `transpile`, `error_overlay`, `input/{mod,pointer,keyboard}`, `renderer/{mod,quad,image,widgets/*}` | Native OS windows, GPU rendering, input, tray/menus/hotkeys, single-instance lock, and recursive hot-reload. |
| **`prism-cli`** | `main`, `commands/{init,run,build,installer,clean,test}`, `templates/` | Standalone `prism` binary, PE GUI patcher, optional UPX compression, and cross-platform packager. |
| **`prism-installer`** | `main` | Minimal standalone Windows GUI installer host that extracts and launches embedded `PRISMAPP` apps. |
