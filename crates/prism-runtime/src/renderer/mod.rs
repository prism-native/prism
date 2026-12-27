mod image;
mod quad;
mod widgets;

use std::path::PathBuf;
use std::sync::Arc;

use glyphon::{
    Cache, FontSystem, Resolution, SwashCache, TextArea, TextAtlas, TextRenderer, Viewport,
};
use prism_core::PaintItem;
use winit::window::Window;

use self::image::ImagePipeline;
use self::quad::QuadPipeline;

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    quad_pipeline: QuadPipeline,
    image_pipeline: ImagePipeline,

    font_system: FontSystem,
    swash_cache: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    text_renderer: TextRenderer,
    overlay_text_renderer: TextRenderer,
    pub inspector: bool,
}

impl GpuRenderer {
    pub fn new(window: Arc<Window>, asset_base_dir: Option<PathBuf>) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::default();

        let surface = instance
            .create_surface(window)
            .expect("Failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to find a suitable GPU adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("prism-device"),
            ..Default::default()
        }))
        .expect("Failed to create wgpu device");

        let surface_caps = surface.get_capabilities(&adapter);
        let format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| !f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width,
            height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let quad_pipeline = QuadPipeline::new(&device, format, width, height);
        let image_pipeline = ImagePipeline::new(&device, format, asset_base_dir);

        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let cache = Cache::new(&device);
        let mut viewport = Viewport::new(&device, &cache);
        viewport.update(&queue, Resolution { width, height });
        let mut atlas = TextAtlas::new(&device, &queue, &cache, format);
        let text_renderer =
            TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);
        let overlay_text_renderer =
            TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);

        Self {
            surface,
            device,
            queue,
            config,
            quad_pipeline,
            image_pipeline,
            font_system,
            swash_cache,
            viewport,
            atlas,
            text_renderer,
            overlay_text_renderer,
            inspector: false,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        self.quad_pipeline
            .update_viewport(&self.queue, width, height);
        self.viewport
            .update(&self.queue, Resolution { width, height });
    }

    pub fn load_font_file(&mut self, path: &std::path::Path) -> bool {
        let Ok(bytes) = std::fs::read(path) else {
            return false;
        };
        self.font_system.db_mut().load_font_data(bytes);
        true
    }

    pub fn font_families(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .font_system
            .db()
            .faces()
            .filter_map(|face| face.families.first().map(|(n, _)| n.clone()))
            .collect();
        names.sort();
        names.dedup();
        names
    }

    pub fn trim_memory(&mut self) {
        self.image_pipeline.trim_memory();
        self.quad_pipeline.trim_memory();
        widgets::clear_text_cache();
        self.swash_cache = SwashCache::new();
        self.atlas.trim();
    }

    pub fn cache_stats(&self) -> (usize, usize, usize) {
        let (img_bytes, img_count) = self.image_pipeline.cache_stats();
        (img_bytes, img_count, widgets::text_cache_len())
    }

    pub fn render(&mut self, items: &[PaintItem], scale_factor: f32) {
        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex)
            | wgpu::CurrentSurfaceTexture::Suboptimal(tex) => tex,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            other => {
                eprintln!("Surface error: {other:?}");
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let scene = widgets::build_scene(
            items,
            scale_factor,
            self.config.width,
            self.config.height,
            &mut self.font_system,
            self.inspector,
        );

        self.quad_pipeline
            .upload_instances(&self.device, &self.queue, &scene.quads, false);
        self.quad_pipeline
            .upload_instances(&self.device, &self.queue, &scene.overlay_quads, true);

        let prepared_images = self.image_pipeline.prepare(
            &self.device,
            &self.queue,
            &scene.images,
            self.config.width,
            self.config.height,
        );

        fn to_text_areas(list: &[widgets::ShapedText]) -> Vec<TextArea<'_>> {
            list.iter()
                .map(|t| TextArea {
                    buffer: &t.buffer,
                    left: t.left,
                    top: t.top,
                    scale: 1.0,
                    bounds: t.bounds,
                    default_color: t.color,
                    custom_glyphs: &[],
                })
                .collect()
        }

        if let Err(e) = self.text_renderer.prepare(
            &self.device,
            &self.queue,
            &mut self.font_system,
            &mut self.atlas,
            &self.viewport,
            to_text_areas(&scene.texts),
            &mut self.swash_cache,
        ) {
            eprintln!("Text prepare error: {e:?}");
        }

        if let Err(e) = self.overlay_text_renderer.prepare(
            &self.device,
            &self.queue,
            &mut self.font_system,
            &mut self.atlas,
            &self.viewport,
            to_text_areas(&scene.overlay_texts),
            &mut self.swash_cache,
        ) {
            eprintln!("Overlay text prepare error: {e:?}");
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("prism-render-encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("prism-render-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.043,
                            g: 0.067,
                            b: 0.125,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            self.quad_pipeline.draw_uploaded(
                &mut pass,
                &scene.quads,
                false,
                self.config.width,
                self.config.height,
            );

            self.image_pipeline.draw(
                &mut pass,
                &prepared_images,
                self.config.width,
                self.config.height,
            );

            if let Err(e) = self
                .text_renderer
                .render(&self.atlas, &self.viewport, &mut pass)
            {
                eprintln!("Text render error: {e:?}");
            }

            self.quad_pipeline.draw_uploaded(
                &mut pass,
                &scene.overlay_quads,
                true,
                self.config.width,
                self.config.height,
            );

            if !scene.overlay_texts.is_empty()
                && let Err(e) =
                    self.overlay_text_renderer
                        .render(&self.atlas, &self.viewport, &mut pass)
            {
                eprintln!("Overlay text render error: {e:?}");
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        self.atlas.trim();
    }
}
