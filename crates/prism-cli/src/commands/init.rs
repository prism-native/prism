use std::path::Path;

const STARTER_CONFIG: &str = include_str!("../templates/prism.config.json");
const STARTER_APP_TS: &str = include_str!("../templates/app.ts");
const STARTER_TSCONFIG: &str = include_str!("../templates/tsconfig.template.json");
const STARTER_PRISM_DTS: &str = include_str!("../../../../prism.d.ts");

pub fn execute(dir: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dir)
        .map_err(|e| format!("Failed to create {}: {e}", dir.display()))?;

    let files = [
        ("prism.config.json", STARTER_CONFIG),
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
