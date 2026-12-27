use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::{InstallMode, PrismConfig};

fn nsi_escape(value: &str) -> String {
    value.replace('$', "$$").replace('"', "$\\\"")
}

fn nsi_path(path: &Path) -> String {
    let resolved = std::fs::canonicalize(path).unwrap_or_else(|_| {
        if path.is_relative() {
            std::env::current_dir()
                .map(|cwd| cwd.join(path))
                .unwrap_or_else(|_| path.to_path_buf())
        } else {
            path.to_path_buf()
        }
    });
    let text = resolved.to_string_lossy();
    let stripped = text.strip_prefix(r"\\?\").unwrap_or(&text);
    stripped.replace('/', "\\")
}

fn find_makensis() -> Option<PathBuf> {
    if Command::new("makensis")
        .arg("/VERSION")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("makensis"));
    }
    for candidate in [
        r"C:\Program Files (x86)\NSIS\makensis.exe",
        r"C:\Program Files\NSIS\makensis.exe",
    ] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return Some(path);
        }
    }
    None
}

fn render_nsis_script(
    out_exe: &Path,
    bundle_dir: &Path,
    single_file_exe: Option<&Path>,
    config: &PrismConfig,
    slug: &str,
) -> String {
    let app_name = nsi_escape(&config.name);
    let app_id_esc = nsi_escape(&config.app_id);
    let version = nsi_escape(&config.version);
    let slug_esc = nsi_escape(slug);
    let exe_name = format!("{slug}.exe");
    let exe_esc = nsi_escape(&exe_name);
    let out_file = nsi_path(out_exe);

    let file_lines = match single_file_exe {
        Some(exe) => {
            let mut lines = format!("  File \"{}\"\n", nsi_path(exe));
            if let Some(parent) = exe.parent() {
                let loader = parent.join("WebView2Loader.dll");
                if loader.is_file() {
                    lines.push_str(&format!("  File \"{}\"\n", nsi_path(&loader)));
                }
            }
            lines
        }
        None => format!("  File /r \"{}\\*.*\"\n", nsi_path(bundle_dir)),
    };

    let per_machine = config.installer.install_mode == InstallMode::PerMachine;
    let (install_dir, exec_level, reg_root, shell_ctx) = if per_machine {
        (
            r"$PROGRAMFILES64\${APP_NAME}",
            "admin",
            "HKLM",
            "  SetShellVarContext all\n",
        )
    } else {
        (r"$LOCALAPPDATA\Programs\${APP_NAME}", "user", "HKCU", "")
    };

    let mut protocol_install = String::new();
    let mut protocol_uninstall = String::new();
    for proto in &config.protocols {
        let scheme = nsi_escape(&proto.scheme);
        protocol_install.push_str(&format!(
            "  WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\" \"\" \"URL:{app_name} Protocol\"\n\
             \x20 WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\" \"URL Protocol\" \"\"\n\
             \x20 WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\\shell\\open\\command\" \"\" '\"$INSTDIR\\{exe_esc}\" \"%1\"'\n"
        ));
        protocol_uninstall.push_str(&format!(
            "  DeleteRegKey {reg_root} \"Software\\Classes\\{scheme}\"\n"
        ));
    }

    format!(
        r#"Unicode true
!include "MUI2.nsh"

!define APP_NAME "{app_name}"
!define APP_ID "{app_id_esc}"
!define APP_SLUG "{slug_esc}"
!define APP_VERSION "{version}"
!define EXE_NAME "{exe_esc}"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${{APP_ID}}"

Name "${{APP_NAME}} ${{APP_VERSION}}"
OutFile "{out_file}"
InstallDir "{install_dir}"
InstallDirRegKey {reg_root} "Software\${{APP_SLUG}}" "InstallDir"
RequestExecutionLevel {exec_level}
SetCompressor /SOLID lzma

!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_RUN "$INSTDIR\${{EXE_NAME}}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${{APP_NAME}}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

Section "${{APP_NAME}} (required)" SecMain
  SectionIn RO
{shell_ctx}  SetOutPath "$INSTDIR"
{file_lines}
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${{APP_NAME}}"
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}\${{APP_NAME}}.lnk" "$INSTDIR\${{EXE_NAME}}" "" "$INSTDIR\${{EXE_NAME}}" 0
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}\Uninstall ${{APP_NAME}}.lnk" "$INSTDIR\uninstall.exe"

  WriteRegStr {reg_root} "Software\${{APP_SLUG}}" "InstallDir" "$INSTDIR"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayName" "${{APP_NAME}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayVersion" "${{APP_VERSION}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayIcon" "$INSTDIR\${{EXE_NAME}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "InstallLocation" "$INSTDIR"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD {reg_root} "${{UNINSTALL_KEY}}" "NoModify" 1
  WriteRegDWORD {reg_root} "${{UNINSTALL_KEY}}" "NoRepair" 1
{protocol_install}SectionEnd

Section "Desktop Shortcut" SecDesktop
{shell_ctx}  CreateShortcut "$DESKTOP\${{APP_NAME}}.lnk" "$INSTDIR\${{EXE_NAME}}" "" "$INSTDIR\${{EXE_NAME}}" 0
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${{SecMain}} "Install ${{APP_NAME}} and Start Menu shortcuts."
  !insertmacro MUI_DESCRIPTION_TEXT ${{SecDesktop}} "Create a shortcut on your Desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
{shell_ctx}  Delete "$DESKTOP\${{APP_NAME}}.lnk"
  RMDir /r "$SMPROGRAMS\${{APP_NAME}}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR"

  DeleteRegKey {reg_root} "${{UNINSTALL_KEY}}"
  DeleteRegKey {reg_root} "Software\${{APP_SLUG}}"
{protocol_uninstall}SectionEnd
"#
    )
}

pub fn generate_windows_installer(
    out_root: &Path,
    bundle_dir: &Path,
    single_file_exe: Option<&Path>,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    std::fs::create_dir_all(out_root)
        .map_err(|e| format!("Failed to create {}: {e}", out_root.display()))?;

    let setup_exe = out_root.join(format!("{slug}-{}-setup.exe", config.version));
    let nsi_path_file = out_root.join("installer.nsi");
    let script = render_nsis_script(&setup_exe, bundle_dir, single_file_exe, config, slug);
    std::fs::write(&nsi_path_file, script)
        .map_err(|e| format!("Failed to write {}: {e}", nsi_path_file.display()))?;

    let Some(makensis) = find_makensis() else {
        println!(
            "Generated native Windows NSIS script: {}",
            nsi_path_file.display()
        );
        println!(
            "Install NSIS to compile it into a setup .exe: winget install NSIS.NSIS (or `choco install nsis` / `scoop install nsis`)"
        );
        return Ok(());
    };

    let output = Command::new(&makensis)
        .args(["/V2", &nsi_path(&nsi_path_file)])
        .output()
        .map_err(|e| format!("Failed to run {}: {e}", makensis.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "NSIS compilation failed ({}):\n{stdout}\n{stderr}",
            output.status
        ));
    }

    let _ = std::fs::remove_file(&nsi_path_file);

    let size_mb = std::fs::metadata(&setup_exe)
        .map(|m| m.len() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0);
    println!(
        "Built native Windows NSIS installer: {} ({size_mb:.2} MB)",
        setup_exe.display()
    );
    Ok(())
}

