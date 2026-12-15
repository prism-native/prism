use std::path::Path;

/// Reads an app entry/plugin script, transpiling `.ts`/`.tsx`/`.jsx` with the embedded OXC compiler.
pub fn load_entry_script(entry_path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(entry_path)
        .map_err(|e| format!("Failed to read entry script {}: {e}", entry_path.display()))?;

    let ext = entry_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    let compiled = match ext.as_str() {
        "ts" | "tsx" | "jsx" => prism_js::transpile_ts(&entry_path.to_string_lossy(), &source)?,
        _ => source,
    };
    Ok(compiled)
}
