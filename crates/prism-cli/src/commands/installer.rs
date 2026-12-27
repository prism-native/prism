use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::{FrontendMode, InstallMode, PrismConfig};

fn nsi_escape(value: &str) -> String {
    value.replace('$', "$$").replace('"', "$\\\"")
}

fn format_vi_version(version: &str) -> String {
    let mut parts: Vec<u32> = version
        .split(['.', '-', '+'])
        .filter_map(|p| p.parse::<u32>().ok())
        .take(4)
        .collect();
    while parts.len() < 4 {
        parts.push(0);
    }
    format!("{}.{}.{}.{}", parts[0], parts[1], parts[2], parts[3])
}

fn resolve_ico_path(bundle_dir: &Path, config: &PrismConfig) -> Option<String> {
    let rel = config.icon.as_deref()?.trim();
    if rel.is_empty() {
        return None;
    }
    let candidate = bundle_dir.join(rel);
    let is_ico = candidate
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("ico"));
    (is_ico && candidate.is_file()).then(|| nsi_path(&candidate))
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
    let vi_version = format_vi_version(&config.version);
    let publisher = nsi_escape(
        config
            .installer
            .publisher
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&config.name),
    );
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
    let homepage_reg = config
        .installer
        .homepage
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|url| {
            format!(
                "  WriteRegStr {reg_root} \"${{UNINSTALL_KEY}}\" \"URLInfoAbout\" \"{}\"\n",
                nsi_escape(url)
            )
        })
        .unwrap_or_default();
    let slug_esc = nsi_escape(slug);
    let exe_name = format!("{slug}.exe");
    let exe_esc = nsi_escape(&exe_name);
    let out_file = nsi_path(out_exe);
    let icon_defines = resolve_ico_path(bundle_dir, config)
        .map(|ico| format!("!define MUI_ICON \"{ico}\"\n!define MUI_UNICON \"{ico}\"\n"))
        .unwrap_or_default();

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

    let mut assoc_install = String::new();
    let mut assoc_uninstall = String::new();
    for proto in &config.protocols {
        let scheme = nsi_escape(&proto.scheme);
        assoc_install.push_str(&format!(
            "  WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\" \"\" \"URL:{app_name} Protocol\"\n\
             \x20 WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\" \"URL Protocol\" \"\"\n\
             \x20 WriteRegStr {reg_root} \"Software\\Classes\\{scheme}\\shell\\open\\command\" \"\" '\"$INSTDIR\\{exe_esc}\" \"%1\"'\n"
        ));
        assoc_uninstall.push_str(&format!(
            "  DeleteRegKey {reg_root} \"Software\\Classes\\{scheme}\"\n"
        ));
    }
    for assoc in &config.file_associations {
        for raw_ext in &assoc.extensions {
            let trimmed = raw_ext.trim().trim_start_matches('.');
            if trimmed.is_empty() {
                continue;
            }
            let ext = nsi_escape(&format!(".{trimmed}"));
            let prog_id = nsi_escape(&format!("{}.{}", config.app_id, trimmed));
            assoc_install.push_str(&format!(
                "  WriteRegStr {reg_root} \"Software\\Classes\\{ext}\" \"\" \"{prog_id}\"\n"
            ));
            if let Some(mime) = assoc
                .mime_type
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                assoc_install.push_str(&format!(
                    "  WriteRegStr {reg_root} \"Software\\Classes\\{ext}\" \"Content Type\" \"{}\"\n",
                    nsi_escape(mime)
                ));
            }
            assoc_install.push_str(&format!(
                "  WriteRegStr {reg_root} \"Software\\Classes\\{prog_id}\" \"\" \"{app_name} File\"\n\
                 \x20 WriteRegStr {reg_root} \"Software\\Classes\\{prog_id}\\DefaultIcon\" \"\" '\"$INSTDIR\\{exe_esc}\",0'\n\
                 \x20 WriteRegStr {reg_root} \"Software\\Classes\\{prog_id}\\shell\\open\\command\" \"\" '\"$INSTDIR\\{exe_esc}\" \"%1\"'\n"
            ));
            assoc_uninstall.push_str(&format!(
                "  DeleteRegKey {reg_root} \"Software\\Classes\\{prog_id}\"\n\
                 \x20 DeleteRegKey {reg_root} \"Software\\Classes\\{ext}\"\n"
            ));
        }
    }

    let sh_change_notify = if !assoc_install.is_empty() {
        "  System::Call 'Shell32::SHChangeNotify(i 0x8000000, i 0, i 0, i 0)'\n"
    } else {
        ""
    };

    let webview2_check = if config.frontend.mode == FrontendMode::Webview {
        r#"  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $0 "" 0 webview2_ok
  ReadRegStr $0 HKLM "SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $0 "" 0 webview2_ok
  ReadRegStr $0 HKCU "Software\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
  StrCmp $0 "" 0 webview2_ok
  MessageBox MB_YESNO|MB_ICONEXCLAMATION "${APP_NAME} requires the Microsoft Edge WebView2 Runtime, which was not detected on this system.$\n$\nOpen the official Microsoft download page now?" /SD IDNO IDNO webview2_ok
  ExecShell "open" "https://go.microsoft.com/fwlink/p/?LinkId=2124703"
  webview2_ok:
"#
    } else {
        ""
    };

    let close_running_fn = r#"Function CloseRunningApp
  nsExec::ExecToStack 'tasklist /FI "IMAGENAME eq ${EXE_NAME}" /NH'
  Pop $0
  Pop $1
  StrCpy $2 ""
  Push $1
  Push "${EXE_NAME}"
  Call StrContainsCheck
  Pop $2
  StrCmp $2 "" close_done
  MessageBox MB_YESNO|MB_ICONQUESTION "${APP_NAME} is currently running. Close it now to continue?" /SD IDYES IDYES close_kill
  Abort
  close_kill:
  nsExec::ExecToStack 'taskkill /F /IM "${EXE_NAME}"'
  Pop $0
  Pop $1
  Sleep 500
  close_done:
