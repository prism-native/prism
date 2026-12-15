use std::path::Path;

const STARTER_CONFIG: &str = include_str!("../templates/prism.config.json");
const STARTER_APP_TS: &str = include_str!("../templates/app.ts");

pub fn execute(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let cfg_path = dir.join("prism.config.json");
    let app_path = dir.join("app.ts");

    if !cfg_path.exists() {
        std::fs::write(&cfg_path, STARTER_CONFIG)
            .map_err(|e| format!("Failed to write {}: {e}", cfg_path.display()))?;
    }
    if !app_path.exists() {
        std::fs::write(&app_path, STARTER_APP_TS)
            .map_err(|e| format!("Failed to write {}: {e}", app_path.display()))?;
    }

    println!("Scaffolded Prism app in {}", dir.display());
    println!("Run it with: prism dev {}", dir.display());
    Ok(())
}
