use std::collections::HashMap;
use taffy::prelude::*;

use crate::style::{Color, NodeStyle};

pub type ElementId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    Box,
    Scroll,
    Text,
    Button,
    Input,
    Checkbox,
    Switch,
    Slider,
    Progress,
    Divider,
    Badge,
}

#[derive(Debug, Clone)]
pub struct UiNode {
    pub id: ElementId,
    pub taffy_node: NodeId,
    pub kind: NodeKind,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub style: NodeStyle,
    pub children: Vec<ElementId>,
    pub clickable: bool,
    pub focusable: bool,

    // Interactive widget state
    pub checked: bool,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub secure: bool,
    pub caret_pos: usize,
    pub scroll_y: f32,
    pub content_height: f32,
}

#[derive(Debug, Clone)]
pub struct PaintItem {
    pub id: ElementId,
    pub kind: NodeKind,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub clip_rect: Option<[f32; 4]>,
    pub background: Color,
    pub border_color: Color,
    pub border_width: f32,
    pub border_radius: f32,
    pub accent_color: Color,
    pub text: Option<String>,
    pub placeholder: Option<String>,
    pub text_color: Color,
    pub placeholder_color: Color,
    pub font_size: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub center_text: bool,
    pub clickable: bool,
    pub focused: bool,
    pub hovered: bool,
    pub checked: bool,
    pub value: f32,
    pub min: f32,
    pub max: f32,
    pub secure: bool,
    pub scroll_y: f32,
    pub content_height: f32,
}

pub struct UiTree {
    next_id: ElementId,
    root: Option<ElementId>,
    nodes: HashMap<ElementId, UiNode>,
    taffy: TaffyTree<()>,
    hovered: Option<ElementId>,
    focused: Option<ElementId>,
    active_slider: Option<ElementId>,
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
            focused: None,
            active_slider: None,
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
        self.active_slider = None;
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

        // Sensible defaults per primitive so JS code stays concise
        match kind {
            NodeKind::Input => {
                style.height.get_or_insert(crate::DimensionValue::Px(38.0));
                style.padding_x.get_or_insert(12.0);
                style.background_color.get_or_insert_with(|| "#0f172a".to_string());
                style.border_color.get_or_insert_with(|| "#334155".to_string());
                style.border_width.get_or_insert(1.0);
                style.border_radius.get_or_insert(8.0);
                style.font_size.get_or_insert(14.0);
            }
            NodeKind::Checkbox => {
                style.height.get_or_insert(crate::DimensionValue::Px(28.0));
                style.font_size.get_or_insert(14.0);
            }
            NodeKind::Switch => {
                style.height.get_or_insert(crate::DimensionValue::Px(28.0));
                style.font_size.get_or_insert(14.0);
            }
            NodeKind::Slider => {
                style.height.get_or_insert(crate::DimensionValue::Px(28.0));
            }
            NodeKind::Progress => {
                style.height.get_or_insert(crate::DimensionValue::Px(10.0));
                style.background_color.get_or_insert_with(|| "#1e293b".to_string());
                style.border_radius.get_or_insert(999.0);
            }
            NodeKind::Divider => {
                style.height.get_or_insert(crate::DimensionValue::Px(1.0));
                style.width.get_or_insert(crate::DimensionValue::Str("100%".to_string()));
                style.background_color.get_or_insert_with(|| "#1f2937".to_string());
            }
            NodeKind::Badge => {
                style.height.get_or_insert(crate::DimensionValue::Px(24.0));
                style.padding_x.get_or_insert(10.0);
                style.background_color.get_or_insert_with(|| "#1e293b".to_string());
                style.border_radius.get_or_insert(999.0);
                style.font_size.get_or_insert(12.0);
            }
            NodeKind::Scroll => {
                style.overflow.get_or_insert_with(|| "scroll".to_string());
            }
            _ => {}
        }

        let taffy_style = style.to_taffy_style();
        let taffy_node = self
            .taffy
            .new_leaf(taffy_style)
            .expect("taffy new_leaf failed");

        let clickable = matches!(
            kind,
            NodeKind::Button | NodeKind::Input | NodeKind::Checkbox | NodeKind::Switch | NodeKind::Slider
        );
        let focusable = matches!(kind, NodeKind::Input);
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
                clickable,
                focusable,
                checked: false,
                value: 0.0,
                min: 0.0,
                max: 100.0,
                step: 1.0,
                secure: false,
                caret_pos,
                scroll_y: 0.0,
                content_height: 0.0,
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

