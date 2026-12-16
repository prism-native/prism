use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rquickjs::loader::{ImportAttributes, Loader, Resolver};
use rquickjs::module::{Declared, Module};
use rquickjs::{Ctx, Error, Result};

use crate::transpile_ts;

/// Normalizes a virtual `/` path (resolving `.` and `..` lexically).
pub fn normalize_virtual_path(base_dir: &str, rel: &str) -> String {
    let combined = format!("{}/{}", base_dir.replace('\\', "/"), rel.replace('\\', "/"));
    let mut stack: Vec<&str> = Vec::new();
    for seg in combined.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                stack.pop();
            }
            other => stack.push(other),
        }
    }
    format!("/{}", stack.join("/"))
}

/// Parses `@prism-native/<pkg>` or `@prism-native/<pkg>/<subpath>` into `(pkg, subpath)`.
fn split_prism_package(specifier: &str) -> Option<(&str, &str)> {
    let rest = specifier.strip_prefix("@prism-native/")?;
    match rest.split_once('/') {
        Some((pkg, sub)) if !pkg.is_empty() && !sub.is_empty() => Some((pkg, sub)),
        None if !rest.is_empty() => Some((rest, "index")),
        _ => None,
    }
}

/// Resolves relative and `@prism-native/*` TypeScript/JavaScript module imports.
pub struct PrismResolver {
    root_dir: Option<PathBuf>,
    virtual_modules: Arc<HashMap<String, String>>,
}

impl PrismResolver {
    pub fn new(root_dir: Option<PathBuf>, virtual_modules: Arc<HashMap<String, String>>) -> Self {
        Self {
            root_dir,
            virtual_modules,
        }
    }

    fn match_virtual_candidates(&self, raw: &str) -> Option<String> {
        let candidates = [
            raw.to_string(),
            format!("{raw}.ts"),
            format!("{raw}.tsx"),
            format!("{raw}.js"),
            format!("{raw}.jsx"),
            format!("{raw}.mjs"),
            format!("{raw}/index.ts"),
            format!("{raw}/index.tsx"),
            format!("{raw}/index.js"),
        ];
        candidates
            .into_iter()
            .find(|c| self.virtual_modules.contains_key(c))
    }

    fn resolve_virtual(&self, base: &str, specifier: &str) -> Option<String> {
        if self.virtual_modules.is_empty() {
            return None;
        }
        if let Some(found) = self.match_virtual_candidates(specifier) {
            return Some(found);
        }
        if let Some((pkg, sub)) = split_prism_package(specifier) {
            let vpkg = normalize_virtual_path(&format!("/__prism__/packages/{pkg}/src"), sub);
            if let Some(found) = self.match_virtual_candidates(&vpkg) {
                return Some(found);
            }
        }
        if !base.starts_with("/__prism__/") {
            return None;
        }
        let base_dir = base
            .rsplit_once('/')
            .map(|(d, _)| d)
            .unwrap_or("/__prism__");
        let raw = normalize_virtual_path(base_dir, specifier);
        self.match_virtual_candidates(&raw)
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

    fn resolve_prism_package_on_disk(start_dir: &Path, specifier: &str) -> Option<PathBuf> {
        let (pkg, sub) = split_prism_package(specifier)?;
        let mut cur: Option<&Path> = Some(start_dir);
        while let Some(dir) = cur {
            let nm_src = dir.join("node_modules/@prism-native").join(pkg).join("src");
            if let Some(found) = Self::resolve_candidate(&nm_src, sub) {
                return Some(found);
            }
            let nm_root = dir.join("node_modules/@prism-native").join(pkg);
            if let Some(found) = Self::resolve_candidate(&nm_root, sub) {
                return Some(found);
            }
            let mono_src = dir.join("packages").join(pkg).join("src");
            if let Some(found) = Self::resolve_candidate(&mono_src, sub) {
                return Some(found);
            }
            cur = dir.parent();
        }
        None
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
        if let Some(vfound) = self.resolve_virtual(base, name) {
            return Ok(vfound);
        }

        let base_path = Path::new(base);
        let base_dir = base_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .map(PathBuf::from)
            .or_else(|| self.root_dir.clone())
            .unwrap_or_else(|| PathBuf::from("."));

        if name.starts_with("@prism-native/") {
            let search_from = std::fs::canonicalize(&base_dir).unwrap_or_else(|_| base_dir.clone());
            if let Some(found) = Self::resolve_prism_package_on_disk(&search_from, name) {
                let canonical = std::fs::canonicalize(&found).unwrap_or(found);
                return Ok(canonical.to_string_lossy().into_owned());
            }
        } else if let Some(found) = Self::resolve_candidate(&base_dir, name) {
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

/// Loads ES modules from embedded virtual memory or disk (transpiling `.ts`/`.tsx`/`.jsx` via OXC).
pub struct PrismLoader {
    virtual_modules: Arc<HashMap<String, String>>,
}

impl PrismLoader {
    pub fn new(virtual_modules: Arc<HashMap<String, String>>) -> Self {
        Self { virtual_modules }
    }
}

impl Loader for PrismLoader {
    fn load<'js>(
        &mut self,
        ctx: &Ctx<'js>,
        name: &str,
        _attributes: Option<ImportAttributes<'js>>,
    ) -> Result<Module<'js, Declared>> {
        if let Some(precompiled) = self.virtual_modules.get(name) {
            return Module::declare(ctx.clone(), name, precompiled.as_str());
        }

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
            "ts" | "tsx" | "jsx" => {
                transpile_ts(name, &raw).map_err(|e| Error::new_loading_message(name, e))?
            }
            _ => raw,
        };

        Module::declare(ctx.clone(), name, source)
    }
}
