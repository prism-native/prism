use glyphon::{Attrs, Buffer, Color as GlyphonColor, Family, FontSystem, Metrics, Shaping, TextBounds};
use prism_core::{tree::SELECT_OPTION_HEIGHT, Color, NodeKind, PaintItem};

use crate::renderer::image::ImageDraw;
use crate::renderer::quad::ClippedQuad;

pub struct ShapedText {
    pub buffer: Buffer,
    pub left: f32,
    pub top: f32,
    pub bounds: TextBounds,
    pub color: GlyphonColor,
}

pub struct SceneData {
    pub quads: Vec<ClippedQuad>,
    pub images: Vec<ImageDraw>,
    pub texts: Vec<ShapedText>,
    pub overlay_quads: Vec<ClippedQuad>,
    pub overlay_texts: Vec<ShapedText>,
}

pub fn build_scene(
    items: &[PaintItem],
    scale: f32,
    viewport_w: u32,
    viewport_h: u32,
    font_system: &mut FontSystem,
) -> SceneData {
    let mut scene = SceneData {
        quads: Vec::with_capacity(items.len() * 2),
        images: Vec::new(),
        texts: Vec::new(),
        overlay_quads: Vec::new(),
        overlay_texts: Vec::new(),
    };
    let full_scissor = [0, 0, viewport_w, viewport_h];

    for item in items {
        let x = item.x * scale;
        let y = item.y * scale;
        let w = item.width * scale;
        let h = item.height * scale;
        let scissor = resolve_scissor(item.clip_rect, scale, viewport_w, viewport_h);
        if scissor[2] == 0 || scissor[3] == 0 {
            continue;
        }

        // Optional SDF soft drop shadow behind element
        if item.shadow_blur > 0.0 && item.shadow_color.a > 0.0 {
            let blur = item.shadow_blur * scale;
            let off_y = item.shadow_offset_y * scale;
            ClippedQuad::push_gradient(
                &mut scene.quads,
                scissor,
                [x - blur, y - blur + off_y, w + blur * 2.0, h + blur * 2.0],
                item.shadow_color,
                item.shadow_color,
                Color::TRANSPARENT,
                item.border_radius * scale,
                0.0,
                blur,
            );
        }

        // Base background / gradient / border quad
        if item.background.a > 0.0 || (item.border_width > 0.0 && item.border_color.a > 0.0) {
            let bg_end = item.gradient_to.unwrap_or(item.background);
            ClippedQuad::push_gradient(
                &mut scene.quads,
                scissor,
                [x, y, w, h],
                item.background,
                bg_end,
                item.border_color,
                item.border_radius * scale,
                item.border_width * scale,
                0.0,
            );
        }

        // Visible keyboard focus ring for non-text interactive widgets
        if item.keyboard_focused && !item.kind.is_text_editable() {
            let pad = 3.0 * scale;
            ClippedQuad::push_if_visible(
                &mut scene.quads,
                scissor,
                [x - pad, y - pad, w + pad * 2.0, h + pad * 2.0],
                Color::TRANSPARENT,
                Color::from_hex("#38bdf8").unwrap(),
                (item.border_radius + 3.0).max(6.0) * scale,
                2.0 * scale,
            );
        }

        match item.kind {
            NodeKind::Checkbox => emit_checkbox(item, x, y, w, h, scale, scissor, font_system, &mut scene),
            NodeKind::Switch => emit_switch(item, x, y, w, h, scale, scissor, font_system, &mut scene),
            NodeKind::Slider => emit_slider(item, x, y, w, h, scale, scissor, &mut scene.quads),
            NodeKind::Progress => emit_progress(item, x, y, w, h, scale, scissor, &mut scene.quads),
            NodeKind::Input | NodeKind::Textarea => {
                emit_text_editor(item, x, y, w, h, scale, scissor, font_system, &mut scene);
            }
            NodeKind::Scroll => emit_scrollbar(item, x, y, w, h, scale, scissor, &mut scene.quads),
            NodeKind::Image => emit_image(item, x, y, w, h, scale, scissor, &mut scene.images),
            NodeKind::Select => {
                emit_select(item, x, y, w, h, scale, scissor, full_scissor, font_system, &mut scene);
            }
            NodeKind::WebView => {
                emit_webview_card(item, x, y, w, h, scale, scissor, font_system, &mut scene);
            }
            _ => emit_generic_text(item, x, y, w, h, scale, scissor, font_system, &mut scene.texts),
        }
    }

    scene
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

fn shape_text(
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

fn measure_line_width(font_system: &mut FontSystem, text: &str, font_size: f32, line_height: f32) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let buf = shape_text(font_system, text, font_size, line_height, 10000.0, line_height);
    buf.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max)
}

