use std::path::{Path, PathBuf};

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
  prism                 Run the app in the current directory (or next to prism.exe)
  prism run [dir]       Run a Prism app directory containing prism.config.json / app.js
  prism dev [dir]       Run with live hot-reload when the entry JS file changes
  prism init <dir>      Scaffold a new standalone Prism JS desktop app
  prism --help          Show this help message
"#
    );
}

fn resolve_default_dir() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    if cwd.join("prism.config.json").exists() || cwd.join("app.js").exists() {
        return cwd;
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            if parent.join("prism.config.json").exists() || parent.join("app.js").exists() {
                return parent.to_path_buf();
            }
        }
    }
    cwd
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
