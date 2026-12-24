use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use prism_core::{EmbeddedAppBundle, PrismConfig, slugify, write_single_file_executable};
use prism_js::{frontend_modules, normalize_virtual_path};
use prism_runtime::transpile::load_entry_script;

use crate::commands::installer;
use crate::commands::run::resolve_default_dir;

const VIRTUAL_APP_ROOT: &str = "/__prism__/r0/r1/r2/r3";

fn is_bundlable_script(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name.ends_with(".d.ts")
        || name.ends_with(".test.ts")
        || name.ends_with(".test.tsx")
        || name.ends_with(".test.js")
    {
        return false;
    }
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("ts" | "tsx" | "js" | "jsx" | "mjs")
    )
}

fn walk_files<F, S>(cur_dir: &Path, should_skip_dir: F, visit_file: &mut S) -> Result<(), String>
where
    F: Fn(&Path) -> bool + Copy,
    S: FnMut(&Path) -> Result<(), String>,
{
    let entries = std::fs::read_dir(cur_dir)
        .map_err(|e| format!("Failed to read {}: {e}", cur_dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !should_skip_dir(&path) {
                walk_files(&path, should_skip_dir, visit_file)?;
            }
        } else if path.is_file() {
            visit_file(&path)?;
        }
    }
    Ok(())
}

fn collect_virtual_modules(
    root_dir: &Path,
    virtual_base: &str,
    cur_dir: &Path,
    out: &mut HashMap<String, String>,
) -> Result<(), String> {
    walk_files(
        cur_dir,
        |path| {
            matches!(
                path.file_name().and_then(|name| name.to_str()),
                Some("dist" | "target" | "node_modules" | ".git" | ".DS_Store")
            )
        },
        &mut |path| {
            if !is_bundlable_script(path) {
                return Ok(());
            }
            let rel = path
                .strip_prefix(root_dir)
                .unwrap_or(path)
                .to_string_lossy();
            let vpath = normalize_virtual_path(virtual_base, &rel);
            if let std::collections::hash_map::Entry::Vacant(entry) = out.entry(vpath) {
                let compiled = load_entry_script(path)?;
                entry.insert(compiled);
            }
            Ok(())
        },
    )
}

fn collect_frontend_assets(
    root_dir: &Path,
    cur_dir: &Path,
    out: &mut HashMap<String, Vec<u8>>,
) -> Result<(), String> {
    walk_files(
        cur_dir,
        |path| {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or_default();
            name.ends_with("-windows")
                || name.ends_with("-linux")
                || name.ends_with(".app")
                || name.ends_with(".WebView2")
        },
        &mut |path| {
            let extension = path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            if matches!(extension.as_str(), "exe" | "dll") {
                return Ok(());
            }
            let rel = path
                .strip_prefix(root_dir)
                .unwrap_or(path)
                .to_string_lossy()
                .replace('\\', "/");
            out.insert(
                rel,
                std::fs::read(path).map_err(|e| {
                    format!("Failed to read frontend asset {}: {e}", path.display())
                })?,
            );
            Ok(())
        },
    )
}

