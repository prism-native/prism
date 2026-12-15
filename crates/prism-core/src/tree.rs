use std::collections::HashMap;
use taffy::prelude::*;

use crate::animation::{AnimProp, Animator, Easing};
use crate::node::{ElementId, NodeKind, PaintItem, UiNode};
use crate::style::NodeStyle;

pub const SELECT_OPTION_HEIGHT: f32 = 34.0;

pub struct UiTree {
    next_id: ElementId,
    root: Option<ElementId>,
    nodes: HashMap<ElementId, UiNode>,
    taffy: TaffyTree<()>,
    hovered: Option<ElementId>,
    focused: Option<ElementId>,
    focused_via_keyboard: bool,
    active_slider: Option<ElementId>,
    animator: Animator,
    prev_layout_bounds: HashMap<ElementId, [f32; 4]>,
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
            .new_leaf(style.to_taffy_style())
            .expect("taffy new_leaf failed");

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
                options: Vec::new(),
                selected_index: 0,
                dropdown_open: false,
                aria_label: None,
                role: None,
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
            node.selection_anchor = None;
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

    pub fn step_slider(&mut self, id: ElementId, direction: f32) -> Option<f32> {
        let node = self.nodes.get_mut(&id)?;
        if node.kind != NodeKind::Slider {
            return None;
        }
        let next = (node.value + node.step * direction).clamp(node.min, node.max);
        if (next - node.value).abs() > 0.0001 {
            node.value = next;
            self.dirty = true;
            Some(next)
        } else {
            None
        }
    }

    pub fn step_select(&mut self, id: ElementId, delta: isize) -> Option<String> {
        let node = self.nodes.get_mut(&id)?;
        if node.kind != NodeKind::Select || node.options.is_empty() {
            return None;
        }
        let len = node.options.len() as isize;
        let next = (node.selected_index as isize + delta).rem_euclid(len) as usize;
        if next != node.selected_index {
            node.selected_index = next;
            self.dirty = true;
            return node.options.get(next).cloned();
        }
        None
    }

    pub fn set_options(&mut self, id: ElementId, options: Vec<String>) {
        if let Some(node) = self.nodes.get_mut(&id) {
            node.options = options;
            if node.selected_index >= node.options.len() {
                node.selected_index = 0;
            }
            self.dirty = true;
        }
    }

    pub fn set_selected_index(&mut self, id: ElementId, index: usize) {
        if let Some(node) = self.nodes.get_mut(&id) {
            if index < node.options.len() {
                node.selected_index = index;
                self.dirty = true;
            }
        }
    }

    pub fn toggle_dropdown(&mut self, id: ElementId) {
        let currently_open = self.nodes.get(&id).map(|n| n.dropdown_open).unwrap_or(false);
        self.close_all_dropdowns();
        if let Some(node) = self.nodes.get_mut(&id) {
            node.dropdown_open = !currently_open;
            self.dirty = true;
        }
    }

    pub fn close_all_dropdowns(&mut self) -> bool {
        let mut closed_any = false;
        for node in self.nodes.values_mut() {
            if node.dropdown_open {
                node.dropdown_open = false;
                closed_any = true;
            }
        }
        if closed_any {
            self.dirty = true;
        }
        closed_any
    }

