use std::sync::{Arc, Mutex};

use prism_core::NodeKind;
use prism_js::{JsEngine, SharedState};
use winit::event::{ElementState, KeyEvent, MouseScrollDelta};
use winit::keyboard::{Key, NamedKey};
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

    let (hit_kind, changed) = {
        let mut guard = state.lock().unwrap();
        let hit = guard.tree.hit_test_clickable(lx, ly);
        let changed = guard.tree.set_hovered(hit);
        let kind = hit.and_then(|id| guard.tree.node_kind(id));
        (kind, changed)
    };

    window.set_cursor(match hit_kind {
        Some(NodeKind::Input) => CursorIcon::Text,
        Some(_) => CursorIcon::Pointer,
        None => CursorIcon::Default,
    });

    changed
}

pub fn handle_mouse_left_pressed(
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    lx: f32,
    ly: f32,
) {
    let (hit_id, hit_kind) = {
        let guard = state.lock().unwrap();
        let hit = guard.tree.hit_test_clickable(lx, ly);
        let kind = hit.and_then(|id| guard.tree.node_kind(id));
        (hit, kind)
    };

    {
        let mut guard = state.lock().unwrap();
        if hit_kind == Some(NodeKind::Input) {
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
            NodeKind::Input => {}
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

pub fn handle_keyboard(
    state: &Arc<Mutex<SharedState>>,
    js: &JsEngine,
    event: &KeyEvent,
) -> bool {
    if event.state != ElementState::Pressed {
        return false;
    }

    match &event.logical_key {
        Key::Named(NamedKey::Backspace) => {
            let res = state.lock().unwrap().tree.input_backspace();
            if let Some((id, val)) = res {
                js.dispatch_change_str(id, &val);
                return true;
            }
        }
        Key::Named(NamedKey::Enter) => {
            let focused = {
                let guard = state.lock().unwrap();
                guard.tree.focused().map(|id| (id, guard.tree.get_text(id)))
            };
            if let Some((id, val)) = focused {
                js.dispatch_submit(id, &val);
                return true;
            }
        }
        Key::Named(NamedKey::Tab) => {
            return state.lock().unwrap().tree.focus_next();
        }
        Key::Named(NamedKey::Escape) => {
            return state.lock().unwrap().tree.set_focused(None);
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

    false
}
