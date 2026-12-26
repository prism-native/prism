mod focus;
mod layout;
mod text_edit;

use std::collections::HashMap;
use taffy::prelude::*;

use crate::animation::{AnimProp, Animator, Easing};
use crate::node::{CanvasCmd, ElementId, NodeKind, PaintItem, UiNode};
use crate::style::NodeStyle;

pub const SELECT_OPTION_HEIGHT: f32 = 34.0;

pub struct UiTree {
    pub(crate) next_id: ElementId,
    pub(crate) root: Option<ElementId>,
    pub(crate) nodes: HashMap<ElementId, UiNode>,
    pub(crate) taffy: TaffyTree<ElementId>,
    pub(crate) hovered: Option<ElementId>,
    pub(crate) focused: Option<ElementId>,
    pub(crate) focused_via_keyboard: bool,
    pub(crate) active_slider: Option<ElementId>,
    pub(crate) animator: Animator,
    pub(crate) prev_layout_bounds: HashMap<ElementId, [f32; 4]>,
    pub(crate) paint_cache: Vec<PaintItem>,
    pub(crate) dirty: bool,
}

impl Default for UiTree {
    fn default() -> Self {
        Self::new()
    }
}

impl UiTree {
    pub fn new() -> Self {
        Self {
            next_id: 1,
            root: None,
            nodes: HashMap::new(),
            taffy: TaffyTree::new(),
            hovered: None,
            focused: None,
            focused_via_keyboard: false,
            active_slider: None,
            animator: Animator::default(),
            prev_layout_bounds: HashMap::new(),
            paint_cache: Vec::new(),
            dirty: true,
        }
    }

    pub fn reset(&mut self) {
        self.next_id = 1;
        self.root = None;
        self.nodes.clear();
        self.taffy = TaffyTree::new();
        self.hovered = None;
        self.focused = None;
        self.focused_via_keyboard = false;
        self.active_slider = None;
        self.animator.reset();
        self.prev_layout_bounds.clear();
        self.paint_cache.clear();
        self.dirty = true;
    }

    pub fn create_node(
        &mut self,
        kind: NodeKind,
        mut style: NodeStyle,
        text: Option<String>,
    ) -> ElementId {
        let id = self.next_id;
        self.next_id += 1;

        kind.apply_default_style(&mut style);
        let taffy_node = self
            .taffy
            .new_leaf_with_context(style.to_taffy_style(), id)
            .expect("taffy new_leaf_with_context failed");

        let caret_pos = text.as_ref().map(|t| t.chars().count()).unwrap_or(0);

        self.nodes.insert(
            id,
            UiNode {
                id,
                taffy_node,
                kind,
                text,
                placeholder: None,
                style,
                children: Vec::new(),
                clickable: kind.is_default_clickable(),
                focusable: kind.is_focusable(),
                checked: false,
                value: 0.0,
                min: 0.0,
                max: 100.0,
                step: 1.0,
                secure: false,
                caret_pos,
                selection_anchor: None,
                scroll_y: 0.0,
                content_height: 0.0,
                image_src: None,
                options: Vec::new().into(),
                selected_index: 0,
                dropdown_open: false,
                aria_label: None,
                role: None,
                canvas_commands: Vec::new().into(),
            },
        );
        self.dirty = true;
        id
    }

    pub fn root(&self) -> Option<ElementId> {
        self.root
    }

    pub fn set_root(&mut self, id: ElementId) {
        if self.nodes.contains_key(&id) {
            self.root = Some(id);
            self.dirty = true;
        }
    }

    pub fn append_child(&mut self, parent_id: ElementId, child_id: ElementId) {
        let Some(child_taffy) = self.nodes.get(&child_id).map(|n| n.taffy_node) else {
            return;
        };
        let Some(parent_taffy) = self.nodes.get(&parent_id).map(|n| n.taffy_node) else {
            return;
        };
        let should_append = self
            .nodes
            .get(&parent_id)
            .map(|parent| !parent.children.contains(&child_id))
            .unwrap_or(false);
        if should_append {
            let parent = self.nodes.get_mut(&parent_id).expect("parent exists");
            parent.children.push(child_id);
            let _ = self.taffy.add_child(parent_taffy, child_taffy);
            self.sync_taffy_style(child_id);
            self.dirty = true;
        }
    }

    pub fn remove_child(&mut self, parent_id: ElementId, child_id: ElementId) {
        let Some(child_taffy) = self.nodes.get(&child_id).map(|n| n.taffy_node) else {
            return;
        };
        let Some(parent_taffy) = self.nodes.get(&parent_id).map(|n| n.taffy_node) else {
            return;
        };
        let position = self
            .nodes
            .get(&parent_id)
            .and_then(|parent| parent.children.iter().position(|&c| c == child_id));
        if let Some(pos) = position {
            let parent = self.nodes.get_mut(&parent_id).expect("parent exists");
            parent.children.remove(pos);
            let _ = self.taffy.remove_child(parent_taffy, child_taffy);
            self.sync_taffy_style(child_id);
            self.dirty = true;
        }
    }

    pub fn clear_children(&mut self, parent_id: ElementId) {
        let Some(parent) = self.nodes.get_mut(&parent_id) else {
            return;
        };
        let taffy_node = parent.taffy_node;
        parent.children.clear();
        let _ = self.taffy.set_children(taffy_node, &[]);
        self.dirty = true;
    }

