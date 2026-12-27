use std::collections::BTreeSet;
use std::path::Path;

use crate::config::PrismConfig;

/// Single source of truth for all Prism TypeScript declarations.
const FULL_PRISM_DTS: &str = include_str!("../../../prism.d.ts");

const CORE_PRISM_IDENTS: &[&str] = &[
    "signal", "computed", "effect", "h", "Fragment", "ui", "theme", "events", "window", "app",
    "openUrl",
];

const OPTIONAL_NAMESPACES: &[(&str, &str)] = &[
    ("dialog", "PrismFileFilter"),
    ("fs", "PrismFsStat"),
    ("path", ""),
    ("menu", ""),
    ("notifications", ""),
    ("secrets", ""),
    ("tray", ""),
    ("globalShortcut", ""),
    ("db", "PrismDbHandle"),
    ("autostart", ""),
    ("deepLink", ""),
    ("power", ""),
    ("env", ""),
    ("clipboard", ""),
    ("storage", ""),
    ("process", "PrismSpawnedProcess"),
    ("shell", ""),
    ("screen", "PrismDisplayInfo"),
    ("fonts", ""),
    ("crypto", ""),
    ("network", ""),
    ("archive", ""),
    ("audio", ""),
    ("permissions", ""),
    ("updater", "PrismUpdateInfo"),
    ("plugins", "PrismPluginInfo"),
    ("test", "PrismRect"),
];

const OPTIONAL_DECL_BLOCK_MAP: &[(&str, &[&str])] = &[
    ("test", &["PrismRect", "PrismA11yNode"]),
    ("dialog", &["PrismFileFilter"]),
    ("fs", &["PrismFsStat"]),
    ("db", &["PrismDbHandle"]),
    ("process", &["PrismSpawnedProcess"]),
    ("screen", &["PrismDisplayInfo"]),
    ("updater", &["PrismUpdateInfo"]),
    ("plugins", &["PrismPluginInfo"]),
];

fn extract_block(source: &str, header: &str) -> Option<String> {
    let start = source.find(header)?;
    let bytes = source.as_bytes();
    let mut i = start;
    let mut depth = 0usize;
    let mut seen_brace = false;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => {
                depth += 1;
                seen_brace = true;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                if seen_brace && depth == 0 {
                    let mut end = i + 1;
                    if end < bytes.len() && bytes[end] == b';' {
                        end += 1;
                    }
                    return Some(source[start..end].to_string());
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn extract_prism_member(prism_body: &str, key: &str) -> Option<String> {
    let needle = format!("  {key}: {{");
    extract_block(prism_body, &needle)
}

fn collect_source_text(dir: &Path, out: &mut String) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if !matches!(name.as_ref(), "node_modules" | "dist" | "target" | ".git") {
                collect_source_text(&path, out);
            }
        } else if path.is_file()
            && !name.ends_with(".d.ts")
            && matches!(
                path.extension().and_then(|e| e.to_str()),
                Some("ts" | "tsx" | "js" | "jsx" | "mjs")
            )
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            out.push_str(&text);
            out.push('\n');
        }
    }
}

fn extract_prism_namespaces(source: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let bytes = source.as_bytes();
    let needle = b"prism.";
    let mut i = 0;
    while i + needle.len() < bytes.len() {
        if &bytes[i..i + needle.len()] == needle {
            let prev_ok = i == 0
                || !(bytes[i - 1].is_ascii_alphanumeric()
                    || bytes[i - 1] == b'_'
                    || bytes[i - 1] == b'.');
            if prev_ok {
                let start = i + needle.len();
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
                {
                    end += 1;
                }
                if end > start {
                    let ident = &source[start..end];
                    if !ident.starts_with('_') {
                        found.insert(ident.to_string());
                    }
                }
                i = end;
                continue;
            }
        }
        i += 1;
    }
    found
}

