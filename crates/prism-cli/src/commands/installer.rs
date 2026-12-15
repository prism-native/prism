use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use prism_core::{
    write_single_file_executable, EmbeddedAppBundle, PermissionsConfig, PrismConfig, WindowConfig,
};

use crate::commands::build::patch_pe_subsystem_gui;

fn b64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
        let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { TABLE[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn collect_static_assets(
    root: &Path,
    cur: &Path,
    skip_exe_name: &str,
    out: &mut Vec<(String, String)>,
) {
    let Ok(entries) = std::fs::read_dir(cur) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let fname = entry.file_name().to_string_lossy().into_owned();
        if fname == skip_exe_name || fname == "installer.nsi" {
            continue;
        }
        if path.is_dir() {
            collect_static_assets(root, &path, skip_exe_name, out);
        } else if path.is_file() {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            // Code & config are already embedded inside the single-file app executable
            if matches!(ext.as_str(), "ts" | "tsx" | "js" | "jsx" | "mjs")
                || fname == "prism.config.json"
                || fname == "tsconfig.json"
            {
                continue;
            }
            if let Ok(bytes) = std::fs::read(&path) {
                let rel = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, b64_encode(&bytes)));
            }
        }
    }
}

fn render_setup_wizard_script(
    config: &PrismConfig,
    slug: &str,
    app_bundle_json: &str,
    assets_json: &str,
) -> String {
    let name_lit = serde_json::to_string(&config.name).unwrap_or_else(|_| "\"Prism App\"".into());
    let ver_lit = serde_json::to_string(&config.version).unwrap_or_else(|_| "\"0.1.0\"".into());
    let slug_lit = serde_json::to_string(slug).unwrap_or_else(|_| "\"prism-app\"".into());
    let bundle_str_lit = serde_json::to_string(app_bundle_json).unwrap_or_else(|_| "\"\"".into());

    format!(
        r#"(function () {{
  const APP_NAME = {name_lit};
  const APP_VERSION = {ver_lit};
  const SLUG = {slug_lit};
  const APP_BUNDLE_JSON = {bundle_str_lit};
  const STATIC_ASSETS = {assets_json};

  const {{ box, text, button, input, checkbox, progress, badge, divider, mount }} = prism.ui;

  const defaultDir = prism.path.appData().replace(/\//g, "\\") + "\\Programs\\" + SLUG;
  const installDir = prism.signal(defaultDir);
  const startMenu = prism.signal(true);
  const desktopIcon = prism.signal(true);
  const launchAfter = prism.signal(true);
  const pct = prism.signal(0);
  const statusMsg = prism.signal("Ready to install " + APP_NAME + " on your computer.");
  const statusColor = prism.signal("#94a3b8");
  let installedExePath = "";
  let finished = false;

  const dirInput = input({{
    value: installDir,
    style: {{ flexGrow: 1, height: 36, fontSize: 13, backgroundColor: "#0f172a", borderColor: "#1e293b" }},
    onChange: (v) => installDir.set(v),
  }});

  const installBtn = button(
    "Install Now",
    {{
      width: 140,
      height: 38,
      backgroundColor: "#2563eb",
      hoverBackgroundColor: "#3b82f6",
      borderRadius: 8,
      fontSize: 14,
      color: "#ffffff",
    }},
    () => runInstall()
  );

  function psEscape(s) {{
    return String(s).replace(/'/g, "''");
  }}

  function createShortcut(lnkPath, targetExe, workDir) {{
    const script =
      "$ws = New-Object -ComObject WScript.Shell; " +
      "$s = $ws.CreateShortcut('" + psEscape(lnkPath) + "'); " +
      "$s.TargetPath = '" + psEscape(targetExe) + "'; " +
      "$s.WorkingDirectory = '" + psEscape(workDir) + "'; " +
      "$s.IconLocation = '" + psEscape(targetExe) + ",0'; " +
      "$s.Save()";
    prism.process.run("powershell", ["-NoProfile", "-NonInteractive", "-Command", script]);
  }}

  function runInstall() {{
    if (finished) {{
      if (launchAfter() && installedExePath) {{
        __prism_spawn_detached(installedExePath);
      }}
      prism.app.quit();
      return;
    }}

    try {{
      const dir = installDir().trim().replace(/[\\/]+$/, "");
      statusColor.set("#38bdf8");
      statusMsg.set("Creating installation directory...");
      pct.set(15);
      prism.fs.mkdir(dir);

      installedExePath = dir + "\\" + SLUG + ".exe";
      statusMsg.set("Extracting " + SLUG + ".exe...");
      pct.set(45);
      const writeRes = __prism_install_write_exe(installedExePath, APP_BUNDLE_JSON);
      if (String(writeRes).startsWith("__ERR__:")) {{
        throw new Error(String(writeRes).slice(8));
      }}

      for (const [rel, b64] of STATIC_ASSETS) {{
        const target = dir + "\\" + rel.replace(/\//g, "\\");
        const lastSep = target.lastIndexOf("\\");
        if (lastSep > 0) prism.fs.mkdir(target.slice(0, lastSep));
        prism.fs.writeBytes(target, b64);
      }}

      pct.set(70);
      statusMsg.set("Configuring uninstaller & shortcuts...");

      const home = prism.path.home().replace(/\//g, "\\");
      const startMenuLnk = home + "\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\" + APP_NAME + ".lnk";
      const desktopLnk = prism.path.desktop().replace(/\//g, "\\") + "\\" + APP_NAME + ".lnk";
      const regKey = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\" + SLUG;
      const uninstallerPath = dir + "\\uninstall.cmd";

      const uninstallCmd = [
        "@echo off",
        "del /f /q \"" + startMenuLnk + "\" >nul 2>&1",
        "del /f /q \"" + desktopLnk + "\" >nul 2>&1",
        "reg delete \"" + regKey + "\" /f >nul 2>&1",
        "start \"\" /b cmd /c \"ping 127.0.0.1 -n 2 >nul & rmdir /s /q \"\"" + dir + "\"\"\"",
      ].join("\r\n");
      prism.fs.writeText(uninstallerPath, uninstallCmd);

      if (startMenu()) createShortcut(startMenuLnk, installedExePath, dir);
      if (desktopIcon()) createShortcut(desktopLnk, installedExePath, dir);

      prism.process.run("reg", ["add", regKey, "/v", "DisplayName", "/d", APP_NAME, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "DisplayVersion", "/d", APP_VERSION, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "InstallLocation", "/d", dir, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "DisplayIcon", "/d", installedExePath, "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "UninstallString", "/d", "\"" + uninstallerPath + "\"", "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "NoModify", "/t", "REG_DWORD", "/d", "1", "/f"]);
      prism.process.run("reg", ["add", regKey, "/v", "NoRepair", "/t", "REG_DWORD", "/d", "1", "/f"]);

      pct.set(100);
      finished = true;
      statusColor.set("#34d399");
      statusMsg.set("Installed successfully to " + dir);
      installBtn.setText(launchAfter() ? "Launch & Finish" : "Finish");
      installBtn.setStyle({{ backgroundColor: "#059669", hoverBackgroundColor: "#10b981" }});
    }} catch (err) {{
      statusColor.set("#f87171");
      statusMsg.set("Install error: " + (err && err.message ? err.message : String(err)));
    }}
  }}

  mount(
    box(
      {{
        width: "100%",
        height: "100%",
        padding: 26,
        gap: 14,
        backgroundColor: "#0b1120",
        flexDirection: "column",
        justifyContent: "space-between",
      }},
      [
        box({{ flexDirection: "column", gap: 14 }}, [
          box({{ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }}, [
            text("Install " + APP_NAME, {{ fontSize: 22, height: 30, color: "#f8fafc" }}),
            badge("v" + APP_VERSION, {{ height: 24, paddingX: 10, fontSize: 12, backgroundColor: "#1e3a8a", color: "#93c5fd" }}),
          ]),
          text("Choose where to install the application and configure shortcuts.", {{ fontSize: 13, height: 20, color: "#94a3b8" }}),
          divider({{ backgroundColor: "#1e293b" }}),
          box({{ flexDirection: "column", gap: 6 }}, [
            text("Destination Folder", {{ fontSize: 12, height: 18, color: "#cbd5e1" }}),
            box({{ flexDirection: "row", gap: 8, alignItems: "center" }}, [
              dirInput,
              button(
                "Browse...",
                {{ height: 36, paddingX: 14, backgroundColor: "#1e293b", hoverBackgroundColor: "#334155", borderRadius: 7, fontSize: 13 }},
                () => {{
                  const picked = prism.dialog.openFolder("Select Installation Folder");
                  if (picked) installDir.set(picked.replace(/\//g, "\\") + "\\" + SLUG);
                }}
              ),
            ]),
          ]),
          box({{ flexDirection: "column", gap: 8, paddingY: 4 }}, [
            checkbox({{ label: "Create Start Menu shortcut", checked: startMenu, onChange: (v) => startMenu.set(v) }}),
            checkbox({{ label: "Create Desktop shortcut", checked: desktopIcon, onChange: (v) => desktopIcon.set(v) }}),
            checkbox({{ label: "Launch " + APP_NAME + " when setup finishes", checked: launchAfter, onChange: (v) => launchAfter.set(v) }}),
          ]),
        ]),
        box({{ flexDirection: "column", gap: 12 }}, [
          progress({{ value: pct, max: 100, style: {{ width: "100%", height: 8, accentColor: "#38bdf8" }} }}),
          text(statusMsg, {{ fontSize: 12, height: 18, color: "#94a3b8" }}),
          box({{ flexDirection: "row", justifyContent: "flex-end", gap: 10 }}, [
            button(
              "Cancel",
              {{ height: 38, paddingX: 16, backgroundColor: "#1e293b", hoverBackgroundColor: "#334155", borderRadius: 8, fontSize: 13 }},
              () => prism.app.quit()
            ),
            installBtn,
          ]),
        ]),
      ]
    )
  );
}})();
"#
    )
}

pub fn generate_windows_installer(
    out_root: &Path,
    bundle_dir: &Path,
    runtime_src: &Path,
    app_bundle: &EmbeddedAppBundle,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    // 1. Build a real, self-contained GPU Windows Setup executable (`<slug>-<version>-setup.exe`)
    //    with zero external tools (no NSIS / WiX required).
    let exe_name = format!("{slug}.exe");
    let mut static_assets = Vec::new();
    collect_static_assets(bundle_dir, bundle_dir, &exe_name, &mut static_assets);

    let app_bundle_json = serde_json::to_string(app_bundle)
        .map_err(|e| format!("Failed to serialize app payload for installer: {e}"))?;
    let assets_json =
        serde_json::to_string(&static_assets).unwrap_or_else(|_| "[]".to_string());

    let wizard_script = render_setup_wizard_script(config, slug, &app_bundle_json, &assets_json);
    let wizard_config = PrismConfig {
        name: format!("{} Setup", config.name),
        version: config.version.clone(),
        entry: "setup.js".to_string(),
        window: WindowConfig {
            title: format!("{} v{} — Setup", config.name, config.version),
            width: 560.0,
            height: 430.0,
        },
        menu: Vec::new(),
        permissions: PermissionsConfig {
            dialog: true,
            fs: true,
            http: false,
            http_allowlist: Vec::new(),
            process: true,
        },
        plugins: Vec::new(),
    };

    let wizard_bundle = EmbeddedAppBundle {
        config: wizard_config,
        entry_script: wizard_script,
        entry_module: None,
        modules: HashMap::new(),
        preload_modules: Vec::new(),
    };

    let setup_exe = out_root.join(format!("{slug}-{}-setup.exe", config.version));
    write_single_file_executable(runtime_src, &setup_exe, &wizard_bundle)?;
    patch_pe_subsystem_gui(&setup_exe)?;
    println!("Built Windows Setup Installer: {}", setup_exe.display());

    // 2. Also emit optional `installer.nsi` for custom NSIS pipelines
    let nsi_path = bundle_dir.join("installer.nsi");
    let nsis_script = format!(
        r#"!define APP_NAME "{name}"
!define APP_VERSION "{version}"
!define APP_EXE "{slug}.exe"

Name "${{APP_NAME}}"
OutFile "..\\{slug}-${{APP_VERSION}}-nsis-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\${{APP_NAME}}"
RequestExecutionLevel user

Section "Install"
  SetOutPath "$INSTDIR"
  File /r "*.*"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\${{APP_NAME}}.lnk" "$INSTDIR\${{APP_EXE}}"
  CreateShortcut "$DESKTOP\${{APP_NAME}}.lnk" "$INSTDIR\${{APP_EXE}}"
SectionEnd

Section "Uninstall"
  Delete "$DESKTOP\${{APP_NAME}}.lnk"
  Delete "$SMPROGRAMS\${{APP_NAME}}.lnk"
  RMDir /r "$INSTDIR"
SectionEnd
"#,
        name = config.name,
        version = config.version,
        slug = slug
    );
    let _ = std::fs::write(&nsi_path, nsis_script);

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
        if let Ok(s) = status {
            if s.success() {
                println!("Built macOS DMG installer: {}", dmg_path.display());
                return Ok(());
            }
        }
    }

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
    println!("Generated macOS DMG builder script: {}", script_path.display());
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

    let desktop = format!(
        "[Desktop Entry]\nType=Application\nName={}\nExec={}\nCategories=Utility;\n",
        config.name, slug
    );
    std::fs::write(appdir.join(format!("{slug}.desktop")), &desktop)
        .map_err(|e| format!("Failed to write .desktop: {e}"))?;

    let apprun_path = appdir.join("AppRun");
    let apprun = format!(
        "#!/usr/bin/env bash\nHERE=\"$(dirname \"$(readlink -f \"$0\")\")\"\nexec \"$HERE/{slug}\" \"$@\"\n"
    );
    std::fs::write(&apprun_path, apprun)
        .map_err(|e| format!("Failed to write AppRun: {e}"))?;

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
        std::fs::create_dir_all(d)
            .map_err(|e| format!("Failed to create {}: {e}", d.display()))?;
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

    if let Ok(status) = Command::new("dpkg-deb").args(["--build", &deb_dir.display().to_string()]).status() {
        if status.success() {
            println!("Built Debian package: {}.deb", deb_dir.display());
            return Ok(());
        }
    }

    println!(
        "Generated Linux AppDir ({}) and .deb layout ({})",
        appdir.display(),
        deb_dir.display()
    );
    Ok(())
}
