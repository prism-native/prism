use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::Value;
use sha2::{Digest, Sha256};

const DEFAULT_REPO: &str = "prism-native/prism";

fn platform_artifacts() -> Result<(&'static str, &'static str), String> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => Ok(("prism-win-x64.exe", "prism-webview-win-x64.exe")),
        ("macos", "aarch64") => Ok(("prism-macos-arm64", "prism-webview-macos-arm64")),
        ("macos", "x86_64") => Ok(("prism-macos-x64", "prism-webview-macos-x64")),
        ("linux", "x86_64") => Ok(("prism-linux-x64", "prism-webview-linux-x64")),
        (os, arch) => Err(format!(
            "No prebuilt Prism binary available for {os}-{arch}."
        )),
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn parse_checksums(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(raw_name)) = (parts.next(), parts.next()) else {
            continue;
        };
        if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let name = raw_name
            .trim_start_matches('*')
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(raw_name);
        map.insert(name.to_string(), hash.to_ascii_lowercase());
    }
    map
}

fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    let mut res = ureq::get(url)
        .header("User-Agent", "prism-cli")
        .call()
        .map_err(|e| format!("Failed to fetch {url}: {e}"))?;
    res.body_mut()
        .read_to_vec()
        .map_err(|e| format!("Failed to read response from {url}: {e}"))
}

fn fetch_latest_tag(repo: &str) -> Result<String, String> {
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let bytes = fetch_bytes(&url)?;
    let parsed: Value = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Invalid GitHub release response: {e}"))?;
    parsed
        .get("tag_name")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .ok_or_else(|| "GitHub release response is missing tag_name".to_string())
}

fn download_verified(
    release_base: &str,
    artifact: &str,
    checksums: &HashMap<String, String>,
) -> Result<Vec<u8>, String> {
    let url = format!("{release_base}/{artifact}");
    let bytes = fetch_bytes(&url)?;
    if let Some(expected) = checksums.get(artifact) {
        let actual = sha256_hex(&bytes);
        if &actual != expected {
            return Err(format!(
                "SHA-256 mismatch for {artifact} (expected {expected}, got {actual})"
            ));
        }
    } else if !checksums.is_empty() {
        return Err(format!(
            "Missing SHA-256 entry for {artifact} in SHA256SUMS"
        ));
    }
    Ok(bytes)
}

fn replace_binary(dest: &Path, bytes: &[u8]) -> Result<(), String> {
    let tmp = dest.with_extension("prism-new");
    std::fs::write(&tmp, bytes).map_err(|e| format!("Failed to write {}: {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755));
    }
    #[cfg(windows)]
    if dest.exists() {
        // Windows locks running .exe files from overwrite, but allows renaming them.
        let backup = dest.with_extension("prism-old");
        let _ = std::fs::remove_file(&backup);
        std::fs::rename(dest, &backup)
            .map_err(|e| format!("Failed to rotate {}: {e}", dest.display()))?;
    }
    std::fs::rename(&tmp, dest)
        .map_err(|e| format!("Failed to install {}: {e}", dest.display()))?;
    Ok(())
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut version_override: Option<String> = None;
    let mut force = false;
    let mut include_webview = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--force" => force = true,
            "--webview" => include_webview = true,
            "--version" => {
                i += 1;
                version_override = Some(
                    args.get(i)
                        .ok_or("Missing value for --version")?
                        .to_string(),
                );
            }
            other => return Err(format!("Unknown upgrade argument: {other}")),
        }
        i += 1;
    }

    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to locate current prism binary: {e}"))?;
    if !force && crate::runtime_select::find_workspace_root().is_some() {
        println!(
            "You are running a local Prism workspace build ({}).",
            current_exe.display()
        );
        println!("To upgrade from source:  git pull && cargo build --release -p prism-cli");
        println!("Or re-run with `--force` to download a published GitHub Release binary.");
        return Ok(());
    }

    let repo = std::env::var("PRISM_REPO").unwrap_or_else(|_| DEFAULT_REPO.to_string());
    let tag = match version_override {
        Some(v) if v.starts_with('v') => v,
        Some(v) => format!("v{v}"),
        None => fetch_latest_tag(&repo)?,
    };
    let latest_version = tag.strip_prefix('v').unwrap_or(&tag);
    let current_version = env!("CARGO_PKG_VERSION");

    if !force && latest_version == current_version {
        println!("Prism is already up to date (v{current_version}).");
        return Ok(());
    }

    let (native_art, webview_art) = platform_artifacts()?;
    let release_base = format!("https://github.com/{repo}/releases/download/{tag}");
    let checksums = fetch_bytes(&format!("{release_base}/SHA256SUMS"))
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .map(|s| parse_checksums(&s))
        .unwrap_or_default();

    let exe_dir = current_exe
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));

    println!("Upgrading Prism from v{current_version} to {tag}...");
    let primary_is_webview = crate::runtime_select::HAS_WEBVIEW;
    let primary_art = if primary_is_webview {
        webview_art
    } else {
        native_art
    };
    let bytes = download_verified(&release_base, primary_art, &checksums)?;
    replace_binary(&current_exe, &bytes)?;
    println!("Updated {} ({primary_art})", current_exe.display());

    let sibling_webview = exe_dir.join(if cfg!(windows) {
        "prism-webview.exe"
    } else {
        "prism-webview"
    });
    if include_webview || (!primary_is_webview && sibling_webview.is_file()) {
        let wv_bytes = download_verified(&release_base, webview_art, &checksums)?;
        replace_binary(&sibling_webview, &wv_bytes)?;
        println!("Updated {} ({webview_art})", sibling_webview.display());
    }

    #[cfg(windows)]
    if include_webview || primary_is_webview || sibling_webview.is_file() {
        let loader_dst = exe_dir.join("WebView2Loader.dll");
        if let Ok(loader_bytes) = download_verified(&release_base, "WebView2Loader.dll", &checksums)
        {
            std::fs::write(&loader_dst, loader_bytes)
                .map_err(|e| format!("Failed to write {}: {e}", loader_dst.display()))?;
            println!("Updated {}", loader_dst.display());
        }
    }

    println!("Prism upgraded to {tag}.");
    Ok(())
}