    pub fn remove_child(&mut self, parent_id: ElementId, child_id: ElementId) {
        let Some(child_taffy) = self.nodes.get(&child_id).map(|n| n.taffy_node) else {
            return;
        };
        let Some(parent) = self.nodes.get_mut(&parent_id) else {
            return;
        };
        if let Some(pos) = parent.children.iter().position(|&c| c == child_id) {
            parent.children.remove(pos);
            let _ = self.taffy.remove_child(parent.taffy_node, child_taffy);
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
            node.caret_pos = text.chars().count();
            node.text = Some(text);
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

    pub fn node_kind(&self, id: ElementId) -> Option<NodeKind> {
        self.nodes.get(&id).map(|n| n.kind)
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

    pub fn set_focused(&mut self, id: Option<ElementId>) -> bool {
        let valid_id = id.filter(|i| self.nodes.get(i).map(|n| n.focusable).unwrap_or(false));
        if self.focused != valid_id {
            self.focused = valid_id;
            self.dirty = true;
            true
        } else {
            false
        }
    }

    pub fn focused(&self) -> Option<ElementId> {
        self.focused
    }

    pub fn focus_next(&mut self) -> bool {
        let focusables: Vec<ElementId> = self
            .paint_cache
            .iter()
            .filter(|p| matches!(p.kind, NodeKind::Input))
            .map(|p| p.id)
            .collect();
        if focusables.is_empty() {
            return false;
        }
        let next = match self.focused {
            Some(curr) => {
                let idx = focusables.iter().position(|&id| id == curr).unwrap_or(0);
                focusables[(idx + 1) % focusables.len()]
            }
            None => focusables[0],
        };
        self.set_focused(Some(next))
    }

    pub fn set_active_slider(&mut self, id: Option<ElementId>) {
        self.active_slider = id;
    }

    pub fn active_slider(&self) -> Option<ElementId> {
        self.active_slider
    }

    pub fn update_slider_from_x(&mut self, id: ElementId, cursor_x: f32) -> Option<f32> {
        let item = self.paint_cache.iter().find(|p| p.id == id)?;
        let track_x = item.x + 8.0;
        let track_w = (item.width - 16.0).max(1.0);
        let ratio = ((cursor_x - track_x) / track_w).clamp(0.0, 1.0);

        let node = self.nodes.get_mut(&id)?;
        let raw = node.min + ratio * (node.max - node.min);
        let stepped = ((raw - node.min) / node.step).round() * node.step + node.min;
        let clamped = stepped.clamp(node.min, node.max);
        if (node.value - clamped).abs() > 0.0001 {
            node.value = clamped;
            self.dirty = true;
            Some(clamped)
        } else {
            None
        }
    }

    pub fn input_insert_text(&mut self, text: &str) -> Option<(ElementId, String)> {
        let id = self.focused?;
        let node = self.nodes.get_mut(&id)?;
        if node.kind != NodeKind::Input {
            return None;
        }
        let mut current = node.text.take().unwrap_or_default();
        let filtered: String = text.chars().filter(|c| !c.is_control()).collect();
        if filtered.is_empty() {
            node.text = Some(current);
            return None;
        }
        current.push_str(&filtered);
        node.caret_pos = current.chars().count();
        node.text = Some(current.clone());
        self.dirty = true;
        Some((id, current))
    }

    pub fn input_backspace(&mut self) -> Option<(ElementId, String)> {
        let id = self.focused?;
        let node = self.nodes.get_mut(&id)?;
        if node.kind != NodeKind::Input {
            return None;
        }
        let mut current = node.text.take().unwrap_or_default();
        if current.pop().is_some() {
            node.caret_pos = current.chars().count();
            node.text = Some(current.clone());
            self.dirty = true;
            Some((id, current))
        } else {
            node.text = Some(current);
            None
        }
    }

    pub fn scroll_at(&mut self, x: f32, y: f32, delta_y: f32) -> bool {
        let target = self
            .paint_cache
            .iter()
            .rev()
            .find(|item| {
                item.kind == NodeKind::Scroll
                    && x >= item.x
                    && x <= item.x + item.width
                    && y >= item.y
                    && y <= item.y + item.height
            })
            .map(|item| (item.id, item.height, item.content_height));

        if let Some((id, view_h, content_h)) = target {
            if let Some(node) = self.nodes.get_mut(&id) {
                let max_scroll = (content_h - view_h).max(0.0);
                let next = (node.scroll_y - delta_y).clamp(0.0, max_scroll);
                if (node.scroll_y - next).abs() > 0.1 {
                    node.scroll_y = next;
                    self.dirty = true;
                    return true;
                }
            }
        }
        false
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
        self.collect_recursive(root_id, 0.0, 0.0, None, &mut items);
        self.paint_cache = items;
        self.dirty = false;
    }

    fn intersect_clip(a: Option<[f32; 4]>, b: [f32; 4]) -> [f32; 4] {
        match a {
            None => b,
            Some(prev) => {
                let x1 = prev[0].max(b[0]);
                let y1 = prev[1].max(b[1]);
                let x2 = (prev[0] + prev[2]).min(b[0] + b[2]);
                let y2 = (prev[1] + prev[3]).min(b[1] + b[3]);
                [x1, y1, (x2 - x1).max(0.0), (y2 - y1).max(0.0)]
            }
        }
    }

    fn collect_recursive(
        &mut self,
        id: ElementId,
        offset_x: f32,
        offset_y: f32,
        clip_rect: Option<[f32; 4]>,
        out: &mut Vec<PaintItem>,
    ) {
        let Some(node_snapshot) = self.nodes.get(&id).cloned() else {
            return;
        };
        let Ok(layout) = self.taffy.layout(node_snapshot.taffy_node) else {
            return;
        };

        if node_snapshot.style.display.as_deref() == Some("none") {
            return;
        }

        let abs_x = offset_x + layout.location.x;
        let abs_y = offset_y + layout.location.y;
        let hovered = self.hovered == Some(id);
        let focused = self.focused == Some(id);

        let padding_x = node_snapshot
            .style
            .padding_x
            .or(node_snapshot.style.padding)
            .unwrap_or(0.0);
        let padding_y = node_snapshot
            .style
            .padding_y
            .or(node_snapshot.style.padding)
            .unwrap_or(0.0);

        let is_clip = node_snapshot.kind == NodeKind::Scroll
            || matches!(
                node_snapshot.style.overflow.as_deref(),
                Some("hidden") | Some("scroll")
            );

        // Estimate scroll content height from children layouts
        let mut content_h = layout.size.height;
        if node_snapshot.kind == NodeKind::Scroll {
            let mut max_bottom = 0.0_f32;
            for &child_id in &node_snapshot.children {
                if let Some(child_node) = self.nodes.get(&child_id) {
                    if let Ok(cl) = self.taffy.layout(child_node.taffy_node) {
                        max_bottom = max_bottom.max(cl.location.y + cl.size.height + padding_y);
                    }
                }
            }
            content_h = max_bottom.max(layout.size.height);
            if let Some(n) = self.nodes.get_mut(&id) {
                n.content_height = content_h;
                let max_scroll = (content_h - layout.size.height).max(0.0);
                n.scroll_y = n.scroll_y.clamp(0.0, max_scroll);
            }
        }

        let scroll_y = self.nodes.get(&id).map(|n| n.scroll_y).unwrap_or(0.0);

        out.push(PaintItem {
            id,
            kind: node_snapshot.kind,
            x: abs_x,
            y: abs_y,
            width: layout.size.width,
            height: layout.size.height,
            clip_rect,
            background: node_snapshot.style.resolved_background(hovered),
            border_color: node_snapshot.style.resolved_border_color(focused),
            border_width: if focused && node_snapshot.kind == NodeKind::Input {
                node_snapshot.style.border_width.unwrap_or(1.0).max(1.5)
            } else {
                node_snapshot.style.border_width.unwrap_or(0.0)
            },
            border_radius: node_snapshot.style.border_radius.unwrap_or(0.0),
            accent_color: node_snapshot.style.resolved_accent_color(),
            text: node_snapshot.text.clone(),
            placeholder: node_snapshot.placeholder.clone(),
            text_color: node_snapshot.style.resolved_text_color(),
            placeholder_color: node_snapshot.style.resolved_placeholder_color(),
            font_size: node_snapshot.style.font_size.unwrap_or(16.0),
            padding_x,
            padding_y,
            center_text: matches!(node_snapshot.kind, NodeKind::Button | NodeKind::Badge)
                || node_snapshot.style.text_align.as_deref() == Some("center"),
            clickable: node_snapshot.clickable,
            focused,
            hovered,
            checked: node_snapshot.checked,
            value: node_snapshot.value,
            min: node_snapshot.min,
            max: node_snapshot.max,
            secure: node_snapshot.secure,
            scroll_y,
            content_height: content_h,
        });

        let child_clip = if is_clip {
            Some(Self::intersect_clip(
                clip_rect,
                [abs_x, abs_y, layout.size.width, layout.size.height],
            ))
        } else {
            clip_rect
        };

        let child_offset_y = if node_snapshot.kind == NodeKind::Scroll {
            abs_y - scroll_y
        } else {
            abs_y
        };

        for &child_id in &node_snapshot.children {
            self.collect_recursive(child_id, abs_x, child_offset_y, child_clip, out);
        }
    }

    pub fn paint_items(&self) -> &[PaintItem] {
        &self.paint_cache
    }

    pub fn hit_test_clickable(&self, x: f32, y: f32) -> Option<ElementId> {
        for item in self.paint_cache.iter().rev() {
            if !item.clickable {
                continue;
            }
            if let Some(clip) = item.clip_rect {
                if x < clip[0] || x > clip[0] + clip[2] || y < clip[1] || y > clip[1] + clip[3] {
                    continue;
                }
            }
            if x >= item.x && x <= item.x + item.width && y >= item.y && y <= item.y + item.height {
                return Some(item.id);
            }
        }
        None
    }
}
