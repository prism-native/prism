use std::path::Path;

use prism_core::default_app_id;

const STARTER_CONFIG: &str = include_str!("../templates/prism.config.json");
const STARTER_APP_TS: &str = include_str!("../templates/app.ts");
const STARTER_TSCONFIG: &str = include_str!("../templates/tsconfig.template.json");
const STARTER_PRISM_DTS: &str = include_str!("../../../../prism.d.ts");

pub fn execute(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let folder_name = dir
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty() && *s != ".")
        .map(ToOwned::to_owned)
        .or_else(|| {
            std::fs::canonicalize(dir)
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        })
        .unwrap_or_else(|| "my-prism-app".to_string());
    let app_id = default_app_id(&folder_name);
    let rendered_config = STARTER_CONFIG.replace("com.prism.my-app", &app_id);

    let files: [(&str, &str); 4] = [
        ("prism.config.json", &rendered_config),
        ("app.ts", STARTER_APP_TS),
        ("tsconfig.json", STARTER_TSCONFIG),
        ("prism.d.ts", STARTER_PRISM_DTS),
    ];

    for (name, content) in files {
        let target = dir.join(name);
        if !target.exists() {
            std::fs::write(&target, content)
                .map_err(|e| format!("Failed to write {}: {e}", target.display()))?;
        }
    }

    println!("Scaffolded Prism TypeScript app in {}", dir.display());
    println!("Run it with: prism dev {}", dir.display());
    Ok(())
}