pub fn generate_macos_dmg_script(
    out_root: &Path,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    let app_bundle = out_root.join(format!("{}.app", config.name));
    let dmg_path = out_root.join(format!("{slug}-{}.dmg", config.version));

    if cfg!(target_os = "macos") {
        let status = Command::new("hdiutil")
            .args([
                "create",
                "-volname",
                &config.name,
                "-srcfolder",
                &app_bundle.display().to_string(),
                "-ov",
                "-format",
                "UDZO",
                &dmg_path.display().to_string(),
            ])
            .status();
        if let Ok(s) = status
            && s.success()
        {
            println!("Built macOS DMG installer: {}", dmg_path.display());
            return Ok(());
        }
    }

    let script_path = out_root.join(format!("create-{slug}-dmg.sh"));
    let script = format!(
        "#!/usr/bin/env bash\nset -euo pipefail\nhdiutil create -volname \"{name}\" -srcfolder \"{name}.app\" -ov -format UDZO \"{slug}-{version}.dmg\"\necho \"Created {slug}-{version}.dmg\"\n",
        name = config.name,
        slug = slug,
        version = config.version
    );
    std::fs::write(&script_path, script)
        .map_err(|e| format!("Failed to write {}: {e}", script_path.display()))?;
    println!(
        "Generated macOS DMG builder script: {}",
        script_path.display()
    );
    Ok(())
}