FunctionEnd

Function StrContainsCheck
  Exch $R1 ; needle
  Exch
  Exch $R0 ; haystack
  Push $R2
  Push $R3
  Push $R4
  Push $R5
  StrLen $R2 $R1
  StrLen $R3 $R0
  StrCpy $R4 0
  loop:
    IntCmp $R4 $R3 notfound notfound
    StrCpy $R5 $R0 $R2 $R4
    StrCmp $R5 $R1 found
    IntOp $R4 $R4 + 1
    Goto loop
  found:
    StrCpy $R0 $R1
    Goto done
  notfound:
    StrCpy $R0 ""
  done:
    Pop $R5
    Pop $R4
    Pop $R3
    Pop $R2
    Pop $R1
    Exch $R0
FunctionEnd

Function .onInit
"#;

    let close_running_un_fn = r#"Function un.CloseRunningApp
  nsExec::ExecToStack 'tasklist /FI "IMAGENAME eq ${EXE_NAME}" /NH'
  Pop $0
  Pop $1
  StrCpy $2 ""
  Push $1
  Push "${EXE_NAME}"
  Call un.StrContainsCheck
  Pop $2
  StrCmp $2 "" un_close_done
  MessageBox MB_YESNO|MB_ICONQUESTION "${APP_NAME} is currently running. Close it now to uninstall?" /SD IDYES IDYES un_close_kill
  Abort
  un_close_kill:
  nsExec::ExecToStack 'taskkill /F /IM "${EXE_NAME}"'
  Pop $0
  Pop $1
  Sleep 500
  un_close_done:
FunctionEnd

Function un.StrContainsCheck
  Exch $R1 ; needle
  Exch
  Exch $R0 ; haystack
  Push $R2
  Push $R3
  Push $R4
  Push $R5
  StrLen $R2 $R1
  StrLen $R3 $R0
  StrCpy $R4 0
  un_loop:
    IntCmp $R4 $R3 un_notfound un_notfound
    StrCpy $R5 $R0 $R2 $R4
    StrCmp $R5 $R1 un_found
    IntOp $R4 $R4 + 1
    Goto un_loop
  un_found:
    StrCpy $R0 $R1
    Goto un_done
  un_notfound:
    StrCpy $R0 ""
  un_done:
    Pop $R5
    Pop $R4
    Pop $R3
    Pop $R2
    Pop $R1
    Exch $R0