#[allow(clippy::too_many_arguments)]
fn emit_webview_card(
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
    let pad = 16.0 * scale;
    let badge_w = 150.0 * scale;
    let badge_h = 22.0 * scale;
    ClippedQuad::push_if_visible(
        &mut scene.quads,
        scissor,
        [x + pad, y + pad, badge_w, badge_h],
        Color::from_hex("#1e3a8a").unwrap(),
        Color::TRANSPARENT,
        badge_h * 0.5,
        0.0,
    );

    let badge_buf = shape_text(font_system, "WEBVIEW ESCAPE HATCH", 10.5 * scale, 14.0 * scale, badge_w, badge_h);
    scene.texts.push(ShapedText {
        buffer: badge_buf,
        left: x + pad + 10.0 * scale,
        top: y + pad + 4.0 * scale,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(147, 197, 253, 255),
    });

    let url = item.text.as_deref().unwrap_or("about:blank");
    let url_buf = shape_text(font_system, url, 14.0 * scale, 20.0 * scale, w - pad * 2.0, 24.0 * scale);
    scene.texts.push(ShapedText {
        buffer: url_buf,
        left: x + pad,
        top: y + pad + badge_h + 10.0 * scale,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(248, 250, 252, 255),
    });

    let hint_buf = shape_text(
        font_system,
        "Click to open in system browser (keeps Prism zero-WebView by default)",
        12.0 * scale,
        18.0 * scale,
        w - pad * 2.0,
        20.0 * scale,
    );
    scene.texts.push(ShapedText {
        buffer: hint_buf,
        left: x + pad,
        top: y + pad + badge_h + 34.0 * scale,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(148, 163, 184, 255),
    });
}

