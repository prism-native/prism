use std::process::Command;
use std::sync::{Arc, Mutex};

use rquickjs::{Ctx, Function};

use crate::SharedState;

#[cfg(target_os = "windows")]
extern "system" {
    fn SetThreadExecutionState(es_flags: u32) -> u32;
}

pub fn register(ctx: &Ctx<'_>, _state: &Arc<Mutex<SharedState>>) -> Result<(), String> {
    let globals = ctx.globals();

    macro_rules! bind {
        ($name:expr, $closure:expr) => {
            let f = Function::new(ctx.clone(), $closure).map_err(|e| e.to_string())?;
            globals.set($name, f).map_err(|e| e.to_string())?;
        };
    }

    // Autostart on OS login
    bind!("__prism_autostart_set", move |name: String, enable: bool| -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let exe_str = exe.display().to_string();

        #[cfg(target_os = "windows")]
        {
            let key = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
            if enable {
                Command::new("reg")
                    .args(["add", key, "/v", &name, "/t", "REG_SZ", "/d", &exe_str, "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            } else {
                Command::new("reg")
                    .args(["delete", key, "/v", &name, "/f"])
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            }
        }

        #[cfg(target_os = "macos")]
        {
            let Some(home) = std::env::var_os("HOME") else { return false };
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
            let Some(home) = std::env::var_os("HOME") else { return false };
            let desktop = std::path::PathBuf::from(home)
                .join(format!(".config/autostart/{name}.desktop"));
            if enable {
                let _ = std::fs::create_dir_all(desktop.parent().unwrap());
                std::fs::write(&desktop, format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exe_str}\n")).is_ok()
            } else {
                let _ = std::fs::remove_file(&desktop);
                true
            }
        }
    });

    bind!("__prism_autostart_is_enabled", move |name: String| -> bool {
        #[cfg(target_os = "windows")]
        {
            Command::new("reg")
                .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", &name])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(target_os = "macos")]
        {
            std::env::var_os("HOME")
                .map(|h| std::path::PathBuf::from(h).join(format!("Library/LaunchAgents/com.prism.{name}.plist")).exists())
                .unwrap_or(false)
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            std::env::var_os("HOME")
                .map(|h| std::path::PathBuf::from(h).join(format!(".config/autostart/{name}.desktop")).exists())
                .unwrap_or(false)
        }
    });

    // Deep Link URL scheme registration
    bind!("__prism_deeplink_register", move |scheme: String| -> bool {
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        #[cfg(target_os = "windows")]
        {
            let base = format!(r"HKCU\Software\Classes\{scheme}");
            let cmd_key = format!(r"{base}\shell\open\command");
            let cmd_val = format!("\"{}\" \"%1\"", exe.display());
            let ok1 = Command::new("reg")
                .args(["add", &base, "/ve", "/d", &format!("URL:{scheme} Protocol"), "/f"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            let ok2 = Command::new("reg")
                .args(["add", &base, "/v", "URL Protocol", "/d", "", "/f"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            let ok3 = Command::new("reg")
                .args(["add", &cmd_key, "/ve", "/d", &cmd_val, "/f"])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            ok1 && ok2 && ok3
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = (scheme, exe);
            false
        }
    });

    // Power / Prevent Sleep
    bind!("__prism_power_prevent_sleep", move |prevent: bool| -> bool {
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
    });

    Ok(())
}
