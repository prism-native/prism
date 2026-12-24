# Getting Started

Prism lets developers write native GPU-rendered desktop applications in **TypeScript** without installing Rust, Chromium, or WebView runtimes.

## 1. Get the `prism` Runtime

### Option A — Via npm CLI (Node 22+)
```bash
npx @prism-native/cli init my-app
npx @prism-native/cli dev my-app
```

### Option B — Build from Source (Rust)
```powershell
cargo build --release -p prism-cli
# Produces target/release/prism.exe (~11.6 MB, no wry by default)
# Add --features webview only for frontend.mode = "webview" apps
```

## 2. Scaffold a New App

```bash
prism init my-app
```

This creates a minimal TypeScript project:

```text
my-app/
├── prism.config.json   # Window settings, native menus, permissions, plugins
└── app.ts              # Your TypeScript application entry
```

## 3. Run with Live Hot-Reload

```bash
prism dev my-app
```

Every time you save `app.ts`:
- Prism transpiles TypeScript/JSX natively in pure Rust via **OXC** (no `esbuild` or `tsc` needed).
- The QuickJS context and UI tree reset cleanly and redraw immediately.
- If there is a syntax or runtime error, Prism displays an **in-window GPU error overlay** with stack traces and recovers automatically when you fix and save.

## 4. Write Your First Reactive App

```ts
const { signal, computed, h, ui } = prism;

const count = signal(0);
const label = computed(() => `Count: ${count()}`);

ui.mount(
  h(
    "box",
    {
      style: {
        width: "100%",
        height: "100%",
        padding: 28,
        gap: 16,
        backgroundColor: "#0b1120",
      },
    },
    h("text", { style: { height: 34, fontSize: 24, color: "#f8fafc" } }, label),
    h(
      "button",
      {
        style: {
          width: 150,
          height: 40,
          backgroundColor: "#2563eb",
          hoverBackgroundColor: "#3b82f6",
          borderRadius: 8,
          transitionMs: 160,
        },
        onClick: () => count.update((c) => c + 1),
      },
      "+ Increment"
    )
  )
);
```

## 5. Run Headless Tests & Package

```bash
# Run headless layout, interaction, a11y, and plugin tests
prism test my-app

# Package a self-contained single-file executable (~12 MB, or ~5.6 MB with --compress)
./target/release/prism build my-app --single-file
# Or pack with UPX (requires `upx` on PATH):
./target/release/prism build my-app --single-file --compress
```
