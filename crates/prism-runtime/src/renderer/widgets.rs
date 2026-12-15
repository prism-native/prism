use glyphon::{Attrs, Buffer, Color as GlyphonColor, Family, FontSystem, Metrics, Shaping, TextBounds};
use prism_core::{Color, NodeKind, PaintItem};

use crate::renderer::quad::ClippedQuad;

pub struct ShapedText {
    pub buffer: Buffer,
    pub left: f32,
    pub top: f32,
    pub bounds: TextBounds,
    pub color: GlyphonColor,
}

pub fn build_scene(
    items: &[PaintItem],
    scale: f32,
    viewport_w: u32,
    viewport_h: u32,
    font_system: &mut FontSystem,
) -> (Vec<ClippedQuad>, Vec<ShapedText>) {
    let mut quads = Vec::with_capacity(items.len() * 2);
    let mut texts = Vec::new();

    for item in items {
        let x = item.x * scale;
        let y = item.y * scale;
        let w = item.width * scale;
        let h = item.height * scale;
        let scissor = resolve_scissor(item.clip_rect, scale, viewport_w, viewport_h);
        if scissor[2] == 0 || scissor[3] == 0 {
            continue;
        }

        if item.background.a > 0.0 || (item.border_width > 0.0 && item.border_color.a > 0.0) {
            ClippedQuad::push_if_visible(
                &mut quads,
                scissor,
                [x, y, w, h],
                item.background,
                item.border_color,
                item.border_radius * scale,
                item.border_width * scale,
            );
        }

        match item.kind {
            NodeKind::Checkbox => emit_checkbox(item, x, y, w, h, scale, scissor, font_system, &mut quads, &mut texts),
            NodeKind::Switch => emit_switch(item, x, y, w, h, scale, scissor, font_system, &mut quads, &mut texts),
            NodeKind::Slider => emit_slider(item, x, y, w, h, scale, scissor, &mut quads),
            NodeKind::Progress => emit_progress(item, x, y, w, h, scale, scissor, &mut quads),
            NodeKind::Input => emit_input(item, x, y, w, h, scale, scissor, font_system, &mut quads, &mut texts),
            NodeKind::Scroll => emit_scrollbar(item, x, y, w, h, scale, scissor, &mut quads),
            _ => emit_generic_text(item, x, y, w, h, scale, scissor, font_system, &mut texts),
        }
    }

    (quads, texts)
}

fn resolve_scissor(clip_rect: Option<[f32; 4]>, scale: f32, max_w: u32, max_h: u32) -> [u32; 4] {
    match clip_rect {
        None => [0, 0, max_w, max_h],
        Some(c) => {
            let x = ((c[0] * scale).floor().max(0.0) as u32).min(max_w);
            let y = ((c[1] * scale).floor().max(0.0) as u32).min(max_h);
            let r = (((c[0] + c[2]) * scale).ceil().max(0.0) as u32).min(max_w);
            let b = (((c[1] + c[3]) * scale).ceil().max(0.0) as u32).min(max_h);
            [x, y, r.saturating_sub(x), b.saturating_sub(y)]
        }
    }
}

fn intersect_text_bounds(bounds: TextBounds, scissor: [u32; 4]) -> TextBounds {
    TextBounds {
        left: bounds.left.max(scissor[0] as i32),
        top: bounds.top.max(scissor[1] as i32),
        right: bounds.right.min((scissor[0] + scissor[2]) as i32),
        bottom: bounds.bottom.min((scissor[1] + scissor[3]) as i32),
    }
}

fn shape_single_line(
    font_system: &mut FontSystem,
    text: &str,
    font_size: f32,
    line_height: f32,
    width: f32,
    height: f32,
) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(font_size, line_height));
    buffer.set_size(font_system, Some(width.max(1.0)), Some(height.max(line_height)));
    buffer.set_text(
        font_system,
        text,
        Attrs::new().family(Family::SansSerif),
        Shaping::Advanced,
    );
    buffer.shape_until_scroll(font_system, false);
    buffer
}