pub(crate) fn build_embedded_app_bundle(
    app_dir: &Path,
    config: &PrismConfig,
) -> Result<EmbeddedAppBundle, String> {
    let mut modules = HashMap::new();
    let mut frontend_assets = HashMap::new();
    for (name, source) in frontend_modules(&config.frontend.adapters, config.frontend.enabled) {
        modules.insert(name, source);
    }
    collect_virtual_modules(app_dir, VIRTUAL_APP_ROOT, app_dir, &mut modules)?;
    if config.frontend.mode == prism_core::FrontendMode::Webview {
        let frontend_dir = app_dir.join(&config.frontend.build_dir);
        if !frontend_dir.join("index.html").is_file() {
            return Err(format!(
                "WebView frontend build output not found: {}. Run the frontend build first (for example: npm run build).",
                frontend_dir.join("index.html").display()
            ));
        }
        collect_frontend_assets(&frontend_dir, &frontend_dir, &mut frontend_assets)?;
    }

    let canon_app = std::fs::canonicalize(app_dir).unwrap_or_else(|_| app_dir.to_path_buf());
    let mut cur: Option<&Path> = Some(&canon_app);
    while let Some(dir) = cur {
        for root in [dir.join("node_modules/@prism-native"), dir.join("packages")] {
            if let Ok(entries) = std::fs::read_dir(&root) {
                for entry in entries.flatten() {
                    let pkg_name = entry.file_name().to_string_lossy().into_owned();
                    // Never embed the Node.js CLI package into desktop app bundles.
                    if pkg_name == "cli" {
                        continue;
                    }
                    let src_dir = entry.path().join("src");
                    if src_dir.is_dir() {
                        let vbase = format!("/__prism__/packages/{pkg_name}/src");
                        let _ = collect_virtual_modules(&src_dir, &vbase, &src_dir, &mut modules);
                    }
                }
            }
        }
        cur = dir.parent();
    }

    let mut preload_modules = Vec::new();
    for decl in &config.plugins {
        if !decl.enabled {
            continue;
        }
        if let Some(rel_path) = &decl.path {
            let disk_path = app_dir.join(rel_path);
            let vpath = normalize_virtual_path(VIRTUAL_APP_ROOT, rel_path);
            if let Some(parent_disk) = disk_path.parent()
                && let Some((parent_vdir, _)) = vpath.rsplit_once('/')
            {
                let _ =
                    collect_virtual_modules(parent_disk, parent_vdir, parent_disk, &mut modules);
            }
            if !modules.contains_key(&vpath) {
                let compiled = load_entry_script(&disk_path)?;
                modules.insert(vpath.clone(), compiled);
            }
            preload_modules.push(vpath);
        }
    }

    let (entry_script, entry_module) = if config.frontend.mode == prism_core::FrontendMode::Webview
    {
        (String::new(), None)
    } else {
        let entry_vpath = normalize_virtual_path(VIRTUAL_APP_ROOT, &config.entry);
        let entry_script = match modules.get(&entry_vpath) {
            Some(code) => code.clone(),
            None => {
                let entry_path = app_dir.join(&config.entry);
                let compiled = load_entry_script(&entry_path)?;
                modules.insert(entry_vpath.clone(), compiled.clone());
                compiled
            }
        };
        (entry_script, Some(entry_vpath))
    };
    let icon_bytes = config
        .icon
        .as_ref()
        .map(|path| {
            std::fs::read(app_dir.join(path)).map_err(|e| {
                format!(
                    "Failed to read app icon {}: {e}",
                    app_dir.join(path).display()
                )
            })
        })
        .transpose()?;

    Ok(EmbeddedAppBundle {
        config: config.clone(),
        entry_script,
        entry_module,
        modules,
        preload_modules,
        frontend_assets,
        icon_bytes,
    })
}

/// Patches a Windows PE executable's `Subsystem` field from `WINDOWS_CUI` (3, console)
/// to `WINDOWS_GUI` (2, windowed) so packaged apps launch without a Command Prompt window.
pub(crate) fn patch_pe_subsystem_gui(exe_path: &Path) -> Result<(), String> {
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(exe_path)
        .map_err(|e| format!("Failed to open {} for PE patching: {e}", exe_path.display()))?;

    let mut dos = [0u8; 64];
    file.read_exact(&mut dos)
        .map_err(|e| format!("Failed to read DOS header: {e}"))?;
    if &dos[0..2] != b"MZ" {
        return Ok(());
    }

    let pe_offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]) as u64;
    file.seek(SeekFrom::Start(pe_offset))
        .map_err(|e| format!("Failed to seek to PE header: {e}"))?;

    let mut pe_sig = [0u8; 4];
    file.read_exact(&mut pe_sig)
        .map_err(|e| format!("Failed to read PE signature: {e}"))?;
    if &pe_sig != b"PE\0\0" {
        return Ok(());
    }

    let opt_offset = pe_offset + 24;
    file.seek(SeekFrom::Start(opt_offset))
        .map_err(|e| format!("Failed to seek to Optional Header: {e}"))?;
    let mut magic = [0u8; 2];
    file.read_exact(&mut magic)
        .map_err(|e| format!("Failed to read Optional Header magic: {e}"))?;
    let magic_val = u16::from_le_bytes(magic);
    if magic_val != 0x010B && magic_val != 0x020B {
        return Ok(());
    }

    file.seek(SeekFrom::Start(opt_offset + 64))
        .map_err(|e| format!("Failed to seek to PE subsystem field: {e}"))?;
    file.write_all(&[0u8, 0, 0, 0, 2, 0])
        .map_err(|e| format!("Failed to write PE GUI subsystem: {e}"))?;
    Ok(())
}

