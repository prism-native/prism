use std::path::PathBuf;

use prism_core::{PrismConfig, slugify, write_single_file_executable};

use crate::commands::build_bundle::{
    build_embedded_app_bundle, compress_runtime, copy_app_assets, copy_frontend_assets,
    copy_webview_loader, patch_pe_subsystem_gui, render_macos_plist, run_frontend_build,
    runtime_bin_is_current_exe,
};
use crate::commands::installer;
use crate::commands::run::resolve_default_dir;

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut app_dir: Option<PathBuf> = None;
    let mut target_os = std::env::consts::OS.to_string();
    let mut runtime_bin: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;
    let mut single_file = false;
    let mut with_installer = false;
    let mut compress = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--single-file" => {
                single_file = true;
            }
            "--compress" => {
                compress = true;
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
                out_dir = Some(PathBuf::from(args.get(i).ok_or("Missing value for --out")?));
            }
            other if !other.starts_with("--") && app_dir.is_none() => {
                app_dir = Some(PathBuf::from(other));
            }
            other => return Err(format!("Unknown build argument: {other}")),
        }
        i += 1;
    }

    if with_installer && cfg!(debug_assertions) {
        return Err(
            "Distributable installers must use a release Prism runtime. Run `cargo run --release -p prism-cli -- build <app> --installer`."
                .to_string(),
        );
    }

    let app_dir = app_dir.unwrap_or_else(resolve_default_dir);
    if !app_dir.is_dir() {
        return Err(format!(
            "App directory does not exist: {}. Run `prism build .` from the app directory or provide a valid path from the current directory.",
            app_dir.display()
        ));
    }
    let config_path = app_dir.join("prism.config.json");
    if !config_path.is_file() {
        return Err(format!(
            "No prism.config.json found in {}. The build path is resolved from the current directory; use `prism build .` when running inside the app folder.",
            app_dir.display()
        ));
    }
    let config = PrismConfig::load_from_dir(&app_dir)?;
    crate::commands::project::finalize_and_check_types(&app_dir, &config)?;
    if config.frontend.mode == prism_core::FrontendMode::Webview {
        run_frontend_build(&app_dir, &config)?;
        let frontend_index = app_dir.join(&config.frontend.build_dir).join("index.html");
        if !frontend_index.is_file() {
            return Err(format!(
                "WebView frontend build output not found: {}. Add `frontend.buildCommand` to prism.config.json or a `scripts.build` entry in package.json.",
                frontend_index.display()
            ));
        }
    }
    let target_os = match target_os.as_str() {
        "windows" => "windows",
        "macos" => "macos",
        "linux" => "linux",
        other => {
            return Err(format!(
                "Unsupported --target '{other}'. Expected windows, macos, or linux."
            ));
        }
    };
    let is_webview = config.frontend.mode == prism_core::FrontendMode::Webview;
    let runtime_src = crate::runtime_select::resolve_runtime(is_webview, runtime_bin)?;
    if !runtime_src.exists() {
        return Err(format!(
            "Runtime binary not found at {}",
            runtime_src.display()
        ));
    }

    let compressed_tmp;
    let runtime_src = if compress {
        compressed_tmp = compress_runtime(&runtime_src)?;
        compressed_tmp.clone()
    } else {
        runtime_src
    };
    let runtime_mb = std::fs::metadata(&runtime_src)
        .map(|m| m.len() >> 20)
        .unwrap_or(0);
    if cfg!(debug_assertions) && runtime_bin_is_current_exe(&runtime_src) || runtime_mb > 100 {
        eprintln!(
            "warning: bundling a {runtime_mb} MB debug runtime. For a small build use the release runtime:\n  cargo build --release -p prism-cli\n  target\\release\\prism build <app> --single-file"
        );
    }

    let slug = slugify(&config.name, "prism-app");
    let out_root = out_dir.unwrap_or_else(|| app_dir.join("dist"));

    if single_file {
        let bundle = build_embedded_app_bundle(&app_dir, &config)?;

        let out_exe = match target_os {
            "windows" => out_root.join(format!("{slug}.exe")),
            "macos" => out_root.join(format!("{slug}-macos")),
            "linux" => out_root.join(format!("{slug}-linux")),
            _ => unreachable!("target_os validated"),
        };

        write_single_file_executable(&runtime_src, &out_exe, &bundle)?;

        if is_webview {
            copy_webview_loader(&runtime_src, &out_root)?;
        }

        if target_os == "windows" {
            patch_pe_subsystem_gui(&out_exe)?;
            if with_installer {
                installer::generate_windows_installer(
                    &out_root,
                    &app_dir,
                    Some(&out_exe),
                    &config,
                    &slug,
                )?;
            }
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out_exe, std::fs::Permissions::from_mode(0o755));
        }

        println!(
            "Built self-contained single-file executable: {}",
            out_exe.display()
        );
        return Ok(());
    }

    match target_os {
        "windows" => {
            let bundle_dir = out_root.join(format!("{slug}-windows"));
            copy_app_assets(&app_dir, &bundle_dir)?;
            if config.frontend.mode == prism_core::FrontendMode::Webview {
                let frontend_dir = app_dir.join(&config.frontend.build_dir);
                copy_frontend_assets(
                    &frontend_dir,
                    &bundle_dir.join(&config.frontend.build_dir),
                    &bundle_dir,
                )?;
            }
            let exe_dst = bundle_dir.join(format!("{slug}.exe"));
            std::fs::copy(&runtime_src, &exe_dst)
                .map_err(|e| format!("Failed to copy runtime binary: {e}"))?;
            if is_webview {
                copy_webview_loader(&runtime_src, &bundle_dir)?;
            }
            patch_pe_subsystem_gui(&exe_dst)?;
            println!("Built Windows bundle: {}", bundle_dir.display());
            println!("Executable: {}", exe_dst.display());
            if with_installer {
                installer::generate_windows_installer(
                    &out_root,
                    &bundle_dir,
                    None,
                    &config,
                    &slug,
                )?;
            }
        }
        "macos" => {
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

            std::fs::write(
                contents.join("Info.plist"),
                render_macos_plist(&config, &slug),
            )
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
