use prism_runtime::{run, PrismAppConfig, PrismConfig};

fn main() {
    let mut cfg = PrismConfig::default();
    cfg.window.title = "Prism — Zero-WebView JS Desktop Runtime".to_string();
    cfg.window.width = 960.0;
    cfg.window.height = 640.0;
    cfg.permissions.fs = true;

    let app_config = PrismAppConfig {
        config: cfg,
        entry_script: include_str!("../../demo-app/app.js").to_string(),
        entry_path: None,
        hot_reload: false,
    };

    if let Err(err) = run(app_config) {
        eprintln!("Prism fatal error: {err}");
        std::process::exit(1);
    }
}
