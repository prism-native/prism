# Architecture

Prism separates platform-agnostic UI logic, JavaScript/TypeScript execution, GPU rendering, and CLI packaging into four cleanly layered Rust crates with zero circular dependencies.

```mermaid
flowchart TD
    CLI["prism-cli\ninit • dev • run • build • test\nPRISMAPP single-file + installers"]
    RT["prism-runtime\nwinit multi-window • wgpu 29 SDF & images\nglyphon 0.11 text • muda menus • hot reload"]
    JS["prism-js\nrquickjs 0.15 • OXC 0.163 TS/JSX transpiler\nsdk/*.ts • ureq fetch • arboard • plugins"]
    CORE["prism-core (Platform-Agnostic)\nTaffy 0.16 Flexbox • UiTree • Animator\nA11y tree • PluginRegistry • PRISMAPP bundle"]

    CLI --> RT
    CLI --> JS
    CLI --> CORE
    RT --> JS
    RT --> CORE
    JS --> CORE
```

## Retained UI Tree Model

TypeScript code never issues per-frame GPU draw calls. Instead:
1. TypeScript mutates a **retained `UiTree` in Rust** (`createNode`, `setStyle`, `setText`, `appendChild`).
2. Rust computes Flexbox layout via **Taffy 0.16** only when `dirty` is set.
3. Rust runs native 60–120fps animations (`Animator`) and emits instanced GPU primitives.
4. Rust dispatches discrete events (`onClick`, `onChange`, `onSubmit`, `onMenu`, `onShortcut`, `onFileDrop`) back into QuickJS.

## GPU Rendering Pipeline (`prism-runtime`)

Each frame executes in a single `wgpu` render pass:
1. **SDF Quads (`quad.wgsl`)**: One instanced draw call (batched by scissor clip rect) renders solid fills, vertical linear gradients, crisp anti-aliased rounded borders, focus rings, and soft SDF box shadows.
2. **Textured Images (`image.wgsl`)**: Cached PNG/JPEG/WebP GPU textures with rounded-corner SDF masking, opacity, and scissor clipping.
3. **Text (`glyphon` + `cosmic-text`)**: Native system font discovery, Unicode BiDi shaping, and glyph atlas rendering clipped to ancestor scroll containers.
4. **Overlay Pass**: Floating `select` dropdown menus and shadows render above all normal content.

## Modular Crate Map

| Crate | Modules | Role |
| :--- | :--- | :--- |
| **`prism-core`** | `config`, `style`, `node`, `tree/{mod,focus,text_edit,layout}`, `animation`, `a11y`, `plugin`, `bundle` | Pure Rust UI engine, layout, animations, a11y, plugins, single-file format. |
| **`prism-js`** | `lib`, `ts`, `async_state`, `builtin_plugins`, `bindings/{ui,native,fs,async_os,plugins,test}`, `sdk/{core,signals,ui,jsx,os,test}.ts` | Embedded QuickJS runtime, OXC TypeScript compiler, host bindings, and JS SDK. |
| **`prism-runtime`** | `app`, `menu`, `watcher`, `transpile`, `error_overlay`, `input/{mod,pointer,keyboard}`, `renderer/{mod,quad,image,widgets/*}` | Native OS windows, GPU rendering, input, menus, and live hot-reload. |
| **`prism-cli`** | `main`, `commands/{init,run,build,installer,test}`, `templates/` | Standalone `prism` binary and cross-platform packager. |