fn emit_image(
    item: &PaintItem,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    scissor: [u32; 4],
    images: &mut Vec<ImageDraw>,
) {
    if let Some(src) = &item.image_src {
        images.push(ImageDraw {
            src: src.clone(),
            rect: [x, y, w, h],
            radius: item.border_radius * scale,
            opacity: item.opacity,
            scissor,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_select(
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

    let display = format!("{label}");
    let buffer = shape_text(font_system, &display, font_size, line_height, w - pad_x * 2.0 - 18.0 * scale, line_height);
    let [r, g, b, a] = item.text_color.to_rgba_u8();
    scene.texts.push(ShapedText {
        buffer,
        left: x + pad_x,
        top: y + (h - line_height) * 0.5,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(r, g, b, a),
    });

    // Chevron indicator
    let chev = if item.dropdown_open { "▲" } else { "▼" };
    let chev_buf = shape_text(font_system, chev, font_size * 0.75, line_height, 24.0 * scale, line_height);
    scene.texts.push(ShapedText {
        buffer: chev_buf,
        left: x + w - pad_x - 12.0 * scale,
        top: y + (h - line_height) * 0.5,
        bounds: intersect_text_bounds(
            TextBounds { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 },
            scissor,
        ),
        color: GlyphonColor::rgba(148, 163, 184, 255),
    });

    // Floating overlay menu when open
    if item.dropdown_open && !item.options.is_empty() {
        let opt_h = SELECT_OPTION_HEIGHT * scale;
        let menu_y = y + h + 4.0 * scale;
        let menu_h = item.options.len() as f32 * opt_h;
        let blur = 12.0 * scale;

        // Shadow under dropdown
        ClippedQuad::push_gradient(
            &mut scene.overlay_quads,
            full_scissor,
            [x - blur, menu_y - blur + 4.0 * scale, w + blur * 2.0, menu_h + blur * 2.0],
            Color::from_hex("#00000088").unwrap(),
            Color::from_hex("#00000088").unwrap(),
            Color::TRANSPARENT,
            8.0 * scale,
            0.0,
            blur,
        );

        // Dropdown panel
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
                    [x + 3.0 * scale, oy + 3.0 * scale, w - 6.0 * scale, opt_h - 6.0 * scale],
                    item.accent_color,
                    Color::TRANSPARENT,
                    6.0 * scale,
                    0.0,
                );
            }
            let obuf = shape_text(font_system, opt, font_size, line_height, w - pad_x * 2.0, line_height);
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
fn emit_checkbox(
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
    let fill = if item.checked { item.accent_color } else { Color::from_hex("#0f172a").unwrap() };
    let border = if item.checked { item.accent_color } else { Color::from_hex("#475569").unwrap() };

    ClippedQuad::push_if_visible(&mut scene.quads, scissor, [x, by, box_sz, box_sz], fill, border, 5.0 * scale, 1.5 * scale);

    if item.checked {
        let inner = 8.0 * scale;
        ClippedQuad::push_if_visible(
            &mut scene.quads,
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
        let buffer = shape_text(font_system, label, font_size, line_height, x + w - label_x, line_height);
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        scene.texts.push(ShapedText {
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

#[allow(clippy::too_many_arguments)]
fn emit_switch(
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
    let track_color = if item.checked { item.accent_color } else { Color::from_hex("#334155").unwrap() };

    ClippedQuad::push_if_visible(&mut scene.quads, scissor, [x, ty, track_w, track_h], track_color, Color::TRANSPARENT, track_h * 0.5, 0.0);

    let thumb_sz = 16.0 * scale;
    let pad = 3.0 * scale;
    let thumb_x = if item.checked { x + track_w - thumb_sz - pad } else { x + pad };
    ClippedQuad::push_if_visible(&mut scene.quads, scissor, [thumb_x, ty + pad, thumb_sz, thumb_sz], Color::WHITE, Color::TRANSPARENT, thumb_sz * 0.5, 0.0);

    if let Some(label) = &item.text {
        let font_size = item.font_size * scale;
        let line_height = font_size * 1.3;
        let label_x = x + track_w + 10.0 * scale;
        let buffer = shape_text(font_system, label, font_size, line_height, x + w - label_x, line_height);
        let [r, g, b, a] = item.text_color.to_rgba_u8();
        scene.texts.push(ShapedText {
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

#[allow(clippy::too_many_arguments)]
fn emit_text_editor(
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
    let inner_h = if is_multiline { (h - pad_y * 2.0).max(line_height) } else { line_height };
    let text_top = if is_multiline { y + pad_y } else { y + (h - line_height) * 0.5 };

    // Selection highlight (single-line & simple multi-line prefix highlight)
    if item.focused && !is_empty {
        if let Some((sel_start, sel_end)) = item.selection_range {
            if !is_multiline {
                let chars: Vec<char> = display_text.chars().collect();
                let before: String = chars[..sel_start.min(chars.len())].iter().collect();
                let selected: String = chars[sel_start.min(chars.len())..sel_end.min(chars.len())]
                    .iter()
                    .collect();
                let x0 = x + pad_x + measure_line_width(font_system, &before, font_size, line_height);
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

    // Caret at exact caret_pos
    if item.focused {
        let chars: Vec<char> = if is_empty { Vec::new() } else { display_text.chars().collect() };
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
                [caret_x, caret_y + (line_height - font_size * 1.1) * 0.5, 2.0 * scale, font_size * 1.1],
                Color::from_hex("#38bdf8").unwrap(),
                Color::TRANSPARENT,
                1.0,
                0.0,
            );
        }
    }

    if !display_text.is_empty() {
        let buffer = shape_text(font_system, &display_text, font_size, line_height, inner_w, inner_h);
        let color = if is_empty { item.placeholder_color } else { item.text_color };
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

#[allow(clippy::too_many_arguments)]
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
    let buffer = shape_text(font_system, text, font_size, line_height, w - pad_x * 2.0, h - pad_y * 2.0);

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
