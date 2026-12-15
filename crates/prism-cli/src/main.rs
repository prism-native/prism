use std::path::{Path, PathBuf};

use prism_core::PrismConfig;
use prism_runtime::{run, PrismAppConfig};

const STARTER_CONFIG: &str = r#"{
  "name": "My Prism App",
  "entry": "app.js",
  "window": {
    "title": "My Prism App",
    "width": 860,
    "height": 580
  },
  "menu": [
    {
      "label": "&File",
      "items": [
        { "id": "file.open", "label": "Open File..." },
        { "separator": true },
        { "id": "file.quit", "label": "Quit" }
      ]
    },
    {
      "label": "&Help",
      "items": [
        { "id": "help.about", "label": "About" }
      ]
    }
  ],
  "permissions": {
    "dialog": true,
    "fs": true
  }
}
"#;

const STARTER_APP_JS: &str = r##"const { box, text, button, input, switch: toggle, slider, progress, badge, divider, mount } = prism.ui;

let progressVal = 40;
const progressBar = progress({ value: progressVal, max: 100, style: { width: "100%", accentColor: "#38bdf8" } });
const statusBadge = badge("40%", { backgroundColor: "#1e3a8a", color: "#93c5fd" });
const greeting = text("Type your name below!", { height: 26, fontSize: 15, color: "#94a3b8" });

prism.app.onMenu((id) => {
  if (id === "file.quit") prism.app.quit();
  if (id === "help.about") prism.dialog.alert("My Prism App", "Built with Prism standalone JS runtime.");
});

mount(
  box(
    { width: "100%", height: "100%", padding: 28, gap: 18, backgroundColor: "#0b1120" },
    [
      box({ flexDirection: "row", justifyContent: "space-between", alignItems: "center" }, [
        text("My Prism App", { height: 36, fontSize: 26, color: "#f8fafc" }),
        statusBadge,
      ]),
      greeting,
      input({
        placeholder: "Enter your name and press Enter...",
        onChange: (val) => greeting.setText(val ? "Hello, " + val + "!" : "Type your name below!"),
        onSubmit: (val) => prism.dialog.alert("Submitted", "Hello, " + (val || "World") + "!"),
      }),
      divider(),
      slider({
        min: 0,
        max: 100,
        value: progressVal,
        onChange: (v) => {
          progressBar.setValue(v);
          statusBadge.setText(Math.round(v) + "%");
        },
      }),
      progressBar,
      toggle({
        label: "Enable Notifications",
        checked: true,
        onChange: (on) => console.log("Notifications:", on),
      }),
      button(
        "Say Hello",
        { width: 140, height: 40, backgroundColor: "#2563eb", hoverBackgroundColor: "#3b82f6", borderRadius: 8 },
        () => prism.dialog.alert("Prism", "Running standalone without Rust or a WebView!")
      ),
    ]
  )
);
"##;

fn print_help() {
    println!(
        r#"Prism Standalone Desktop Runtime (v0.2.0)

USAGE:
  prism                              Run the app in the current dir, beside binary, or macOS .app Resources
  prism run [dir]                    Run a Prism app directory containing prism.config.json / app.js
  prism dev [dir]                    Run with live hot-reload when the entry JS file changes
  prism init <dir>                   Scaffold a new standalone Prism JS desktop app
  prism build [dir] [options]        Package a standalone distributable app bundle
  prism --help                       Show this help message

BUILD OPTIONS:
  --target <windows|macos|linux>     Target bundle format (defaults to current OS)
  --runtime <path>                   Prebuilt prism runtime binary to bundle (defaults to current exe)
  --out <dir>                        Output directory (defaults to <dir>/dist)
"#
    );
}

fn has_app_files(dir: &Path) -> bool {
    dir.join("prism.config.json").exists() || dir.join("app.js").exists()
}

fn resolve_default_dir() -> PathBuf {
    // 1. Check macOS .app bundle Contents/Resources/ first when launched from a .app
    if let Ok(exe) = std::env::current_exe() {
        if let Some(macos_dir) = exe.parent() {
            if let Some(contents_dir) = macos_dir.parent() {
                let resources = contents_dir.join("Resources");
                if has_app_files(&resources) {
                    return resources;
                }
            }
            // 2. Check next to the executable (portable Windows/Linux distribution)
            if has_app_files(macos_dir) {
                return macos_dir.to_path_buf();
            }
        }
    }

    // 3. Fallback to current working directory
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn init_app(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;
    let cfg_path = dir.join("prism.config.json");
    let app_path = dir.join("app.js");

    if !cfg_path.exists() {
        std::fs::write(&cfg_path, STARTER_CONFIG)
            .map_err(|e| format!("Failed to write {}: {e}", cfg_path.display()))?;
    }
    if !app_path.exists() {
        std::fs::write(&app_path, STARTER_APP_JS)
            .map_err(|e| format!("Failed to write {}: {e}", app_path.display()))?;
    }

    println!("Scaffolded Prism app in {}", dir.display());
    println!("Run it with: prism dev {}", dir.display());
    Ok(())
}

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

        // Skip build/VCS artifacts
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

fn build_app(args: &[String]) -> Result<(), String> {
    let mut app_dir: Option<PathBuf> = None;
    let mut target_os = std::env::consts::OS.to_string();
    let mut runtime_bin: Option<PathBuf> = None;
    let mut out_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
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
    let config_path = app_dir.join("prism.config.json");
    let config: PrismConfig = if config_path.exists() {
        let raw = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read {}: {e}", config_path.display()))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid {}: {e}", config_path.display()))?
    } else {
        PrismConfig::default()
    };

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

    match target_os.as_str() {
        "windows" | "win" => {
            let bundle_dir = out_root.join(format!("{slug}-windows"));
            copy_app_assets(&app_dir, &bundle_dir)?;
            let exe_dst = bundle_dir.join(format!("{slug}.exe"));
            std::fs::copy(&runtime_src, &exe_dst)
                .map_err(|e| format!("Failed to copy runtime binary: {e}"))?;
            println!("Built Windows bundle: {}", bundle_dir.display());
            println!("Executable: {}", exe_dst.display());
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

            let info_plist = format!(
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
"#,
                name = config.name,
                slug = slug
            );
            std::fs::write(contents.join("Info.plist"), info_plist)
                .map_err(|e| format!("Failed to write Info.plist: {e}"))?;

            println!("Built macOS .app bundle: {}", app_bundle.display());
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
        }
        other => {
            return Err(format!(
                "Unsupported --target '{other}'. Expected windows, macos, or linux."
            ));
        }
    }

    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let result = match args.first().map(String::as_str) {
        Some("-h" | "--help" | "help") => {
            print_help();
            Ok(())
        }
        Some("init") => {
            let target = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("my-prism-app"));
            init_app(&target)
        }
        Some("build") => build_app(&args[1..]),
        Some("dev") => {
            let dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(resolve_default_dir);
            PrismAppConfig::from_directory(dir, true).and_then(run)
        }
        Some("run") => {
            let dir = args
                .get(1)
                .map(PathBuf::from)
                .unwrap_or_else(resolve_default_dir);
            PrismAppConfig::from_directory(dir, false).and_then(run)
        }
        Some(dir_arg) => {
            PrismAppConfig::from_directory(PathBuf::from(dir_arg), false).and_then(run)
        }
        None => PrismAppConfig::from_directory(resolve_default_dir(), false).and_then(run),
    };

    if let Err(err) = result {
        eprintln!("Prism error: {err}");
        std::process::exit(1);
    }
}
