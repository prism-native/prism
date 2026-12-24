use serde::{Deserialize, Serialize};

use crate::node::{ElementId, NodeKind, PaintItem};
use crate::tree::UiTree;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A11yNode {
    pub id: ElementId,
    pub role: String,
    pub name: Option<String>,
    pub bounds: [f32; 4],
    pub focused: bool,
    pub checked: Option<bool>,
    pub value: Option<f32>,
}

pub fn default_role_for_kind(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Button => "Button",
        NodeKind::Input | NodeKind::Textarea => "TextInput",
        NodeKind::Checkbox => "CheckBox",
        NodeKind::Switch => "Switch",
        NodeKind::Slider => "Slider",
        NodeKind::Progress => "ProgressIndicator",
        NodeKind::Select => "ComboBox",
        NodeKind::Text | NodeKind::Badge => "StaticText",
        NodeKind::Image => "Image",
        NodeKind::Divider => "Splitter",
        NodeKind::Scroll => "ScrollView",
        NodeKind::WebView => "WebView",
        NodeKind::Canvas => "Canvas",
        NodeKind::Box => "GenericContainer",
    }
}

pub fn build_a11y_tree(tree: &UiTree) -> Vec<A11yNode> {
    tree.paint_items().iter().map(paint_item_to_a11y).collect()
}

fn paint_item_to_a11y(item: &PaintItem) -> A11yNode {
    let role = default_role_for_kind(item.kind).to_string();
    let name = item
        .aria_label
        .clone()
        .or_else(|| item.text.clone())
        .or_else(|| item.placeholder.clone());

    let checked =
        matches!(item.kind, NodeKind::Checkbox | NodeKind::Switch).then_some(item.checked);
    let value = matches!(item.kind, NodeKind::Slider | NodeKind::Progress).then_some(item.value);

    A11yNode {
        id: item.id,
        role,
        name,
        bounds: [item.x, item.y, item.width, item.height],
        focused: item.focused,
        checked,
        value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::NodeStyle;

    #[test]
    fn builds_semantic_a11y_nodes() {
        let mut tree = UiTree::new();
        let root = tree.create_node(NodeKind::Box, NodeStyle::default(), None);
        let btn = tree.create_node(NodeKind::Button, NodeStyle::default(), Some("Save".into()));
        tree.set_aria_label(btn, "Save Document".into());
        tree.append_child(root, btn);
        tree.set_root(root);
        tree.compute_layout(800.0, 600.0);

        let a11y = build_a11y_tree(&tree);
        assert_eq!(a11y.len(), 2);
        assert_eq!(a11y[1].role, "Button");
        assert_eq!(a11y[1].name.as_deref(), Some("Save Document"));
    }
}
