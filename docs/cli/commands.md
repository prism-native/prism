# CLI Commands

## `prism init <dir>`
Scaffolds a starter TypeScript Prism project (`prism.config.json`, `app.ts`, `tsconfig.json`, `prism.d.ts`) in `<dir>`.

```bash
prism init my-app
```

## `prism dev [dir]`
Runs the app in `[dir]` with **recursive live hot-reload** and the **in-window GPU error overlay**. Transpiles `.ts`/`.tsx` natively via OXC on every save.

```bash
prism dev examples/pulse-studio
```

## `prism run [dir]` (or `prism`)
Runs the app in `[dir]` without hot-reload. When invoked with no arguments:
1. Checks if the executable itself contains an embedded `PRISMAPP` single-file bundle.
2. Checks macOS `.app/Contents/Resources/`.
3. Checks next to the `prism` binary.
4. Falls back to the current working directory.

## `prism test [dir|file]`
Executes all `*.test.ts`, `*.test.tsx`, `*.test.js`, or `test.js` files headlessly without a GPU/display and exits with `0` (pass) or `1` (fail).

```bash
prism test examples/signals-app
prism test examples/pulse-studio
```

## `prism clean [dir]`

Removes generated `target/`, `dist/`, and `release-artifacts/` directories recursively, plus VitePress cache/output under `docs/.vitepress`. Source files, lockfiles, `.git`, `node_modules`, and configuration files are preserved.

```bash
prism clean
```

## `prism build [dir] [options]`
Packages your app for distribution. Always run with the **release** runtime (`target/release/prism.exe`) for small binaries — debug runtimes include symbols and exceed 600 MB (Prism prints a warning if you accidentally bundle one).

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--single-file` | flag | Embeds `prism.config.json`, transpiled modules, `@prism-native/plugins`, and icons into one console-free executable (`PRISMAPP` footer). |
| `--compress` | flag | Packs the runtime with UPX (`--best --lzma`) before embedding your app bundle (~5.6 MB on Windows; requires `upx` on `PATH`). |
| `--installer` | flag | Generates a native Windows NSIS `*-setup.exe` installer (Welcome, install path, shortcuts, Add/Remove Programs, `uninstall.exe`), macOS `.dmg` script, or Linux `AppDir` + `.deb`. Requires a release runtime. |
| `--target` | `windows` \| `macos` \| `linux` | Target OS bundle format (defaults to host OS). |
| `--runtime` | `<path>` | Path to a prebuilt `prism` binary for cross-OS packaging. |
| `--out` | `<dir>` | Output directory (defaults to `<dir>/dist`). |
