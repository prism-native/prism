use crate::node::{ElementId, NodeKind, UiNode};
use crate::tree::UiTree;

impl UiTree {
    pub(crate) fn selection_bounds(node: &UiNode) -> Option<(usize, usize)> {
        let anchor = node.selection_anchor?;
        if anchor == node.caret_pos {
            None
        } else {
            Some((anchor.min(node.caret_pos), anchor.max(node.caret_pos)))
        }
    }

    fn char_to_byte(s: &str, char_idx: usize) -> usize {
        s.char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(s.len())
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

    fn caret_index_from_point(&self, id: ElementId, lx: f32, ly: f32) -> Option<usize> {
        let item = self.paint_cache.iter().find(|p| p.id == id)?;
        let node = self.nodes.get(&id)?;
        if !node.kind.is_text_editable() {
            return None;
        }
        let text = node.text.as_deref().unwrap_or("");
        let pad_x = item.padding_x.max(10.0);
        let char_w = (item.font_size * 0.54).max(4.0);
        let rel_x = (lx - (item.x + pad_x)).max(0.0);
        let target_col = (rel_x / char_w).round() as usize;

        let new_caret = if node.kind == NodeKind::Textarea {
            let pad_y = item.padding_y.max(8.0);
            let line_h = (item.font_size * 1.35).max(12.0);
            let target_line = ((ly - (item.y + pad_y)).max(0.0) / line_h).floor() as usize;
            let lines: Vec<&str> = text.split('\n').collect();
            let line_idx = target_line.min(lines.len().saturating_sub(1));
            let mut offset = 0usize;
            for l in &lines[..line_idx] {
                offset += l.chars().count() + 1;
            }
            let line_len = lines.get(line_idx).map(|l| l.chars().count()).unwrap_or(0);
            offset + target_col.min(line_len)
        } else {
            target_col.min(text.chars().count())
        };
        Some(new_caret)
    }

    /// Positions the caret inside a clicked `Input` or `Textarea` based on logical pointer coordinates.
    pub fn input_set_caret_from_point(&mut self, id: ElementId, lx: f32, ly: f32) -> bool {
        let Some(new_caret) = self.caret_index_from_point(id, lx, ly) else {
            return false;
        };
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        node.caret_pos = new_caret;
        node.selection_anchor = None;
        self.dirty = true;
        true
    }

    /// Extends the text selection from its anchor (or current caret) to the pointer position.
    pub fn input_extend_selection_to_point(&mut self, id: ElementId, lx: f32, ly: f32) -> bool {
        let Some(new_caret) = self.caret_index_from_point(id, lx, ly) else {
            return false;
        };
        let Some(node) = self.nodes.get_mut(&id) else {
            return false;
        };
        let anchor = node.selection_anchor.unwrap_or(node.caret_pos);
        if node.caret_pos == new_caret && node.selection_anchor == Some(anchor) {
            return false;
        }
        node.selection_anchor = Some(anchor);
        node.caret_pos = new_caret;
        self.dirty = true;
        true
    }
}
