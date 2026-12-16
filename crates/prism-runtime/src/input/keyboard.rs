use std::sync::{Arc, Mutex};

use prism_core::NodeKind;
use prism_js::{JsEngine, SharedState};
use winit::event::{ElementState, KeyEvent};
use winit::keyboard::{Key, ModifiersState, NamedKey};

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

    if let Some(combo) = format_shortcut_combo(&event.logical_key, modifiers) {
        if js.dispatch_shortcut(&combo) {
            return true;
        }
    }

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
                g.tree
                    .focused()
                    .and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Slider)) = focused {
                let stepped = state.lock().unwrap().tree.step_slider(id, -1.0);
                if let Some(val) = stepped {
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
                g.tree
                    .focused()
                    .and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Slider)) = focused {
                let stepped = state.lock().unwrap().tree.step_slider(id, 1.0);
                if let Some(val) = stepped {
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
                g.tree
                    .focused()
                    .and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Select)) = focused {
                let stepped = state.lock().unwrap().tree.step_select(id, -1);
                if let Some(label) = stepped {
                    js.dispatch_change_str(id, &label);
                    return true;
                }
            }
        }
        Key::Named(NamedKey::ArrowDown) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree
                    .focused()
                    .and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            if let Some((id, NodeKind::Select)) = focused {
                let stepped = state.lock().unwrap().tree.step_select(id, 1);
                if let Some(label) = stepped {
                    js.dispatch_change_str(id, &label);
                    return true;
                }
            }
        }
        Key::Named(NamedKey::Space) => {
            let focused = {
                let g = state.lock().unwrap();
                g.tree
                    .focused()
                    .and_then(|id| g.tree.node_kind(id).map(|k| (id, k)))
            };
            match focused {
                Some((id, NodeKind::Button)) => {
                    js.dispatch_click(id);
                    return true;
                }
                Some((id, NodeKind::Checkbox | NodeKind::Switch)) => {
                    let toggled = state.lock().unwrap().tree.toggle_checked(id);
                    if let Some(checked) = toggled {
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
                        let inserted = state.lock().unwrap().tree.input_insert_text(text.as_str());
                        if let Some((id, val)) = inserted {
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
                        let inserted = state.lock().unwrap().tree.input_insert_newline();
                        if let Some((eid, val)) = inserted {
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
                        let toggled = state.lock().unwrap().tree.toggle_checked(id);
                        if let Some(checked) = toggled {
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
                    let inserted = state.lock().unwrap().tree.input_insert_text(text.as_str());
                    if let Some((id, val)) = inserted {
                        js.dispatch_change_str(id, &val);
                        return true;
                    }
                }
            }
        }
    }

    false
}
