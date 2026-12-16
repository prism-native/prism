use crate::animation::Easing;
use crate::node::{ElementId, NodeKind};
use crate::tree::{UiTree, SELECT_OPTION_HEIGHT};

impl UiTree {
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
        let currently_open = self
            .nodes
            .get(&id)
            .map(|n| n.dropdown_open)
            .unwrap_or(false);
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

    /// Returns all elements under `(x, y)` from front-to-back, respecting scissor clip rects.
    pub fn hit_test_stack(&self, x: f32, y: f32) -> Vec<ElementId> {
        Self::hit_test_stack_in(&self.paint_cache, x, y)
    }

    pub fn hit_test_stack_in(items: &[crate::node::PaintItem], x: f32, y: f32) -> Vec<ElementId> {
        let mut hits = Vec::new();
        for item in items.iter().rev() {
            if let Some([cx, cy, cw, ch]) = item.clip_rect {
                if x < cx || x > cx + cw || y < cy || y > cy + ch {
                    continue;
                }
            }
            if x >= item.x && x <= item.x + item.width && y >= item.y && y <= item.y + item.height {
                hits.push(item.id);
            }
        }
        hits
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

    pub fn set_hovered(&mut self, id: Option<ElementId>) -> bool {
        if self.hovered != id {
            let prev = self.hovered;
            self.hovered = id;
            for changed_id in [prev, id].into_iter().flatten() {
                if let Some(node) = self.nodes.get(&changed_id) {
                    if let Some(ms) = node.style.transition_ms {
                        if ms > 0.0 {
                            let from = node.style.resolved_background(prev == Some(changed_id));
                            let to = node.style.resolved_background(id == Some(changed_id));
                            self.animator.animate_bg_color(
                                changed_id,
                                from,
                                to,
                                ms,
                                Easing::EaseOut,
                            );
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
}