/// Renders a tailored `prism.d.ts` by slicing declarations directly from the canonical
/// workspace `prism.d.ts`, keeping only core primitives plus APIs used in the project.
pub fn render_project_dts(app_dir: &Path, config: Option<&PrismConfig>) -> String {
    let mut source = String::new();
    collect_source_text(app_dir, &mut source);

    let mut active: BTreeSet<&str> = BTreeSet::new();
    for (key, _) in OPTIONAL_NAMESPACES {
        if source.contains(&format!("prism.{key}"))
            || (*key == "shell" && source.contains("prism.openUrl"))
        {
            active.insert(key);
        }
    }

    if let Some(cfg) = config {
        if !cfg.protocols.is_empty() {
            active.insert("deepLink");
        }
        if !cfg.plugins.is_empty() {
            active.insert("plugins");
        }
        if cfg.updater.enabled {
            active.insert("updater");
        }
        if cfg.permissions.fs {
            active.insert("fs");
        }
        if cfg.permissions.process {
            active.insert("process");
        }
        if cfg.permissions.shell {
            active.insert("shell");
        }
        if cfg.permissions.secrets {
            active.insert("secrets");
        }
    }

    let has_fetch = source.contains("fetch(");
    let has_ws = source.contains("WebSocket");
    let prism_block = extract_block(FULL_PRISM_DTS, "declare const prism: {").unwrap_or_default();

    let mut out = String::from(
        "// Auto-generated by `prism dev` — tailored to the Prism APIs used in this project.\n/// <reference lib=\"es2024\" />\n\n",
    );

    // Core type declarations sliced from prism.d.ts
    for line in [
        "declare type PrismDimension = number | string;",
        "declare type MaybeReactive<T> = T | (() => T);",
    ] {
        out.push_str(line);
        out.push('\n');
    }
    out.push('\n');

    for header in [
        "declare interface PrismStyle {",
        "declare interface PrismAnimateSpec {",
        "declare interface PrismElement {",
        "declare interface PrismSignal<T> {",
        "declare interface PrismEventMap {",
        "declare const console: {",
    ] {
        if let Some(block) = extract_block(FULL_PRISM_DTS, header) {
            out.push_str(&block);
            out.push_str("\n\n");
        }
    }

    if let Some(start) = FULL_PRISM_DTS.find("declare type PrismCanvasCommand =")
        && let Some(end) = FULL_PRISM_DTS[start..].find("\ndeclare interface ")
    {
        out.push_str(FULL_PRISM_DTS[start..start + end].trim_end());
        out.push_str("\n\n");
    }

    // Conditionally included supporting interfaces
    for (ns, ifaces) in OPTIONAL_DECL_BLOCK_MAP {
        if active.contains(ns) {
            for iface in *ifaces {
                let header = format!("declare interface {iface} {{");
                if let Some(block) = extract_block(FULL_PRISM_DTS, &header) {
                    out.push_str(&block);
                    out.push_str("\n\n");
                }
            }
        }
    }

    if has_fetch {
        if let Some(block) = extract_block(FULL_PRISM_DTS, "declare interface PrismResponse {") {
            out.push_str(&block);
            out.push('\n');
        }
        out.push_str(
            "declare function fetch(url: string, opts?: { method?: string; headers?: Record<string, string>; body?: string }): Promise<PrismResponse>;\n\n",
        );
    }

    if has_ws && let Some(block) = extract_block(FULL_PRISM_DTS, "declare class WebSocket {") {
        out.push_str(&block);
        out.push_str("\n\n");
    }

    out.push_str(
        "declare function setTimeout(fn: () => void, ms?: number): number;\ndeclare function clearTimeout(id: number): void;\ndeclare function setInterval(fn: () => void, ms?: number): number;\ndeclare function clearInterval(id: number): void;\ndeclare function queueMicrotask(fn: () => void): void;\n\n",
    );

    out.push_str("declare const prism: {\n");
    for core_line in [
        "  signal<T>(initialValue: T): PrismSignal<T>;",
        "  computed<T>(fn: () => T): PrismSignal<T>;",
        "  effect(fn: () => void): () => void;",
        "  h(tag: string | symbol | ((props: any) => any), props?: Record<string, any> | null, ...children: any[]): any;",
        "  readonly Fragment: symbol;",
    ] {
        out.push_str(core_line);
        out.push('\n');
    }

    for core_ns in ["ui", "theme", "events", "window", "app"] {
        if let Some(member) = extract_prism_member(&prism_block, core_ns) {
            out.push_str(&member);
            out.push('\n');
        }
    }

    for (key, _) in OPTIONAL_NAMESPACES {
        if active.contains(key) {
            if *key == "shell" {
                out.push_str("  openUrl(url: string): boolean;\n");
            }
            if let Some(member) = extract_prism_member(&prism_block, key) {
                out.push_str(&member);
                out.push('\n');
            }
        }
    }

    out.push_str("};\n");
    out
}

/// Generates or updates `prism.d.ts` in `app_dir` if the tailored output differs from disk.
/// Returns `Ok(true)` if the file was created or updated.
pub fn generate_project_dts(app_dir: &Path, config: Option<&PrismConfig>) -> Result<bool, String> {
    let dts_path = app_dir.join("prism.d.ts");
    let rendered = render_project_dts(app_dir, config);
    if let Ok(existing) = std::fs::read_to_string(&dts_path)
        && existing == rendered
    {
        return Ok(false);
    }
    std::fs::write(&dts_path, rendered)
        .map_err(|e| format!("Failed to write {}: {e}", dts_path.display()))?;
    Ok(true)
}

