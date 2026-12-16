#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use prism_core::{EmbeddedAppBundle, read_embedded_bundle, slugify, write_single_file_from_bytes};

#[cfg(windows)]
fn install(bundle: &EmbeddedAppBundle) -> Result<PathBuf, String> {
    let runtime = bundle
        .installer_runtime_bytes
        .as_deref()
        .ok_or("Installer payload is missing the application runtime")?;
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .ok_or("Windows LOCALAPPDATA is unavailable")?;
    let slug = slugify(&bundle.config.name, "prism-app");
    let install_dir = PathBuf::from(local_app_data).join("Prism").join(&slug);
    std::fs::create_dir_all(&install_dir)
        .map_err(|e| format!("Failed to create {}: {e}", install_dir.display()))?;

    for (relative, bytes) in &bundle.installer_assets {
        let destination = install_dir.join(relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
        }
        std::fs::write(&destination, bytes)
            .map_err(|e| format!("Failed to write {}: {e}", destination.display()))?;
    }

    let mut app_bundle = bundle.clone();
    app_bundle.installer_runtime_bytes = None;
    app_bundle.installer_assets.clear();
    let executable = install_dir.join(format!("{slug}.exe"));
    write_single_file_from_bytes(runtime, &executable, &app_bundle)?;
    Ok(executable)
}

#[cfg(not(windows))]
fn install(_bundle: &EmbeddedAppBundle) -> Result<PathBuf, String> {
    Err("The standalone Prism installer is Windows-only".to_string())
}

#[cfg(windows)]
fn launch(path: &Path) -> Result<(), String> {
    std::process::Command::new(path)
        .current_dir(path.parent().unwrap_or_else(|| Path::new(".")))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to launch installed application: {e}"))
}

#[cfg(not(windows))]
fn launch(_path: &Path) -> Result<(), String> {
    Ok(())
}

fn show_window(message: String) {
    let level = if message.starts_with("Installation failed") {
        rfd::MessageLevel::Error
    } else {
        rfd::MessageLevel::Info
    };
    let _ = rfd::MessageDialog::new()
        .set_title("Prism Installer")
        .set_description(message.as_str())
        .set_level(level)
        .set_buttons(rfd::MessageButtons::Ok)
        .show();
}

fn main() {
    let executable = std::env::current_exe().ok();
    let result = executable
        .as_deref()
        .and_then(read_embedded_bundle)
        .ok_or_else(|| "Installer payload could not be read".to_string())
        .and_then(|bundle| {
            let app = install(&bundle)?;
            Ok(app)
        });
    let launch_path = result.as_ref().ok().cloned();
    show_window(match &result {
        Ok(path) => format!("Installed to {}", path.display()),
        Err(error) => format!("Installation failed: {error}"),
    });
    if let Some(path) = launch_path {
        let _ = launch(&path);
    }
}
