use prism_runtime::{run, PrismAppConfig};

fn main() {
    let config = PrismAppConfig {
        title: "Prism — Zero-WebView JS Desktop Runtime".to_string(),
        width: 820.0,
        height: 540.0,
        entry_script: include_str!("../app.js").to_string(),
    };

    if let Err(err) = run(config) {
        eprintln!("Prism fatal error: {err}");
        std::process::exit(1);
    }
}
