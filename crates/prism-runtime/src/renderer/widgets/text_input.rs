use glyphon::{Color as GlyphonColor, FontSystem, TextBounds};
use prism_core::{Color, NodeKind, PaintItem};

use crate::renderer::quad::ClippedQuad;

use super::{intersect_text_bounds, measure_line_width, shape_text, SceneData, ShapedText};

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_text_editor(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    font_system: &mut FontSystem,
    scene: &mut SceneData,
) {
    let raw_text = item.text.as_deref().unwrap_or("");
    let is_empty = raw_text.is_empty();
    let is_multiline = item.kind == NodeKind::Textarea;

    let display_text = if is_empty {
        item.placeholder.clone().unwrap_or_default()
    } else if item.secure && !is_multiline {
        "•".repeat(raw_text.chars().count())
    } else {
        raw_text.to_string()
    };

    let font_size = item.font_size * scale;
    let line_height = font_size * 1.35;
    let pad_x = item.padding_x * scale;
    let pad_y = item.padding_y * scale;
    let inner_w = (w - pad_x * 2.0).max(1.0);
    let inner_h = if is_multiline {
        (h - pad_y * 2.0).max(line_height)
    } else {
        line_height
    };
    let text_top = if is_multiline {
        y + pad_y
    } else {
        y + (h - line_height) * 0.5
    };

    if item.focused && !is_empty {
        if let Some((sel_start, sel_end)) = item.selection_range {
            if !is_multiline {
                let chars: Vec<char> = display_text.chars().collect();
                let before: String = chars[..sel_start.min(chars.len())].iter().collect();
                let selected: String = chars[sel_start.min(chars.len())..sel_end.min(chars.len())]
                    .iter()
                    .collect();
                let x0 =
                    x + pad_x + measure_line_width(font_system, &before, font_size, line_height);
                let sw = measure_line_width(font_system, &selected, font_size, line_height);
                ClippedQuad::push_if_visible(
                    &mut scene.quads,
                    scissor,
                    [x0, text_top, sw.min(x + w - pad_x - x0), line_height],
                    Color::from_hex("#2563eb66").unwrap(),
                    Color::TRANSPARENT,
                    3.0 * scale,
                    0.0,
                );
            } else {
                ClippedQuad::push_if_visible(
                    &mut scene.quads,
                    scissor,
                    [x + pad_x, text_top, inner_w, line_height],
                    Color::from_hex("#2563eb44").unwrap(),
                    Color::TRANSPARENT,
                    3.0 * scale,
                    0.0,
                );
            }
        }
    }

    if item.focused {
        let chars: Vec<char> = if is_empty {
            Vec::new()
        } else {
            display_text.chars().collect()
        };
        let clamped_caret = item.caret_pos.min(chars.len());
        let prefix: String = chars[..clamped_caret].iter().collect();

        let (caret_x, caret_y) = if is_multiline {
            let line_idx = prefix.matches('\n').count();
            let last_line = prefix.rsplit('\n').next().unwrap_or("");
            let lw = measure_line_width(font_system, last_line, font_size, line_height);
            (
                (x + pad_x + lw + 1.0 * scale).min(x + w - pad_x),
                text_top + line_idx as f32 * line_height,
            )
        } else {
            let lw = measure_line_width(font_system, &prefix, font_size, line_height);
            ((x + pad_x + lw + 1.0 * scale).min(x + w - pad_x), text_top)
        };

        if caret_y + font_size <= y + h {
            ClippedQuad::push_if_visible(
                &mut scene.quads,
                scissor,
                [
                    caret_x,
                    caret_y + (line_height - font_size * 1.1) * 0.5,
                    2.0 * scale,
                    font_size * 1.1,
                ],
                Color::from_hex("#38bdf8").unwrap(),
                Color::TRANSPARENT,
                1.0,
                0.0,
            );
        }
    }

    if !display_text.is_empty() {
        let buffer = shape_text(
            font_system,
            &display_text,
            font_size,
            line_height,
            inner_w,
            inner_h,
        );
        let color = if is_empty {
            item.placeholder_color
        } else {
            item.text_color
        };
        let [r, g, b, a] = color.to_rgba_u8();
        scene.texts.push(ShapedText {
            buffer,
            left: x + pad_x,
            top: text_top,
            bounds: intersect_text_bounds(
                TextBounds {
                    left: (x + pad_x * 0.5) as i32,
                    top: y as i32,
                    right: (x + w - pad_x * 0.5) as i32,
                    bottom: (y + h) as i32,
                },
                scissor,
            ),
            color: GlyphonColor::rgba(r, g, b, a),
        });
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_generic_text(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    font_system: &mut FontSystem,
    texts: &mut Vec<ShapedText>,
) {
    let Some(text) = &item.text else {
        return;
    };
    let font_size = item.font_size * scale;
    let line_height = font_size * 1.35;
    let pad_x = item.padding_x * scale;
    let pad_y = item.padding_y * scale;
    let buffer = shape_text(
        font_system,
        text,
        font_size,
        line_height,
        w - pad_x * 2.0,
        h - pad_y * 2.0,
    );

    let (left, top) = if item.center_text {
        let measured_w = buffer
            .layout_runs()
            .map(|r| r.line_w)
            .fold(0.0_f32, f32::max);
        (
            x + ((w - measured_w) * 0.5).max(pad_x),
            y + ((h - line_height) * 0.5).max(0.0),
        )
    } else {
        (x + pad_x, y + pad_y)
    };

    let [r, g, b, a] = item.text_color.to_rgba_u8();
    texts.push(ShapedText {
        buffer,
        left,
        top,
        bounds: intersect_text_bounds(
            TextBounds {
                left: x as i32,
                top: y as i32,
                right: (x + w) as i32,
                bottom: (y + h) as i32,
            },
            scissor,
        ),
        color: GlyphonColor::rgba(r, g, b, a),
    });
}
