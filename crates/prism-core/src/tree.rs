use std::collections::HashMap;
use taffy::prelude::*;

use crate::style::{Color, NodeStyle};

pub type ElementId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Box,
    Text,
    Button,
}

#[derive(Debug, Clone)]
pub struct UiNode {
    pub id: ElementId,
    pub taffy_node: NodeId,
    pub kind: NodeKind,
    pub text: Option<String>,
    pub style: NodeStyle,
    pub children: Vec<ElementId>,
    pub clickable: bool,
}

#[derive(Debug, Clone)]
pub struct PaintItem {
    pub id: ElementId,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub background: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub border_radius: f32,
    pub text: Option<String>,
    pub text_color: Color,
    pub font_size: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub center_text: bool,
    pub clickable: bool,
}

pub struct UiTree {
    next_id: ElementId,
    root: Option<ElementId>,
    nodes: HashMap<ElementId, UiNode>,
    taffy: TaffyTree<()>,
    hovered: Option<ElementId>,
    paint_cache: Vec<PaintItem>,
    dirty: bool,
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
            paint_cache: Vec::new(),
            dirty: true,
        }
    }

    pub fn create_node(&mut self, kind: NodeKind, style: NodeStyle, text: Option<String>) -> ElementId {
        let id = self.next_id;
        self.next_id += 1;

        let taffy_style = style.to_taffy_style();
        let taffy_node = self
            .taffy
            .new_leaf(taffy_style)
            .expect("taffy new_leaf failed");

        let clickable = matches!(kind, NodeKind::Button);

        self.nodes.insert(
            id,
            UiNode {
                id,
                taffy_node,
                kind,
                text,
                style,
                children: Vec::new(),
                clickable,
            },
        );
        self.dirty = true;
        id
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
        let Some(parent) = self.nodes.get_mut(&parent_id) else {
            return;
        };
        if !parent.children.contains(&child_id) {
            parent.children.push(child_id);
            let _ = self.taffy.add_child(parent.taffy_node, child_taffy);
            self.dirty = true;
        }
    }

    pub fn set_text(&mut self, id: ElementId, text: String) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.text = Some(text);
            self.dirty = true;
        }
    }

    pub fn update_style(&mut self, id: ElementId, patch: NodeStyle) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.style.merge_from(patch);
            let taffy_style = node.style.to_taffy_style();
            let _ = self.taffy.set_style(node.taffy_node, taffy_style);
            self.dirty = true;
        }
    }

    pub fn set_clickable(&mut self, id: ElementId, clickable: bool) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.clickable = clickable;
        }
    }

    pub fn set_hovered(&mut self, id: Option<ElementId>) -> bool {
        if self.hovered != id {
            self.hovered = id;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn hovered(&self) -> Option<ElementId> {
        self.hovered
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn compute_layout(&mut self, viewport_width: f32, viewport_height: f32) {
        let Some(root_id) = self.root else {
            self.paint_cache.clear();
            self.dirty = false;
            return;
        };
        let Some(root_taffy) = self.nodes.get(&root_id).map(|n| n.taffy_node) else {
            return;
        };

        let _ = self.taffy.compute_layout(
            root_taffy,
            Size {
                width: AvailableSpace::Definite(viewport_width),
                height: AvailableSpace::Definite(viewport_height),
            },
        );

        let mut items = Vec::new();
        self.collect_recursive(root_id, 0.0, 0.0, &mut items);
        self.paint_cache = items;
        self.dirty = false;
    }

    fn collect_recursive(
        &self,
        id: ElementId,
        offset_x: f32,
        offset_y: f32,
        out: &mut Vec<PaintItem>,
    ) {
        let Some(node) = self.nodes.get(&id) else {
            return;
        };
        let Ok(layout) = self.taffy.layout(node.taffy_node) else {
            return;
        };

        let abs_x = offset_x + layout.location.x;
        let abs_y = offset_y + layout.location.y;
        let hovered = self.hovered == Some(id);

        let padding_x = node.style.padding_x.or(node.style.padding).unwrap_or(0.0);
        let padding_y = node.style.padding_y.or(node.style.padding).unwrap_or(0.0);

        out.push(PaintItem {
            id,
            x: abs_x,
            y: abs_y,
            width: layout.size.width,
            height: layout.size.height,
            background: node.style.resolved_background(hovered),
            border_color: node.style.resolved_border_color(),
            border_width: node.style.border_width.unwrap_or(0.0),
            border_radius: node.style.border_radius.unwrap_or(0.0),
            text: node.text.clone(),
            text_color: node.style.resolved_text_color(),
            font_size: node.style.font_size.unwrap_or(16.0),
            padding_x,
            padding_y,
            center_text: matches!(node.kind, NodeKind::Button),
            clickable: node.clickable,
        });

        for &child_id in &node.children {
            self.collect_recursive(child_id, abs_x, abs_y, out);
        }
    }

    pub fn paint_items(&self) -> &[PaintItem] {
        &self.paint_cache
    }

    pub fn hit_test_clickable(&self, x: f32, y: f32) -> Option<ElementId> {
        for item in self.paint_cache.iter().rev() {
            if item.clickable
                && x >= item.x
                && x <= item.x + item.width
                && y >= item.y
                && y <= item.y + item.height
            {
                return Some(item.id);
            }
        }
        None
    }
}
