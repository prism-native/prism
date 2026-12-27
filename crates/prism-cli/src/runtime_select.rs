use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::{FrontendMode, PrismConfig};

pub const HAS_WEBVIEW: bool = cfg!(feature = "webview");

fn exe_file_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}

/// Walks up from `current_exe()` to detect if Prism is running inside its own Cargo workspace.
pub(crate) fn find_workspace_root() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let mut cur = exe.parent();
    while let Some(dir) = cur {
        if dir.join("Cargo.toml").is_file()
            && dir
                .join("crates")
                .join("prism-cli")
                .join("Cargo.toml")
                .is_file()
        {
            return Some(dir.to_path_buf());
        }
        cur = dir.parent();
    }
    None
}

fn find_sibling_runtime(is_webview: bool) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let name = if is_webview {
        exe_file_name("prism-webview")
    } else {
        exe_file_name("prism-native")
    };
    let candidate = dir.join(name);
    candidate.is_file().then_some(candidate)
}

fn build_workspace_runtime(workspace: &Path, is_webview: bool) -> Result<PathBuf, String> {
    let mode_name = if is_webview { "webview" } else { "native" };
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    let target_dir = workspace.join("target").join(mode_name);
    let out_bin = target_dir.join(profile).join(exe_file_name("prism"));

    println!(
        "Detected frontend.mode = \"{mode_name}\" — ensuring {mode_name} runtime ({})...",
        target_dir.display()
    );

    let mut cmd = Command::new("cargo");
    cmd.current_dir(workspace)
        .args(["build", "-p", "prism-cli"])
        .arg("--target-dir")
        .arg(&target_dir);
    if !cfg!(debug_assertions) {
        cmd.arg("--release");
    }
    if is_webview {
        cmd.args(["--features", "webview"]);
    } else {
        cmd.arg("--no-default-features");
    }

    let status = cmd
        .status()
        .map_err(|e| format!("Failed to invoke cargo to build {mode_name} runtime: {e}"))?;
    if !status.success() || !out_bin.is_file() {
        return Err(format!(
            "Failed to build {mode_name} runtime ({status}) at {}",
            out_bin.display()
        ));
    }

    // Keep sibling WebView2Loader.dll beside the cached webview runtime on Windows.
    #[cfg(windows)]
    if is_webview {
        let loader_dst = target_dir.join(profile).join("WebView2Loader.dll");
        if !loader_dst.is_file() {
            let arch_dir = if cfg!(target_arch = "aarch64") {
                "arm64"
            } else if cfg!(target_arch = "x86") {
                "x86"
            } else {
                "x64"
            };
            if let Ok(entries) = std::fs::read_dir(target_dir.join(profile).join("build")) {
                for entry in entries.flatten() {
                    if entry
                        .file_name()
                        .to_string_lossy()
                        .starts_with("webview2-com-sys-")
                    {
                        let src = entry
                            .path()
                            .join("out")
                            .join(arch_dir)
                            .join("WebView2Loader.dll");
                        if src.is_file() {
                            let _ = std::fs::copy(src, &loader_dst);
                            break;
                        }
                    }
                }
            }
        }
    }

    Ok(out_bin)
}

/// Resolves the runtime binary matching `is_webview` (`true` = `wry`, `false` = slim native-only).
/// Explicit `--runtime` always wins. Otherwise Prism matches `current_exe()`, checks for a cached
/// sibling binary (`prism-webview` / `prism-native`), or builds the matching variant inside the
/// Cargo workspace cache (`target/webview` or `target/native`).
pub fn resolve_runtime(is_webview: bool, explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return Ok(path);
    }

    if HAS_WEBVIEW == is_webview {
        return std::env::current_exe()
            .map_err(|e| format!("Failed to locate current prism executable: {e}"));
    }

    if let Some(workspace) = find_workspace_root() {
        return build_workspace_runtime(&workspace, is_webview);
    }

    if let Some(sibling) = find_sibling_runtime(is_webview) {
        return Ok(sibling);
    }

    let wanted = if is_webview { "webview" } else { "native" };
    let hint = if is_webview {
        "Install/pass the WebView runtime via `--runtime <path>`, or build with `cargo build --release -p prism-cli --features webview`."
    } else {
        "Install/pass the native runtime via `--runtime <path>`, or build with `cargo build --release -p prism-cli`."
    };
    Err(format!(
        "This Prism binary does not match frontend.mode = \"{wanted}\". {hint}"
    ))
}

/// If running `run`/`dev` on a WebView app with a native-only runtime, delegates execution
/// to the WebView runtime automatically.
pub fn maybe_delegate_for_run(
    app_dir: &Path,
    args: &[String],
    dev_url_override: Option<&str>,
) -> Option<Result<(), String>> {
    if HAS_WEBVIEW || std::env::var_os("PRISM_RUNTIME_DELEGATED").is_some() {
        return None;
    }
    let config = PrismConfig::load_from_dir(app_dir).ok()?;
    if config.frontend.mode != FrontendMode::Webview {
        return None;
    }

    let runtime = match resolve_runtime(true, None) {
        Ok(path) => path,
        Err(err) => return Some(Err(err)),
    };
    if std::env::current_exe().ok().as_ref() == Some(&runtime) {
        return None;
    }

    let mut cmd = Command::new(&runtime);
    cmd.args(args).env("PRISM_RUNTIME_DELEGATED", "1");
    if let Some(url) = dev_url_override {
        cmd.env("PRISM_DEV_URL", url);
    }
    let status = cmd.status();
    match status {
        Ok(s) if s.success() => Some(Ok(())),
        Ok(s) => Some(Err(format!("WebView runtime exited with status {s}"))),
        Err(e) => Some(Err(format!(
            "Failed to launch WebView runtime {}: {e}",
            runtime.display()
        ))),
    }
}
