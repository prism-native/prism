# CLI Commands

## `prism init <dir>`
Scaffolds a starter TypeScript Prism project (`prism.config.json`, `app.ts`, `tsconfig.json`, `prism.d.ts`) in `<dir>`. If the directory already contains `tsconfig.json`, Prism updates it to include the local SDK types without replacing the rest of the compiler settings.

```bash
prism init my-app
```

## `prism setup [dir] [options]`
Detects an existing **Vite, React, Vue, Svelte, Solid, Next.js, Nuxt, Astro, Angular, or CRA** project in `[dir]` (defaults to `.`), writes a ready-to-run `prism.config.json` configured with `"frontend": { "mode": "webview" }`, and provisions local `prism.d.ts` types. Existing `tsconfig.json` files are updated in place to include those types.

```bash
cd my-existing-vite-app
npx @prism-native/cli setup
```

| Flag | Description |
| :--- | :--- |
| `--webview` | Generate a WebView config even if no framework is detected. |
| `--dev-url <url>` | Override the detected dev server URL. |
| `--build-dir <dir>` | Override the detected build output directory. |
| `--force` | Overwrite an existing `prism.config.json`. |

## `prism doctor [dir] [options]`

Checks an app's Prism alignment: configuration, entry file, local `prism.d.ts`,
TypeScript configuration, permissions, updater settings, and stale repository-relative
type references.

```bash
prism doctor my-app
prism doctor my-app --fix
```

`--fix` creates missing `prism.d.ts` and `tsconfig.json` files and removes stale
`/// <reference ... prism.d.ts>` directives that point back into the Prism repository.

## `prism upgrade [options]`
Downloads and installs the latest published Prism runtime release from GitHub Releases (verifying `SHA256SUMS`). Works in both the standalone Rust binary and `npx @prism-native/cli`.

```bash
prism upgrade
prism upgrade --webview            # Also pull the WebView (wry) runtime
prism upgrade --version v0.2.4     # Pin a specific release tag
```

| Flag | Description |
| :--- | :--- |
| `--version <vX.Y.Z>` | Install a specific release tag instead of `latest`. |
| `--webview` | Also download/update the WebView (`wry`) runtime (and `WebView2Loader.dll` on Windows). |
| `--force` | Reinstall even if already on the latest version or running inside the Prism workspace. |

## `prism release [dir] [options]`

Bumps an app version, updates `prism.config.json` and `package.json` when present,
commits the release, and pushes the current branch so the app's GitHub Actions release
workflow can build and publish it.

```bash
prism release my-app --bump patch
prism release my-app --bump minor
prism release my-app --version 2.0.0
```

Use `--tag` for workflows that trigger from Git tags. Pulse Studio's workflow is
branch-driven, so it uses the default mode without `--tag`.

## `prism keys [options]`

Interactively generates the signing secrets for an app. Enter `1,2` to generate both the
Ed25519 update-manifest key pair and the Windows code-signing PFX. This does not require OpenSSL.

```powershell
prism keys
```

The update private key is written as `pulse-update-private.pem`; the public key is written as
`pulse-update-public.der`. The code-signing certificate is written as `pulse-code-signing.pfx`.
The command prints the values for all four GitHub secrets. Keep the PEM and PFX private and do
not commit them. Pass `--github` to upload the generated secrets with the GitHub CLI (`gh`); it
defaults to the current Git repository's `origin`. An explicit `--github owner/repository` may
override that. Use `--all` for non-interactive generation and `--force` only when intentionally
replacing existing keys.

```powershell
prism keys --all --github
```

## `prism sign <file> [options]`

Signs a Windows executable or installer with Authenticode using a `.pfx` certificate,
adds an RFC 3161 timestamp, and verifies the result.

```powershell
$env:PRISM_SIGNING_PASSWORD = "your-pfx-password"
prism sign dist\pulse-studio.exe --certificate pulse-code-signing.pfx
```

The password is read from `PRISM_SIGNING_PASSWORD` by default and is never written to
the command line. Prism locates `signtool.exe` from the Windows SDK automatically. For a
self-signed certificate, add `--allow-untrusted`; this accepts the signature while warning that
the certificate is not trusted by the current machine.

To create a self-signed certificate once and print the GitHub Actions PFX secret:

```powershell
$env:PRISM_SIGNING_PASSWORD = "choose-a-long-password"
prism sign --create-certificate `
  --certificate pulse-code-signing.pfx `
  --subject "CN=Prism Pulse Studio" `
  --print-secret
```

Store the printed `PULSE_CODESIGN_PFX_BASE64` and
`PRISM_SIGNING_PASSWORD` as GitHub repository secrets. Keep the generated `.pfx`
file private and reuse the same certificate for future releases.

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
