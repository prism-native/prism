# Single-File Binaries & Native Installers

## Single-File Self-Contained Executables (`--single-file`)

Build the slim release runtime once (`opt-level = "z"`, full LTO, `codegen-units = 1`, `panic = "abort"`, stripped, `wry` excluded by default):

```bash
cargo build --release -p prism-cli
./target/release/prism build examples/pulse-studio --single-file
```

On Windows, Prism patches the PE Optional Header `Subsystem` field from console (`3`) to GUI (`2`) so packaged apps launch without a Command Prompt window, and skips copying `WebView2Loader.dll` for native-mode apps.

| Build Mode | Measured Size (`examples/pulse-studio`) |
| :--- | :--- |
| Debug runtime (dev only — emits warning) | ~621 MB |
| Release runtime (`--single-file`) | **12.59 MB** (11.64 MB runtime) |
| Release runtime + UPX (`--single-file --compress`) | **5.62 MB** |

> **Note on `--compress`:** UPX (`--best --lzma`) cuts binary size roughly in half, though packed Windows executables can occasionally trigger antivirus false positives and take slightly longer to start.

Prism transpiles your TypeScript modules via OXC and appends a compact binary footer to the runtime executable:

```text
[ prebuilt prism runtime binary (~11.6 MB release / ~5.6 MB UPX) ]
[ JSON payload: { config, entry_script, entry_module, modules,   ]
[                 preload_modules, frontend_assets, icon_bytes } ]
[ payload_len: u64 little-endian (8 bytes)                       ]
[ magic: "PRISMAPP" (8 bytes)                                    ]
```

When end users double-click the resulting `.exe` / binary, Prism reads the footer and boots directly from memory with **zero external files**.

> **Automatic WebView detection:** You don't need to pass `--features webview` manually. When `prism.config.json` sets `"frontend": { "mode": "webview" }`, Prism automatically builds/reuses the cached WebView (`wry`) runtime in `target/webview` (and runs `frontend.buildCommand` or `package.json`'s `scripts.build` first). Native apps always use the slim zero-WebView runtime (no `wry`, no `WebView2Loader.dll`).

## Cross-Platform Packaging From One Machine

Download the prebuilt release binaries from GitHub Releases (`.github/workflows/release.yml`) and pass `--runtime`:

```bash
prism build my-app --target windows --runtime ./prism-win-x64.exe --installer
prism build my-app --target macos   --runtime ./prism-macos-arm64 --installer
prism build my-app --target linux   --runtime ./prism-linux-x64   --installer
```

### Generated Outputs With `--installer`

- **Windows:** Generates a native Win32 **NSIS (MUI2)** script (`dist/installer.nsi`) with Welcome, install directory chooser, optional Desktop shortcut, Start Menu shortcuts, progress bar, Finish launch option, custom URL scheme registration, Add/Remove Programs entry, and `uninstall.exe`. When `makensis` is installed (e.g. `winget install NSIS.NSIS`), Prism compiles **`dist/<slug>-<version>-setup.exe`** with solid LZMA compression automatically. Requires a release runtime.
- **macOS:** `dist/<Name>.app/Contents/` (`Info.plist`, `MacOS/<slug>`, `Resources/`) + `create-<slug>-dmg.sh` (`hdiutil`).
- **Linux:** `dist/<slug>-linux/` + `<slug>.AppDir/` (`AppRun`, `.desktop`) + `<slug>_<version>_amd64/DEBIAN/control`.

## Automated Multi-OS Releases (GitHub Actions)

Tagging the version from the workspace `Cargo.toml` triggers `.github/workflows/release.yml`, which builds and publishes:
- `prism-win-x64.exe` (plus `WebView2Loader.dll` if built with `--features webview`)
- `prism-macos-arm64`
- `prism-macos-x64`
- `prism-linux-x64`
- Signed Ed25519 `manifest.json` and `SHA256SUMS`
- `@prism-native/cli` on npm (zero-dependency wrapper; `bin/prism.mjs` generated via `scripts/build.ts`)