    pub fn hit_test_dropdown_option(&self, x: f32, y: f32) -> Option<(ElementId, usize, String)> {
        for item in self.paint_cache.iter().rev() {
            if item.kind != NodeKind::Select || !item.dropdown_open || item.options.is_empty() {
                continue;
            }
            let menu_y = item.y + item.height + 4.0;
            let menu_h = item.options.len() as f32 * SELECT_OPTION_HEIGHT;
            if x >= item.x && x <= item.x + item.width && y >= menu_y && y <= menu_y + menu_h {
                let idx = ((y - menu_y) / SELECT_OPTION_HEIGHT) as usize;
                if let Some(label) = item.options.get(idx) {
                    return Some((item.id, idx, label.clone()));
                }
            }
        }
        None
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
            let prev = self.hovered;
            self.hovered = id;
            // Smooth hover background transition if transitionMs is set
            for changed_id in [prev, id].into_iter().flatten() {
                if let Some(node) = self.nodes.get(&changed_id) {
                    if let Some(ms) = node.style.transition_ms {
                        if ms > 0.0 {
                            let from = node.style.resolved_background(prev == Some(changed_id));
                            let to = node.style.resolved_background(id == Some(changed_id));
                            self.animator.animate_bg_color(changed_id, from, to, ms, Easing::EaseOut);
                        }
                    }
                }
            }
            self.dirty = true;
            true
        } else {
            false
        }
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
            self.animator
                .animate_scalar(id, AnimProp::TranslateX, default_from, tx, duration_ms, easing);
        }
        if let Some(ty) = translate_y {
            let default_from = node.style.translate_y.unwrap_or(0.0);
            self.animator
                .animate_scalar(id, AnimProp::TranslateY, default_from, ty, duration_ms, easing);
        }
        if let Some(op) = opacity {
            let default_from = node.style.resolved_opacity();
            self.animator
                .animate_scalar(id, AnimProp::Opacity, default_from, op.clamp(0.0, 1.0), duration_ms, easing);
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

    pub fn set_focused(&mut self, id: Option<ElementId>) -> bool {
        self.set_focused_mode(id, false)
    }

    pub fn set_focused_mode(&mut self, id: Option<ElementId>, via_keyboard: bool) -> bool {
        let valid_id = id.filter(|i| self.nodes.get(i).map(|n| n.focusable).unwrap_or(false));
        if self.focused != valid_id || self.focused_via_keyboard != via_keyboard {
            if let Some(prev) = self.focused {
                if let Some(n) = self.nodes.get_mut(&prev) {
                    n.selection_anchor = None;
                }
            }
            self.focused = valid_id;
            self.focused_via_keyboard = valid_id.is_some() && via_keyboard;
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
        self.focus_step(1)
    }

    pub fn focus_prev(&mut self) -> bool {
        self.focus_step(-1)
    }

    fn focus_step(&mut self, delta: isize) -> bool {
        let focusables: Vec<ElementId> = self
            .paint_cache
            .iter()
            .filter(|p| p.kind.is_focusable())
            .map(|p| p.id)
            .collect();
        if focusables.is_empty() {
            return false;
        }
        let len = focusables.len() as isize;
        let next = match self.focused {
            Some(curr) => {
                let idx = focusables.iter().position(|&id| id == curr).unwrap_or(0) as isize;
                focusables[(idx + delta).rem_euclid(len) as usize]
            }
            None => {
                if delta >= 0 {
                    focusables[0]
                } else {
                    focusables[focusables.len() - 1]
                }
            }
        };
        self.set_focused_mode(Some(next), true)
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

    // ---- Rich Text Editing (Input & Textarea) ----

    fn char_to_byte(s: &str, char_idx: usize) -> usize {
        s.char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(s.len())
    }

    fn selection_bounds(node: &UiNode) -> Option<(usize, usize)> {
        let anchor = node.selection_anchor?;
        if anchor == node.caret_pos {
            None
        } else {
            Some((anchor.min(node.caret_pos), anchor.max(node.caret_pos)))
        }
    }

    fn delete_selection_in(node: &mut UiNode, text: &mut String) -> bool {
        if let Some((start, end)) = Self::selection_bounds(node) {
            let b_start = Self::char_to_byte(text, start);
            let b_end = Self::char_to_byte(text, end);
            text.replace_range(b_start..b_end, "");
            node.caret_pos = start;
            node.selection_anchor = None;
            true
        } else {
            false
        }
    }

    pub fn input_insert_text(&mut self, text: &str) -> Option<(ElementId, String)> {
        let id = self.focused?;
        let node = self.nodes.get_mut(&id)?;
        if !node.kind.is_text_editable() {
            return None;
        }
        let allow_newline = node.kind == NodeKind::Textarea;
        let filtered: String = text
            .chars()
            .filter(|&c| !c.is_control() || (allow_newline && c == '\n'))
            .collect();
        if filtered.is_empty() {
            return None;
        }
        let mut current = node.text.take().unwrap_or_default();
        Self::delete_selection_in(node, &mut current);
        let len = current.chars().count();
        node.caret_pos = node.caret_pos.min(len);
        let byte_idx = Self::char_to_byte(&current, node.caret_pos);
        current.insert_str(byte_idx, &filtered);
        node.caret_pos += filtered.chars().count();
        node.selection_anchor = None;
        node.text = Some(current.clone());
        self.dirty = true;
        Some((id, current))
    }

    pub fn input_insert_newline(&mut self) -> Option<(ElementId, String)> {
        self.input_insert_text("\n")
    }

    pub fn input_backspace(&mut self) -> Option<(ElementId, String)> {
        let id = self.focused?;
        let node = self.nodes.get_mut(&id)?;
        if !node.kind.is_text_editable() {
            return None;
        }
        let mut current = node.text.take().unwrap_or_default();
        let changed = if Self::delete_selection_in(node, &mut current) {
            true
        } else if node.caret_pos > 0 {
            let len = current.chars().count();
            node.caret_pos = node.caret_pos.min(len);
            let b_start = Self::char_to_byte(&current, node.caret_pos - 1);
            let b_end = Self::char_to_byte(&current, node.caret_pos);
            current.replace_range(b_start..b_end, "");
            node.caret_pos -= 1;
            true
        } else {
            false
        };
        node.text = Some(current.clone());
        if changed {
            self.dirty = true;
            Some((id, current))
        } else {
            None
        }
    }

    pub fn input_delete(&mut self) -> Option<(ElementId, String)> {
        let id = self.focused?;
        let node = self.nodes.get_mut(&id)?;
        if !node.kind.is_text_editable() {
            return None;
        }
        let mut current = node.text.take().unwrap_or_default();
        let len = current.chars().count();
        let changed = if Self::delete_selection_in(node, &mut current) {
            true
        } else if node.caret_pos < len {
            let b_start = Self::char_to_byte(&current, node.caret_pos);
            let b_end = Self::char_to_byte(&current, node.caret_pos + 1);
            current.replace_range(b_start..b_end, "");
            true
        } else {
            false
        };
        node.text = Some(current.clone());
        if changed {
            self.dirty = true;
            Some((id, current))
        } else {
            None
        }
    }

    pub fn input_move_caret(&mut self, delta: isize, extend_selection: bool) -> bool {
        let Some(id) = self.focused else { return false };
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        if !node.kind.is_text_editable() {
            return false;
        }
        let len = node.text.as_deref().map(|s| s.chars().count()).unwrap_or(0);
        if extend_selection {
            if node.selection_anchor.is_none() {
                node.selection_anchor = Some(node.caret_pos);
            }
        } else {
            node.selection_anchor = None;
        }
        let next = (node.caret_pos as isize + delta).clamp(0, len as isize) as usize;
        node.caret_pos = next;
        self.dirty = true;
        true
    }

    pub fn input_move_home_end(&mut self, to_end: bool, extend_selection: bool) -> bool {
        let Some(id) = self.focused else { return false };
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        if !node.kind.is_text_editable() {
            return false;
        }
        let len = node.text.as_deref().map(|s| s.chars().count()).unwrap_or(0);
        if extend_selection {
            if node.selection_anchor.is_none() {
                node.selection_anchor = Some(node.caret_pos);
            }
        } else {
            node.selection_anchor = None;
        }
        node.caret_pos = if to_end { len } else { 0 };
        self.dirty = true;
        true
    }

    pub fn input_select_all(&mut self) -> bool {
        let Some(id) = self.focused else { return false };
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        if !node.kind.is_text_editable() {
            return false;
        }
        let len = node.text.as_deref().map(|s| s.chars().count()).unwrap_or(0);
        node.selection_anchor = Some(0);
        node.caret_pos = len;
        self.dirty = true;
        true
    }

    pub fn input_selected_text(&self) -> Option<String> {
        let id = self.focused?;
        let node = self.nodes.get(&id)?;
        if !node.kind.is_text_editable() || node.secure {
            return None;
        }
        let text = node.text.as_deref()?;
        let (start, end) = Self::selection_bounds(node)?;
        let b_start = Self::char_to_byte(text, start);
        let b_end = Self::char_to_byte(text, end);
        Some(text[b_start..b_end].to_string())
    }

    pub fn input_cut_selection(&mut self) -> Option<(ElementId, String, String)> {
        let selected = self.input_selected_text()?;
        let (id, remaining) = self.input_backspace()?;
        Some((id, selected, remaining))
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

    pub fn root(&self) -> Option<ElementId> {
        self.root
    }

    pub fn compute_layout(&mut self, viewport_width: f32, viewport_height: f32) {
        let Some(root_id) = self.root else {
            self.paint_cache.clear();
            self.dirty = false;
            return;
        };
        self.paint_cache = self.compute_layout_for(root_id, viewport_width, viewport_height);
        self.dirty = false;
    }

    pub fn compute_layout_for(
        &mut self,
        root_id: ElementId,
        viewport_width: f32,
        viewport_height: f32,
    ) -> Vec<PaintItem> {
        let Some(root_taffy) = self.nodes.get(&root_id).map(|n| n.taffy_node) else {
            return Vec::new();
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
        items
    }

    pub fn get_computed_rect(&self, id: ElementId) -> Option<[f32; 4]> {
        self.paint_cache
            .iter()
            .find(|p| p.id == id)
            .map(|p| [p.x, p.y, p.width, p.height])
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

        let target_x = offset_x + layout.location.x;
        let target_y = offset_y + layout.location.y;
        let target_rect = [target_x, target_y, layout.size.width, layout.size.height];

        if let Some(ms) = node_snapshot.style.layout_transition_ms {
            if ms > 0.0 {
                if let Some(&prev) = self.prev_layout_bounds.get(&id) {
                    if (prev[0] - target_rect[0]).abs() > 0.5
                        || (prev[1] - target_rect[1]).abs() > 0.5
                        || (prev[2] - target_rect[2]).abs() > 0.5
                        || (prev[3] - target_rect[3]).abs() > 0.5
                    {
                        self.animator
                            .animate_rect(id, prev, target_rect, ms, Easing::EaseOut);
                    }
                }
            }
        }
        self.prev_layout_bounds.insert(id, target_rect);

        let anim = self.animator.values_for(id);
        let base_rect = anim.rect.unwrap_or(target_rect);
        let abs_x = base_rect[0] + anim.translate_x.or(node_snapshot.style.translate_x).unwrap_or(0.0);
        let abs_y = base_rect[1] + anim.translate_y.or(node_snapshot.style.translate_y).unwrap_or(0.0);
        let draw_w = base_rect[2];
        let draw_h = base_rect[3];
        let hovered = self.hovered == Some(id);
        let focused = self.focused == Some(id);
        let effective_opacity = anim.opacity.unwrap_or_else(|| node_snapshot.style.resolved_opacity());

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
        let selection_range = Self::selection_bounds(&node_snapshot);

        out.push(PaintItem {
            id,
            kind: node_snapshot.kind,
            x: abs_x,
            y: abs_y,
            width: draw_w,
            height: draw_h,
            clip_rect,
            background: anim
                .background
                .unwrap_or_else(|| node_snapshot.style.resolved_background(hovered))
                .with_opacity(if anim.opacity.is_some() { effective_opacity } else { 1.0 }),
            gradient_to: node_snapshot.style.resolved_gradient_to(),
            border_color: node_snapshot.style.resolved_border_color(focused),
            border_width: if focused && node_snapshot.kind.is_text_editable() {
                node_snapshot.style.border_width.unwrap_or(1.0).max(1.5)
            } else {
                node_snapshot.style.border_width.unwrap_or(0.0)
            },
            border_radius: node_snapshot.style.border_radius.unwrap_or(0.0),
            shadow_color: node_snapshot.style.resolved_shadow_color(),
            shadow_blur: node_snapshot.style.shadow_blur.unwrap_or(0.0),
            shadow_offset_y: node_snapshot.style.shadow_offset_y.unwrap_or(4.0),
            opacity: effective_opacity,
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
            keyboard_focused: focused && self.focused_via_keyboard,
            hovered,
            checked: node_snapshot.checked,
            value: node_snapshot.value,
            min: node_snapshot.min,
            max: node_snapshot.max,
            secure: node_snapshot.secure,
            caret_pos: node_snapshot.caret_pos,
            selection_range,
            scroll_y,
            content_height: content_h,
            image_src: node_snapshot.image_src.clone(),
            object_fit: node_snapshot
                .style
                .object_fit
                .clone()
                .unwrap_or_else(|| "cover".to_string()),
            options: node_snapshot.options.clone(),
            selected_index: node_snapshot.selected_index,
            dropdown_open: node_snapshot.dropdown_open,
            aria_label: node_snapshot.aria_label.clone(),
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
        Self::hit_test_clickable_in(&self.paint_cache, x, y)
    }

    pub fn hit_test_clickable_in(items: &[PaintItem], x: f32, y: f32) -> Option<ElementId> {
        for item in items.iter().rev() {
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
