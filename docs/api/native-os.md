# Native OS & Storage APIs

All sensitive OS APIs are gated by `permissions` in `prism.config.json`.

## Dialogs (`prism.dialog`) — requires `permissions.dialog: true`

```ts
const filePath: string | null = prism.dialog.openFile("Pick a file");
const savePath: string | null = prism.dialog.saveFile("Save report");
const folderPath: string | null = prism.dialog.openFolder("Choose workspace");
prism.dialog.alert("Title", "Native OS message box");
```

## Filesystem (`prism.fs`) — requires `permissions.fs: true`

```ts
const content: string = prism.fs.readText("/path/to/file.txt");
prism.fs.writeText("/path/to/out.txt", "Hello Prism");
const ok: boolean = prism.fs.exists("/path/to/out.txt");
const entries: string[] = prism.fs.readDir("/path/to/dir");
```

## Clipboard (`prism.clipboard`)

```ts
prism.clipboard.writeText("Copied from Prism");
const text: string = prism.clipboard.readText();
```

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

```ts
prism.env.os();                   // "windows" | "macos" | "linux"
prism.openUrl("https://...");     // launches system default browser

prism.window.setTitle("New Title");
prism.window.onFileDrop((path) => console.log("Dropped:", path));
const child = prism.window.create({ id: "sub", title: "Sub", width: 500, height: 350, root });
child.close();

prism.app.version();              // from prism.config.json "version"
prism.app.onMenu((id) => { ... });
prism.app.onShortcut("Ctrl+K", () => { ... });
prism.app.quit();
```
