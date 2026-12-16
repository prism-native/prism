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

#[cfg(windows)]
fn show_window(message: String) {
    use winit::application::ApplicationHandler;
    use winit::dpi::LogicalSize;
    use winit::event::WindowEvent;
    use winit::event_loop::{ActiveEventLoop, EventLoop};
    use winit::window::{Window, WindowId};

    struct InstallerWindow {
        message: String,
        window: Option<Window>,
    }

    impl ApplicationHandler for InstallerWindow {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if self.window.is_none() {
                let attributes = Window::default_attributes()
                    .with_title(format!("Prism Installer - {}", self.message))
                    .with_inner_size(LogicalSize::new(360.0, 180.0));
                self.window = event_loop.create_window(attributes).ok();
            }
        }

        fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            _window_id: WindowId,
            event: WindowEvent,
        ) {
            if matches!(event, WindowEvent::CloseRequested) {
                event_loop.exit();
            }
        }
    }

    let Ok(event_loop) = EventLoop::new() else { return };
    let mut app = InstallerWindow { message, window: None };
    let _ = event_loop.run_app(&mut app);
}

#[cfg(not(windows))]
fn show_window(message: String) {
    eprintln!("{message}");
}

fn main() {
    let executable = std::env::current_exe().ok();
    let result = executable
        .as_deref()
        .and_then(read_embedded_bundle)
        .ok_or_else(|| "Installer payload could not be read".to_string())
        .and_then(|bundle| {
            let app = install(&bundle)?;
            launch(&app)?;
            Ok(format!("Prism was installed to {}", app.display()))
        });
    show_window(result.unwrap_or_else(|error| format!("Installation failed: {error}")));
}
