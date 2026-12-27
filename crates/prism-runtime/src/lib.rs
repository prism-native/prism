pub mod app;
mod app_actions;
pub mod error_overlay;
pub mod hotkeys;
pub mod input;
pub mod instance;
pub mod menu;
mod menu_theme;
pub mod renderer;
pub mod transpile;
pub mod tray;
pub mod watcher;
mod webview;
mod window_ops;

pub use app::{PrismAppConfig, run};

#[cfg(test)]
mod tests {
    use super::*;
    use prism_core::{NodeKind, NodeStyle, UiTree};

    #[test]
    fn app_config_errors_on_missing_directory() {
        let err = PrismAppConfig::from_directory("non_existent_prism_dir_12345", false)
            .err()
            .expect("missing directory should return Err");
        assert!(!err.is_empty());
    }

    #[test]
    fn ui_tree_layout_and_hit_testing() {
        let mut tree = UiTree::new();
        let root = tree.create_node(NodeKind::Box, NodeStyle::default(), None);
        let btn = tree.create_node(
            NodeKind::Button,
            NodeStyle {
                width: Some(prism_core::DimensionValue::Px(120.0)),
                height: Some(prism_core::DimensionValue::Px(40.0)),
                ..NodeStyle::default()
            },
            Some("Click".to_string()),
        );
        tree.append_child(root, btn);
        tree.set_root(root);
        tree.compute_layout(800.0, 600.0);

        let hit = UiTree::hit_test_clickable_in(tree.paint_items(), 20.0, 20.0);
        assert_eq!(hit, Some(btn));
        assert_eq!(
            UiTree::hit_test_clickable_in(tree.paint_items(), 500.0, 500.0),
            None
        );
    }
}
