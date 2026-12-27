#[cfg(all(unix, not(target_os = "macos")))]
use std::path::Path;
#[cfg(not(target_os = "windows"))]
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

pub(crate) fn open_target(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let result = super::no_window_command("cmd")
        .args(["/C", "start", "", target])
        .spawn();
    #[cfg(target_os = "macos")]
    let result = super::no_window_command("open").arg(target).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let result = super::no_window_command("xdg-open").arg(target).spawn();
    result
        .map(|_| ())
        .map_err(|e| format!("Failed to open '{target}': {e}"))
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    bind!(ctx, "__prism_open_url", move |url: String| -> bool {
        open_target(&url).is_ok()
    });

    // Permission-gated native shell helpers. These invoke the platform shell directly;
    // they never evaluate user input through a command interpreter.
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_shell_open_path",
            move |path: String| -> bool {
                if !s.lock().unwrap().permissions.shell {
                    return false;
                }
                #[cfg(target_os = "windows")]
                let result = super::no_window_command("explorer.exe").arg(&path).spawn();
                #[cfg(target_os = "macos")]
                let result = super::no_window_command("open").arg(&path).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = super::no_window_command("xdg-open").arg(&path).spawn();
                result.is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_shell_show_in_folder",
            move |path: String| -> bool {
                if !s.lock().unwrap().permissions.shell {
                    return false;
                }
                #[cfg(target_os = "windows")]
                let result = super::no_window_command("explorer.exe")
                    .args(["/select,", &path])
                    .spawn();
                #[cfg(target_os = "macos")]
                let result = super::no_window_command("open").args(["-R", &path]).spawn();
                #[cfg(all(unix, not(target_os = "macos")))]
                let result = super::no_window_command("xdg-open")
                    .arg(Path::new(&path).parent().unwrap_or_else(|| Path::new(".")))
                    .spawn();
                result.is_ok()
            }
        );
    }

    {
        let s = Arc::clone(state);
        bind!(ctx, "__prism_shell_trash", move |path: String| -> bool {
            if !s.lock().unwrap().permissions.shell {
                return false;
            }
            let target = std::path::Path::new(&path);
            if !target.exists() {
                return false;
            }
            #[cfg(target_os = "windows")]
            {
                let escaped = path.replace('\'', "''");
                let ps = if target.is_dir() {
                    format!(
                        "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteDirectory('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
                    )
                } else {
                    format!(
                        "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.FileIO.FileSystem]::DeleteFile('{escaped}', 'OnlyErrorDialogs', 'SendToRecycleBin')"
                    )
                };
                super::no_window_command("powershell")
                    .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
                    .status()
                    .map(|st| st.success())
                    .unwrap_or(false)
            }
            #[cfg(target_os = "macos")]
            {
                let Some(home) = std::env::var_os("HOME") else {
                    return false;
                };
                let Some(name) = target.file_name() else {
                    return false;
                };
                let trash_dest = PathBuf::from(home).join(".Trash").join(name);
                std::fs::rename(target, trash_dest).is_ok()
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let Some(home) = std::env::var_os("HOME") else {
                    return false;
                };
                let Some(name) = target.file_name() else {
                    return false;
                };
                let trash_dir = PathBuf::from(home).join(".local/share/Trash/files");
                let _ = std::fs::create_dir_all(&trash_dir);
                std::fs::rename(target, trash_dir.join(name)).is_ok()
            }
        });
    }

    Ok(())
}