pub fn generate_linux_packages(
    out_root: &Path,
    bundle_dir: &Path,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    let bin_src = bundle_dir.join(slug);

    // 1. Complete AppImage AppDir
    let appdir = out_root.join(format!("{slug}.AppDir"));
    std::fs::create_dir_all(&appdir)
        .map_err(|e| format!("Failed to create {}: {e}", appdir.display()))?;
    if bin_src.exists() {
        let _ = std::fs::copy(&bin_src, appdir.join(slug));
    }

    let mut mime_types = config
        .file_associations
        .iter()
        .filter_map(|association| association.mime_type.as_deref())
        .map(ToOwned::to_owned)
        .collect::<Vec<_>>();
    mime_types.extend(
        config
            .protocols
            .iter()
            .map(|protocol| format!("x-scheme-handler/{}", protocol.scheme)),
    );
    let mime_line = if mime_types.is_empty() {
        String::new()
    } else {
        format!("MimeType={};\n", mime_types.join(";"))
    };
    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={} %U\nCategories=Utility;\n{}",
        config.name, slug, mime_line
    );
    std::fs::write(appdir.join(format!("{slug}.desktop")), &desktop)
        .map_err(|e| format!("Failed to write .desktop: {e}"))?;

    let apprun_path = appdir.join("AppRun");
    let apprun = format!(
        "#!/usr/bin/env bash\nHERE=\"$(dirname \"$(readlink -f \"$0\")\")\"\nexec \"$HERE/{slug}\" \"$@\"\n"
    );
    std::fs::write(&apprun_path, apprun).map_err(|e| format!("Failed to write AppRun: {e}"))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&apprun_path, std::fs::Permissions::from_mode(0o755));
        let _ = std::fs::set_permissions(appdir.join(slug), std::fs::Permissions::from_mode(0o755));
    }

    // 2. Complete Debian .deb layout + automatic `dpkg-deb --build` when available
    let deb_dir = out_root.join(format!("{slug}_{}_amd64", config.version));
    let debian_meta = deb_dir.join("DEBIAN");
    let usr_bin = deb_dir.join("usr/bin");
    let usr_apps = deb_dir.join("usr/share/applications");
    for d in [&debian_meta, &usr_bin, &usr_apps] {
        std::fs::create_dir_all(d).map_err(|e| format!("Failed to create {}: {e}", d.display()))?;
    }
    if bin_src.exists() {
        let deb_bin = usr_bin.join(slug);
        let _ = std::fs::copy(&bin_src, &deb_bin);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&deb_bin, std::fs::Permissions::from_mode(0o755));
        }
    }
    std::fs::write(usr_apps.join(format!("{slug}.desktop")), &desktop)
        .map_err(|e| format!("Failed to write .deb desktop entry: {e}"))?;

    let control = format!(
        "Package: {slug}\nVersion: {}\nSection: utils\nPriority: optional\nArchitecture: amd64\nMaintainer: Prism App\nDescription: {}\n",
        config.version, config.name
    );
    std::fs::write(debian_meta.join("control"), control)
        .map_err(|e| format!("Failed to write DEBIAN/control: {e}"))?;

    if let Ok(status) = Command::new("dpkg-deb")
        .args(["--build", &deb_dir.display().to_string()])
        .status()
        && status.success()
    {
        println!("Built Debian package: {}.deb", deb_dir.display());
        return Ok(());
    }

    println!(
        "Generated Linux AppDir ({}) and .deb layout ({})",
        appdir.display(),
        deb_dir.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prism_core::{InstallMode, PrismConfig};

    use super::render_nsis_script;

    #[test]
    fn renders_nsis_for_per_user_and_per_machine() {
        let mut cfg = PrismConfig::default();
        let per_user = render_nsis_script(
            Path::new("setup.exe"),
            Path::new("bundle"),
            None,
            &cfg,
            "my-app",
        );
        assert!(per_user.contains(r#"InstallDir "$LOCALAPPDATA\Programs\${APP_NAME}""#));
        assert!(per_user.contains("RequestExecutionLevel user"));
        assert!(per_user.contains("WriteRegStr HKCU"));
        assert!(!per_user.contains("SetShellVarContext all"));

        cfg.installer.install_mode = InstallMode::PerMachine;
        let per_machine = render_nsis_script(
            Path::new("setup.exe"),
            Path::new("bundle"),
            None,
            &cfg,
            "my-app",
        );
        assert!(per_machine.contains(r#"InstallDir "$PROGRAMFILES64\${APP_NAME}""#));
        assert!(per_machine.contains("RequestExecutionLevel admin"));
        assert!(per_machine.contains("WriteRegStr HKLM"));
        assert!(per_machine.contains("SetShellVarContext all"));
    }
}
