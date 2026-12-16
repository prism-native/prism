use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::{
    EmbeddedAppBundle, PermissionsConfig, PrismConfig, WindowConfig, extract_clean_runtime_bytes,
    write_single_file_executable,
};

use crate::commands::build::{copy_webview_loader, patch_pe_subsystem_gui};

const SETUP_WIZARD_TS: &str = include_str!("../templates/setup_wizard.ts");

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
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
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
        if matches!(
            fname.as_str(),
            "dist" | "target" | "node_modules" | ".git" | ".DS_Store" | "installer.nsi"
        ) || fname == skip_exe_name
        {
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

#[allow(unreachable_code)]
pub fn generate_windows_installer(
    out_root: &Path,
    bundle_dir: &Path,
    runtime_src: &Path,
    app_bundle: &EmbeddedAppBundle,
    config: &PrismConfig,
    slug: &str,
) -> Result<(), String> {
    if cfg!(debug_assertions) {
        return Err(
            "Distributable installers must use a release Prism runtime. Run `cargo run --release -p prism-cli -- build <app> --installer`."
                .to_string(),
        );
    }
    let installer_host = ensure_standalone_installer_host()?;
    let mut payload_bundle = app_bundle.clone();
    let patched_app = [
        bundle_dir.join(format!("{slug}.exe")),
        out_root.join(format!("{slug}.exe")),
    ]
    .into_iter()
    .find(|path| path.is_file())
    .unwrap_or_else(|| runtime_src.to_path_buf());
    payload_bundle.installer_runtime_bytes = Some(extract_clean_runtime_bytes(&patched_app)?);
    let loader = [
        bundle_dir.join("WebView2Loader.dll"),
        out_root.join("WebView2Loader.dll"),
    ]
    .into_iter()
    .find(|path| path.is_file());
    if let Some(loader) = loader {
        payload_bundle.installer_assets.insert(
            "WebView2Loader.dll".to_string(),
            std::fs::read(&loader)
                .map_err(|e| format!("Failed to read {}: {e}", loader.display()))?,
        );
    }
    let setup_exe = out_root.join(format!("{slug}-{}-setup.exe", config.version));
    write_single_file_executable(&installer_host, &setup_exe, &payload_bundle)?;
    patch_pe_subsystem_gui(&setup_exe)?;
    println!("Built standalone Windows installer: {}", setup_exe.display());
    return Ok(());

    #[allow(unreachable_code)]
    let exe_name = format!("{slug}.exe");
    let mut static_assets = Vec::new();
    collect_static_assets(bundle_dir, bundle_dir, &exe_name, &mut static_assets);
    copy_webview_loader(runtime_src, out_root)?;
    if !static_assets
        .iter()
        .any(|(path, _)| path == "WebView2Loader.dll")
    {
        let loader = out_root.join("WebView2Loader.dll");
        let bytes = std::fs::read(&loader)
            .map_err(|e| format!("Failed to read {}: {e}", loader.display()))?;
        static_assets.push(("WebView2Loader.dll".to_string(), b64_encode(&bytes)));
    }

    let app_bundle_json = serde_json::to_string(app_bundle)
        .map_err(|e| format!("Failed to serialize app payload for installer: {e}"))?;

    let payload = serde_json::json!({
        "appName": config.name,
        "appVersion": config.version,
        "slug": slug,
        "bundleJson": app_bundle_json,
        "assets": static_assets,
    });
    let payload_js = serde_json::to_string(&payload)
        .map_err(|e| format!("Failed to serialize setup payload: {e}"))?;
    let wizard_body = prism_js::transpile_ts("setup_wizard.ts", SETUP_WIZARD_TS)?;
    let wizard_script = format!("globalThis.__PRISM_SETUP_PAYLOAD = {payload_js};\n{wizard_body}");

    let wizard_config = PrismConfig {
        name: format!("{} Setup", config.name),
        version: config.version.clone(),
        entry: "setup_wizard.ts".to_string(),
        icon: None,
        window: WindowConfig {
            title: format!("{} v{} — Setup", config.name, config.version),
            width: 560.0,
            height: 430.0,
        },
        menu: Vec::new(),
        permissions: PermissionsConfig {
            dialog: true,
            fs: true,
            process: true,
            ..PermissionsConfig::default()
        },
        plugins: Vec::new(),
        single_instance: false,
        protocols: Vec::new(),
        file_associations: Vec::new(),
        frontend: Default::default(),
    };

    let wizard_bundle = EmbeddedAppBundle {
        config: wizard_config,
        entry_script: wizard_script,
        entry_module: None,
        modules: HashMap::new(),
        preload_modules: Vec::new(),
        frontend_assets: HashMap::new(),
        icon_bytes: None,
        installer_runtime_bytes: None,
        installer_assets: HashMap::new(),
    };

    let setup_exe = out_root.join(format!("{slug}-{}-setup.exe", config.version));
    write_single_file_executable(runtime_src, &setup_exe, &wizard_bundle)?;
    patch_pe_subsystem_gui(&setup_exe)?;
    println!("Built Windows Setup Installer: {}", setup_exe.display());

    Ok(())
}

fn ensure_standalone_installer_host() -> Result<PathBuf, String> {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    let executable = workspace
        .join("target")
        .join(profile)
        .join(if cfg!(windows) {
            "prism-installer.exe"
        } else {
            "prism-installer"
        });
    let mut command = Command::new("cargo");
    command.current_dir(&workspace).args(["build", "-p", "prism-installer"]);
    if !cfg!(debug_assertions) {
        command.arg("--release");
    }
    let status = command
        .status()
        .map_err(|e| format!("Failed to build standalone installer host: {e}"))?;
    if !status.success() || !executable.is_file() {
        return Err("Standalone installer host build failed".to_string());
    }
    Ok(executable)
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
