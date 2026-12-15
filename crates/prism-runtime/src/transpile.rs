use std::path::Path;
use std::process::Command;

pub fn load_entry_script(entry_path: &Path) -> Result<String, String> {
    let ext = entry_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();

    match ext.as_str() {
        "ts" | "tsx" | "jsx" => transpile_with_esbuild(entry_path),
        _ => std::fs::read_to_string(entry_path)
            .map_err(|e| format!("Failed to read entry script {}: {e}", entry_path.display())),
    }
}

fn transpile_with_esbuild(entry_path: &Path) -> Result<String, String> {
    let app_dir = entry_path.parent().unwrap_or_else(|| Path::new("."));
    let local_esbuild = if cfg!(windows) {
        app_dir.join("node_modules/.bin/esbuild.cmd")
    } else {
        app_dir.join("node_modules/.bin/esbuild")
    };

    let program = if local_esbuild.exists() {
        local_esbuild.to_string_lossy().to_string()
    } else if cfg!(windows) {
        "esbuild.cmd".to_string()
    } else {
        "esbuild".to_string()
    };

    let output = Command::new(&program)
        .arg(entry_path)
        .arg("--bundle")
        .arg("--format=iife")
        .arg("--target=es2022")
        .arg("--jsx-factory=prism.h")
        .arg("--jsx-fragment=prism.Fragment")
        .output()
        .map_err(|_| {
            format!(
                "TypeScript/JSX entry '{}' requires esbuild. Install it with `npm i -D esbuild` (or globally with `npm i -g esbuild`).",
                entry_path.display()
            )
        })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("esbuild transpile failed:\n{stderr}"));
    }

    String::from_utf8(output.stdout)
        .map_err(|e| format!("esbuild produced invalid UTF-8: {e}"))
}
