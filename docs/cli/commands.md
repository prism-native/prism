# CLI Commands

## `prism init <dir>`
Scaffolds a starter TypeScript Prism project (`prism.config.json` + `app.ts`) in `<dir>`.

```bash
prism init my-app
```

## `prism dev [dir]`
Runs the app in `[dir]` with **live hot-reload** and the **in-window GPU error overlay**. Transpiles `.ts`/`.tsx` natively via OXC on every save.

```bash
prism dev examples/demo-app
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
```

## `prism clean [dir]`

Removes generated `target/`, `dist/`, and `release-artifacts/` directories recursively, plus VitePress cache/output under `docs/.vitepress`. Source files, lockfiles, `.git`, `node_modules`, and configuration files are preserved.

```bash
prism clean
```

## `prism build [dir] [options]`
Packages your app for distribution.

| Flag | Values | Description |
| :--- | :--- | :--- |
| `--single-file` | flag | Embeds `prism.config.json` + transpiled JS into a single self-contained executable (`PRISMAPP` footer). |
| `--installer` | flag | Generates native installer scripts/skeletons (NSIS, `.dmg` script, or Linux `AppDir` + `.deb`). |
| `--target` | `windows` \| `macos` \| `linux` | Target OS bundle format (defaults to host OS). |
| `--runtime` | `<path>` | Path to a prebuilt `prism` binary for cross-OS packaging. |
| `--out` | `<dir>` | Output directory (defaults to `<dir>/dist`). |
