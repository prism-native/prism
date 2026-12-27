pub mod a11y;
pub mod animation;
pub mod bundle;
pub mod codegen_dts;
pub mod config;
pub mod node;
pub mod plugin;
pub mod style;
pub mod tree;

pub use a11y::{A11yNode, build_a11y_tree};
pub use animation::{AnimProp, Animator, Easing};
pub use bundle::{EmbeddedAppBundle, read_embedded_bundle, write_single_file_executable};
pub use codegen_dts::{generate_project_dts, render_project_dts, verify_project_dts};
pub use config::{
    FileAssociationConfig, FrontendConfig, FrontendMode, InstallMode, InstallerConfig,
    MenuBarItemConfig, MenuItemConfig, PermissionsConfig, PluginDeclaration, PrismConfig,
    ProtocolConfig, UpdaterConfig, WindowConfig, default_app_id, slugify,
};
pub use node::{CanvasCmd, ElementId, NodeKind, PaintItem, UiNode};
pub use plugin::{PluginInfo, PluginRegistry, PrismPlugin};
pub use style::{Color, DimensionValue, NodeStyle};
pub use tree::UiTree;
