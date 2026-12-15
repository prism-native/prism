use std::path::{Path, PathBuf};

use prism_core::{write_single_file_executable, EmbeddedAppBundle, PrismConfig};
use prism_runtime::transpile::load_entry_script;

use crate::commands::installer;
use crate::commands::run::resolve_default_dir;

fn sanitize_slug(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "prism-app".to_string()
    } else {
        trimmed.to_string()
    }
}

fn copy_app_assets(src_dir: &Path, dst_dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst_dir)
        .map_err(|e| format!("Failed to create {}: {e}", dst_dir.display()))?;

    let entries = std::fs::read_dir(src_dir)
        .map_err(|e| format!("Failed to read {}: {e}", src_dir.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();

        if matches!(
            name_str.as_ref(),
            "dist" | "target" | "node_modules" | ".git" | ".DS_Store"
        ) {
            continue;
        }

        let target = dst_dir.join(&name);
        if path.is_dir() {
            copy_app_assets(&path, &target)?;
        } else if path.is_file() {
            std::fs::copy(&path, &target).map_err(|e| {
                format!("Failed to copy {} -> {}: {e}", path.display(), target.display())
            })?;
        }
    }
    Ok(())
}

fn load_config(app_dir: &Path) -> Result<PrismConfig, String> {
    let config_path = app_dir.join("prism.config.json");
    if config_path.exists() {
        let raw = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read {}: {e}", config_path.display()))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid {}: {e}", config_path.display()))
    } else {
        Ok(PrismConfig::default())
    }
}

fn render_macos_plist(name: &str, slug: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>{name}</string>
  <key>CFBundleDisplayName</key>
  <string>{name}</string>
  <key>CFBundleIdentifier</key>
  <string>com.prism.{slug}</string>
  <key>CFBundleVersion</key>
  <string>1.0.0</string>
  <key>CFBundleShortVersionString</key>
  <string>1.0.0</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>{slug}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
"#
    )
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut app_dir: Option<PathBuf> = None;
    let mut target_os = std::env::consts::OS.to_string();
    let mut runtime_bin: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut single_file = false;
    let mut with_installer = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--single-file" => {
                single_file = true;
            }
            "--installer" => {
                with_installer = true;
            }
            "--target" => {
                i += 1;
                target_os = args
                    .get(i)
                    .ok_or("Missing value for --target")?
                    .to_ascii_lowercase();
            }
            "--runtime" => {
                i += 1;
                runtime_bin = Some(PathBuf::from(
                    args.get(i).ok_or("Missing value for --runtime")?,
                ));
            }
            "--out" => {
                i += 1;
                out_dir = Some(PathBuf::from(
                    args.get(i).ok_or("Missing value for --out")?,
                ));
            }
            other if !other.starts_with("--") && app_dir.is_none() => {
                app_dir = Some(PathBuf::from(other));
            }
            other => return Err(format!("Unknown build argument: {other}")),
        }
        i += 1;
    }

    let app_dir = app_dir.unwrap_or_else(resolve_default_dir);
    let config = load_config(&app_dir)?;
    let runtime_src = match runtime_bin {
        Some(p) => p,
        None => std::env::current_exe()
            .map_err(|e| format!("Failed to locate current prism executable: {e}"))?,
    };
    if !runtime_src.exists() {
        return Err(format!(
            "Runtime binary not found at {}",
            runtime_src.display()
        ));
    }

    let slug = sanitize_slug(&config.name);
    let out_root = out_dir.unwrap_or_else(|| app_dir.join("dist"));

    if single_file {
        let entry_path = app_dir.join(&config.entry);
        let entry_script = load_entry_script(&entry_path)?;
        let bundle = EmbeddedAppBundle {
            config: config.clone(),
            entry_script,
        };

        let out_exe = match target_os.as_str() {
            "windows" | "win" => out_root.join(format!("{slug}.exe")),
            "macos" | "mac" | "darwin" => out_root.join(format!("{slug}-macos")),
            "linux" => out_root.join(format!("{slug}-linux")),
            other => {
                return Err(format!(
                    "Unsupported --target '{other}'. Expected windows, macos, or linux."
                ));
            }
        };

        write_single_file_executable(&runtime_src, &out_exe, &bundle)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out_exe, std::fs::Permissions::from_mode(0o755));
        }

        println!("Built self-contained single-file executable: {}", out_exe.display());
        return Ok(());
    }

    match target_os.as_str() {
        "windows" | "win" => {
            let bundle_dir = out_root.join(format!("{slug}-windows"));
            copy_app_assets(&app_dir, &bundle_dir)?;
            let exe_dst = bundle_dir.join(format!("{slug}.exe"));
            std::fs::copy(&runtime_src, &exe_dst)
                .map_err(|e| format!("Failed to copy runtime binary: {e}"))?;
            println!("Built Windows bundle: {}", bundle_dir.display());
            println!("Executable: {}", exe_dst.display());
            if with_installer {
                installer::generate_windows_nsis(&bundle_dir, &config, &slug)?;
            }
        }
        "macos" | "mac" | "darwin" => {
            let app_bundle = out_root.join(format!("{}.app", config.name));
            let contents = app_bundle.join("Contents");
            let macos_dir = contents.join("MacOS");
            let resources_dir = contents.join("Resources");

            std::fs::create_dir_all(&macos_dir)
                .map_err(|e| format!("Failed to create {}: {e}", macos_dir.display()))?;
            copy_app_assets(&app_dir, &resources_dir)?;

            let bin_dst = macos_dir.join(&slug);
            std::fs::copy(&runtime_src, &bin_dst)
                .map_err(|e| format!("Failed to copy runtime binary: {e}"))?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&bin_dst, std::fs::Permissions::from_mode(0o755));
            }

            std::fs::write(contents.join("Info.plist"), render_macos_plist(&config.name, &slug))
                .map_err(|e| format!("Failed to write Info.plist: {e}"))?;

            println!("Built macOS .app bundle: {}", app_bundle.display());
            if with_installer {
                installer::generate_macos_dmg_script(&out_root, &config, &slug)?;
            }
        }
        "linux" => {
            let bundle_dir = out_root.join(format!("{slug}-linux"));
            copy_app_assets(&app_dir, &bundle_dir)?;
            let bin_dst = bundle_dir.join(&slug);
            std::fs::copy(&runtime_src, &bin_dst)
                .map_err(|e| format!("Failed to copy runtime binary: {e}"))?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&bin_dst, std::fs::Permissions::from_mode(0o755));
            }

            println!("Built Linux bundle: {}", bundle_dir.display());
            println!("Executable: {}", bin_dst.display());
            if with_installer {
                installer::generate_linux_packages(&out_root, &bundle_dir, &config, &slug)?;
            }
        }
        other => {
            return Err(format!(
                "Unsupported --target '{other}'. Expected windows, macos, or linux."
            ));
        }
    }

    Ok(())
}
