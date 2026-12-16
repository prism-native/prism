use glyphon::{Color as GlyphonColor, FontSystem, TextBounds};
use prism_core::{tree::SELECT_OPTION_HEIGHT, Color, PaintItem};

use crate::renderer::quad::ClippedQuad;

use super::{intersect_text_bounds, shape_text, SceneData, ShapedText};

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_select(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    full_scissor: [u32; 4],
    font_system: &mut FontSystem,
    scene: &mut SceneData,
) {
    let label = item
        .options
        .get(item.selected_index)
        .map(String::as_str)
        .unwrap_or("Select...");
    let font_size = item.font_size * scale;
    let line_height = font_size * 1.3;
    let pad_x = item.padding_x * scale;

    let buffer = shape_text(
        font_system,
        label,
        font_size,
        line_height,
        w - pad_x * 2.0 - 18.0 * scale,
        line_height,
    );
    let [r, g, b, a] = item.text_color.to_rgba_u8();
    scene.texts.push(ShapedText {
        buffer,
        left: x + pad_x,
        top: y + (h - line_height) * 0.5,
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

    let chev = if item.dropdown_open { "▲" } else { "▼" };
    let chev_buf = shape_text(
        font_system,
        chev,
        font_size * 0.75,
        line_height,
        24.0 * scale,
        line_height,
    );
    scene.texts.push(ShapedText {
        buffer: chev_buf,
        left: x + w - pad_x - 12.0 * scale,
        top: y + (h - line_height) * 0.5,
        bounds: intersect_text_bounds(
            TextBounds {
                left: x as i32,
                top: y as i32,
                right: (x + w) as i32,
                bottom: (y + h) as i32,
            },
            scissor,
        ),
        color: GlyphonColor::rgba(148, 163, 184, 255),
    });

    if item.dropdown_open && !item.options.is_empty() {
        let opt_h = SELECT_OPTION_HEIGHT * scale;
        let menu_y = y + h + 4.0 * scale;
        let menu_h = item.options.len() as f32 * opt_h;
        let blur = 12.0 * scale;

        ClippedQuad::push_gradient(
            &mut scene.overlay_quads,
            full_scissor,
            [
                x - blur,
                menu_y - blur + 4.0 * scale,
                w + blur * 2.0,
                menu_h + blur * 2.0,
            ],
            Color::from_hex("#00000088").unwrap(),
            Color::from_hex("#00000088").unwrap(),
            Color::TRANSPARENT,
            8.0 * scale,
            0.0,
            blur,
        );

        ClippedQuad::push_if_visible(
            &mut scene.overlay_quads,
            full_scissor,
            [x, menu_y, w, menu_h],
            Color::from_hex("#0f172a").unwrap(),
            Color::from_hex("#334155").unwrap(),
            8.0 * scale,
            1.0 * scale,
        );

        for (idx, opt) in item.options.iter().enumerate() {
            let oy = menu_y + idx as f32 * opt_h;
            if idx == item.selected_index {
                ClippedQuad::push_if_visible(
                    &mut scene.overlay_quads,
                    full_scissor,
                    [
                        x + 3.0 * scale,
                        oy + 3.0 * scale,
                        w - 6.0 * scale,
                        opt_h - 6.0 * scale,
                    ],
                    item.accent_color,
                    Color::TRANSPARENT,
                    6.0 * scale,
                    0.0,
                );
            }
            let obuf = shape_text(
                font_system,
                opt,
                font_size,
                line_height,
                w - pad_x * 2.0,
                line_height,
            );
            scene.overlay_texts.push(ShapedText {
                buffer: obuf,
                left: x + pad_x,
                top: oy + (opt_h - line_height) * 0.5,
                bounds: TextBounds {
                    left: x as i32,
                    top: oy as i32,
                    right: (x + w) as i32,
                    bottom: (oy + opt_h) as i32,
                },
                color: GlyphonColor::rgba(248, 250, 252, 255),
            });
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_checkbox(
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

    ClippedQuad::push_if_visible(
        &mut scene.quads,
        scissor,
        [x, by, box_sz, box_sz],
        fill,
        border,
        5.0 * scale,
        1.5 * scale,
    );

    if item.checked {
        let inner = 8.0 * scale;
        ClippedQuad::push_if_visible(
            &mut scene.quads,
            scissor,
            [
                x + (box_sz - inner) * 0.5,
                by + (box_sz - inner) * 0.5,
                inner,
                inner,
            ],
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
        let buffer = shape_text(
            font_system,
            label,
            font_size,
            line_height,
            x + w - label_x,
            line_height,
        );
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        scene.texts.push(ShapedText {
            buffer,
            left: label_x,
            top: y + (h - line_height) * 0.5,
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
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_switch(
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
    let track_w = 42.0 * scale;
    let track_h = 22.0 * scale;
    let ty = y + (h - track_h) * 0.5;
    let track_color = if item.checked {
        item.accent_color
    } else {
        Color::from_hex("#334155").unwrap()
    };

    ClippedQuad::push_if_visible(
        &mut scene.quads,
        scissor,
        [x, ty, track_w, track_h],
        track_color,
        Color::TRANSPARENT,
        track_h * 0.5,
        0.0,
    );

    let thumb_sz = 16.0 * scale;
    let pad = 3.0 * scale;
    let thumb_x = if item.checked {
        x + track_w - thumb_sz - pad
    } else {
        x + pad
    };
    ClippedQuad::push_if_visible(
        &mut scene.quads,
        scissor,
        [thumb_x, ty + pad, thumb_sz, thumb_sz],
        Color::WHITE,
        Color::TRANSPARENT,
        thumb_sz * 0.5,
        0.0,
    );

    if let Some(label) = &item.text {
        let font_size = item.font_size * scale;
        let line_height = font_size * 1.3;
        let label_x = x + track_w + 10.0 * scale;
        let buffer = shape_text(
            font_system,
            label,
            font_size,
            line_height,
            x + w - label_x,
            line_height,
        );
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        scene.texts.push(ShapedText {
            buffer,
            left: label_x,
            top: y + (h - line_height) * 0.5,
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
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_slider(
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

    ClippedQuad::push_if_visible(
        quads,
        scissor,
        [track_x, track_y, track_w, track_h],
        Color::from_hex("#1e293b").unwrap(),
        Color::TRANSPARENT,
        track_h * 0.5,
        0.0,
    );
    ClippedQuad::push_if_visible(
        quads,
        scissor,
        [track_x, track_y, track_w * ratio, track_h],
        item.accent_color,
        Color::TRANSPARENT,
        track_h * 0.5,
        0.0,
    );

    let thumb_sz = 16.0 * scale;
    let thumb_x = track_x + track_w * ratio - thumb_sz * 0.5;
    let thumb_y = y + (h - thumb_sz) * 0.5;
    ClippedQuad::push_if_visible(
        quads,
        scissor,
        [thumb_x, thumb_y, thumb_sz, thumb_sz],
        Color::WHITE,
        item.accent_color,
        thumb_sz * 0.5,
        2.0 * scale,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_progress(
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
        ClippedQuad::push_if_visible(
            quads,
            scissor,
            [x, y, fill_w, h],
            item.accent_color,
            Color::TRANSPARENT,
            item.border_radius * scale,
            0.0,
        );
    }
}
