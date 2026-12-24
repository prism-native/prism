use std::path::{Path, PathBuf};

use prism_core::{FrontendMode, PrismConfig};
use serde_json::Value;

use super::project::provision_sdk_files;

#[derive(Default)]
struct Report {
    errors: usize,
    warnings: usize,
}

impl Report {
    fn ok(&self, message: impl AsRef<str>) {
        println!("  [ok] {}", message.as_ref());
    }

    fn warn(&mut self, message: impl AsRef<str>) {
        self.warnings += 1;
        println!("  [warn] {}", message.as_ref());
    }

    fn error(&mut self, message: impl AsRef<str>) {
        self.errors += 1;
        println!("  [error] {}", message.as_ref());
    }
}

fn repair_reference_directives(dir: &Path) -> Result<usize, String> {
    let mut repaired = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in std::fs::read_dir(&current)
            .map_err(|e| format!("Failed to read {}: {e}", current.display()))?
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !matches!(name.as_str(), "node_modules" | "dist" | "target" | ".git") {
                    stack.push(path);
                }
                continue;
            }
            let is_script = matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("ts" | "tsx" | "js" | "jsx")
            );
            if !is_script {
                continue;
            }
            let Ok(source) = std::fs::read_to_string(&path) else {
                continue;
            };
            let updated = source
                .lines()
                .filter(|line| !(line.contains("<reference path=") && line.contains("prism.d.ts")))
                .collect::<Vec<_>>()
                .join("\n");
            if updated != source {
                std::fs::write(&path, format!("{updated}\n"))
                    .map_err(|e| format!("Failed to update {}: {e}", path.display()))?;
                repaired += 1;
            }
        }
    }
    Ok(repaired)
}

fn tsconfig_includes_sdk(value: &Value) -> bool {
    value
        .get("files")
        .or_else(|| value.get("include"))
        .and_then(Value::as_array)
        .map(|entries| {
            entries.iter().any(|entry| {
                entry
                    .as_str()
                    .map(|s| s == "prism.d.ts" || s.contains("**/*"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

fn check_updater(config: &PrismConfig, report: &mut Report) {
    if !config.updater.enabled {
        return;
    }
    if config.updater.manifest_url.is_none() {
        report.error("updater.enabled is true but updater.manifestUrl is missing");
    } else {
        report.ok("updater manifest URL is configured");
    }
    if !config.permissions.http {
        report.error("automatic updates require permissions.http=true");
    }
    if config.updater.auto_install && !config.updater.auto_download {
        report.warn("updater.autoInstall has no effect unless updater.autoDownload=true");
    }
    if config.updater.check_interval_hours < 0.0 {
        report.error("updater.checkIntervalHours cannot be negative");
    }
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut target = PathBuf::from(".");
    let mut fix = false;
    for arg in args {
        match arg.as_str() {
            "--fix" => fix = true,
            value if !value.starts_with("--") && target == PathBuf::from(".") => {
                target = PathBuf::from(value)
            }
            value => return Err(format!("Unknown doctor argument: {value}")),
        }
    }

    if !target.is_dir() {
        return Err(format!("Directory does not exist: {}", target.display()));
    }
    let target = std::fs::canonicalize(&target)
        .map_err(|e| format!("Failed to resolve {}: {e}", target.display()))?;
    println!("Checking Prism app: {}", target.display());
    let mut report = Report::default();

    let config_path = target.join("prism.config.json");
    let config = if !config_path.is_file() {
        report.error("missing prism.config.json");
        None
    } else {
        match PrismConfig::load_from_dir(&target) {
            Ok(config) => {
                report.ok("prism.config.json is valid");
                Some(config)
            }
            Err(error) => {
                report.error(error);
                None
            }
        }
    };

    let sdk_path = target.join("prism.d.ts");
    if fix {
        for change in provision_sdk_files(&target)? {
            report.ok(change);
        }
    }
    if sdk_path.is_file() {
        report.ok("local prism.d.ts is present");
    } else {
        report.error("missing prism.d.ts; run `prism doctor --fix`");
    }

    let tsconfig_path = target.join("tsconfig.json");
    if !tsconfig_path.is_file() {
        report.warn("missing tsconfig.json; TypeScript editor diagnostics may be incomplete");
    } else {
        match std::fs::read_to_string(&tsconfig_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        {
            Some(value) if tsconfig_includes_sdk(&value) => {
                report.ok("tsconfig.json includes Prism types")
            }
            Some(_) => report.warn("tsconfig.json does not explicitly include prism.d.ts"),
            None => report.warn("tsconfig.json is not valid JSON"),
        }
    }

    if fix {
        let repaired = repair_reference_directives(&target)?;
        if repaired > 0 {
            report.ok(format!(
                "removed stale repository-relative Prism type references from {repaired} file(s)"
            ));
        }
    }

    if let Some(config) = &config {
        let entry = target.join(&config.entry);
        if config.frontend.mode == FrontendMode::Native {
            if entry.is_file() {
                report.ok(format!("native entry exists: {}", config.entry));
                if let Ok(source) = std::fs::read_to_string(&entry)
                    && source.contains("../../../prism.d.ts")
                {
                    report.error("entry uses a repository-relative prism.d.ts reference; run `prism doctor --fix`");
                }
            } else {
                report.error(format!("native entry is missing: {}", config.entry));
            }
        } else {
            report.ok("WebView frontend configuration detected");
        }
        check_updater(config, &mut report);
    }

    println!(
        "\nDoctor summary: {} error(s), {} warning(s)",
        report.errors, report.warnings
    );
    if report.errors > 0 {
        Err("Prism doctor found errors".to_string())
    } else {
        Ok(())
    }
}
