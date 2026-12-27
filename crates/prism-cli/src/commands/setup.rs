use std::path::{Path, PathBuf};

use prism_core::{PrismConfig, default_app_id};
use serde_json::Value;

use super::project::provision_sdk_files;

struct DetectedFrontend {
    framework: &'static str,
    dev_url: &'static str,
    build_dir: &'static str,
}

fn title_case_slug(raw: &str) -> String {
    let base = raw.rsplit('/').next().unwrap_or(raw);
    let words: Vec<String> = base
        .split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() {
        "My Prism App".to_string()
    } else {
        words.join(" ")
    }
}

fn merge_missing_defaults(existing: &mut Value, defaults: &Value) -> bool {
    let (Some(dst), Some(src)) = (existing.as_object_mut(), defaults.as_object()) else {
        return false;
    };
    let mut changed = false;
    for (key, default_val) in src {
        match dst.get_mut(key) {
            None => {
                dst.insert(key.clone(), default_val.clone());
                changed = true;
            }
            Some(existing_val) if existing_val.is_object() && default_val.is_object() => {
                if merge_missing_defaults(existing_val, default_val) {
                    changed = true;
                }
            }
            _ => {}
        }
    }
    changed
}

fn has_dep(pkg: &Value, name: &str) -> bool {
    pkg.get("dependencies").and_then(|d| d.get(name)).is_some()
        || pkg
            .get("devDependencies")
            .and_then(|d| d.get(name))
            .is_some()
}

fn detect_framework(app_dir: &Path, pkg: &Value) -> Option<DetectedFrontend> {
    if has_dep(pkg, "next") {
        return Some(DetectedFrontend {
            framework: "Next.js",
            dev_url: "http://localhost:3000",
            build_dir: "out",
        });
    }
    if has_dep(pkg, "nuxt") {
        return Some(DetectedFrontend {
            framework: "Nuxt",
            dev_url: "http://localhost:3000",
            build_dir: ".output/public",
        });
    }
    if has_dep(pkg, "astro") {
        return Some(DetectedFrontend {
            framework: "Astro",
            dev_url: "http://localhost:4321",
            build_dir: "dist",
        });
    }
    if has_dep(pkg, "@angular/core") {
        return Some(DetectedFrontend {
            framework: "Angular",
            dev_url: "http://localhost:4200",
            build_dir: "dist",
        });
    }
    if has_dep(pkg, "react-scripts") {
        return Some(DetectedFrontend {
            framework: "Create React App",
            dev_url: "http://localhost:3000",
            build_dir: "build",
        });
    }
    if has_dep(pkg, "vite")
        || app_dir.join("vite.config.ts").is_file()
        || app_dir.join("vite.config.js").is_file()
        || app_dir.join("vite.config.mts").is_file()
    {
        let label = if has_dep(pkg, "react") {
            "Vite + React"
        } else if has_dep(pkg, "vue") {
            "Vite + Vue"
        } else if has_dep(pkg, "svelte") {
            "Vite + Svelte"
        } else if has_dep(pkg, "solid-js") {
            "Vite + Solid"
        } else {
            "Vite"
        };
        return Some(DetectedFrontend {
            framework: label,
            dev_url: "http://localhost:5173",
            build_dir: "dist",
        });
    }
    if has_dep(pkg, "@sveltejs/kit") {
        return Some(DetectedFrontend {
            framework: "SvelteKit",
            dev_url: "http://localhost:5173",
            build_dir: "build",
        });
    }
    if app_dir.join("index.html").is_file() {
        return Some(DetectedFrontend {
            framework: "Web App",
            dev_url: "http://localhost:5173",
            build_dir: "dist",
        });
    }
    None
}

fn detect_build_command(app_dir: &Path, pkg: Option<&Value>) -> Option<String> {
    let has_build_script = pkg
        .and_then(|p| p.get("scripts"))
        .and_then(|s| s.get("build"))
        .and_then(Value::as_str)
        .is_some();
    if !has_build_script {
        return None;
    }
    let cmd = if app_dir.join("pnpm-lock.yaml").is_file() {
        "pnpm run build"
    } else if app_dir.join("yarn.lock").is_file() {
        "yarn build"
    } else if app_dir.join("bun.lock").is_file() || app_dir.join("bun.lockb").is_file() {
        "bun run build"
    } else {
        "npm run build"
    };
    Some(cmd.to_string())
}

