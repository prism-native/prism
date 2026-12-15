use std::path::Path;

pub fn transpile_source(filename: &str, source: &str) -> Result<String, String> {
    prism_js::transpile_ts(filename, source)
}

pub fn load_entry_script(entry_path: &Path) -> Result<String, String> {
    let raw = std::fs::read_to_string(entry_path)
        .map_err(|e| format!("Failed to read entry script {}: {e}", entry_path.display()))?;

    let ext = entry_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "ts" | "tsx" | "jsx" => {
            let name = entry_path.to_string_lossy();
            prism_js::transpile_ts(&name, &raw)
        }
        _ => Ok(raw),
    }
}
