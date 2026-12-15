use std::path::Path;
use std::process::Command;

use prism_core::PrismConfig;

pub fn generate_windows_nsis(
    bundle_dir: &Path,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    let nsi_path = bundle_dir.join("installer.nsi");
    let script = format!(
        r#"!define APP_NAME "{name}"
!define APP_VERSION "{version}"
!define APP_EXE "{slug}.exe"

Name "${{APP_NAME}}"
OutFile "{slug}-${{APP_VERSION}}-setup.exe"
InstallDir "$LOCALAPPDATA\${{APP_NAME}}"
RequestExecutionLevel user

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "*.*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateDirectory "$SMPROGRAMS\${{APP_NAME}}"
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}\${{APP_NAME}}.lnk" "$INSTDIR\${{APP_EXE}}"
  CreateShortcut "$DESKTOP\${{APP_NAME}}.lnk" "$INSTDIR\${{APP_EXE}}"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${{APP_NAME}}.lnk"
  RMDir /r "$SMPROGRAMS\${{APP_NAME}}"
  RMDir /r "$INSTDIR"
SectionEnd
"#,
        name = config.name,
        version = config.version,
        slug = slug
    );

    std::fs::write(&nsi_path, script)
        .map_err(|e| format!("Failed to write {}: {e}", nsi_path.display()))?;
    println!("Generated Windows NSIS script: {}", nsi_path.display());

    // Automatically compile installer if makensis is installed
    if let Ok(status) = Command::new("makensis").arg(&nsi_path).status() {
        if status.success() {
            println!("Compiled NSIS installer executable.");
        }
    }
    Ok(())
}

pub fn generate_macos_dmg_script(
    out_root: &Path,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    let script_path = out_root.join(format!("create-{slug}-dmg.sh"));
    let script = format!(
        r#"#!/usr/bin/env bash
set -euo pipefail
hdiutil create -volname "{name}" -srcfolder "{name}.app" -ov -format UDZO "{slug}-{version}.dmg"
echo "Created {slug}-{version}.dmg"
"#,
        name = config.name,
        slug = slug,
        version = config.version
    );
    std::fs::write(&script_path, script)
        .map_err(|e| format!("Failed to write {}: {e}", script_path.display()))?;
    println!("Generated macOS DMG script: {}", script_path.display());
    Ok(())
}

pub fn generate_linux_packages(
    out_root: &Path,
    bundle_dir: &Path,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    // 1. AppImage AppDir layout
    let appdir = out_root.join(format!("{slug}.AppDir"));
    std::fs::create_dir_all(&appdir)
        .map_err(|e| format!("Failed to create {}: {e}", appdir.display()))?;

    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nCategories=Utility;\n",
        config.name, slug
    );
    std::fs::write(appdir.join(format!("{slug}.desktop")), &desktop)
        .map_err(|e| format!("Failed to write .desktop: {e}"))?;

    let apprun = format!(
        "#!/usr/bin/env bash\nHERE=\"$(dirname \"$(readlink -f \"$0\")\")\"\nexec \"$HERE/{slug}\" \"$@\"\n"
    );
    std::fs::write(appdir.join("AppRun"), apprun)
        .map_err(|e| format!("Failed to write AppRun: {e}"))?;

    // 2. Debian .deb control layout
    let deb_dir = out_root.join(format!("{slug}_{}_amd64", config.version));
    let debian_meta = deb_dir.join("DEBIAN");
    std::fs::create_dir_all(&debian_meta)
        .map_err(|e| format!("Failed to create {}: {e}", debian_meta.display()))?;

    let control = format!(
        "Package: {slug}\nVersion: {}\nSection: utils\nPriority: optional\nArchitecture: amd64\nMaintainer: Prism App\nDescription: {}\n",
        config.version, config.name
    );
    std::fs::write(debian_meta.join("control"), control)
        .map_err(|e| format!("Failed to write DEBIAN/control: {e}"))?;

    println!(
        "Generated Linux AppDir ({}) and .deb skeleton ({}) from {}",
        appdir.display(),
        deb_dir.display(),
        bundle_dir.display()
    );
    Ok(())
}