pub fn execute(args: &[String]) -> Result<(), String> {
    let mut app_dir: Option<PathBuf> = None;
    let mut force = false;
    let mut force_webview = false;
    let mut dev_url_override: Option<String> = None;
    let mut build_dir_override: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--force" => force = true,
            "--webview" => force_webview = true,
            "--dev-url" => {
                i += 1;
                dev_url_override = Some(
                    args.get(i)
                        .ok_or("Missing value for --dev-url")?
                        .to_string(),
                );
            }
            "--build-dir" => {
                i += 1;
                build_dir_override = Some(
                    args.get(i)
                        .ok_or("Missing value for --build-dir")?
                        .to_string(),
                );
            }
            other if !other.starts_with("--") && app_dir.is_none() => {
                app_dir = Some(PathBuf::from(other));
            }
            other => return Err(format!("Unknown setup argument: {other}")),
        }
        i += 1;
    }

    let app_dir = app_dir.unwrap_or_else(|| PathBuf::from("."));
    if !app_dir.is_dir() {
        return Err(format!("Directory does not exist: {}", app_dir.display()));
    }

    let config_path = app_dir.join("prism.config.json");
    let merging_existing = config_path.is_file() && !force;

    let pkg_json: Option<Value> = std::fs::read_to_string(app_dir.join("package.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let folder_name = std::fs::canonicalize(&app_dir)
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "My Prism App".to_string());

    let app_name = pkg_json
        .as_ref()
        .and_then(|p| p.get("name"))
        .and_then(Value::as_str)
        .map(title_case_slug)
        .unwrap_or_else(|| title_case_slug(&folder_name));

    let version = pkg_json
        .as_ref()
        .and_then(|p| p.get("version"))
        .and_then(Value::as_str)
        .unwrap_or("0.1.0")
        .to_string();

    let detected = pkg_json
        .as_ref()
        .and_then(|pkg| detect_framework(&app_dir, pkg))
        .or_else(|| {
            force_webview.then_some(DetectedFrontend {
                framework: "WebView App",
                dev_url: "http://localhost:5173",
                build_dir: "dist",
            })
        });

    let Some(frontend) = detected else {
        return Err(format!(
            "No Vite/React/Vue/web frontend detected in {}. Pass `--webview` to generate a WebView config anyway, or run `prism init <dir>` to create a new native GPU app.",
            app_dir.display()
        ));
    };

    let build_command = detect_build_command(&app_dir, pkg_json.as_ref());
    let app_id = default_app_id(&app_name);
    let dev_url = dev_url_override.unwrap_or_else(|| frontend.dev_url.to_string());
    let build_dir = build_dir_override.unwrap_or_else(|| frontend.build_dir.to_string());

    let mut frontend_obj = serde_json::json!({
        "mode": "webview",
        "devUrl": dev_url,
        "buildDir": build_dir,
        "devtools": true
    });
    if let Some(cmd) = build_command {
        frontend_obj
            .as_object_mut()
            .unwrap()
            .insert("buildCommand".to_string(), Value::String(cmd));
    }

    let window_json = serde_json::to_string_pretty(&serde_json::json!({
        "title": app_name,
        "width": 1024,
        "height": 720,
        "minWidth": 640,
        "minHeight": 420
    }))
    .map_err(|e| format!("Failed to serialize window config: {e}"))?;
    let frontend_json = serde_json::to_string_pretty(&frontend_obj)
        .map_err(|e| format!("Failed to serialize frontend config: {e}"))?;

    let indent = |block: &str| {
        block
            .lines()
            .enumerate()
            .map(|(idx, line)| {
                if idx == 0 {
                    line.to_string()
                } else {
                    format!("  {line}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    let json = format!(
        "{{\n  \"name\": {},\n  \"appId\": {},\n  \"version\": {},\n  \"window\": {},\n  \"frontend\": {}\n}}",
        serde_json::to_string(&app_name).unwrap(),
        serde_json::to_string(&app_id).unwrap(),
        serde_json::to_string(&version).unwrap(),
        indent(&window_json),
        indent(&frontend_json),
    );

    let mut final_value: Value =
        serde_json::from_str(&json).map_err(|e| format!("Failed to parse defaults: {e}"))?;
    let action_label = if merging_existing {
        let raw = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("Failed to read {}: {e}", config_path.display()))?;
        let mut existing: Value = serde_json::from_str(&raw)
            .map_err(|e| format!("Invalid existing {}: {e}", config_path.display()))?;
        let merged = merge_missing_defaults(&mut existing, &final_value);
        final_value = existing;
        if merged {
            "merged missing defaults into"
        } else {
            "kept existing (already up to date)"
        }
    } else {
        "wrote"
    };

    // Validate against PrismConfig schema before writing
    let _parsed: PrismConfig = serde_json::from_value(final_value.clone())
        .map_err(|e| format!("Failed to validate prism.config.json: {e}"))?;
    let out_json = serde_json::to_string_pretty(&final_value)
        .map_err(|e| format!("Failed to serialize prism.config.json: {e}"))?;
    if action_label != "kept existing (already up to date)" {
        std::fs::write(&config_path, format!("{out_json}\n"))
            .map_err(|e| format!("Failed to write {}: {e}", config_path.display()))?;
    }
    for change in provision_sdk_files(&app_dir)? {
        println!("{}", change);
    }

    println!(
        "Detected {} — {} {}",
        frontend.framework,
        action_label,
        config_path.display()
    );
    println!();
    println!("Next steps:");
    println!("  1. Start your frontend dev server (e.g. `npm run dev`)");
    println!("  2. Run Prism:  prism dev {}", app_dir.display());
    println!(
        "  3. Build app:  prism build {} --single-file --installer",
        app_dir.display()
    );
    println!();
    println!("Tip: set `frontend.devtools` to `false` in prism.config.json before shipping.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::merge_missing_defaults;

    #[test]
    fn merges_missing_defaults_without_overwriting_existing_values() {
        let mut existing = json!({
            "name": "My Custom App",
            "window": { "width": 1200 }
        });
        let defaults = json!({
            "name": "Default App",
            "appId": "com.prism.default",
            "window": { "width": 960, "height": 640 }
        });
        assert!(merge_missing_defaults(&mut existing, &defaults));
        assert_eq!(existing["name"], "My Custom App");
        assert_eq!(existing["appId"], "com.prism.default");
        assert_eq!(existing["window"]["width"], 1200);
        assert_eq!(existing["window"]["height"], 640);
        // Second merge is a no-op
        assert!(!merge_missing_defaults(&mut existing, &defaults));
    }
}
