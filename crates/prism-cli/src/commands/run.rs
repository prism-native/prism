use std::path::{Path, PathBuf};

use prism_core::{generate_project_dts, read_embedded_bundle};
use prism_runtime::{PrismAppConfig, run};

fn has_app_files(dir: &Path) -> bool {
    dir.join("prism.config.json").exists()
        || dir.join("app.ts").exists()
        || dir.join("app.tsx").exists()
        || dir.join("app.js").exists()
}

pub fn resolve_default_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        if let Some(contents_dir) = exe_dir.parent() {
            let resources = contents_dir.join("Resources");
            if has_app_files(&resources) {
                return resources;
            }
        }
        if has_app_files(exe_dir) {
            return exe_dir.to_path_buf();
        }
    }

    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

pub fn try_run_embedded() -> Option<Result<(), String>> {
    let exe = std::env::current_exe().ok()?;
    let bundle = read_embedded_bundle(&exe)?;
    let app_config = PrismAppConfig {
        config: bundle.config,
        app_dir: None,
        entry_script: bundle.entry_script,
        entry_path: None,
        entry_module: bundle.entry_module,
        virtual_modules: bundle.modules,
        preload_modules: bundle.preload_modules,
        frontend_assets: bundle.frontend_assets,
        icon_bytes: bundle.icon_bytes,
        hot_reload: false,
    };
    Some(run(app_config))
}

pub fn execute(dir: Option<PathBuf>, hot_reload: bool) -> Result<(), String> {
    let target_dir = dir.unwrap_or_else(resolve_default_dir);
    let app_config = PrismAppConfig::from_directory(&target_dir, hot_reload)?;
    if hot_reload && let Ok(true) = generate_project_dts(&target_dir, Some(&app_config.config)) {
        println!("[Prism] Generated tailored prism.d.ts");
    }
    run(app_config)
}
