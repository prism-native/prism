use std::path::{Path, PathBuf};
use std::process::Command;

use prism_core::PrismConfig;

fn git(app_dir: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .current_dir(app_dir)
        .args(args)
        .output()
        .map_err(|e| format!("Failed to run git: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn replace_version(path: &Path, version: &str) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let marker = "\"version\"";
    let start = source
        .find(marker)
        .ok_or_else(|| format!("{} has no version field", path.display()))?;
    let value_start = source[start + marker.len()..]
        .find('"')
        .map(|offset| start + marker.len() + offset + 1)
        .ok_or_else(|| format!("{} has an invalid version field", path.display()))?;
    let value_end = source[value_start..]
        .find('"')
        .map(|offset| value_start + offset)
        .ok_or_else(|| format!("{} has an invalid version field", path.display()))?;
    let updated = format!(
        "{}{}{}",
        &source[..value_start],
        version,
        &source[value_end..]
    );
    std::fs::write(path, updated).map_err(|e| format!("Failed to update {}: {e}", path.display()))
}

fn display_path(path: &Path) -> String {
    let value = path.to_string_lossy();
    value
        .strip_prefix(r"\\?\")
        .unwrap_or(value.as_ref())
        .to_string()
}

fn next_version(current: &str, bump: &str) -> Result<String, String> {
    let parts: Vec<u64> = current
        .split('.')
        .map(|part| part.parse::<u64>())
        .collect::<Result<_, _>>()
        .map_err(|_| format!("Invalid app version '{current}', expected x.y.z"))?;
    if parts.len() != 3 {
        return Err(format!("Invalid app version '{current}', expected x.y.z"));
    }
    Ok(match bump {
        "major" => format!("{}.0.0", parts[0] + 1),
        "minor" => format!("{}.{}.0", parts[0], parts[1] + 1),
        "patch" => format!("{}.{}.{}", parts[0], parts[1], parts[2] + 1),
        other => return Err(format!("Unknown version bump '{other}'")),
    })
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut app_dir = PathBuf::from(".");
    let mut bump = Some("patch".to_string());
    let mut exact_version = None;
    let mut tag = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--bump" => {
                i += 1;
                bump = Some(args.get(i).ok_or("Missing value for --bump")?.clone());
            }
            "--version" => {
                i += 1;
                exact_version = Some(args.get(i).ok_or("Missing value for --version")?.clone());
                bump = None;
            }
            "--tag" => tag = true,
            value if !value.starts_with("--") && app_dir == *"." => app_dir = PathBuf::from(value),
            value => return Err(format!("Unknown release argument: {value}")),
        }
        i += 1;
    }

    if !app_dir.is_dir() {
        return Err(format!("Directory does not exist: {}", app_dir.display()));
    }
    let app_dir = std::fs::canonicalize(&app_dir)
        .map_err(|e| format!("Failed to resolve {}: {e}", app_dir.display()))?;
    let config_path = app_dir.join("prism.config.json");
    let config = PrismConfig::load_from_dir(&app_dir)?;
    crate::commands::project::finalize_and_check_types(&app_dir, &config)?;
    let status = git(&app_dir, &["status", "--porcelain"])?;
    if !status.is_empty() {
        return Err(format!(
            "Working tree is not clean. Commit or stash changes first:\n{status}"
        ));
    }

    let current = config.version.trim_start_matches('v');
    let version = match exact_version {
        Some(version) => version,
        None => next_version(current, bump.as_deref().unwrap_or("patch"))?,
    };
    if version.split('.').count() != 3
        || version.split('.').any(|part| part.parse::<u64>().is_err())
    {
        return Err(format!(
            "Invalid release version '{version}', expected x.y.z"
        ));
    }

    let package_path = app_dir.join("package.json");
    replace_version(&config_path, &version)?;
    if package_path.is_file() {
        let package: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(&package_path)
                .map_err(|e| format!("Failed to read {}: {e}", package_path.display()))?,
        )
        .map_err(|e| format!("Invalid {}: {e}", package_path.display()))?;
        let package_version = package
            .get("version")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("{} has no version field", package_path.display()))?;
        if package_version != current {
            return Err(format!(
                "package.json version ({package_version}) does not match prism.config.json ({current})"
            ));
        }
        replace_version(&package_path, &version)?;
    }

    let branch = git(&app_dir, &["branch", "--show-current"])?;
    if branch.is_empty() {
        return Err("Cannot release from a detached HEAD".to_string());
    }
    let tag_name = format!("v{version}");
    if tag && !git(&app_dir, &["tag", "--list", &tag_name])?.is_empty() {
        return Err(format!("Tag '{tag_name}' already exists"));
    }

    git(&app_dir, &["add", "prism.config.json"])?;
    if package_path.is_file() {
        git(&app_dir, &["add", "package.json"])?;
    }
    git(&app_dir, &["commit", "-m", &format!("Release {tag_name}")])?;
    if tag {
        git(
            &app_dir,
            &["tag", "-a", &tag_name, "-m", &format!("Release {tag_name}")],
        )?;
    }
    git(&app_dir, &["push", "origin", &branch])?;
    if tag {
        git(&app_dir, &["push", "origin", &tag_name])?;
    }

    println!(
        "Released {tag_name} from {}. GitHub Actions will build the app.",
        display_path(&app_dir)
    );
    Ok(())
}
