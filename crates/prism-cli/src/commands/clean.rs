use std::path::{Path, PathBuf};

const GENERATED_DIRS: &[&str] = &["target", "dist", "release-artifacts"];

fn is_generated_dir(name: &str) -> bool {
    GENERATED_DIRS.iter().any(|candidate| candidate == &name)
}

fn collect_generated_dirs(root: &Path, found: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(root)
        .map_err(|e| format!("Failed to read {}: {e}", root.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            continue;
        }

        let name = entry.file_name().to_string_lossy().to_string();
        if is_generated_dir(&name) {
            found.push(path);
            continue;
        }

        if matches!(name.as_str(), ".git" | "node_modules") {
            continue;
        }

        collect_generated_dirs(&path, found)?;
    }

    Ok(())
}

fn add_if_directory(path: PathBuf, found: &mut Vec<PathBuf>) {
    let is_real_dir = std::fs::symlink_metadata(&path)
        .map(|metadata| metadata.is_dir() && !metadata.file_type().is_symlink())
        .unwrap_or(false);
    if is_real_dir && !found.iter().any(|existing| existing == &path) {
        found.push(path);
    }
}

fn clean_directory_except(root: &Path, preserve: &Path) -> Result<(), String> {
    let entries = std::fs::read_dir(root)
        .map_err(|e| format!("Failed to read {}: {e}", root.display()))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path == preserve {
            continue;
        }

        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() || !metadata.is_dir() {
            std::fs::remove_file(&path)
                .map_err(|e| format!("Failed to remove {}: {e}", path.display()))?;
            continue;
        }

        if preserve.starts_with(&path) {
            clean_directory_except(&path, preserve)?;
            let _ = std::fs::remove_dir(&path);
        } else {
            std::fs::remove_dir_all(&path)
                .map_err(|e| format!("Failed to remove {}: {e}", path.display()))?;
        }
    }

    Ok(())
}

pub fn execute(root_arg: Option<PathBuf>) -> Result<(), String> {
    let root = root_arg.unwrap_or_else(|| PathBuf::from("."));
    let root = std::fs::canonicalize(&root)
        .map_err(|e| format!("Failed to resolve clean root {}: {e}", root.display()))?;

    if !root.is_dir() {
        return Err(format!("Clean root is not a directory: {}", root.display()));
    }

    let mut generated = Vec::new();
    collect_generated_dirs(&root, &mut generated)?;
    add_if_directory(root.join("docs/.vitepress/cache"), &mut generated);
    add_if_directory(root.join("docs/.vitepress/dist"), &mut generated);
    generated.sort();
    let running_exe = std::env::current_exe()
        .ok()
        .and_then(|path| std::fs::canonicalize(path).ok());

    if generated.is_empty() {
        println!("Prism clean: nothing to remove in {}", root.display());
        return Ok(());
    }

    for path in generated {
        // The collector only returns directories below the requested root. Keep this
        // guard close to the destructive operation in case the traversal changes later.
        let canonical = std::fs::canonicalize(&path)
            .map_err(|e| format!("Failed to resolve generated path {}: {e}", path.display()))?;
        if canonical == root || !canonical.starts_with(&root) {
            return Err(format!("Refusing to remove path outside clean root: {}", canonical.display()));
        }

        if let Some(exe) = &running_exe {
            if exe == &canonical || exe.starts_with(&canonical) {
                clean_directory_except(&canonical, exe)?;
                println!(
                    "Prism clean: preserved running runtime {}",
                    exe.display()
                );
                continue;
            }
        }

        std::fs::remove_dir_all(&canonical)
            .map_err(|e| format!("Failed to remove {}: {e}", canonical.display()))?;
        println!("Prism clean: removed {}", canonical.display());
    }

    Ok(())
}
