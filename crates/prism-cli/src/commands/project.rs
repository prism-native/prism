use std::path::Path;

use prism_core::{PrismConfig, generate_project_dts, verify_project_dts};
use serde_json::Value;

pub const STARTER_TSCONFIG: &str = include_str!("../templates/tsconfig.template.json");

fn add_string_to_array(
    object: &mut serde_json::Map<String, Value>,
    key: &str,
    value: &str,
) -> bool {
    let Some(entries) = object.get_mut(key) else {
        object.insert(
            key.to_string(),
            Value::Array(vec![Value::String(value.to_string())]),
        );
        return true;
    };
    let Some(entries) = entries.as_array_mut() else {
        return false;
    };
    if entries.iter().any(|entry| entry.as_str() == Some(value)) {
        false
    } else {
        entries.push(Value::String(value.to_string()));
        true
    }
}

fn update_tsconfig(path: &Path) -> Result<bool, String> {
    let raw = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
    let mut config: Value = serde_json::from_str(&raw).map_err(|e| {
        format!(
            "Cannot update {} because it is not standard JSON: {e}",
            path.display()
        )
    })?;
    let object = config
        .as_object_mut()
        .ok_or_else(|| format!("{} must contain a JSON object", path.display()))?;

    let changed = if object.contains_key("files") {
        add_string_to_array(object, "files", "prism.d.ts")
    } else if object.contains_key("include") {
        add_string_to_array(object, "include", "prism.d.ts")
    } else {
        object.insert(
            "include".to_string(),
            serde_json::json!(["prism.d.ts", "**/*.ts", "**/*.tsx"]),
        );
        true
    };
    if changed {
        let formatted = serde_json::to_string_pretty(&config)
            .map_err(|e| format!("Failed to serialize {}: {e}", path.display()))?;
        std::fs::write(path, format!("{formatted}\n"))
            .map_err(|e| format!("Failed to update {}: {e}", path.display()))?;
    }
    Ok(changed)
}

/// Ensures an app has local Prism types and a TypeScript config that includes them.
/// Existing compiler settings are preserved; only the SDK type entry is added.
pub fn provision_sdk_files(app_dir: &Path) -> Result<Vec<String>, String> {
    let mut changes = Vec::new();
    let config = PrismConfig::load_from_dir(app_dir).ok();
    if generate_project_dts(app_dir, config.as_ref())? {
        changes.push(format!(
            "generated {}",
            app_dir.join("prism.d.ts").display()
        ));
    }

    let tsconfig_path = app_dir.join("tsconfig.json");
    if tsconfig_path.exists() {
        if update_tsconfig(&tsconfig_path)? {
            changes.push(format!(
                "updated {} to include prism.d.ts",
                tsconfig_path.display()
            ));
        }
    } else {
        std::fs::write(&tsconfig_path, STARTER_TSCONFIG)
            .map_err(|e| format!("Failed to write {}: {e}", tsconfig_path.display()))?;
        changes.push(format!("created {}", tsconfig_path.display()));
    }
    Ok(changes)
}

/// Finalizes `prism.d.ts` for build/release, verifies no unknown Prism APIs are used,
/// and runs `tsc --noEmit` if a local TypeScript compiler is installed.
pub fn finalize_and_check_types(app_dir: &Path, config: &PrismConfig) -> Result<(), String> {
    let warnings = verify_project_dts(app_dir, config)?;
    for warning in warnings {
        eprintln!("[Prism] Warning: {warning}");
    }

    let tsc_bin = if cfg!(windows) {
        app_dir.join("node_modules/.bin/tsc.cmd")
    } else {
        app_dir.join("node_modules/.bin/tsc")
    };
    if tsc_bin.is_file() && app_dir.join("tsconfig.json").is_file() {
        let output = std::process::Command::new(&tsc_bin)
            .arg("--noEmit")
            .current_dir(app_dir)
            .output()
            .map_err(|e| format!("Failed to run {}: {e}", tsc_bin.display()))?;
        if !output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("TypeScript check failed:\n{stdout}{stderr}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_existing_tsconfig_without_replacing_settings() {
        let dir = std::env::temp_dir().join(format!(
            "prism-project-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create test directory");
        std::fs::write(
            dir.join("tsconfig.json"),
            r#"{"compilerOptions":{"strict":true},"include":["src/**/*.ts"]}"#,
        )
        .expect("write tsconfig");

        let changes = provision_sdk_files(&dir).expect("provision project files");
        assert!(
            changes
                .iter()
                .any(|change| change.contains("to include prism.d.ts"))
        );
        assert!(dir.join("prism.d.ts").is_file());
        let config: Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join("tsconfig.json")).expect("read tsconfig"),
        )
        .expect("parse updated tsconfig");
        assert_eq!(config["compilerOptions"]["strict"], true);
        assert!(
            config["include"]
                .as_array()
                .unwrap()
                .iter()
                .any(|entry| entry == "prism.d.ts")
        );

        std::fs::remove_dir_all(&dir).expect("remove test directory");
    }
}
