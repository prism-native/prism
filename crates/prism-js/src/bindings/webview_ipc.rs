use std::path::Path;

use prism_core::PermissionsConfig;
use serde_json::{Value, json};

#[cfg(target_os = "windows")]
fn shell_open(target: &str) -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", target])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open '{target}': {e}"))
}

#[cfg(target_os = "macos")]
fn shell_open(target: &str) -> Result<(), String> {
    std::process::Command::new("open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open '{target}': {e}"))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn shell_open(target: &str) -> Result<(), String> {
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Failed to open '{target}': {e}"))
}

/// Handles permission-gated async RPC calls sent from a WebView frontend over `window.ipc`.
pub fn handle_webview_rpc(
    permissions: &PermissionsConfig,
    app_name: &str,
    method: &str,
    args: &Value,
) -> Result<Value, String> {
    let str_arg = |key: &str| args.get(key).and_then(Value::as_str).unwrap_or("");

    match method {
        "clipboard.readText" => {
            if !permissions.clipboard {
                return Err("Clipboard permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
                Ok(Value::String(cb.get_text().unwrap_or_default()))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                Err("Clipboard support is disabled in this runtime build".to_string())
            }
        }
        "clipboard.writeText" => {
            if !permissions.clipboard {
                return Err("Clipboard permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
                cb.set_text(str_arg("text")).map_err(|e| e.to_string())?;
                Ok(Value::Bool(true))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                Err("Clipboard support is disabled in this runtime build".to_string())
            }
        }
        "dialog.openFile" => {
            if !permissions.dialog {
                return Err("Dialog permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let mut dialog = rfd::FileDialog::new();
                let title = str_arg("title");
                if !title.is_empty() {
                    dialog = dialog.set_title(title);
                }
                let picked = dialog.pick_file().map(|p| p.to_string_lossy().to_string());
                Ok(picked.map_or(Value::Null, Value::String))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                Err("Dialog support is disabled in this runtime build".to_string())
            }
        }
        "dialog.openFolder" => {
            if !permissions.dialog {
                return Err("Dialog permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let mut dialog = rfd::FileDialog::new();
                let title = str_arg("title");
                if !title.is_empty() {
                    dialog = dialog.set_title(title);
                }
                let picked = dialog
                    .pick_folder()
                    .map(|p| p.to_string_lossy().to_string());
                Ok(picked.map_or(Value::Null, Value::String))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                Err("Dialog support is disabled in this runtime build".to_string())
            }
        }
        "dialog.saveFile" => {
            if !permissions.dialog {
                return Err("Dialog permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let mut dialog = rfd::FileDialog::new();
                let title = str_arg("title");
                if !title.is_empty() {
                    dialog = dialog.set_title(title);
                }
                let default_name = str_arg("defaultName");
                if !default_name.is_empty() {
                    dialog = dialog.set_file_name(default_name);
                }
                let picked = dialog.save_file().map(|p| p.to_string_lossy().to_string());
                Ok(picked.map_or(Value::Null, Value::String))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                Err("Dialog support is disabled in this runtime build".to_string())
            }
        }
        "dialog.message" => {
            if !permissions.dialog {
                return Err("Dialog permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let title = str_arg("title");
                rfd::MessageDialog::new()
                    .set_title(if title.is_empty() { app_name } else { title })
                    .set_description(str_arg("message"))
                    .set_buttons(rfd::MessageButtons::Ok)
                    .show();
                Ok(Value::Bool(true))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                let _ = app_name;
                Err("Dialog support is disabled in this runtime build".to_string())
            }
        }
        "dialog.confirm" => {
            if !permissions.dialog {
                return Err("Dialog permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let title = str_arg("title");
                let res = rfd::MessageDialog::new()
                    .set_title(if title.is_empty() { app_name } else { title })
                    .set_description(str_arg("message"))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                Ok(Value::Bool(matches!(
                    res,
                    rfd::MessageDialogResult::Yes | rfd::MessageDialogResult::Ok
                )))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                let _ = app_name;
                Err("Dialog support is disabled in this runtime build".to_string())
            }
        }
        "fs.readText" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            let content = std::fs::read_to_string(str_arg("path")).map_err(|e| e.to_string())?;
            Ok(Value::String(content))
        }
        "fs.writeText" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            let path = Path::new(str_arg("path"));
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(path, str_arg("content")).map_err(|e| e.to_string())?;
            Ok(Value::Bool(true))
        }
        "fs.exists" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            Ok(Value::Bool(Path::new(str_arg("path")).exists()))
        }
        "fs.listDir" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            let entries = std::fs::read_dir(str_arg("path")).map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for entry in entries.flatten() {
                let path = entry.path();
                out.push(json!({
                    "name": entry.file_name().to_string_lossy(),
                    "path": path.to_string_lossy(),
                    "isDir": path.is_dir(),
                }));
            }
            Ok(Value::Array(out))
        }
        "fs.mkdir" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            std::fs::create_dir_all(str_arg("path")).map_err(|e| e.to_string())?;
            Ok(Value::Bool(true))
        }
        "fs.remove" => {
            if !permissions.fs {
                return Err("Filesystem permission is disabled in prism.config.json".to_string());
            }
            let path = Path::new(str_arg("path"));
            if path.is_dir() {
                std::fs::remove_dir_all(path).map_err(|e| e.to_string())?;
            } else {
                std::fs::remove_file(path).map_err(|e| e.to_string())?;
            }
            Ok(Value::Bool(true))
        }
        "shell.openUrl" => {
            if !permissions.shell {
                return Err("Shell permission is disabled in prism.config.json".to_string());
            }
            let url = str_arg("url").trim();
            if !(url.starts_with("http://")
                || url.starts_with("https://")
                || url.starts_with("mailto:"))
            {
                return Err("Only http://, https://, and mailto: URLs are allowed".to_string());
            }
            shell_open(url)?;
            Ok(Value::Bool(true))
        }
        "shell.openPath" => {
            if !permissions.shell {
                return Err("Shell permission is disabled in prism.config.json".to_string());
            }
            shell_open(str_arg("path"))?;
            Ok(Value::Bool(true))
        }
        "notify.send" => {
            if !permissions.notifications {
                return Err("Notifications permission is disabled in prism.config.json".to_string());
            }
            #[cfg(feature = "os-desktop")]
            {
                let title = str_arg("title");
                notify_rust::Notification::new()
                    .summary(if title.is_empty() { app_name } else { title })
                    .body(str_arg("body"))
                    .show()
                    .map_err(|e| e.to_string())?;
                Ok(Value::Bool(true))
            }
            #[cfg(not(feature = "os-desktop"))]
            {
                let _ = app_name;
                Err("Notification support is disabled in this runtime build".to_string())
            }
        }
        other => Err(format!("Unknown Prism WebView RPC method: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use prism_core::PermissionsConfig;
    use serde_json::json;

    use super::handle_webview_rpc;

    #[test]
    fn enforces_permissions_and_validates_rpc() {
        let mut perms = PermissionsConfig::default();
        // fs is disabled by default
        assert!(handle_webview_rpc(&perms, "TestApp", "fs.exists", &json!({"path": "."})).is_err());
        // shell is disabled by default
        assert!(
            handle_webview_rpc(
                &perms,
                "TestApp",
                "shell.openUrl",
                &json!({"url": "https://example.com"})
            )
            .is_err()
        );
        // unknown method returns clear error
        assert!(
            handle_webview_rpc(&perms, "TestApp", "nope.method", &json!({}))
                .unwrap_err()
                .contains("Unknown Prism WebView RPC method")
        );

        // Enable shell and verify unsafe scheme is rejected
        perms.shell = true;
        assert!(
            handle_webview_rpc(
                &perms,
                "TestApp",
                "shell.openUrl",
                &json!({"url": "javascript:alert(1)"})
            )
            .is_err()
        );

        // Enable fs and verify write/read/exists/remove round-trip
        perms.fs = true;
        let path =
            std::env::temp_dir().join(format!("prism-webview-ipc-test-{}.txt", std::process::id()));
        let path_str = path.to_string_lossy().to_string();
        assert_eq!(
            handle_webview_rpc(
                &perms,
                "TestApp",
                "fs.writeText",
                &json!({"path": path_str, "content": "hello prism"})
            )
            .unwrap(),
            json!(true)
        );
        assert_eq!(
            handle_webview_rpc(&perms, "TestApp", "fs.exists", &json!({"path": path_str})).unwrap(),
            json!(true)
        );
        assert_eq!(
            handle_webview_rpc(&perms, "TestApp", "fs.readText", &json!({"path": path_str}))
                .unwrap(),
            json!("hello prism")
        );
        assert_eq!(
            handle_webview_rpc(&perms, "TestApp", "fs.remove", &json!({"path": path_str})).unwrap(),
            json!(true)
        );
        assert_eq!(
            handle_webview_rpc(&perms, "TestApp", "fs.exists", &json!({"path": path_str})).unwrap(),
            json!(false)
        );
    }
}
