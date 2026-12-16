pub mod a11y;
pub mod animation;
pub mod bundle;
pub mod config;
pub mod node;
pub mod plugin;
pub mod style;
pub mod tree;

pub use a11y::{build_a11y_tree, A11yNode};
pub use animation::{AnimProp, Animator, Easing};
pub use bundle::{
    extract_clean_runtime_bytes, read_embedded_bundle, write_single_file_executable,
    write_single_file_from_bytes, EmbeddedAppBundle,
};
pub use config::{
    slugify, FileAssociationConfig, FrontendConfig, FrontendMode, MenuBarItemConfig,
    MenuItemConfig, PermissionsConfig, PluginDeclaration, PrismConfig, ProtocolConfig,
    WindowConfig,
};
pub use node::{ElementId, NodeKind, PaintItem, UiNode};
pub use plugin::{PluginInfo, PluginRegistry, PrismPlugin};
pub use style::{Color, DimensionValue, NodeStyle};
pub use tree::UiTree;
