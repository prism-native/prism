# Single-File Binaries & Native Installers

## Single-File Self-Contained Executables (`--single-file`)

```bash
prism build examples/signals-app --single-file
```

Prism transpiles your TypeScript entry via OXC and appends a compact binary footer to the runtime executable:

```text
[ prebuilt prism runtime binary (~7.98 MB release) ]
[ JSON payload: { config, entry_script }           ]
[ payload_len: u64 little-endian (8 bytes)         ]
[ magic: "PRISMAPP" (8 bytes)                      ]
```

When end users double-click the resulting `.exe` / binary, Prism reads the footer and boots directly from memory with **zero external files**.

## Cross-Platform Packaging From One Machine

Download the prebuilt release binaries from GitHub Releases (`.github/workflows/release.yml`) and pass `--runtime`:

```bash
prism build my-app --target windows --runtime ./prism-win-x64.exe --installer
prism build my-app --target macos   --runtime ./prism-macos-arm64 --installer
prism build my-app --target linux   --runtime ./prism-linux-x64   --installer
```

### Generated Outputs With `--installer`

- **Windows:** `dist/<slug>-windows/` + `installer.nsi` (automatically compiles `<slug>-<version>-setup.exe` if `makensis` is installed).
- **macOS:** `dist/<Name>.app/Contents/` (`Info.plist`, `MacOS/<slug>`, `Resources/`) + `create-<slug>-dmg.sh` (`hdiutil`).
- **Linux:** `dist/<slug>-linux/` + `<slug>.AppDir/` (`AppRun`, `.desktop`) + `<slug>_<version>_amd64/DEBIAN/control`.

## Automated Multi-OS Releases (GitHub Actions)

Tagging the version from the workspace `Cargo.toml` (for example, `git tag v$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')`) triggers `.github/workflows/release.yml`, which builds and publishes:
- `prism-win-x64.exe`
- `prism-macos-arm64`
- `prism-macos-x64`
- `prism-linux-x64`
