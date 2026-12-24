# Native OS & Storage APIs

All sensitive OS APIs are gated by `permissions` in `prism.config.json`.

Applications can inspect the effective capability set at runtime:

```ts
const capabilities = prism.permissions.get();
```

## Dialogs (`prism.dialog`) — requires `permissions.dialog: true`

```ts
const filePath: string | null = prism.dialog.openFile("Pick a file");
const imagePath = prism.dialog.openFile({
  title: "Pick an image",
  filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg"] }],
});
const filePaths: string[] = prism.dialog.openFiles({
  title: "Pick several files",
  filters: [{ name: "Documents", extensions: ["pdf", "txt"] }],
});
const savePath: string | null = prism.dialog.saveFile("Save report");
const filteredSavePath: string | null = prism.dialog.saveFile({
  title: "Export Markdown",
  filters: [{ name: "Markdown", extensions: ["md"] }],
});
const folderPath: string | null = prism.dialog.openFolder("Choose workspace");
prism.dialog.alert("Title", "Native OS message box");
const accepted = prism.dialog.confirm("Delete file", "Move this file to the trash?");
```

File filters use `{ name, extensions }`. `openFiles()` returns an empty array when cancelled.
`confirm()` returns `false` when the user chooses No or dialog permission is disabled.

## Filesystem (`prism.fs`) — requires `permissions.fs: true`

```ts
const content: string = prism.fs.readText("/path/to/file.txt");
prism.fs.writeText("/path/to/out.txt", "Hello Prism");
const b64: string = prism.fs.readBytes("/path/to/icon.png");
prism.fs.writeBytes("/path/to/copy.png", b64);
const ok: boolean = prism.fs.exists("/path/to/out.txt");
prism.fs.mkdir("/path/to/nested/dir");
prism.fs.copy("/path/to/a.txt", "/path/to/b.txt");
prism.fs.rename("/path/to/b.txt", "/path/to/c.txt");
prism.fs.remove("/path/to/c.txt");
const info = prism.fs.stat("/path/to/file.txt"); // { isFile, isDir, size, modifiedMs }
const entries: string[] = prism.fs.readDir("/path/to/dir");
prism.fs.watch("/path/to/dir", (changedPath) => console.log("Changed:", changedPath));
const watcherId = prism.fs.watch("/path/to/file.txt", () => console.log("Changed"));
prism.fs.unwatch(watcherId);
```

## OS Paths (`prism.path`) & Theme (`prism.theme`)

```ts
const appData = prism.path.appData();
const target = prism.path.join(prism.path.documents(), "notes.db");
// Also: home(), desktop(), downloads(), temp()

const currentTheme = prism.theme.current(); // "dark" | "light"
prism.theme.onChange((theme) => console.log("OS theme:", theme));
```

## Embedded SQLite (`prism.db`)

Zero-dependency bundled SQLite via `rusqlite`:

```ts
const db = prism.db.open(prism.path.join(prism.path.appData(), "app.db")); // or ":memory:"
db.execute("CREATE TABLE IF NOT EXISTS todos (id INTEGER PRIMARY KEY, title TEXT, done INTEGER)");
db.execute("INSERT INTO todos (title, done) VALUES (?1, ?2)", ["Ship Prism", 0]);
const rows = db.query("SELECT * FROM todos WHERE done = ?1", [0]);
db.close();
```

## System Tray, Notifications, Context Menus & Global Hotkeys

```ts
prism.tray.create({
  tooltip: "Prism App",
  items: [
    { id: "show", label: "Show Window" },
    { id: "sep", label: "---" },
    { id: "quit", label: "Quit" },
  ],
});
prism.tray.setTooltip("Prism — Running");
// Tray & context menu clicks fire prism.app.onMenu(id => ...)

prism.menu.setBar([
  {
    label: "&File",
    items: [
      { label: "Open...", onClick: () => console.log("Open") },
      "---",
      { label: "Quit", onClick: () => prism.app.quit() },
    ],
  },
]);

prism.menu.popup([
  { id: "copy", label: "Copy", onClick: () => console.log("Copy") },
  "---",
  { id: "paste", label: "Paste" },
]);

prism.notifications.show({ title: "Build Finished", body: "Ready in 1.2s" });

// Clicking a notification emits notification-click and focuses the main window.
prism.events.on("notification-click", ({ title, action }) => {
  console.log("Notification opened:", title, action);
});

prism.globalShortcut.register("Ctrl+Shift+Space", () => {
  prism.window.show();
  prism.window.focus();
});
```

Notifications use the native OS notification service. Prism derives a stable Windows
AppUserModelID from the configured app name so packaged applications can use their registered
identity and icon. Development builds may still use Windows' fallback identity until packaged.

## OS Keychain (`prism.secrets`), Autostart, Deep Links & Power

```ts
prism.secrets.set("my-app", "api-token", "sk-live-123");
const token = prism.secrets.get("my-app", "api-token");
prism.secrets.delete("my-app", "api-token");

prism.autostart.enable("MyPrismApp");
const enabled = prism.autostart.isEnabled("MyPrismApp");
prism.autostart.disable("MyPrismApp");

prism.deepLink.register("myprism"); // registers myprism:// URL scheme
prism.deepLink.onOpen((url) => console.log("Opened via deep link:", url));

prism.power.preventSleep(true); // keep display & system awake
```

## Streaming Processes (`prism.process.spawn`) & Shell Helpers (`prism.shell`)

