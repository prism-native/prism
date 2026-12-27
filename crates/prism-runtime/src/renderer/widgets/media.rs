use glyphon::{Color as GlyphonColor, FontSystem, TextBounds};
use prism_core::{CanvasCmd, Color, PaintItem};

use crate::renderer::image::ImageDraw;
use crate::renderer::quad::ClippedQuad;

use super::{SceneData, ShapedText, intersect_text_bounds, shape_text};

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_image(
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
pub(super) fn emit_webview_card(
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

    let badge_buf = shape_text(
        font_system,
        "WEBVIEW ESCAPE HATCH",
        10.5 * scale,
        14.0 * scale,
        badge_w,
        badge_h,
    );
    scene.texts.push(ShapedText {
        buffer: badge_buf,
        left: x + pad + 10.0 * scale,
        top: y + pad + 4.0 * scale,
        bounds: intersect_text_bounds(
            TextBounds {
                left: x as i32,
                top: y as i32,
                right: (x + w) as i32,
                bottom: (y + h) as i32,
            },
            scissor,
        ),
        color: GlyphonColor::rgba(147, 197, 253, 255),
    });

    let url = item.text.as_deref().unwrap_or("about:blank");
    let url_buf = shape_text(
        font_system,
        url,
        14.0 * scale,
        20.0 * scale,
        w - pad * 2.0,
        24.0 * scale,
    );
    scene.texts.push(ShapedText {
        buffer: url_buf,
        left: x + pad,
        top: y + pad + badge_h + 10.0 * scale,
        bounds: intersect_text_bounds(
            TextBounds {
                left: x as i32,
                top: y as i32,
                right: (x + w) as i32,
                bottom: (y + h) as i32,
            },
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
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_scrollbar(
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
    let bar_w = 4.0 * scale;
    let track_h = h - 8.0 * scale;
    let ratio = (item.height / item.content_height).clamp(0.1, 1.0);
    let thumb_h = (track_h * ratio).max(20.0 * scale);
    let max_scroll = (item.content_height - item.height).max(1.0);
    let scroll_frac = (item.scroll_y / max_scroll).clamp(0.0, 1.0);
    let thumb_y = y + 4.0 * scale + (track_h - thumb_h) * scroll_frac;
    ClippedQuad::push_if_visible(
        quads,
        scissor,
        [x + w - bar_w - 2.0 * scale, thumb_y, bar_w, thumb_h],
        Color::from_hex("#64748b80").unwrap(),
        Color::TRANSPARENT,
        bar_w * 0.5,
        0.0,
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn emit_canvas(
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
    let canvas_scissor = super::resolve_scissor(
        Some([item.x, item.y, item.width, item.height]),
        scale,
        scissor[0] + scissor[2],
        scissor[1] + scissor[3],
    );
    let clipped = [
        canvas_scissor[0].max(scissor[0]),
        canvas_scissor[1].max(scissor[1]),
        (canvas_scissor[0] + canvas_scissor[2])
            .min(scissor[0] + scissor[2])
            .saturating_sub(canvas_scissor[0].max(scissor[0])),
        (canvas_scissor[1] + canvas_scissor[3])
            .min(scissor[1] + scissor[3])
            .saturating_sub(canvas_scissor[1].max(scissor[1])),
    ];
    if clipped[2] == 0 || clipped[3] == 0 {
        return;
    }

    for cmd in item.canvas_commands.iter() {
        match cmd {
            CanvasCmd::Rect {
                x: rx,
                y: ry,
                width: rw,
                height: rh,
                color,
                radius,
                border_color,
                border_width,
            } => {
                let fill = Color::from_hex(color)
                    .unwrap_or(Color::TRANSPARENT)
                    .with_opacity(item.opacity);
                let border = border_color
                    .as_deref()
                    .and_then(Color::from_hex)
                    .unwrap_or(Color::TRANSPARENT);
                ClippedQuad::push_if_visible(
                    &mut scene.quads,
                    clipped,
                    [x + rx * scale, y + ry * scale, rw * scale, rh * scale],
                    fill,
                    border,
                    radius * scale,
                    border_width * scale,
                );
            }
            CanvasCmd::Circle {
                cx,
                cy,
                r,
                color,
                border_color,
                border_width,
            } => {
                let fill = Color::from_hex(color)
                    .unwrap_or(Color::TRANSPARENT)
                    .with_opacity(item.opacity);
                let border = border_color
                    .as_deref()
                    .and_then(Color::from_hex)
                    .unwrap_or(Color::TRANSPARENT);
                let d = r * 2.0 * scale;
                ClippedQuad::push_if_visible(
                    &mut scene.quads,
                    clipped,
                    [x + (cx - r) * scale, y + (cy - r) * scale, d, d],
                    fill,
                    border,
                    r * scale,
                    border_width * scale,
                );
            }
            CanvasCmd::Line {
                x1,
                y1,
                x2,
                y2,
                thickness,
                color,
            } => {
                let fill = Color::from_hex(color)
                    .unwrap_or(Color::WHITE)
                    .with_opacity(item.opacity);
                let t = thickness.max(1.0) * scale;
                let dx = (x2 - x1) * scale;
                let dy = (y2 - y1) * scale;
                if dy.abs() < 0.5 {
                    let lx = x + x1.min(*x2) * scale;
                    ClippedQuad::push_if_visible(
                        &mut scene.quads,
                        clipped,
                        [lx, y + y1 * scale - t * 0.5, dx.abs().max(t), t],
                        fill,
                        Color::TRANSPARENT,
                        t * 0.5,
                        0.0,
                    );
                } else if dx.abs() < 0.5 {
                    let ly = y + y1.min(*y2) * scale;
                    ClippedQuad::push_if_visible(
                        &mut scene.quads,
                        clipped,
                        [x + x1 * scale - t * 0.5, ly, t, dy.abs().max(t)],
                        fill,
                        Color::TRANSPARENT,
                        t * 0.5,
                        0.0,
                    );
                } else {
                    let dist = (dx * dx + dy * dy).sqrt();
                    let step = (t * 0.45).max(1.5);
                    let steps = ((dist / step).ceil() as usize).clamp(1, 512);
                    for i in 0..=steps {
                        let frac = i as f32 / steps as f32;
                        let px = x + x1 * scale + dx * frac - t * 0.5;
                        let py = y + y1 * scale + dy * frac - t * 0.5;
                        ClippedQuad::push_if_visible(
                            &mut scene.quads,
                            clipped,
                            [px, py, t, t],
                            fill,
                            Color::TRANSPARENT,
                            t * 0.5,
                            0.0,
                        );
                    }
                }
            }
            CanvasCmd::Text {
                x: tx,
                y: ty,
                text,
                color,
                font_size,
            } => {
                let fs = font_size.unwrap_or(12.0) * scale;
                let lh = fs * 1.35;
                let col = color
                    .as_deref()
                    .and_then(Color::from_hex)
                    .unwrap_or(item.text_color);
                let buf = shape_text(
                    font_system,
                    text,
                    fs,
                    lh,
                    (w - tx * scale).max(20.0),
                    lh * 2.0,
                );
                scene.texts.push(ShapedText {
                    buffer: buf,
                    left: x + tx * scale,
                    top: y + ty * scale,
                    bounds: intersect_text_bounds(
                        TextBounds {
                            left: x as i32,
                            top: y as i32,
                            right: (x + w) as i32,
                            bottom: (y + h) as i32,
                        },
                        clipped,
                    ),
                    color: GlyphonColor::rgba(
                        (col.r * 255.0) as u8,
                        (col.g * 255.0) as u8,
                        (col.b * 255.0) as u8,
                        (col.a * item.opacity * 255.0) as u8,
                    ),
                });
            }
        }
    }
}