    pub fn set_text(&mut self, id: ElementId, text: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            if node.text.as_deref() == Some(text.as_str()) {
                return;
            }
            node.caret_pos = node.caret_pos.min(text.chars().count());
            node.selection_anchor = None;
            node.text = Some(text);
            let _ = self.taffy.mark_dirty(node.taffy_node);
            self.dirty = true;
        }
    }

    pub fn get_text(&self, id: ElementId) -> String {
        self.nodes
            .get(&id)
            .and_then(|n| n.text.clone())
            .unwrap_or_default()
    }

    pub fn set_placeholder(&mut self, id: ElementId, placeholder: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.placeholder = Some(placeholder);
            self.dirty = true;
        }
    }

    pub fn set_checked(&mut self, id: ElementId, checked: bool) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.checked = checked;
            self.dirty = true;
        }
    }

    pub fn toggle_checked(&mut self, id: ElementId) -> Option<bool> {
        let node = self.nodes.get_mut(&id)?;
        node.checked = !node.checked;
        self.dirty = true;
        Some(node.checked)
    }

    pub fn set_value(&mut self, id: ElementId, value: f32) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.value = value.clamp(node.min, node.max);
            self.dirty = true;
        }
    }

    pub fn set_range(&mut self, id: ElementId, min: f32, max: f32, step: f32) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.min = min;
            node.max = max.max(min + 0.0001);
            node.step = step.max(0.0001);
            node.value = node.value.clamp(node.min, node.max);
            self.dirty = true;
        }
    }

    pub fn set_secure(&mut self, id: ElementId, secure: bool) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.secure = secure;
            self.dirty = true;
        }
    }

    pub fn set_image_src(&mut self, id: ElementId, src: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.image_src = Some(src);
            self.dirty = true;
        }
    }

    pub fn set_aria_label(&mut self, id: ElementId, label: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.aria_label = Some(label);
        }
    }

    pub fn set_role(&mut self, id: ElementId, role: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.role = Some(role);
        }
    }

    pub fn set_canvas_commands(&mut self, id: ElementId, commands: Vec<CanvasCmd>) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.canvas_commands = commands.into();
            self.dirty = true;
        }
    }

    pub fn update_style(&mut self, id: ElementId, patch: NodeStyle) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.style.merge_from(patch);
            self.dirty = true;
        }
        self.sync_taffy_style(id);
    }

    /// Scroll content must keep its natural main-axis size. Taffy's default
    /// flex-shrink of 1 otherwise compresses rows to the viewport, leaving no
    /// overflow for the native scroll model to consume.
    fn sync_taffy_style(&mut self, id: ElementId) {
        let Some(node) = self.nodes.get(&id) else {
            return;
        };
        let mut style = node.style.to_taffy_style();
        let is_scroll_child = self
            .nodes
            .values()
            .any(|parent| parent.kind == NodeKind::Scroll && parent.children.contains(&id));
        if is_scroll_child {
            style.flex_shrink = 0.0;
        }
        let _ = self.taffy.set_style(node.taffy_node, style);
    }

    pub fn set_clickable(&mut self, id: ElementId, clickable: bool) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.clickable = clickable;
        }
    }

    pub fn node_kind(&self, id: ElementId) -> Option<NodeKind> {
        self.nodes.get(&id).map(|n| n.kind)
    }

    pub fn animate_node(
        &mut self,
        id: ElementId,
        translate_x: Option<f32>,
        translate_y: Option<f32>,
        opacity: Option<f32>,
        duration_ms: f32,
        easing_name: &str,
    ) {
        let Some(node) = self.nodes.get(&id) else {
            return;
        };
        let easing = Easing::from_str_name(easing_name);
        if let Some(tx) = translate_x {
            let default_from = node.style.translate_x.unwrap_or(0.0);
            self.animator.animate_scalar(
                id,
                AnimProp::TranslateX,
                default_from,
                tx,
                duration_ms,
                easing,
            );
        }
        if let Some(ty) = translate_y {
            let default_from = node.style.translate_y.unwrap_or(0.0);
            self.animator.animate_scalar(
                id,
                AnimProp::TranslateY,
                default_from,
                ty,
                duration_ms,
                easing,
            );
        }
        if let Some(op) = opacity {
            let default_from = node.style.resolved_opacity();
            self.animator.animate_scalar(
                id,
                AnimProp::Opacity,
                default_from,
                op.clamp(0.0, 1.0),
                duration_ms,
                easing,
            );
        }
        self.dirty = true;
    }

    pub fn tick_animations(&mut self) -> bool {
        if !self.animator.has_active() {
            return false;
        }
        let still_running = self.animator.tick();
        self.dirty = true;
        still_running
    }

    pub fn has_active_animations(&self) -> bool {
        self.animator.has_active()
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::style::{DimensionValue, NodeStyle};

    #[test]
    fn scroll_content_keeps_natural_height() {
        let mut tree = UiTree::new();
        let root = tree.create_node(
            NodeKind::Box,
            NodeStyle {
                width: Some(DimensionValue::Px(200.0)),
                height: Some(DimensionValue::Px(100.0)),
                ..Default::default()
            },
            None,
        );
        let scroll = tree.create_node(
            NodeKind::Scroll,
            NodeStyle {
                width: Some(DimensionValue::Px(200.0)),
                flex_grow: Some(1.0),
                ..Default::default()
            },
            None,
        );
        tree.append_child(root, scroll);
        for _ in 0..5 {
            let row = tree.create_node(
                NodeKind::Text,
                NodeStyle {
                    width: Some(DimensionValue::Px(180.0)),
                    height: Some(DimensionValue::Px(40.0)),
                    ..Default::default()
                },
                Some("row".to_string()),
            );
            tree.append_child(scroll, row);
        }
        tree.set_root(root);
        tree.compute_layout(200.0, 100.0);

        let item = tree
            .paint_items()
            .iter()
            .find(|item| item.id == scroll)
            .expect("scroll item should be painted");
        assert!(item.content_height > item.height);
        assert!(tree.scroll_at(10.0, 50.0, -20.0));
    }
}
