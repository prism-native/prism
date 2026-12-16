use glyphon::{Color as GlyphonColor, FontSystem, TextBounds};
use prism_core::{Color, PaintItem};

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
