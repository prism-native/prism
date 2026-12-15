use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Reads an app entry/plugin script, transpiling `.ts`/`.tsx`/`.jsx` with the embedded OXC compiler.
pub fn load_entry_script(entry_path: &Path) -> Result<String, String> {
    let mut visited = HashSet::new();
    load_module_graph(entry_path, &mut visited)
}

/// Loads `/// <reference path="..." />` dependencies before the entry module.
/// This gives Prism apps a small, deterministic module graph without requiring Node or a bundler.
fn load_module_graph(entry_path: &Path, visited: &mut HashSet<PathBuf>) -> Result<String, String> {
    let canonical = std::fs::canonicalize(entry_path)
        .map_err(|e| format!("Failed to resolve entry script {}: {e}", entry_path.display()))?;
    if !visited.insert(canonical.clone()) {
        return Ok(String::new());
    }

    let raw = std::fs::read_to_string(&canonical)
        .map_err(|e| format!("Failed to read entry script {}: {e}", canonical.display()))?;
    let mut bundled = String::new();
    for line in raw.lines() {
        let marker = "<reference path=\"";
        let Some(start) = line.find(marker) else { continue };
        let rest = &line[start + marker.len()..];
        let Some(end) = rest.find('"') else { continue };
        let dependency = canonical
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(&rest[..end]);
        bundled.push_str(&load_module_graph(&dependency, visited)?);
    }

    let source = raw
        .lines()
        .filter(|line| !line.contains("<reference path=\""))
        .collect::<Vec<_>>()
        .join("\n");

    let ext = canonical
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let compiled = match ext.as_str() {
        "ts" | "tsx" | "jsx" => prism_js::transpile_ts(&canonical.to_string_lossy(), &source)?,
        _ => source,
    };
    bundled.push_str(&compiled);
    bundled.push('\n');
    Ok(bundled)
}
