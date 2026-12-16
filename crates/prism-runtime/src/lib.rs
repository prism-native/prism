pub mod app;
pub mod error_overlay;
pub mod hotkeys;
pub mod input;
pub mod instance;
pub mod menu;
pub mod renderer;
pub mod transpile;
pub mod tray;
pub mod watcher;

pub use app::{run, PrismAppConfig};
pub use prism_core::PrismConfig;
