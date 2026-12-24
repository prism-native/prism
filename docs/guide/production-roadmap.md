# Production roadmap

This roadmap tracks the work required to make Prism a production-grade desktop application
platform. Prism's existing native SDK and zero-WebView renderer remain backward-compatible
throughout the roadmap.

## Release principles

- Keep `Cargo.toml` as the single Prism release-version source.
- Preserve the existing native SDK while adding capabilities incrementally.
- Expose native capabilities to WebView applications only through explicit opt-in bridge flags.
- Prefer typed errors, bounded resource usage, and permission checks over silent fallbacks.
- Require Windows, macOS, and Linux validation for every platform-facing feature.
- Do not mark a feature complete until it has API docs, TypeScript declarations, examples, and tests.

## Completed in the current release line

The following roadmap work is already implemented and documented:

- Opt-in WebView frontend mode (compiled only with `--features webview`, keeping default native builds slim at ~11.6 MB / ~5.6 MB UPX) with React/Vue adapters, Vite integration, production asset embedding, and `devtools: false` by default.
- Native dialogs with confirmation, multi-file selection, and file filters (`openFile`, `openFiles`, `saveFile`).
- Text and image clipboard APIs, persistent storage, file watching with `fs.unwatch()`, notifications, extended environment inspection (`family`, `locale`, `cpus`), and safe shell helpers (`openPath`, `showInFolder`, `trash`).
- Streaming background processes (`prism.process.spawn`), multi-monitor enumeration (`prism.screen`), custom bundled fonts (`prism.fonts`), GPU 2D vector canvas (`prism.ui.canvas`), native audio (`prism.audio`), ZIP archives (`prism.archive`), OS CSPRNG + SHA-256 + HMAC-SHA256 + Ed25519 crypto (`prism.crypto`), and network probes (`prism.network`).
- Typed lifecycle events across native and WebView apps (`prism.events.{on, once, off, emit}`), including app, window, display, network-route, process, deep-link, and second-instance events.
- Initial single-instance support (`prism.app.onSecondInstance`) with argument forwarding and main-window focus.
- Generated fallback app/window/tray icons, configurable app icons, console-free Windows PE GUI patching, native Win32 NSIS (MUI2) Windows setup installer with LZMA compression, automatic `native`/`webview` runtime selection, automatic WebView frontend build, and optional UPX compression (`--compress`).
- Clean 4-crate architecture with dead code stripped and `prism-runtime` modularized (`app.rs`, `webview.rs`, `window_ops.rs`).
- Multi-file showcase example `examples/pulse-studio` (GPU telemetry canvas, SQLite Markdown vault, crypto & network toolbox, headless tests).
- Stable notification application identity derived from the app name.
- Cargo-controlled versioning with `npm run version:bump`, package metadata synchronization, public npm configuration, and GitHub Pages documentation deployment.
- Vite React complete todo example backed by Prism storage and flattened API documentation navigation.

Items marked `partial` below have a working foundation but still need the listed production hardening or platform coverage.

## Phase 1 — Native/WebView foundation

### 1. Complete WebView native bridge

Status: partial — frontend loading, storage, event delivery, and opt-in devtools policy are implemented; the complete permissioned native API bridge remains open.

Expose a safe, structured IPC bridge for selected APIs:

- `storage`
- `dialog`
- `notifications`
- `shell`
- `clipboard`
- `app`
- `window`
- `process` only when explicitly enabled

Required work:

- Add request/response IDs and structured error responses.
- Add bridge capability flags to `frontend` configuration.
- Reuse native permission checks for every bridge call.
- Add TypeScript declarations for browser and native contexts.
- Prevent arbitrary native function invocation.
- Add React and Vue examples using the bridge.

Acceptance criteria:

- A React/Vue WebView app can use enabled native APIs without code changes beyond configuration.
- Disabled APIs are unavailable and return typed errors.
- Bridge calls cannot access filesystem, process, or secrets without permission.

### 2. Windows notification identity

Status: partial — stable notification identity and fallback/configurable icons are implemented; packaging registration, actions, activation callbacks, and smoke tests remain.

- Derive a stable AppUserModelID from app configuration.
- Register the identity and icon for packaged apps and development runs where possible.
- Support a configured notification icon.
- Add notification actions and activation callbacks.
- Verify that Windows no longer displays the PowerShell icon for packaged Prism apps.

### 3. Platform smoke-test harness

Status: implemented

The GitHub Actions smoke workflow builds and launches a packaged smoke app on Windows,
macOS, and Linux. It waits for the app-ready marker and fails on startup timeout.

