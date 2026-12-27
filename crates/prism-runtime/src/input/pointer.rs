use std::sync::{Arc, Mutex};

use prism_core::NodeKind;
use prism_js::{JsEngine, SharedState};
use winit::event::MouseScrollDelta;
use winit::window::{CursorIcon, Window};

pub fn handle_cursor_moved(
    window: &Window,
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    lx: f32,
    ly: f32,
) -> bool {
    let slider_update = {
        let mut guard = state.lock().unwrap();
        if let Some(slider_id) = guard.tree.active_slider() {
            guard
                .tree
                .update_slider_from_x(slider_id, lx)
                .map(|val| (slider_id, val))
        } else {
            None
        }
    };
    if let Some((slider_id, val)) = slider_update {
        js.dispatch_change_num(slider_id, val);
        return true;
    }

    let text_dragged = {
        let mut guard = state.lock().unwrap();
        guard
            .tree
            .active_text_drag()
            .map(|input_id| guard.tree.input_extend_selection_to_point(input_id, lx, ly))
    };
    if let Some(changed) = text_dragged {
        window.set_cursor(CursorIcon::Text);
        return changed;
    }

    let (hit_kind, changed, in_dropdown) = {
        let mut guard = state.lock().unwrap();
        let dropdown_hit = guard.tree.hit_test_dropdown_option(lx, ly).is_some();
        let hit = guard.tree.hit_test_clickable(lx, ly);
        let changed = guard.tree.set_hovered(hit);
        let kind = hit.and_then(|id| guard.tree.node_kind(id));
        (kind, changed, dropdown_hit)
    };

    window.set_cursor(if in_dropdown {
        CursorIcon::Pointer
    } else {
        match hit_kind {
            Some(NodeKind::Input | NodeKind::Textarea) => CursorIcon::Text,
            Some(_) => CursorIcon::Pointer,
            None => CursorIcon::Default,
        }
    });

    changed
}

pub fn handle_mouse_left_pressed(state: &Arc<Mutex<SharedState>>, js: &JsEngine, lx: f32, ly: f32) {
    let dropdown_pick = {
        let mut guard = state.lock().unwrap();
        if let Some((id, idx, label)) = guard.tree.hit_test_dropdown_option(lx, ly) {
            guard.tree.set_selected_index(id, idx);
            guard.tree.close_all_dropdowns();
            Some((id, label))
        } else {
            None
        }
    };
    if let Some((id, label)) = dropdown_pick {
        js.dispatch_change_str(id, &label);
        return;
    }

    let (hit_id, hit_kind) = {
        let guard = state.lock().unwrap();
        let hit = guard.tree.hit_test_clickable(lx, ly);
        let kind = hit.and_then(|id| guard.tree.node_kind(id));
        (hit, kind)
    };

    {
        let mut guard = state.lock().unwrap();
        if hit_kind != Some(NodeKind::Select) {
            guard.tree.close_all_dropdowns();
        }
        if matches!(hit_kind, Some(NodeKind::Input | NodeKind::Textarea)) {
            guard.tree.set_focused(hit_id);
            if let Some(id) = hit_id {
                guard.tree.input_set_caret_from_point(id, lx, ly);
                guard.tree.set_active_text_drag(Some(id));
            }
        } else {
            guard.tree.set_focused(None);
            guard.tree.set_active_text_drag(None);
        }
    }

    if let (Some(id), Some(kind)) = (hit_id, hit_kind) {
        match kind {
            NodeKind::Checkbox | NodeKind::Switch => {
                let toggled = state.lock().unwrap().tree.toggle_checked(id);
                if let Some(checked) = toggled {
                    js.dispatch_change_bool(id, checked);
                }
            }
            NodeKind::Slider => {
                let val = {
                    let mut guard = state.lock().unwrap();
                    guard.tree.set_active_slider(Some(id));
                    guard.tree.update_slider_from_x(id, lx)
                };
                if let Some(v) = val {
                    js.dispatch_change_num(id, v);
                }
            }
            NodeKind::Select => {
                state.lock().unwrap().tree.toggle_dropdown(id);
            }
            NodeKind::Input | NodeKind::Textarea => {}
            _ => {
                js.dispatch_click(id);
            }
        }
    }
}

pub fn handle_mouse_right_pressed(
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    lx: f32,
    ly: f32,
) {
    let hits = state.lock().unwrap().tree.hit_test_stack(lx, ly);
    for id in hits {
        if js.dispatch_context_menu(id, lx, ly) {
            break;
        }
    }
}

pub fn handle_mouse_wheel(
    state: &Arc<Mutex<SharedState>>,
    lx: f32,
    ly: f32,
    delta: MouseScrollDelta,
) -> bool {
    let dy = match delta {
        MouseScrollDelta::LineDelta(_, y) => y * 36.0,
        MouseScrollDelta::PixelDelta(pos) => pos.y as f32,
    };
    state.lock().unwrap().tree.scroll_at(lx, ly, dy)
}
