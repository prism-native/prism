use std::sync::{Arc, Mutex};

use prism_core::NodeKind;
use prism_js::{JsEngine, SharedState};
use winit::event::{ElementState, KeyEvent, MouseScrollDelta};
use winit::keyboard::{Key, ModifiersState, NamedKey};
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

pub fn handle_mouse_left_pressed(
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    lx: f32,
    ly: f32,
) {
    // 1. Check floating dropdown overlays first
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

    // 2. Regular hit test
    let (hit_id, hit_kind) = {
        let guard = state.lock().unwrap();
        let hit = guard.tree.hit_test_clickable(lx, ly);
        let kind = hit.and_then(|id| guard.tree.node_kind(id));
        (hit, kind)
    };

    // Update focus and close unrelated dropdowns
    {
        let mut guard = state.lock().unwrap();
        if hit_kind != Some(NodeKind::Select) {
            guard.tree.close_all_dropdowns();
        }
        if matches!(hit_kind, Some(NodeKind::Input | NodeKind::Textarea)) {
            guard.tree.set_focused(hit_id);
        } else {
            guard.tree.set_focused(None);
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

fn format_shortcut_combo(key: &Key, modifiers: ModifiersState) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if modifiers.control_key() || modifiers.super_key() {
        parts.push("ctrl".to_string());
    }
    if modifiers.alt_key() {
        parts.push("alt".to_string());
    }
    if modifiers.shift_key() {
        parts.push("shift".to_string());
    }
    if parts.is_empty() {
        return None;
    }
    match key {
        Key::Character(c) => parts.push(c.to_ascii_lowercase()),
        Key::Named(NamedKey::Enter) => parts.push("enter".to_string()),
        Key::Named(NamedKey::Escape) => parts.push("escape".to_string()),
        _ => return None,
    }
    Some(parts.join("+"))
}

pub fn handle_keyboard(
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    event: &KeyEvent,
    modifiers: ModifiersState,
) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    let ctrl_or_cmd = modifiers.control_key() || modifiers.super_key();
    let shift = modifiers.shift_key();

    // Global registered keyboard shortcuts (e.g. "Ctrl+K", "Ctrl+S")
    if let Some(combo) = format_shortcut_combo(&event.logical_key, modifiers) {
        if js.dispatch_shortcut(&combo) {
            return true;
        }
    }

    // Clipboard & Select All shortcuts
    if ctrl_or_cmd {
        if let Key::Character(c) = &event.logical_key {
            match c.to_ascii_lowercase().as_str() {
                "a" => return state.lock().unwrap().tree.input_select_all(),
                "c" => {
                    if let Some(selected) = state.lock().unwrap().tree.input_selected_text() {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(selected);
                        }
                    }
                    return false;
                }
                "x" => {
                    let cut = state.lock().unwrap().tree.input_cut_selection();
                    if let Some((id, cut_text, remaining)) = cut {
                        if let Ok(mut cb) = arboard::Clipboard::new() {
                            let _ = cb.set_text(cut_text);
                        }
                        js.dispatch_change_str(id, &remaining);
                        return true;
                    }
                    return false;
                }
                "v" => {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        if let Ok(clip) = cb.get_text() {
                            let res = state.lock().unwrap().tree.input_insert_text(&clip);
                            if let Some((id, val)) = res {
                                js.dispatch_change_str(id, &val);
                                return true;
                            }
                        }
                    }
                    return false;
                }
                _ => {}
            }
        }
    }

    match &event.logical_key {
        Key::Named(NamedKey::Backspace) => {
            let res = state.lock().unwrap().tree.input_backspace();
            if let Some((id, val)) = res {
                js.dispatch_change_str(id, &val);
                return true;
            }
        }
        Key::Named(NamedKey::Delete) => {
            let res = state.lock().unwrap().tree.input_delete();
            if let Some((id, val)) = res {
                js.dispatch_change_str(id, &val);
                return true;
            }
        }
        Key::Named(NamedKey::ArrowLeft) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree.focused().and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Slider)) = focused {
                if let Some(val) = state.lock().unwrap().tree.step_slider(id, -1.0) {
                    js.dispatch_change_num(id, val);
                    return true;
                }
                return false;
            }
            return state.lock().unwrap().tree.input_move_caret(-1, shift);
        }
        Key::Named(NamedKey::ArrowRight) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree.focused().and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Slider)) = focused {
                if let Some(val) = state.lock().unwrap().tree.step_slider(id, 1.0) {
                    js.dispatch_change_num(id, val);
                    return true;
                }
                return false;
            }
            return state.lock().unwrap().tree.input_move_caret(1, shift);
        }
        Key::Named(NamedKey::ArrowUp) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree.focused().and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Select)) = focused {
                if let Some(label) = state.lock().unwrap().tree.step_select(id, -1) {
                    js.dispatch_change_str(id, &label);
                    return true;
                }
            }
        }
        Key::Named(NamedKey::ArrowDown) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree.focused().and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Select)) = focused {
                if let Some(label) = state.lock().unwrap().tree.step_select(id, 1) {
                    js.dispatch_change_str(id, &label);
                    return true;
                }
            }
        }
        Key::Named(NamedKey::Space) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree.focused().and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            match focused {
                Some((id, NodeKind::Button)) => {
                    js.dispatch_click(id);
                    return true;
                }
                Some((id, NodeKind::Checkbox | NodeKind::Switch)) => {
                    if let Some(checked) = state.lock().unwrap().tree.toggle_checked(id) {
                        js.dispatch_change_bool(id, checked);
                        return true;
                    }
                }
                Some((id, NodeKind::Select)) => {
                    state.lock().unwrap().tree.toggle_dropdown(id);
                    return true;
                }
                _ => {
                    if let Some(text) = &event.text {
                        let res = state.lock().unwrap().tree.input_insert_text(text.as_str());
                        if let Some((id, val)) = res {
                            js.dispatch_change_str(id, &val);
                            return true;
                        }
                    }
                }
            }
        }
        Key::Named(NamedKey::Home) => {
            return state.lock().unwrap().tree.input_move_home_end(false, shift);
        }
        Key::Named(NamedKey::End) => {
            return state.lock().unwrap().tree.input_move_home_end(true, shift);
        }
        Key::Named(NamedKey::Enter) => {
            let focused_kind = {
                let guard = state.lock().unwrap();
                guard
                    .tree
                    .focused()
                    .and_then(|id| guard.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, kind)) = focused_kind {
                match kind {
                    NodeKind::Textarea => {
                        let res = state.lock().unwrap().tree.input_insert_newline();
                        if let Some((eid, val)) = res {
                            js.dispatch_change_str(eid, &val);
                            return true;
                        }
                    }
                    NodeKind::Input => {
                        let val = state.lock().unwrap().tree.get_text(id);
                        js.dispatch_submit(id, &val);
                        return true;
                    }
                    NodeKind::Button => {
                        js.dispatch_click(id);
                        return true;
                    }
                    NodeKind::Checkbox | NodeKind::Switch => {
                        if let Some(checked) = state.lock().unwrap().tree.toggle_checked(id) {
                            js.dispatch_change_bool(id, checked);
                            return true;
                        }
                    }
                    NodeKind::Select => {
                        state.lock().unwrap().tree.toggle_dropdown(id);
                        return true;
                    }
                    _ => {}
                }
            }
        }
        Key::Named(NamedKey::Tab) => {
            let mut guard = state.lock().unwrap();
            return if shift {
                guard.tree.focus_prev()
            } else {
                guard.tree.focus_next()
            };
        }
        Key::Named(NamedKey::Escape) => {
            let mut guard = state.lock().unwrap();
            let a = guard.tree.close_all_dropdowns();
            let b = guard.tree.set_focused(None);
            return a || b;
        }
        _ => {
            if !ctrl_or_cmd {
                if let Some(text) = &event.text {
                    let res = state.lock().unwrap().tree.input_insert_text(text.as_str());
                    if let Some((id, val)) = res {
                        js.dispatch_change_str(id, &val);
                        return true;
                    }
                }
            }
        }
    }

    false
}
