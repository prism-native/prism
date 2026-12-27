mod controls;
mod media;
mod text_input;

use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use glyphon::{
    Attrs, Buffer, Color as GlyphonColor, Family, FontSystem, Metrics, Shaping, TextBounds,
};
use prism_core::{Color, NodeKind, PaintItem};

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
    inspector: bool,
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
            NodeKind::Checkbox => {
                controls::emit_checkbox(item, x, y, w, h, scale, scissor, font_system, &mut scene)
            }
            NodeKind::Switch => {
                controls::emit_switch(item, x, y, w, h, scale, scissor, font_system, &mut scene)
            }
            NodeKind::Slider => {
                controls::emit_slider(item, x, y, w, h, scale, scissor, &mut scene.quads)
            }
            NodeKind::Progress => {
                controls::emit_progress(item, x, y, w, h, scale, scissor, &mut scene.quads)
            }
            NodeKind::Select => controls::emit_select(
                item,
                x,
                y,
                w,
                h,
                scale,
                scissor,
                full_scissor,
                font_system,
                &mut scene,
            ),
            NodeKind::Input | NodeKind::Textarea => text_input::emit_text_editor(
                item,
                x,
                y,
                w,
                h,
                scale,
                scissor,
                font_system,
                &mut scene,
            ),
            NodeKind::Scroll => {
                media::emit_scrollbar(item, x, y, w, h, scale, scissor, &mut scene.quads)
            }
            NodeKind::Image => {
                media::emit_image(item, x, y, w, h, scale, scissor, &mut scene.images)
            }
            NodeKind::WebView => {
                media::emit_webview_card(item, x, y, w, h, scale, scissor, font_system, &mut scene)
            }
            NodeKind::Canvas => {
                media::emit_canvas(item, x, y, w, h, scale, scissor, font_system, &mut scene)
            }
            _ => text_input::emit_generic_text(
                item,
                x,
                y,
                w,
                h,
                scale,
                scissor,
                font_system,
                &mut scene.texts,
            ),
        }

        if inspector {
            ClippedQuad::push_if_visible(
                &mut scene.overlay_quads,
                scissor,
                [x, y, w, h],
                Color::TRANSPARENT,
                Color::from_hex("#22d3ee").unwrap().with_opacity(0.65),
                0.0,
                1.0 * scale,
            );
        }
    }

    scene
}

pub(super) fn resolve_scissor(
    clip_rect: Option<[f32; 4]>,
    scale: f32,
    max_w: u32,
    max_h: u32,
) -> [u32; 4] {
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

pub(super) fn intersect_text_bounds(bounds: TextBounds, scissor: [u32; 4]) -> TextBounds {
    TextBounds {
        left: bounds.left.max(scissor[0] as i32),
        top: bounds.top.max(scissor[1] as i32),
        right: bounds.right.min((scissor[0] + scissor[2]) as i32),
        bottom: bounds.bottom.min((scissor[1] + scissor[3]) as i32),
    }
}

const MAX_TEXT_CACHE_ENTRIES: usize = 512;

#[derive(Default)]
struct TextShapeCache {
    entries: HashMap<u64, (Buffer, u64)>,
    tick: u64,
}

thread_local! {
    static TEXT_CACHE: RefCell<TextShapeCache> = RefCell::new(TextShapeCache::default());
}

fn text_cache_key(text: &str, font_size: f32, line_height: f32, width: f32, height: f32) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    font_size.to_bits().hash(&mut hasher);
    line_height.to_bits().hash(&mut hasher);
    width.max(1.0).to_bits().hash(&mut hasher);
    height.max(line_height).to_bits().hash(&mut hasher);
    hasher.finish()
}

pub fn clear_text_cache() {
    TEXT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.entries.clear();
        cache.entries.shrink_to_fit();
    });
}

pub fn text_cache_len() -> usize {
    TEXT_CACHE.with(|cache| cache.borrow().entries.len())
}

pub(super) fn shape_text(
    font_system: &mut FontSystem,
    text: &str,
    font_size: f32,
    line_height: f32,
    width: f32,
    height: f32,
) -> Buffer {
    let key = text_cache_key(text, font_size, line_height, width, height);
    if let Some(hit) = TEXT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.tick = cache.tick.wrapping_add(1);
        let tick = cache.tick;
        cache.entries.get_mut(&key).map(|(buf, last_used)| {
            *last_used = tick;
            buf.clone()
        })
    }) {
        return hit;
    }

    let mut buffer = Buffer::new(font_system, Metrics::new(font_size, line_height));
    buffer.set_size(
        font_system,
        Some(width.max(1.0)),
        Some(height.max(line_height)),
    );
    buffer.set_text(
        font_system,
        text,
        &Attrs::new().family(Family::SansSerif),
        Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(font_system, false);

    TEXT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if cache.entries.len() >= MAX_TEXT_CACHE_ENTRIES
            && let Some(evict_key) = cache
                .entries
                .iter()
                .min_by_key(|(_, (_, last_used))| *last_used)
                .map(|(k, _)| *k)
        {
            cache.entries.remove(&evict_key);
        }
        let tick = cache.tick;
        cache.entries.insert(key, (buffer.clone(), tick));
    });

    buffer
}

pub(super) fn measure_line_width(
    font_system: &mut FontSystem,
    text: &str,
    font_size: f32,
    line_height: f32,
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let buf = shape_text(
        font_system,
        text,
        font_size,
        line_height,
        10000.0,
        line_height,
    );
    buf.layout_runs().map(|r| r.line_w).fold(0.0_f32, f32::max)
}
