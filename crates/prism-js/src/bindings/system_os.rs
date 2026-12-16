use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

#[cfg(target_os = "windows")]
fn no_window_cmd(program: &str) -> Command {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let mut cmd = Command::new(program);
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

pub fn register(ctx: &Ctx<'_>, state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    // Autostart on OS login
    bind!(ctx, "__prism_autostart_set", move |name: String,
                                              enable: bool|
          -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let exe_str = exe.display().to_string();

        #[cfg(target_os = "windows")]
        {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            if enable {
                no_window_cmd("reg")
                    .args([
                        "add", key, "/v", &name, "/t", "REG_SZ", "/d", &exe_str, "/f",
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                no_window_cmd("reg")
                    .args(["delete", key, "/v", &name, "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            }
        }

        #[cfg(target_os = "macos")]
        {
            let Some(home) = std::env::var_os("HOME") else {
                return false;
            };
            let plist = std::path::PathBuf::from(home)
                .join(format!("Library/LaunchAgents/com.prism.{name}.plist"));
            if enable {
                let body = format!(
                    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><plist version=\"1.0\"><dict><key>Label</key><string>com.prism.{name}</string><key>ProgramArguments</key><array><string>{exe_str}</string></array><key>RunAtLoad</key><true/></dict></plist>"
                );
                std::fs::write(&plist, body).is_ok()
            } else {
                let _ = std::fs::remove_file(&plist);
                true
            }
        }

        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let Some(home) = std::env::var_os("HOME") else {
                return false;
            };
            let desktop =
                std::path::PathBuf::from(home).join(format!(".config/autostart/{name}.desktop"));
            if enable {
                let _ = std::fs::create_dir_all(desktop.parent().unwrap());
                std::fs::write(
                    &desktop,
                    format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exe_str}\n"),
                )
                .is_ok()
            } else {
                let _ = std::fs::remove_file(&desktop);
                true
            }
        }
    });

    bind!(
        ctx,
        "__prism_autostart_is_enabled",
        move |name: String| -> bool {
            #[cfg(target_os = "windows")]
            {
                no_window_cmd("reg")
                    .args([
                        "query",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                        "/v",
                        &name,
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            }
            #[cfg(target_os = "macos")]
            {
                std::env::var_os("HOME")
                    .map(|h| {
                        std::path::PathBuf::from(h)
                            .join(format!("Library/LaunchAgents/com.prism.{name}.plist"))
                            .exists()
                    })
                    .unwrap_or(false)
            }
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            {
                std::env::var_os("HOME")
                    .map(|h| {
                        std::path::PathBuf::from(h)
                            .join(format!(".config/autostart/{name}.desktop"))
                            .exists()
                    })
                    .unwrap_or(false)
            }
        }
    );

    // Deep Link URL scheme registration
    bind!(
        ctx,
        "__prism_deeplink_register",
        move |scheme: String| -> bool {
            let Ok(exe) = std::env::current_exe() else {
                return false;
            };
            #[cfg(target_os = "windows")]
            {
                let base = format!(r"HKCU\Software\Classes\{scheme}");
                let cmd_key = format!(r"{base}\shell\open\command");
                let cmd_val = format!("\"{}\" \"%1\"", exe.display());
                let ok1 = no_window_cmd("reg")
                    .args([
                        "add",
                        &base,
                        "/ve",
                        "/d",
                        &format!("URL:{scheme} Protocol"),
                        "/f",
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let ok2 = no_window_cmd("reg")
                    .args(["add", &base, "/v", "URL Protocol", "/d", "", "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let ok3 = no_window_cmd("reg")
                    .args(["add", &cmd_key, "/ve", "/d", &cmd_val, "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                ok1 && ok2 && ok3
            }
            #[cfg(not(target_os = "windows"))]
            {
                #[cfg(target_os = "macos")]
                {
                    let _ = (scheme, exe);
                    false
                }
                #[cfg(all(unix, not(target_os = "macos")))]
                {
                    let Some(home) = std::env::var_os("HOME") else {
                        return false;
                    };
                    let applications =
                        std::path::PathBuf::from(home).join(".local/share/applications");
                    if std::fs::create_dir_all(&applications).is_err() {
                        return false;
                    }
                    let desktop = applications.join(format!("prism-{}.desktop", scheme));
                    let body = format!(
                        "[Desktop Entry]\nType=Application\nName=Prism {}\nExec=\"{}\" %u\nTerminal=false\nMimeType=x-scheme-handler/{};\n",
                        scheme,
                        exe.display(),
                        scheme
                    );
                    if std::fs::write(&desktop, body).is_err() {
                        return false;
                    }
                    Command::new("update-desktop-database")
                        .arg(&applications)
                        .status()
                        .map(|status| status.success())
                        .unwrap_or(true)
                }
            }
        }
    );

    bind!(
        ctx,
        "__prism_deeplink_unregister",
        move |scheme: String| -> bool {
            #[cfg(target_os = "windows")]
            {
                no_window_cmd("reg")
                    .args(["delete", &format!(r"HKCU\Software\Classes\{scheme}"), "/f"])
                    .status()
                    .map(|status| status.success())
                    .unwrap_or(false)
            }
            #[cfg(target_os = "macos")]
            {
                let _ = scheme;
                false
            }
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                let Some(home) = std::env::var_os("HOME") else {
                    return false;
                };
                let desktop = std::path::PathBuf::from(home)
                    .join(format!(".local/share/applications/prism-{scheme}.desktop"));
                let removed = std::fs::remove_file(desktop).is_ok();
                let _ = Command::new("update-desktop-database")
                    .arg(
                        std::path::PathBuf::from(std::env::var_os("HOME").unwrap())
                            .join(".local/share/applications"),
                    )
                    .status();
                removed
            }
        }
    );

    // Power / Prevent Sleep
    bind!(
        ctx,
        "__prism_power_prevent_sleep",
        move |prevent: bool| -> bool {
            #[cfg(target_os = "windows")]
            {
                const ES_CONTINUOUS: u32 = 0x80000000;
                const ES_SYSTEM_REQUIRED: u32 = 0x00000001;
                const ES_DISPLAY_REQUIRED: u32 = 0x00000002;
                let flags = if prevent {
                    ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
                } else {
                    ES_CONTINUOUS
                };
                unsafe { SetThreadExecutionState(flags) != 0 }
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = prevent;
                false
            }
        }
    );

    // Installer helper: extracts clean runtime bytes from current_exe and writes an installed app .exe
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_install_write_exe",
            move |dest_path: String, bundle_json: String| -> String {
                if !s.lock().unwrap().permissions.fs {
                    return "__ERR__:Permission denied".into();
                }
                let exe = match std::env::current_exe() {
                    Ok(p) => p,
                    Err(e) => return format!("__ERR__:{e}"),
                };
                let runtime_bytes = match prism_core::extract_clean_runtime_bytes(&exe) {
                    Ok(b) => b,
                    Err(e) => return format!("__ERR__:{e}"),
                };
                let dest = Path::new(&dest_path);
                if bundle_json.trim().is_empty() {
                    if let Some(parent) = dest.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(dest, &runtime_bytes) {
                        Ok(()) => "OK".into(),
                        Err(e) => format!("__ERR__:{e}"),
                    }
                } else {
                    let bundle: prism_core::EmbeddedAppBundle =
                        match serde_json::from_str(&bundle_json) {
                            Ok(b) => b,
                            Err(e) => return format!("__ERR__:Invalid bundle JSON: {e}"),
                        };
                    match prism_core::write_single_file_from_bytes(&runtime_bytes, dest, &bundle) {
                        Ok(()) => "OK".into(),
                        Err(e) => format!("__ERR__:{e}"),
                    }
                }
            }
        );
    }

    // Spawn a detached GUI executable without waiting for exit
    {
        let s = Arc::clone(state);
        bind!(
            ctx,
            "__prism_spawn_detached",
            move |exe_path: String| -> bool {
                if !s.lock().unwrap().permissions.process {
                    return false;
                }
                let mut cmd = Command::new(&exe_path);
                if let Some(dir) = Path::new(&exe_path).parent()
                    && !dir.as_os_str().is_empty()
                {
                    cmd.current_dir(dir);
                }
                cmd.spawn().is_ok()
            }
        );
    }

    Ok(())
}