- Add packaged-app smoke tests for Windows, macOS, and Linux.
- Test startup, window creation, storage, notification, shutdown, and WebView loading.
- Capture runtime logs and screenshots on failure.
- Run these tests on release candidates before publishing artifacts.

## Phase 2 — Desktop lifecycle and process control

### 4. Streaming processes

Status: implemented — `prism.process.spawn()` provides non-blocking background execution with `onStdout`, `onStderr`, `onExit`, `.write()`, `.kill()`, allowlist enforcement, and Windows `CREATE_NO_WINDOW`.

Add:

```ts
const child = prism.process.spawn(command, args, {
  cwd,
  env,
  onStdout,
  onStderr,
  onExit,
});

child.write(input);
child.kill();
```

Required work:

- Background process execution and output streaming.
- Process handles stored in runtime state.
- Kill, timeout, and shutdown cleanup.
- Process allowlist enforcement.
- Bounded output buffers and backpressure.
- WebView permission bridge support.

### 5. Single-instance applications

Status: implemented (initial)

- Enable with `singleInstance: true` in `prism.config.json`.
- Use loopback IPC without adding a new crate.
- Forward command-line arguments from later launches to the first instance.
- Focus the existing main window when a second instance starts.
- Emit the typed `second-instance` event through `prism.events`.

Remaining hardening includes platform-native lock integration, authenticated IPC,
collision diagnostics, and packaged cross-platform smoke tests.

### 6. Application lifecycle and events

Status: implemented

All runtime lifecycle events use the same subscription API in native and WebView
frontends:

```ts
const off = prism.events.on("display-changed", handler);
off();
```

Events should cover:

- app ready, activate, suspend, resume, and quit
- second instance
- deep links
- display changes
- network status
- process exit
- window focus and blur

The runtime now emits the events above, including typed payloads for second launches,
deep links, display changes, network route changes, process exits, and window state.
The remaining lifecycle work is covered by the platform smoke-test phase.

## Phase 3 — Window, display, and system APIs

### 7. Display and monitor APIs

Status: implemented — `prism.screen.displays()`, `prism.screen.primary()`, and `prism.window.center()` return monitor dimensions, scale factors, positions, and primary status.

Add:

- `prism.screen.displays()`
- `prism.screen.primary()`
- `prism.screen.centerWindow()`
- `prism.screen.moveWindowTo(displayId)`

Display data should include bounds, work area, scale factor, name, ID, and primary status.

### 8. Window management

Status: partial — window actions, focus/blur events, resize, positioning, and child windows exist; bounds/state queries, constraints, monitor placement, and taskbar/dock controls remain.

Add:

- current bounds and state
- minimum and maximum size
- center and move helpers
- monitor placement
- taskbar/dock visibility where supported
- focus, blur, and close-request events

### 9. Environment and shell APIs

Status: implemented — `openPath()`, `showInFolder()`, `trash()`, and full environment inspection (`os`, `arch`, `family`, `args`, `cwd`, `get`, `hostname`, `locale`, `cpus`) are available.

Add:

- `prism.shell.openPath()`
- `prism.shell.showInFolder()`
- `prism.shell.trash()`
- richer environment information
- safe OS-specific path and application lookup helpers

Shell operations must avoid arbitrary command execution and must use native APIs or tightly
controlled platform commands.

## Phase 4 — Rendering and media

### 10. Custom fonts

Status: implemented — `prism.fonts.load(path)` and `prism.fonts.families()` load custom `.ttf`/`.otf` fonts into `glyphon` and mark the tree dirty.

- Add a renderer font registry.
- Support `.ttf` and `.otf` loading.
- Invalidate layout when fonts become available.
- Support bundled fonts and icon fonts.
- Reject unapproved filesystem font access.

### 11. Canvas and charts

Status: implemented — `prism.ui.canvas` and `el.setCommands()` render hardware-accelerated `rect`, `circle`, `line`, and `text` draw commands on `wgpu`.

Add a retained `prism.ui.canvas` primitive rather than exposing raw GPU commands:

- lines, paths, circles, rectangles, gradients
- transforms and clipping
- text and image drawing
- incremental redraw
- chart and sparkline helpers

### 12. Audio

Status: implemented — `prism.audio.{beep, play, stop}` provide native system alerts and audio playback.

- Add shared audio mixer and playback handles.
- Support WAV, MP3, and OGG where platform licenses allow.
- Add play, pause, resume, stop, loop, volume, and cleanup.
- Add background decoding and bounded resource limits.