fn emit_checkbox(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    font_system: &mut FontSystem,
    quads: &mut Vec<ClippedQuad>,
    texts: &mut Vec<ShapedText>,
) {
    let box_sz = 18.0 * scale;
    let by = y + (h - box_sz) * 0.5;
    let fill = if item.checked {
        item.accent_color
    } else {
        Color::from_hex("#0f172a").unwrap()
    };
    let border = if item.checked {
        item.accent_color
    } else {
        Color::from_hex("#475569").unwrap()
    };

    ClippedQuad::push_if_visible(quads, scissor, [x, by, box_sz, box_sz], fill, border, 5.0 * scale, 1.5 * scale);

    if item.checked {
        let inner = 8.0 * scale;
        ClippedQuad::push_if_visible(
            quads,
            scissor,
            [x + (box_sz - inner) * 0.5, by + (box_sz - inner) * 0.5, inner, inner],
            Color::WHITE,
            Color::TRANSPARENT,
            2.0 * scale,
            0.0,
        );
    }

    if let Some(label) = &item.text {
        let font_size = item.font_size * scale;
        let line_height = font_size * 1.3;
        let label_x = x + box_sz + 10.0 * scale;
        let buffer = shape_single_line(font_system, label, font_size, line_height, x + w - label_x, line_height);
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        texts.push(ShapedText {
            buffer,
            left: label_x,
            top: y + (h - line_height) * 0.5,
            bounds: intersect_text_bounds(
                TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
                scissor,
            ),
            color: GlyphonColor::rgba(r, g, b, a),
        });
    }
}

fn emit_switch(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    font_system: &mut FontSystem,
    quads: &mut Vec<ClippedQuad>,
    texts: &mut Vec<ShapedText>,
) {
    let track_w = 42.0 * scale;
    let track_h = 22.0 * scale;
    let ty = y + (h - track_h) * 0.5;
    let track_color = if item.checked {
        item.accent_color
    } else {
        Color::from_hex("#334155").unwrap()
    };

    ClippedQuad::push_if_visible(quads, scissor, [x, ty, track_w, track_h], track_color, Color::TRANSPARENT, track_h * 0.5, 0.0);

    let thumb_sz = 16.0 * scale;
    let pad = 3.0 * scale;
    let thumb_x = if item.checked { x + track_w - thumb_sz - pad } else { x + pad };
    ClippedQuad::push_if_visible(quads, scissor, [thumb_x, ty + pad, thumb_sz, thumb_sz], Color::WHITE, Color::TRANSPARENT, thumb_sz * 0.5, 0.0);

    if let Some(label) = &item.text {
        let font_size = item.font_size * scale;
        let line_height = font_size * 1.3;
        let label_x = x + track_w + 10.0 * scale;
        let buffer = shape_single_line(font_system, label, font_size, line_height, x + w - label_x, line_height);
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        texts.push(ShapedText {
            buffer,
            left: label_x,
            top: y + (h - line_height) * 0.5,
            bounds: intersect_text_bounds(
                TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
                scissor,
            ),
            color: GlyphonColor::rgba(r, g, b, a),
        });
    }
}

fn emit_slider(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    quads: &mut Vec<ClippedQuad>,
) {
    let pad = 8.0 * scale;
    let track_x = x + pad;
    let track_w = (w - pad * 2.0).max(1.0);
    let track_h = 6.0 * scale;
    let track_y = y + (h - track_h) * 0.5;
    let ratio = ((item.value - item.min) / (item.max - item.min).max(0.0001)).clamp(0.0, 1.0);

    ClippedQuad::push_if_visible(quads, scissor, [track_x, track_y, track_w, track_h], Color::from_hex("#1e293b").unwrap(), Color::TRANSPARENT, track_h * 0.5, 0.0);
    ClippedQuad::push_if_visible(quads, scissor, [track_x, track_y, track_w * ratio, track_h], item.accent_color, Color::TRANSPARENT, track_h * 0.5, 0.0);

    let thumb_sz = 16.0 * scale;
    let thumb_x = track_x + track_w * ratio - thumb_sz * 0.5;
    let thumb_y = y + (h - thumb_sz) * 0.5;
    ClippedQuad::push_if_visible(quads, scissor, [thumb_x, thumb_y, thumb_sz, thumb_sz], Color::WHITE, item.accent_color, thumb_sz * 0.5, 2.0 * scale);
}

