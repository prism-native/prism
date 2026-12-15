use taffy::prelude::*;
use taffy::LayoutOutput;

use crate::animation::Easing;
use crate::node::{ElementId, NodeKind, PaintItem, UiNode};
use crate::tree::UiTree;

fn estimate_text_size(text: &str, font_size: f32) -> (f32, f32) {
    let mut max_chars = 0usize;
    let mut lines = 0usize;
    for line in text.split('\n') {
        lines += 1;
        max_chars = max_chars.max(line.chars().count());
    }
    let lines = lines.max(1) as f32;
    let width = if max_chars == 0 {
        0.0
    } else {
        (max_chars as f32 * font_size * 0.60 + 6.0).ceil()
    };
    let height = (lines * font_size * 1.35).ceil();
    (width, height)
}

fn measure_intrinsic(node: &UiNode) -> Size<f32> {
    let font_size = node.style.font_size.unwrap_or(16.0);
    let pad_x = node.style.padding_x.or(node.style.padding).unwrap_or(0.0);
    let pad_y = node.style.padding_y.or(node.style.padding).unwrap_or(0.0);
    let border = node.style.border_width.unwrap_or(0.0);
    let extra_w = (pad_x + border) * 2.0;
    let extra_h = (pad_y + border) * 2.0;
    let text = node.text.as_deref().unwrap_or("");
    match node.kind {
        NodeKind::Button | NodeKind::Badge | NodeKind::Text => {
            let (w, h) = estimate_text_size(text, font_size);
            Size {
                width: w + extra_w,
                height: h + extra_h,
            }
        }
        NodeKind::Checkbox => {
            let (w, h) = estimate_text_size(text, font_size);
            Size {
                width: 24.0 + w + extra_w,
                height: (h + extra_h).max(22.0),
            }
        }
        NodeKind::Switch => {
            let (w, h) = estimate_text_size(text, font_size);
            Size {
                width: 46.0 + w + extra_w,
                height: (h + extra_h).max(24.0),
            }
        }
        _ => Size::ZERO,
    }
}

impl UiTree {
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

        let nodes_ref = &self.nodes;
        let _ = self.taffy.compute_layout_with_measure(
            root_taffy,
            Size {
                width: AvailableSpace::Definite(viewport_width),
                height: AvailableSpace::Definite(viewport_height),
            },
            |inputs, _node_id, node_context, _style| {
                let Some(&elem_id) = node_context.as_deref() else {
                    return LayoutOutput::from_outer_size(Size::ZERO);
                };
                let Some(node) = nodes_ref.get(&elem_id) else {
                    return LayoutOutput::from_outer_size(Size::ZERO);
                };
                let intrinsic = measure_intrinsic(node);
                LayoutOutput::from_outer_size(Size {
                    width: inputs.known_dimensions.width.unwrap_or(intrinsic.width),
                    height: inputs.known_dimensions.height.unwrap_or(intrinsic.height),
                })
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
        let abs_x = base_rect[0]
            + anim
                .translate_x
                .or(node_snapshot.style.translate_x)
                .unwrap_or(0.0);
        let abs_y = base_rect[1]
            + anim
                .translate_y
                .or(node_snapshot.style.translate_y)
                .unwrap_or(0.0);
        let draw_w = base_rect[2];
        let draw_h = base_rect[3];
        let hovered = self.hovered == Some(id);
        let focused = self.focused == Some(id);
        let effective_opacity = anim
            .opacity
            .unwrap_or_else(|| node_snapshot.style.resolved_opacity());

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
                .with_opacity(if anim.opacity.is_some() {
                    effective_opacity
                } else {
                    1.0
                }),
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
}