```ts
const proc = prism.process.spawn("git", ["log", "--oneline", "-n", "5"], {
  onStdout: (line) => console.log("[out]", line),
  onStderr: (line) => console.warn("[err]", line),
  onExit: (code) => console.log("Exited:", code),
});
// proc.write("input\n");
// proc.kill();

prism.shell.showInFolder("/path/to/report.pdf");
prism.shell.openPath("/path/to/report.pdf");
prism.shell.trash("/path/to/old-draft.txt"); // move safely to Recycle Bin / Trash
```

## Screen, Custom Fonts, Crypto, Network, ZIP Archive & Audio

```ts
const displays = prism.screen.displays(); // [{ name, width, height, scaleFactor, x, y, isPrimary }]
const primary = prism.screen.primary();
prism.window.center();

prism.fonts.load("./assets/Inter-Regular.ttf");
const loadedFamilies = prism.fonts.families();

const hash = prism.crypto.sha256("hello");
const fileHash = prism.crypto.sha256Bytes(b64);
const mac = prism.crypto.hmacSha256("secret-key", "payload");
const randomHex = prism.crypto.randomBytes(32);
const id = prism.crypto.uuid();
const valid = prism.crypto.verifyEd25519(payload, signatureB64, publicKeyB64);

const online = prism.network.isOnline();
const lanIp = prism.network.localIp();
const reachable = prism.network.checkPort("127.0.0.1", 5432, 500);
prism.network.onChange((isOnline) => console.log("Online:", isOnline));

prism.archive.zip("./my-folder", "./backup.zip");
prism.archive.unzip("./backup.zip", "./restored");

prism.audio.beep();
prism.audio.play("./assets/notify.wav", { loop: false });
prism.audio.stop();
```

## Clipboard (`prism.clipboard`)

```ts
prism.clipboard.writeText("Copied from Prism");
const text: string = prism.clipboard.readText();
const png: string | null = prism.clipboard.readImage(); // base64-encoded PNG
if (png) prism.clipboard.writeImage(png);
prism.clipboard.clear();
```

Image clipboard methods use PNG data encoded as base64. `readImage()` returns `null` when the
clipboard does not contain an image or cannot be accessed.

## Persistent Storage (`prism.storage`)

App-scoped persistent JSON key-value store saved in the OS application data directory (`%LOCALAPPDATA%/Prism/<slug>/storage.json` on Windows, `~/Library/Application Support/Prism/<slug>/storage.json` on macOS, `~/.local/share/prism/<slug>/storage.json` on Linux).

```ts
prism.storage.set("theme", "dark");
const theme: string | null = prism.storage.get("theme");
const keys: string[] = prism.storage.keys();
prism.storage.remove("theme");
prism.storage.clear();
```

## Process Execution (`prism.process`) — requires `permissions.process: true`

```ts
const res = prism.process.run("git", ["status", "--short"]);
console.log(res.status, res.stdout, res.stderr);
```

## Window, App & Environment

### Single-instance applications

Set `singleInstance` to `true` in `prism.config.json` to keep one running instance.
A later launch forwards its command-line arguments to the first instance, emits
`second-instance`, and focuses the main window.

```json
{
  "singleInstance": true
}
```

```ts
const off = prism.events.on("second-instance", (args: string[]) => {
  console.log("Second launch arguments:", args);
});
```

The initial implementation uses loopback IPC and does not require an additional crate.
For packaged production releases, keep the app identity and app directory stable.

```ts
prism.env.os();                   // "windows" | "macos" | "linux"
prism.env.family();               // "windows" | "unix"
prism.env.get("PATH");            // string | null
prism.env.args();                 // process arguments
prism.env.cwd();                  // current working directory
prism.env.arch();                 // "x86_64", "aarch64", ...
prism.env.hostname();             // machine hostname
prism.env.locale();               // e.g. "en-US"
prism.env.cpus();                 // logical CPU core count
prism.openUrl("https://...");     // launches system default browser
prism.shell.openPath("/path/to/report.pdf");
prism.shell.showInFolder("/path/to/report.pdf");

const off = prism.events.on("app-ready", (payload) => console.log(payload));
prism.events.once("app-activate", () => console.log("Activated once"));
prism.events.emit("custom-event", { source: "app" });
off();

prism.app.onSecondInstance((args: string[]) => console.log("Second launch:", args));

// Runtime events: app-ready, app-activate, app-suspend, app-resume, app-quit,
// second-instance, deep-link, display-changed, network-status, process-exit,
// window-focus, window-blur, and window-close-requested.
prism.events.on("network-status", ({ online }) => console.log({ online }));
prism.events.on("window-focus", ({ isMain }) => console.log("focused", isMain));

prism.window.setTitle("New Title");
prism.window.minimize();
prism.window.maximize();
prism.window.unmaximize();
prism.window.setFullscreen(true);
prism.window.setAlwaysOnTop(true);
prism.window.setDecorations(false);
prism.window.setResizable(true);
prism.window.setSize(1024, 720);
prism.window.setPosition(100, 100);
prism.window.hide();
prism.window.show();
prism.window.focus();
prism.window.onResize(({ width, height }) => console.log(width, height));
prism.window.onFileDrop((path) => console.log("Dropped:", path));
const child = prism.window.create({ id: "sub", title: "Sub", width: 500, height: 350, root });
child.close();

prism.app.version();              // from prism.config.json "version"
prism.app.onMenu((id) => { ... });
prism.app.onShortcut("Ctrl+K", () => { ... });
prism.app.quit();
```