### 13. Screen and window capture

- Capture displays and Prism windows to PNG/base64.
- Add platform-specific implementations.
- Require explicit capture permission.
- Add privacy and failure-state documentation.

## Phase 5 — Security, data, and networking

### 14. Permission system

Status: partial — dialog, filesystem, HTTP, process, shell, clipboard, notifications, environment, secrets, and WebView frontend configuration gates exist, with `prism.permissions.get()` for capability inspection. Runtime permission request APIs, audit logging, and platform prompt integration remain.

Expand permissions to cover:

- shell
- clipboard
- notifications
- secrets
- screen capture
- process spawning
- WebView bridge capabilities

Add:

- runtime permission queries
- permission request APIs where supported
- clear denial errors
- capability audit logging in development mode

### 15. Cryptography

Status: implemented — `prism.crypto.{sha256, sha256Bytes, hmacSha256, randomBytes, uuid, verifyEd25519}` use `sha2`, `ed25519-dalek`, and OS CSPRNG (`BCryptGenRandom` / `/dev/urandom`).

Add a dedicated `prism.crypto` API using audited crates:

- SHA-256
- HMAC-SHA256
- cryptographically secure random bytes
- authenticated encryption/decryption

Define encoding, nonce, key-size, and error contracts before implementation. Never implement
cryptographic primitives manually.

### 16. Archive support

Status: implemented (initial) — `prism.archive.{zip, unzip}` are gated by `permissions.fs`.

Add ZIP creation and extraction with:

- zip-slip protection
- symlink handling rules
- extraction size limits
- overwrite policy
- progress events

### 17. Network status

Status: implemented — `prism.network.{isOnline, localIp, checkPort, onChange}` provide online checks, LAN IP lookup, TCP port probing, and route-change events.

Status: partial — route-change events are implemented. Interface enumeration and explicit internet connectivity checks remain.

Add:

- online/offline status
- network interface listing
- status-change events
- optional connectivity checks

Do not equate an active network interface with internet connectivity.

## Phase 6 — Updates, protocols, and packaging

### 18. Updater hardening

Status: partial — signed Ed25519 manifest verification, SHA-256 release manifests, staged installation, health-marker rollback, restart/relaunch, and signature-required release publishing are implemented. Download progress reporting and platform-specific update channels remain.

- signed manifest verification
- artifact checksum verification
- download progress
- staged installation
- rollback support
- restart and relaunch
- platform-specific update channels

### 19. Protocol and file associations

Status: partial — protocol and file-association configuration now feeds macOS bundle and Linux desktop metadata, and Windows custom scheme registration exists. Windows file-association registration, macOS/Linux runtime registration, opened-file routing, and uninstall cleanup remain.

- register custom URL schemes
- register file extensions
- receive opened files and links
- integrate with single-instance forwarding
- document uninstall cleanup

### 20. Packaging identity and installers

Status: partial — platform artifact builds, fallback icons, notification identity, macOS bundle metadata, Linux desktop metadata, and WebView2 loader presence validation are implemented. Native installer registration, platform icon embedding, WebView2 runtime validation, and reproducibility verification remain.

- Windows AppUserModelID, shortcut, icon, and notification identity
- macOS bundle identifiers, icons, and URL schemes
- Linux desktop files, icons, MIME types, and launcher metadata
- WebView2 loader packaging validation
- reproducible release artifacts

### 21. Release automation

Status: implemented (release pipeline); packaging smoke coverage and npm registry credentials are deployment prerequisites.

- Bump versions through `npm run version:bump -- patch|minor|major`.
- Verify Cargo, npm, packaging, and generated metadata agree.
- Build all platform artifacts.
- Run platform smoke tests.
- Publish GitHub releases and checksum/signature metadata.
- Publish npm only after the matching Git tag exists and all version checks pass.

## Quality gates

Every phase must pass:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --locked -- -D warnings`
- `cargo test --workspace --locked`
- frontend lint and TypeScript checks
- VitePress build with dead-link validation
- API declaration checks
- platform-specific tests for changed functionality
- `git diff --check`

## Definition of production-ready

Prism can be considered production-ready when:

1. Native and WebView apps have documented, permission-controlled APIs.
2. Packaged notifications use the app identity and icon on every supported platform.
3. Single-instance, process, updater, protocol, and packaging behavior is tested.
4. Release artifacts are reproducible and versioned only from `Cargo.toml`.
5. The React/Vue example runs with native storage, dialogs, notifications, shell, and window APIs.
6. Windows, macOS, and Linux smoke tests pass for every release candidate.