FunctionEnd
"#;

    format!(
        r#"Unicode true
!include "MUI2.nsh"
!include "FileFunc.nsh"

!define APP_NAME "{app_name}"
!define APP_ID "{app_id_esc}"
!define APP_SLUG "{slug_esc}"
!define APP_VERSION "{version}"
!define APP_PUBLISHER "{publisher}"
!define EXE_NAME "{exe_esc}"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${{APP_ID}}"

Name "${{APP_NAME}} ${{APP_VERSION}}"
OutFile "{out_file}"
InstallDir "{install_dir}"
InstallDirRegKey {reg_root} "Software\${{APP_SLUG}}" "InstallDir"
RequestExecutionLevel {exec_level}
SetCompressor /SOLID lzma

VIProductVersion "{vi_version}"
VIAddVersionKey "ProductName" "${{APP_NAME}}"
VIAddVersionKey "CompanyName" "${{APP_PUBLISHER}}"
VIAddVersionKey "FileDescription" "${{APP_NAME}} Installer"
VIAddVersionKey "FileVersion" "${{APP_VERSION}}"
VIAddVersionKey "ProductVersion" "${{APP_VERSION}}"

!define MUI_ABORTWARNING
{icon_defines}!define MUI_FINISHPAGE_RUN "$INSTDIR\${{EXE_NAME}}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${{APP_NAME}}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

{close_running_fn}{webview2_check}FunctionEnd

{close_running_un_fn}
Section "${{APP_NAME}} (required)" SecMain
  SectionIn RO
{shell_ctx}  Call CloseRunningApp
  SetOutPath "$INSTDIR"
{file_lines}
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateDirectory "$SMPROGRAMS\${{APP_NAME}}"
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}\${{APP_NAME}}.lnk" "$INSTDIR\${{EXE_NAME}}" "" "$INSTDIR\${{EXE_NAME}}" 0
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}\Uninstall ${{APP_NAME}}.lnk" "$INSTDIR\uninstall.exe"

  ${{GetSize}} "$INSTDIR" "/S=0K" $0 $1 $2
  IntFmt $0 "0x%08X" $0

  WriteRegStr {reg_root} "Software\${{APP_SLUG}}" "InstallDir" "$INSTDIR"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayName" "${{APP_NAME}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayVersion" "${{APP_VERSION}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "Publisher" "${{APP_PUBLISHER}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "DisplayIcon" "$INSTDIR\${{EXE_NAME}}"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "InstallLocation" "$INSTDIR"
  WriteRegStr {reg_root} "${{UNINSTALL_KEY}}" "UninstallString" "$INSTDIR\uninstall.exe"
  WriteRegDWORD {reg_root} "${{UNINSTALL_KEY}}" "EstimatedSize" "$0"
  WriteRegDWORD {reg_root} "${{UNINSTALL_KEY}}" "NoModify" 1
  WriteRegDWORD {reg_root} "${{UNINSTALL_KEY}}" "NoRepair" 1
{homepage_reg}{assoc_install}{sh_change_notify}SectionEnd

Section "Desktop Shortcut" SecDesktop
{shell_ctx}  CreateShortcut "$DESKTOP\${{APP_NAME}}.lnk" "$INSTDIR\${{EXE_NAME}}" "" "$INSTDIR\${{EXE_NAME}}" 0
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${{SecMain}} "Install ${{APP_NAME}} and Start Menu shortcuts."
  !insertmacro MUI_DESCRIPTION_TEXT ${{SecDesktop}} "Create a shortcut on your Desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
{shell_ctx}  Call un.CloseRunningApp
  Delete "$DESKTOP\${{APP_NAME}}.lnk"
  RMDir /r "$SMPROGRAMS\${{APP_NAME}}"
  Delete "$INSTDIR\uninstall.exe"
  RMDir /r "$INSTDIR"

  DeleteRegKey {reg_root} "${{UNINSTALL_KEY}}"
  DeleteRegKey {reg_root} "Software\${{APP_SLUG}}"
{assoc_uninstall}{sh_change_notify}
  MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "Also remove ${{APP_NAME}} user data ($APPDATA\${{APP_ID}})?" /SD IDNO IDNO keep_data
  RMDir /r "$APPDATA\${{APP_ID}}"
  keep_data:
SectionEnd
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
        assert!(per_user.contains(r#"!include "FileFunc.nsh""#));
        assert!(per_user.contains("VIProductVersion"));
        assert!(per_user.contains("EstimatedSize"));
        assert!(per_user.contains("Call CloseRunningApp"));
        assert!(per_user.contains("Call un.CloseRunningApp"));
        assert!(per_user.contains("Also remove ${APP_NAME} user data"));
        assert!(!per_user.contains("WebView2 Runtime"));

        cfg.installer.install_mode = InstallMode::PerMachine;
        cfg.installer.publisher = Some("Acme Corp".to_string());
        cfg.installer.homepage = Some("https://example.com".to_string());
        cfg.frontend.mode = prism_core::FrontendMode::Webview;
        cfg.file_associations
            .push(prism_core::FileAssociationConfig {
                extensions: vec!["prismdoc".to_string()],
                mime_type: Some("application/x-prismdoc".to_string()),
            });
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
        assert!(per_machine.contains(r#"!define APP_PUBLISHER "Acme Corp""#));
        assert!(per_machine.contains(
            r#"WriteRegStr HKLM "${UNINSTALL_KEY}" "URLInfoAbout" "https://example.com""#
        ));
        assert!(per_machine.contains(r#"Software\Classes\.prismdoc"#));
        assert!(per_machine.contains(r#"SHChangeNotify"#));
        assert!(per_machine.contains("WebView2 Runtime"));
    }
}