fn emit_progress(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    quads: &mut Vec<ClippedQuad>,
) {
    let ratio = ((item.value - item.min) / (item.max - item.min).max(0.0001)).clamp(0.0, 1.0);
    let fill_w = w * ratio;
    if fill_w > 0.5 {
        ClippedQuad::push_if_visible(quads, scissor, [x, y, fill_w, h], item.accent_color, Color::TRANSPARENT, item.border_radius * scale, 0.0);
    }
}

fn emit_input(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    font_system: &mut FontSystem,
    quads: &mut Vec<ClippedQuad>,
    texts: &mut Vec<ShapedText>,
) {
    let raw_text = item.text.as_deref().unwrap_or("");
    let is_empty = raw_text.is_empty();
    let display_text = if is_empty {
        item.placeholder.clone().unwrap_or_default()
    } else if item.secure {
        "•".repeat(raw_text.chars().count())
    } else {
        raw_text.to_string()
    };

    let font_size = item.font_size * scale;
    let line_height = font_size * 1.3;
    let pad_x = item.padding_x * scale;
    let buffer = shape_single_line(font_system, &display_text, font_size, line_height, w - pad_x * 2.0, line_height);

    let measured_w = if is_empty {
        0.0
    } else {
        buffer.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max)
    };

    if item.focused {
        let caret_x = (x + pad_x + measured_w + 1.0 * scale).min(x + w - pad_x);
        let caret_h = font_size * 1.15;
        ClippedQuad::push_if_visible(
            quads,
            scissor,
            [caret_x, y + (h - caret_h) * 0.5, 2.0 * scale, caret_h],
            Color::from_hex("#38bdf8").unwrap(),
            Color::TRANSPARENT,
            1.0,
            0.0,
        );
    }

    if !display_text.is_empty() {
        let color = if is_empty { item.placeholder_color } else { item.text_color };
        let [r, g, b, a] = color.to_rgba_u8();
        texts.push(ShapedText {
            buffer,
            left: x + pad_x,
            top: y + (h - line_height) * 0.5,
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

fn emit_scrollbar(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    quads: &mut Vec<ClippedQuad>,
) {
    if item.content_height <= item.height + 1.0 {
        return;
    }
    let bar_w = 5.0 * scale;
    let track_h = h - 8.0 * scale;
    let ratio = (item.height / item.content_height).clamp(0.1, 1.0);
    let thumb_h = (track_h * ratio).max(20.0 * scale);
    let max_scroll = (item.content_height - item.height).max(1.0);
    let scroll_frac = (item.scroll_y / max_scroll).clamp(0.0, 1.0);
    let thumb_y = y + 4.0 * scale + (track_h - thumb_h) * scroll_frac;
    ClippedQuad::push_if_visible(
        quads,
        scissor,
        [x + w - bar_w - 3.0 * scale, thumb_y, bar_w, thumb_h],
        Color::from_hex("#475569cc").unwrap(),
        Color::TRANSPARENT,
        bar_w * 0.5,
        0.0,
    );
}

fn emit_generic_text(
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
    let buffer = shape_single_line(font_system, text, font_size, line_height, w - pad_x * 2.0, h - pad_y * 2.0);

    let (left, top) = if item.center_text {
        let measured_w = buffer.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max);
        (x + ((w - measured_w) * 0.5).max(pad_x), y + ((h - line_height) * 0.5).max(0.0))
    } else {
        (x + pad_x, y + pad_y)
    };

    let [r, g, b, a] = item.text_color.to_rgba_u8();
    texts.push(ShapedText {
        buffer,
        left,
        top,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(r, g, b, a),
    });
}
