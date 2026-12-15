use std::path::{Path, PathBuf};

use rquickjs::loader::{ImportAttributes, Loader, Resolver};
use rquickjs::module::{Declared, Module};
use rquickjs::{Ctx, Error, Result};

use crate::transpile_ts;

/// Resolves relative TypeScript/JavaScript module imports (`./foo`, `../bar.ts`, `./dir`).
pub struct PrismResolver {
    root_dir: Option<PathBuf>,
}

impl PrismResolver {
    pub fn new(root_dir: Option<PathBuf>) -> Self {
        Self { root_dir }
    }

    fn resolve_candidate(base_dir: &Path, specifier: &str) -> Option<PathBuf> {
        let raw = base_dir.join(specifier);
        let candidates = [
            raw.clone(),
            raw.with_extension("ts"),
            raw.with_extension("tsx"),
            raw.with_extension("js"),
            raw.with_extension("jsx"),
            raw.with_extension("mjs"),
            raw.join("index.ts"),
            raw.join("index.tsx"),
            raw.join("index.js"),
        ];
        candidates.into_iter().find(|p| p.is_file())
    }
}

impl Resolver for PrismResolver {
    fn resolve<'js>(
        &mut self,
        _ctx: &Ctx<'js>,
        base: &str,
        name: &str,
        _attributes: Option<ImportAttributes<'js>>,
    ) -> Result<String> {
        let base_path = Path::new(base);
        let base_dir = base_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(PathBuf::from)
            .or_else(|| self.root_dir.clone())
            .unwrap_or_else(|| PathBuf::from("."));

        if let Some(found) = Self::resolve_candidate(&base_dir, name) {
            let canonical = std::fs::canonicalize(&found).unwrap_or(found);
            return Ok(canonical.to_string_lossy().into_owned());
        }

        Err(Error::new_resolving_message(
            base,
            name,
            format!("Cannot find module '{name}' from '{}'", base_dir.display()),
        ))
    }
}

/// Loads and transpiles `.ts`/`.tsx`/`.jsx`/`.js` ES modules on demand using embedded OXC.
pub struct PrismLoader;

impl Loader for PrismLoader {
    fn load<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        name: &str,
        _attributes: Option<ImportAttributes<'js>>,
    ) -> Result<Module<'js, Declared>> {
        let path = Path::new(name);
        let raw = std::fs::read_to_string(path).map_err(|e| {
            Error::new_loading_message(name, format!("Failed to read module '{name}': {e}"))
        })?;

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();

        let source = match ext.as_str() {
            "ts" | "tsx" | "jsx" => transpile_ts(name, &raw)
                .map_err(|e| Error::new_loading_message(name, e))?,
            _ => raw,
        };

        Module::declare(ctx.clone(), name, source)
    }
}