/// Finalizes `prism.d.ts` for release/build and checks for unknown `prism.*` APIs
/// or missing `prism.config.json` permissions. Returns non-fatal warnings.
pub fn verify_project_dts(app_dir: &Path, config: &PrismConfig) -> Result<Vec<String>, String> {
    generate_project_dts(app_dir, Some(config))?;
    let dts = std::fs::read_to_string(app_dir.join("prism.d.ts"))
        .map_err(|e| format!("Failed to read generated prism.d.ts: {e}"))?;

    let mut source = String::new();
    collect_source_text(app_dir, &mut source);

    let mut unknown = Vec::new();
    let used = extract_prism_namespaces(&source);
    for ident in &used {
        let is_core = CORE_PRISM_IDENTS.contains(&ident.as_str());
        let is_optional = OPTIONAL_NAMESPACES
            .iter()
            .any(|(k, _)| *k == ident.as_str());
        if !is_core && !is_optional {
            unknown.push(format!("prism.{ident}"));
        } else if !dts.contains(&format!("{ident}:"))
            && !dts.contains(&format!("{ident}("))
            && ident != "Fragment"
        {
            return Err(format!(
                "Generated prism.d.ts is missing declaration for `prism.{ident}`"
            ));
        }
    }

    if !unknown.is_empty() {
        return Err(format!(
            "Unknown Prism API(s) referenced in source: {}",
            unknown.join(", ")
        ));
    }

    let mut warnings = Vec::new();
    for (ns, enabled, flag) in [
        ("fs", config.permissions.fs, "permissions.fs"),
        ("process", config.permissions.process, "permissions.process"),
        ("shell", config.permissions.shell, "permissions.shell"),
        ("secrets", config.permissions.secrets, "permissions.secrets"),
    ] {
        if used.contains(ns) && !enabled {
            warnings.push(format!(
                "Source uses `prism.{ns}`, but `{flag}` is false in prism.config.json"
            ));
        }
    }
    if source.contains("fetch(") && !config.permissions.http {
        warnings.push(
            "Source uses `fetch()`, but `permissions.http` is false in prism.config.json".into(),
        );
    }
    Ok(warnings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_minimal_dts_for_minimal_app() {
        let dir = std::env::temp_dir().join(format!("prism-dts-min-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/app.ts"),
            r#"const label = prism.ui.text("Hi"); prism.ui.mount(label);"#,
        )
        .unwrap();

        assert!(generate_project_dts(&dir, None).unwrap());
        let dts = std::fs::read_to_string(dir.join("prism.d.ts")).unwrap();
        assert!(dts.contains("ui: {"));
        assert!(!dts.contains("db: {"));
        assert!(!dts.contains("updater: {"));
        assert!(!dts.contains("PrismDbHandle"));
        assert!(!generate_project_dts(&dir, None).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn includes_used_namespaces_and_config_permissions() {
        let dir = std::env::temp_dir().join(format!("prism-dts-used-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/app.ts"),
            r#"const db = prism.db.open("app.db"); fetch("https://example.com");"#,
        )
        .unwrap();

        let mut cfg = PrismConfig::default();
        cfg.permissions.fs = true;
        generate_project_dts(&dir, Some(&cfg)).unwrap();
        let dts = std::fs::read_to_string(dir.join("prism.d.ts")).unwrap();
        assert!(dts.contains("PrismDbHandle"));
        assert!(dts.contains("db: {"));
        assert!(dts.contains("PrismFsStat"));
        assert!(dts.contains("fs: {"));
        assert!(dts.contains("declare function fetch("));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn verify_project_dts_catches_unknown_apis_and_missing_permissions() {
        let dir = std::env::temp_dir().join(format!("prism-dts-verify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(
            dir.join("src/app.ts"),
            r#"const data = prism.fs.readText("hello.txt");"#,
        )
        .unwrap();

        let cfg = PrismConfig::default();
        let warnings = verify_project_dts(&dir, &cfg).expect("known API should verify");
        assert!(warnings.iter().any(|w| w.contains("permissions.fs")));

        std::fs::write(dir.join("src/app.ts"), r#"prism.notARealApi.foo();"#).unwrap();
        let err = verify_project_dts(&dir, &cfg).expect_err("unknown API should fail");
        assert!(err.contains("prism.notARealApi"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
