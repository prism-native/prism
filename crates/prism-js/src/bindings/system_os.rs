use std::sync::{Arc, Mutex};

use rquickjs::Ctx;

use crate::SharedState;

#[cfg(target_os = "windows")]
unsafe extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

pub fn register(ctx: &Ctx<'_>, _state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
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
                super::no_window_command("reg")
                    .args([
                        "add", key, "/v", &name, "/t", "REG_SZ", "/d", &exe_str, "/f",
                    ])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                super::no_window_command("reg")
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
                super::no_window_command("reg")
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
                let ok1 = super::no_window_command("reg")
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
                let ok2 = super::no_window_command("reg")
                    .args(["add", &base, "/v", "URL Protocol", "/d", "", "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                let ok3 = super::no_window_command("reg")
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
                    super::no_window_command("update-desktop-database")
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
                super::no_window_command("reg")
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
                let _ = super::no_window_command("update-desktop-database")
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

    Ok(())
}