/// Copies the runtime to a temp file and packs it with UPX (`--compress`).
fn compress_runtime(runtime: &Path) -> Result<PathBuf, String> {
    let tmp = std::env::temp_dir().join(format!("prism-runtime-upx-{}.exe", std::process::id()));
    std::fs::copy(runtime, &tmp).map_err(|e| format!("Failed to stage runtime: {e}"))?;
    let mut cmd = std::process::Command::new("upx");
    cmd.args(["--best", "--lzma", "-q"]).arg(&tmp);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    match cmd.status() {
        Ok(s) if s.success() => Ok(tmp),
        Ok(s) => Err(format!("upx failed with {s}")),
        Err(_) => Err("--compress needs UPX on PATH. Install it: https://upx.github.io (or `scoop install upx` / `choco install upx`).".to_string()),
    }
}

fn detect_frontend_build_command(app_dir: &Path, config: &PrismConfig) -> Option<String> {
    if let Some(cmd) = config
        .frontend
        .build_command
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(cmd.to_string());
    }
    let pkg_json = app_dir.join("package.json");
    let raw = std::fs::read_to_string(pkg_json).ok()?;
    let parsed: serde_json::Value = serde_json::from_str(&raw).ok()?;
    if parsed
        .get("scripts")
        .and_then(|s| s.get("build"))
        .and_then(|v| v.as_str())
        .is_none()
    {
        return None;
    }
    let cmd = if app_dir.join("pnpm-lock.yaml").is_file() {
        "pnpm run build"
    } else if app_dir.join("yarn.lock").is_file() {
        "yarn build"
    } else if app_dir.join("bun.lock").is_file() || app_dir.join("bun.lockb").is_file() {
        "bun run build"
    } else {
        "npm run build"
    };
    Some(cmd.to_string())
}

fn run_frontend_build(app_dir: &Path, config: &PrismConfig) -> Result<(), String> {
    let Some(command_str) = detect_frontend_build_command(app_dir, config) else {
        return Ok(());
    };
    println!("Building WebView frontend: {command_str}");
    let mut cmd = if cfg!(windows) {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", &command_str]);
        c
    } else {
        let mut c = std::process::Command::new("sh");
        c.args(["-c", &command_str]);
        c
    };
    let status = cmd
        .current_dir(app_dir)
        .status()
        .map_err(|e| format!("Failed to run frontend build '{command_str}': {e}"))?;
    if !status.success() {
        return Err(format!("Frontend build '{command_str}' failed ({status})"));
    }
    Ok(())
}

fn runtime_bin_is_current_exe(runtime: &Path) -> bool {
    std::env::current_exe()
        .map(|p| p == runtime)
        .unwrap_or(false)
}

pub(crate) fn copy_webview_loader(
    runtime_src: &Path,
    destination_dir: &Path,
) -> Result<(), String> {
    let mut candidates: Vec<PathBuf> = [
        runtime_src
            .parent()
            .map(|dir| dir.join("WebView2Loader.dll")),
        runtime_src
            .parent()
            .and_then(|dir| dir.parent())
            .map(|dir| dir.join("WebView2Loader.dll")),
    ]
    .into_iter()
    .flatten()
    .collect();

    // Fallback: Cargo's webview2-com-sys out dir (avoids parallel build.rs race in prism-cli).
    let arch_dir = if cfg!(target_arch = "aarch64") {
        "arm64"
    } else if cfg!(target_arch = "x86") {
        "x86"
    } else {
        "x64"
    };
    if let Some(build_dir) = runtime_src.parent().map(|dir| dir.join("build"))
        && let Ok(entries) = std::fs::read_dir(build_dir)
    {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name.to_string_lossy().starts_with("webview2-com-sys-") {
                candidates.push(
                    entry
                        .path()
                        .join("out")
                        .join(arch_dir)
                        .join("WebView2Loader.dll"),
                );
            }
        }
    }

    let Some(loader) = candidates.into_iter().find(|path| path.is_file()) else {
        return Err(format!(
            "Windows WebView build requires WebView2Loader.dll beside the runtime or in its parent directory. Runtime: {}\nRebuild the runtime with WebView support: cargo build --release -p prism-cli --features webview",
            runtime_src.display()
        ));
    };
    std::fs::create_dir_all(destination_dir)
        .map_err(|e| format!("Failed to create {}: {e}", destination_dir.display()))?;
    std::fs::copy(&loader, destination_dir.join("WebView2Loader.dll"))
        .map_err(|e| format!("Failed to copy {}: {e}", loader.display()))?;
    Ok(())
}

