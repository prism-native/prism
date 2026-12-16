#![allow(clippy::arc_with_non_send_sync)]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use prism_core::PrismConfig;
use prism_js::{JsEngine, SharedState};
use prism_runtime::app::load_configured_plugins;
use prism_runtime::transpile::load_entry_script;
use serde::Deserialize;

use crate::commands::run::resolve_default_dir;

#[derive(Deserialize)]
struct TestCaseResult {
    name: String,
    pass: bool,
    error: Option<String>,
}

fn find_test_files(target: &Path) -> Result<Vec<PathBuf>, String> {
    if target.is_file() {
        return Ok(vec![target.to_path_buf()]);
    }
    let mut files = Vec::new();
    collect_test_files(target, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_test_files(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("Failed to read {}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !matches!(name.as_str(), "dist" | "target" | "node_modules" | ".git") {
                collect_test_files(&p, files)?;
            }
            continue;
        }
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.ends_with(".test.js")
            || name.ends_with(".test.ts")
            || name.ends_with(".test.tsx")
            || name == "test.js"
        {
            files.push(p);
        }
    }
    Ok(())
}

pub fn execute(path_arg: Option<PathBuf>) -> Result<(), String> {
    let target = path_arg.unwrap_or_else(resolve_default_dir);
    let test_files = find_test_files(&target)?;

    if test_files.is_empty() {
        return Err(format!(
            "No test files (*.test.js / *.test.ts / test.js) found in {}",
            target.display()
        ));
    }

    let mut total_passed = 0usize;
    let mut total_failed = 0usize;

    for file in &test_files {
        println!("Running {} ...", file.display());
        let source = load_entry_script(file)?;
        let state = Arc::new(Mutex::new(SharedState::default()));
        let base_dir = file.parent().map(PathBuf::from);
        let js = JsEngine::with_base_dir(state, base_dir.clone())?;
        if let Some(dir) = &base_dir {
            if let Ok(cfg) = PrismConfig::load_from_dir(dir) {
                load_configured_plugins(&js, dir, &cfg.plugins);
            }
        }
        js.eval_module(&file.display().to_string(), &source)?;

        let json = js.eval_string("prism.test._runAll()")?;
        let results: Vec<TestCaseResult> = serde_json::from_str(&json)
            .map_err(|e| format!("Failed to parse test results: {e}"))?;

        for r in results {
            if r.pass {
                total_passed += 1;
                println!("  PASS  {}", r.name);
            } else {
                total_failed += 1;
                println!(
                    "  FAIL  {} — {}",
                    r.name,
                    r.error.unwrap_or_else(|| "unknown error".to_string())
                );
            }
        }
    }

    println!("\nTest summary: {total_passed} passed, {total_failed} failed");
    if total_failed > 0 {
        Err(format!("{total_failed} test(s) failed"))
    } else {
        Ok(())
    }
}
