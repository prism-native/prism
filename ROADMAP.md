# Prism — Architecture & Expansion Roadmap

Prism is a **zero-WebView, GPU-rendered TypeScript application runtime** built in Rust (`wgpu 29` + `glyphon 0.11` + `taffy 0.16` + `rquickjs 0.15` + `oxc 0.163` + `winit 0.30`).

---

## Completed Foundation (Phases 1–13)

- [x] **Phase 1 — Core GPU Runtime:** Native `winit` window, instanced SDF `wgpu` quad pipeline, `glyphon` text shaping, `taffy` Flexbox layout, QuickJS bridge, native `muda` menus, and `rfd` dialogs.
- [x] **Phase 2 — Rich UI Primitives & CLI:** 16 built-in UI primitives (`box`, `scroll`, `text`, `button`, `input`, `textarea`, `select`, `checkbox`, `switch`, `slider`, `progress`, `divider`, `badge`, `tabs`, `image`, `webview`), `prism.config.json`, and `prism init/dev/run/build`.
- [x] **Phase 3 — Text Editing, Images & Visual Polish:** Caret navigation, click-to-caret, selection, clipboard (`Ctrl+C/X/V/A`), PNG/JPEG/WebP GPU texture cache, SDF soft shadows, gradients, and floating `select` overlay.
- [x] **Phase 4 — Zero-Bundler TypeScript, ES Modules, JSX & Signals:** Embedded pure-Rust OXC transpiler, native multi-file ES module loader (`import`/`export` + `@prism-native/*`), `prism.signal`/`computed`/`effect`, `prism.h` JSX, recursive hot-reload, and in-window GPU error overlay.
- [x] **Phase 5 — Async Event Loop & Networking:** `setTimeout`/`setInterval`, background TLS `fetch()` with domain allowlisting, `prism.storage`, `prism.window.onFileDrop`, and `prism.process.run`.
- [x] **Phase 6 — Packaging, Single-File Bundles & Native GUI Installers:** Console-free Windows PE GUI patching, multi-module `--single-file` executables, self-contained GPU Windows `*-setup.exe` installer (`--installer`), macOS `.app`/`.dmg`, Linux `AppDir`/`.deb`, `prism.updater`, and `@prism-native/cli`.
- [x] **Phase 7 — Accessibility & Internationalization:** `Tab`/`Shift+Tab` keyboard focus rings, `prism.app.onShortcut`, AccessKit-compatible semantic a11y tree, and RTL Flexbox mirroring (`direction: "rtl"`).
- [x] **Phase 8 — 120fps Rust Motion Engine:** Hardware VSync `linear`/`ease-out`/`ease-in-out`/`spring` transitions (`transitionMs`, `el.animate`) and automatic layout bounds tweening (`layoutTransitionMs`).
- [x] **Phase 9 — Plugin Ecosystem & `@prism-native/plugins`:** Native Rust `PrismPlugin` trait (`system`, `crypto`) + official `@prism-native/plugins` package (`logger`, `store`, `cache`, `i18n`, `markdown`, `commands`).
- [x] **Phase 10 — Multi-Window & Headless Testing:** Multi-window spawning (`prism.window.create`/`close`) and `prism test` CI headless layout & interaction test runner.
- [x] **Phase 11 — Window Controls, Theme, Paths, Extended FS & Context Menus:** Full `prism.window` controls, `prism.theme`, `prism.path`, binary/stat/watch `prism.fs`, `prism.menu.popup`, and `el.onContextMenu`.
- [x] **Phase 12 — System Tray, Notifications, Global Hotkeys & Keychain:** `prism.tray`, `prism.notifications`, `prism.globalShortcut`, and `prism.secrets`.
- [x] **Phase 13 — WebSockets, Embedded SQLite, Autostart, Deep Links & Power:** Global `WebSocket`, bundled `prism.db` SQLite, `prism.autostart`, `prism.deepLink`, and `prism.power.preventSleep`.

---

## Completed Expansion Phases (Phases 14–15)

### Phase 14 — Rich Desktop & Runtime APIs (Zero New Crates) *(Complete)*
- [x] **Rich Dialogs (`prism.dialog`):** `confirm(title, message): boolean`, multi-file `openFiles(opts)`, and file extension filters (`filters: [{ name, extensions }]`) on `openFile`, `openFiles`, and `saveFile`.
- [x] **Image Clipboard (`prism.clipboard`):** `readImage()` (returns base64 PNG), `writeImage(base64Png)`, and `clear()`.
- [x] **Multi-Monitor & Window Centering (`prism.screen`, `prism.window.center`):** `prism.screen.displays()`, `prism.screen.primary()`, and `prism.window.center()`.
- [x] **Custom Bundled Fonts (`prism.fonts`):** `prism.fonts.load(path)` & `prism.fonts.families()` loading custom `.ttf` / `.otf` fonts directly into `glyphon`'s `FontSystem`.
- [x] **Streaming Background Processes (`prism.process.spawn`):** Non-blocking child process spawning with `onStdout`, `onStderr`, `onExit`, `.write(stdin)`, and `.kill()`.
- [x] **Full Environment Introspection (`prism.env`):** `os()`, `arch()`, `family()`, `args()`, `cwd()`, `get(key)`, `hostname()`, `locale()`, and `cpus()`.
- [x] **OS Shell Helpers (`prism.shell`):** `showInFolder(path)`, `openPath(path)`, and safe Recycle Bin / Trash removal via `trash(path)`.
- [x] **Single-Instance Lock, Event Bus & Watcher Cleanup:** `prism.app.onSecondInstance`, pub/sub `prism.events.{on, once, off, emit}`, and `prism.fs.unwatch(id)` (with automatic cleanup on hot reload).

### Phase 15 — Native Crypto, Network, Archive, Audio & GPU 2D Canvas *(Complete)*
- [x] **Standard Cryptography (`prism.crypto`):** FIPS 180-4 `sha256(text)`, `sha256Bytes(base64)`, RFC 2104 `hmacSha256(key, text)`, OS CSPRNG `randomBytes(bytes)` (hex), `uuid()`, and `verifyEd25519(...)`.
- [x] **Network & Connectivity (`prism.network`):** `isOnline()`, `localIp()`, `checkPort(host, port, timeoutMs)`, and `onChange(fn)`.
- [x] **ZIP Archives (`prism.archive`):** `zip(srcPath, destZip)` and `unzip(zipPath, destDir)`.
- [x] **Native Audio & Alerts (`prism.audio`):** `beep()`, `play(wavOrAudioPath, { loop? })`, and `stop()`.
- [x] **GPU 2D Vector Canvas (`prism.ui.canvas`):** Hardware-accelerated 2D drawing primitive (`rect`, `circle`, `line`, `text` draw commands + `el.setCommands(...)`) for real-time charts, sparklines, and custom graphics at 120fps on `wgpu`.

---

## Optional Future Phase (Pending)

### Phase 16 (Optional) — Mobile Expansion (iOS & Android)
- [ ] **Shared Rust Engine:** Compile `prism-core`, `prism-js`, and `wgpu` renderer for `aarch64-apple-ios` and `aarch64-linux-android`.
- [ ] **Thin Native Shells:** Minimal Swift (`MetalLayer`) and Kotlin (`SurfaceView` / `Vulkan`) host wrappers.
- [ ] **Mobile UX & Native APIs:** Multi-touch gestures, safe-area insets, soft-keyboard avoidance, haptics, biometrics, camera, and share sheet.
