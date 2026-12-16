use prism_core::{DimensionValue, NodeKind, NodeStyle, UiTree};

pub fn show_error_overlay(tree: &mut UiTree, source_label: &str, error_message: &str) {
    tree.reset();

    let root = tree.create_node(
        NodeKind::Box,
        NodeStyle {
            width: Some(DimensionValue::Str("100%".to_string())),
            height: Some(DimensionValue::Str("100%".to_string())),
            flex_direction: Some("column".to_string()),
            padding: Some(32.0),
            gap: Some(16.0),
            background_color: Some("#140b10".to_string()),
            ..Default::default()
        },
        None,
    );

    let badge = tree.create_node(
        NodeKind::Badge,
        NodeStyle {
            width: Some(DimensionValue::Px(140.0)),
            background_color: Some("#991b1b".to_string()),
            color: Some("#fecaca".to_string()),
            ..Default::default()
        },
        Some("JS RUNTIME ERROR".to_string()),
    );

    let title = tree.create_node(
        NodeKind::Text,
        NodeStyle {
            height: Some(DimensionValue::Px(32.0)),
            font_size: Some(22.0),
            color: Some("#f8fafc".to_string()),
            ..Default::default()
        },
        Some(format!("Error in {source_label}")),
    );

    let card = tree.create_node(
        NodeKind::Box,
        NodeStyle {
            flex_grow: Some(1.0),
            flex_direction: Some("column".to_string()),
            padding: Some(20.0),
            gap: Some(10.0),
            background_color: Some("#1c1118".to_string()),
            border_color: Some("#7f1d1d".to_string()),
            border_width: Some(1.0),
            border_radius: Some(12.0),
            shadow_color: Some("#00000088".to_string()),
            shadow_blur: Some(16.0),
            shadow_offset_y: Some(6.0),
            ..Default::default()
        },
        None,
    );

    for line in error_message.lines().take(12) {
        let line_node = tree.create_node(
            NodeKind::Text,
            NodeStyle {
                height: Some(DimensionValue::Px(22.0)),
                font_size: Some(14.0),
                color: Some("#fca5a5".to_string()),
                ..Default::default()
            },
            Some(line.to_string()),
        );
        tree.append_child(card, line_node);
    }

    let hint = tree.create_node(
        NodeKind::Text,
        NodeStyle {
            height: Some(DimensionValue::Px(24.0)),
            font_size: Some(13.0),
            color: Some("#94a3b8".to_string()),
            ..Default::default()
        },
        Some(
            "Fix the error in your script and save — Prism dev will hot-reload automatically."
                .to_string(),
        ),
    );

    tree.append_child(root, badge);
    tree.append_child(root, title);
    tree.append_child(root, card);
    tree.append_child(root, hint);
    tree.set_root(root);
}
