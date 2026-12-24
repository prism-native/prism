use std::path::Path;

use serde::{Deserialize, Serialize};

/// Converts an app name into a lowercase, dash-separated slug (e.g. `"My App!"` -> `"my-app"`).
pub fn slugify(name: &str, fallback: &str) -> String {
    let slug: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Builds a reverse-DNS application ID from an app name (e.g. `"My App!"` -> `"com.prism.my-app"`).
pub fn default_app_id(name: &str) -> String {
    format!("com.prism.{}", slugify(name, "app"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrismConfig {
    #[serde(default = "default_name")]
    pub name: String,
    pub app_id: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_entry")]
    pub entry: String,
    /// Optional app icon path, relative to the app directory.
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub window: WindowConfig,
    #[serde(default = "default_menu")]
    pub menu: Vec<MenuBarItemConfig>,
    #[serde(default)]
    pub permissions: PermissionsConfig,
    #[serde(default)]
    pub plugins: Vec<PluginDeclaration>,
    #[serde(default)]
    pub single_instance: bool,
    /// URL schemes registered by installers and `prism.deepLink.register()`.
    #[serde(default)]
    pub protocols: Vec<ProtocolConfig>,
    /// File extensions and MIME types associated with the packaged application.
    #[serde(default)]
    pub file_associations: Vec<FileAssociationConfig>,
    /// Optional compatibility adapters for frontend framework-shaped code.
    #[serde(default)]
    pub frontend: FrontendConfig,
    /// Optional automatic update checks for packaged apps.
    #[serde(default)]
    pub updater: UpdaterConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterConfig {
    /// Enables runtime-managed update checks. Disabled by default.
    #[serde(default)]
    pub enabled: bool,
    /// Signed update manifest URL.
    #[serde(default)]
    pub manifest_url: Option<String>,
    /// Check once shortly after startup.
    #[serde(default = "default_true")]
    pub check_on_launch: bool,
    /// Repeat checks after this many hours. Set to 0 to disable polling.
    #[serde(default = "default_update_interval_hours")]
    pub check_interval_hours: f64,
    /// Download and verify an available update automatically.
    #[serde(default)]
    pub auto_download: bool,
    /// Relaunch into a downloaded update automatically. Disabled by default.
    #[serde(default)]
    pub auto_install: bool,
}

fn default_update_interval_hours() -> f64 {
    24.0
}

impl Default for UpdaterConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            manifest_url: None,
            check_on_launch: true,
            check_interval_hours: default_update_interval_hours(),
            auto_download: false,
            auto_install: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolConfig {
    pub scheme: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileAssociationConfig {
    pub extensions: Vec<String>,
    #[serde(default)]
    pub mime_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrontendConfig {
    /// `native` uses Prism's GPU renderer; `webview` hosts a normal browser app.
    #[serde(default)]
    pub mode: FrontendMode,
    /// Framework adapters are opt-in so the base SDK stays unchanged.
    #[serde(default)]
    pub enabled: bool,
    /// Supported values are `react` and `vue`.
    #[serde(default)]
    pub adapters: Vec<String>,
    /// Vite/webpack development URL used by `prism dev` in webview mode.
    #[serde(default)]
    pub dev_url: Option<String>,
    /// Directory containing the production frontend index.html.
    #[serde(default = "default_frontend_build_dir")]
    pub build_dir: String,
    /// Optional command run by `prism build` before packaging a WebView frontend.
    #[serde(default)]
    pub build_command: Option<String>,
    #[serde(default)]
    pub devtools: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum FrontendMode {
    #[default]
    Native,
    Webview,
}

fn default_frontend_build_dir() -> String {
    "dist".to_string()
}

impl Default for FrontendConfig {
    fn default() -> Self {
        Self {
            mode: FrontendMode::Native,
            enabled: false,
            adapters: Vec::new(),
            dev_url: None,
            build_dir: default_frontend_build_dir(),
            build_command: None,
            devtools: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginDeclaration {
    pub name: String,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_name() -> String {
    "Prism App".to_string()
}

fn default_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

fn default_entry() -> String {
    "app.ts".to_string()
}

impl PrismConfig {
    /// Loads `prism.config.json` from `dir`, falling back to defaults when the file is absent.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let path = dir.join("prism.config.json");
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        let cfg: Self =
            serde_json::from_str(&raw).map_err(|e| format!("Invalid {}: {e}", path.display()))?;
        if cfg.app_id.trim().is_empty() {
            return Err(format!(
                "Invalid {}: `appId` must not be empty",
                path.display()
            ));
        }
        Ok(cfg)
    }
}

impl Default for PrismConfig {
    fn default() -> Self {
        let name = default_name();
        Self {
            app_id: default_app_id(&name),
            name,
            version: default_version(),
            entry: default_entry(),
            icon: None,
            window: WindowConfig::default(),
            menu: default_menu(),
            permissions: PermissionsConfig::default(),
            plugins: Vec::new(),
            single_instance: false,
            protocols: Vec::new(),
            file_associations: Vec::new(),
            frontend: FrontendConfig::default(),
            updater: UpdaterConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WindowConfig {
    #[serde(default = "default_name")]
    pub title: String,
    #[serde(default = "default_width")]
    pub width: f64,
    #[serde(default = "default_height")]
    pub height: f64,
    #[serde(default = "default_min_width")]
    pub min_width: f64,
    #[serde(default = "default_min_height")]
    pub min_height: f64,
}

fn default_width() -> f64 {
    960.0
}

fn default_height() -> f64 {
    640.0
}

fn default_min_width() -> f64 {
    640.0
}

fn default_min_height() -> f64 {
    420.0
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            title: default_name(),
            width: default_width(),
            height: default_height(),
            min_width: default_min_width(),
            min_height: default_min_height(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuBarItemConfig {
    pub label: String,
    #[serde(default)]
    pub items: Vec<MenuItemConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuItemConfig {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub separator: bool,
}

fn default_menu() -> Vec<MenuBarItemConfig> {
    vec![
        MenuBarItemConfig {
            label: "&File".to_string(),
            items: vec![
                MenuItemConfig {
                    id: "file.open".to_string(),
                    label: "Open File...".to_string(),
                    separator: false,
                },
                MenuItemConfig {
                    id: String::new(),
                    label: String::new(),
                    separator: true,
                },
                MenuItemConfig {
                    id: "file.quit".to_string(),
                    label: "Quit".to_string(),
                    separator: false,
                },
            ],
        },
        MenuBarItemConfig {
            label: "&Help".to_string(),
            items: vec![MenuItemConfig {
                id: "help.about".to_string(),
                label: "About".to_string(),
                separator: false,
            }],
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PermissionsConfig {
    #[serde(default = "default_true")]
    pub dialog: bool,
    #[serde(default)]
    pub fs: bool,
    #[serde(default)]
    pub http: bool,
    #[serde(default)]
    pub http_allowlist: Vec<String>,
    #[serde(default)]
    pub process: bool,
    #[serde(default)]
    pub shell: bool,
    #[serde(default = "default_true")]
    pub clipboard: bool,
    #[serde(default = "default_true")]
    pub notifications: bool,
    #[serde(default = "default_true")]
    pub env: bool,
    #[serde(default)]
    pub secrets: bool,
    /// Optional executable allowlist. An empty list preserves the legacy "any executable" behavior.
    #[serde(default)]
    pub process_allowlist: Vec<String>,
}

fn default_true() -> bool {
    true
}

impl Default for PermissionsConfig {
    fn default() -> Self {
        Self {
            dialog: true,
            fs: false,
            http: false,
            http_allowlist: Vec::new(),
            process: false,
            shell: false,
            clipboard: true,
            notifications: true,
            env: true,
            secrets: false,
            process_allowlist: Vec::new(),
        }
    }
}
