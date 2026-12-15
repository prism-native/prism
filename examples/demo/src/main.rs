use prism_runtime::{run, PrismAppConfig, PrismConfig};

fn main() {
    let mut cfg = PrismConfig::default();
    cfg.window.title = "Prism — Zero-WebView JS Desktop Runtime".to_string();
    cfg.window.width = 960.0;
    cfg.window.height = 640.0;
    cfg.permissions.fs = true;

    let entry_script = prism_runtime::transpile::transpile_source(
        "app.ts",
        include_str!("../../demo-app/app.ts"),
    )
    .expect("Failed to transpile demo app.ts");

    let app_config = PrismAppConfig {
        config: cfg,
        entry_script,
        entry_path: None,
        hot_reload: false,
    };

    if let Err(err) = run(app_config) {
        eprintln!("Prism fatal error: {err}");
        std::process::exit(1);
    }
}
