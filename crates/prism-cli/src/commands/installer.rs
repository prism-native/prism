use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::{EmbeddedAppBundle, PrismConfig, extract_clean_runtime_bytes, write_single_file_executable};

use crate::commands::build::patch_pe_subsystem_gui;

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