fn copy_tree_filtered<F, G>(
    src_dir: &Path,
    dst_dir: &Path,
    should_skip_dir: F,
    should_skip_file: G,
) -> Result<(), String>
where
    F: Fn(&Path) -> bool + Copy,
    G: Fn(&Path) -> bool + Copy,
{
    std::fs::create_dir_all(dst_dir)
        .map_err(|e| format!("Failed to create {}: {e}", dst_dir.display()))?;
    walk_files(src_dir, should_skip_dir, &mut |path| {
        if should_skip_file(path) {
            return Ok(());
        }
        let rel = path
            .strip_prefix(src_dir)
            .map_err(|e| format!("Failed to calculate relative asset path: {e}"))?;
        let target = dst_dir.join(rel);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create {}: {e}", parent.display()))?;
        }
        std::fs::copy(path, &target).map_err(|e| {
            format!(
                "Failed to copy {} -> {}: {e}",
                path.display(),
                target.display()
            )
        })?;
        Ok(())
    })
}

fn copy_app_assets(src_dir: &Path, dst_dir: &Path) -> Result<(), String> {
    copy_tree_filtered(
        src_dir,
        dst_dir,
        |path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            matches!(
                name,
                "dist" | "target" | "node_modules" | ".git" | ".DS_Store"
            ) || name.ends_with(".WebView2")
        },
        |path| {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or_default();
            name.ends_with(".exe") || name.ends_with(".dll") || name == ".DS_Store"
        },
    )
}

fn copy_frontend_assets(
    source_dir: &Path,
    destination_dir: &Path,
    excluded_dir: &Path,
) -> Result<(), String> {
    if source_dir == excluded_dir || source_dir.starts_with(excluded_dir) {
        return Ok(());
    }
    copy_tree_filtered(
        source_dir,
        destination_dir,
        |path| path == excluded_dir || path.starts_with(excluded_dir),
        |path| path == excluded_dir || path.starts_with(excluded_dir),
    )
}

fn render_macos_plist(config: &PrismConfig, slug: &str) -> String {
    let icon_file = config
        .icon
        .as_deref()
        .and_then(|path| Path::new(path).file_name())
        .and_then(|name| name.to_str())
        .map(|name| format!("  <key>CFBundleIconFile</key>\n  <string>{name}</string>\n"))
        .unwrap_or_default();
    let url_types = if config.protocols.is_empty() {
        String::new()
    } else {
        let schemes = config
            .protocols
            .iter()
            .map(|protocol| format!("        <string>{}</string>", protocol.scheme))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "  <key>CFBundleURLTypes</key>\n  <array>\n    <dict>\n      <key>CFBundleURLSchemes</key>\n      <array>\n{schemes}\n      </array>\n    </dict>\n  </array>\n"
        )
    };
    let document_types = config
        .file_associations
        .iter()
        .map(|association| {
            let extensions = association
                .extensions
                .iter()
                .map(|extension| format!("          <string>{}</string>", extension.trim_start_matches('.')))
                .collect::<Vec<_>>()
                .join("\n");
            format!(
                "    <dict>\n      <key>CFBundleTypeName</key>\n      <string>{}</string>\n      <key>CFBundleTypeExtensions</key>\n      <array>\n{}\n      </array>\n    </dict>",
                association.mime_type.as_deref().unwrap_or("Prism document"),
                extensions
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let document_types = if document_types.is_empty() {
        String::new()
    } else {
        format!(
            "  <key>CFBundleDocumentTypes</key>\n  <array>\n{}\n  </array>\n",
            document_types
        )
    };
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
  <string>{app_id}</string>
  <key>CFBundleVersion</key>
  <string>{version}</string>
  <key>CFBundleShortVersionString</key>
  <string>{version}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>{slug}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
{icon_file}{url_types}{document_types}
</dict>
</plist>
"#,
        name = config.name,
        app_id = config.app_id,
        version = config.version
    )
}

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
        "windows" | "win" => "windows",
        "macos" | "mac" | "darwin" => "macos",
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
