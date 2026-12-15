use std::sync::Arc;

use bytemuck::{Pod, Zeroable};
use glyphon::{
    Attrs, Buffer, Cache, Color as GlyphonColor, Family, FontSystem, Metrics, Resolution, Shaping,
    SwashCache, TextArea, TextAtlas, TextBounds, TextRenderer, Viewport,
};
use prism_core::{Color, NodeKind, PaintItem};
use wgpu::util::DeviceExt;
use winit::window::Window;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct GlobalsUniform {
    viewport: [f32; 2],
    _pad: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct QuadInstance {
    rect: [f32; 4],
    bg_color: [f32; 4],
    border_color: [f32; 4],
    params: [f32; 4],
}

impl QuadInstance {
    const ATTRIBS: [wgpu::VertexAttribute; 4] = wgpu::vertex_attr_array![
        0 => Float32x4,
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
    ];

    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<QuadInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBS,
        }
    }
}

struct ClippedQuad {
    instance: QuadInstance,
    scissor: [u32; 4],
}

pub struct GpuRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    quad_pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,

    font_system: FontSystem,
    swash_cache: SwashCache,
    viewport: Viewport,
    atlas: TextAtlas,
    text_renderer: TextRenderer,
}

impl GpuRenderer {
    pub fn new(window: Arc<Window>) -> Self {
        let size = window.inner_size();
        let width = size.width.max(1);
        let height = size.height.max(1);

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance
            .create_surface(window)
            .expect("Failed to create wgpu surface");

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))
        .expect("Failed to find a suitable GPU adapter");

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("prism-device"),
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::default(),
            },
            None,
        ))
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

        let globals = GlobalsUniform {
            viewport: [width as f32, height as f32],
            _pad: [0.0, 0.0],
        };
        let globals_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("prism-globals"),
            contents: bytemuck::bytes_of(&globals),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("prism-globals-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("prism-globals-bind-group"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals_buffer.as_entire_binding(),
            }],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("prism-quad-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("quad.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("prism-quad-pipeline-layout"),
            bind_group_layouts: &[&globals_layout],
            push_constant_ranges: &[],
        });

        let quad_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("prism-quad-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[QuadInstance::desc()],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        let font_system = FontSystem::new();
        let swash_cache = SwashCache::new();
        let cache = Cache::new(&device);
        let mut viewport = Viewport::new(&device, &cache);
        viewport.update(&queue, Resolution { width, height });
        let mut atlas = TextAtlas::new(&device, &queue, &cache, format);
        let text_renderer =
            TextRenderer::new(&mut atlas, &device, wgpu::MultisampleState::default(), None);

        Self {
            surface,
            device,
            queue,
            config,
            quad_pipeline,
            globals_buffer,
            globals_bind_group,
            font_system,
            swash_cache,
            viewport,
            atlas,
            text_renderer,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);

        let globals = GlobalsUniform {
            viewport: [width as f32, height as f32],
            _pad: [0.0, 0.0],
        };
        self.queue
            .write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
        self.viewport
            .update(&self.queue, Resolution { width, height });
    }

    fn resolve_scissor(&self, clip_rect: Option<[f32; 4]>, scale: f32) -> [u32; 4] {
        let max_w = self.config.width;
        let max_h = self.config.height;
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

    fn intersect_text_bounds(item_bounds: TextBounds, scissor: [u32; 4]) -> TextBounds {
        TextBounds {
            left: item_bounds.left.max(scissor[0] as i32),
            top: item_bounds.top.max(scissor[1] as i32),
            right: item_bounds.right.min((scissor[0] + scissor[2]) as i32),
            bottom: item_bounds.bottom.min((scissor[1] + scissor[3]) as i32),
        }
    }

    pub fn render(&mut self, items: &[PaintItem], scale_factor: f32) {
        let output = match self.surface.get_current_texture() {
            Ok(tex) => tex,
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
            Err(e) => {
                eprintln!("Surface error: {e:?}");
                return;
            }
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut clipped_quads: Vec<ClippedQuad> = Vec::with_capacity(items.len() * 2);
        let mut text_buffers: Vec<(Buffer, f32, f32, TextBounds, GlyphonColor)> = Vec::new();

        let push_quad = |list: &mut Vec<ClippedQuad>,
                         scissor: [u32; 4],
                         rect: [f32; 4],
                         bg: Color,
                         border: Color,
                         radius: f32,
                         border_w: f32| {
            if scissor[2] == 0 || scissor[3] == 0 || rect[2] <= 0.0 || rect[3] <= 0.0 {
                return;
            }
            list.push(ClippedQuad {
                instance: QuadInstance {
                    rect,
                    bg_color: bg.to_array(),
                    border_color: border.to_array(),
                    params: [radius, border_w, 0.0, 0.0],
                },
                scissor,
            });
        };

        for item in items {
            let x = item.x * scale_factor;
            let y = item.y * scale_factor;
            let w = item.width * scale_factor;
            let h = item.height * scale_factor;
            let scissor = self.resolve_scissor(item.clip_rect, scale_factor);

            if scissor[2] == 0 || scissor[3] == 0 {
                continue;
            }

            // Base background/border quad
            if item.background.a > 0.0 || (item.border_width > 0.0 && item.border_color.a > 0.0) {
                push_quad(
                    &mut clipped_quads,
                    scissor,
                    [x, y, w, h],
                    item.background,
                    item.border_color,
                    item.border_radius * scale_factor,
                    item.border_width * scale_factor,
                );
            }

            match item.kind {
                NodeKind::Checkbox => {
                    let box_sz = 18.0 * scale_factor;
                    let bx = x;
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
                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [bx, by, box_sz, box_sz],
                        fill,
                        border,
                        5.0 * scale_factor,
                        1.5 * scale_factor,
                    );
                    if item.checked {
                        let inner = 8.0 * scale_factor;
                        push_quad(
                            &mut clipped_quads,
                            scissor,
                            [
                                bx + (box_sz - inner) * 0.5,
                                by + (box_sz - inner) * 0.5,
                                inner,
                                inner,
                            ],
                            Color::WHITE,
                            Color::TRANSPARENT,
                            2.0 * scale_factor,
                            0.0,
                        );
                    }

                    if let Some(label) = &item.text {
                        let font_size = item.font_size * scale_factor;
                        let line_height = font_size * 1.3;
                        let mut buffer = Buffer::new(
                            &mut self.font_system,
                            Metrics::new(font_size, line_height),
                        );
                        let label_x = bx + box_sz + 10.0 * scale_factor;
                        let inner_w = (x + w - label_x).max(1.0);
                        buffer.set_size(&mut self.font_system, Some(inner_w), Some(line_height));
                        buffer.set_text(
                            &mut self.font_system,
                            label,
                            Attrs::new().family(Family::SansSerif),
                            Shaping::Advanced,
                        );
                        buffer.shape_until_scroll(&mut self.font_system, false);
                        let bounds = Self::intersect_text_bounds(
                            TextBounds {
                                left: x as i32,
                                top: y as i32,
                                right: (x + w) as i32,
                                bottom: (y + h) as i32,
                            },
                            scissor,
                        );
                        let [r, g, b, a] = item.text_color.to_rgba_u8();
                        text_buffers.push((
                            buffer,
                            label_x,
                            y + (h - line_height) * 0.5,
                            bounds,
                            GlyphonColor::rgba(r, g, b, a),
                        ));
                    }
                }
                NodeKind::Switch => {
                    let track_w = 42.0 * scale_factor;
                    let track_h = 22.0 * scale_factor;
                    let tx = x;
                    let ty = y + (h - track_h) * 0.5;
                    let track_color = if item.checked {
                        item.accent_color
                    } else {
                        Color::from_hex("#334155").unwrap()
                    };
                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [tx, ty, track_w, track_h],
                        track_color,
                        Color::TRANSPARENT,
                        track_h * 0.5,
                        0.0,
                    );

                    let thumb_sz = 16.0 * scale_factor;
                    let pad = 3.0 * scale_factor;
                    let thumb_x = if item.checked {
                        tx + track_w - thumb_sz - pad
                    } else {
                        tx + pad
                    };
                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [thumb_x, ty + pad, thumb_sz, thumb_sz],
                        Color::WHITE,
                        Color::TRANSPARENT,
                        thumb_sz * 0.5,
                        0.0,
                    );

                    if let Some(label) = &item.text {
                        let font_size = item.font_size * scale_factor;
                        let line_height = font_size * 1.3;
                        let mut buffer = Buffer::new(
                            &mut self.font_system,
                            Metrics::new(font_size, line_height),
                        );
                        let label_x = tx + track_w + 10.0 * scale_factor;
                        let inner_w = (x + w - label_x).max(1.0);
                        buffer.set_size(&mut self.font_system, Some(inner_w), Some(line_height));
                        buffer.set_text(
                            &mut self.font_system,
                            label,
                            Attrs::new().family(Family::SansSerif),
                            Shaping::Advanced,
                        );
                        buffer.shape_until_scroll(&mut self.font_system, false);
                        let bounds = Self::intersect_text_bounds(
                            TextBounds {
                                left: x as i32,
                                top: y as i32,
                                right: (x + w) as i32,
                                bottom: (y + h) as i32,
                            },
                            scissor,
                        );
                        let [r, g, b, a] = item.text_color.to_rgba_u8();
                        text_buffers.push((
                            buffer,
                            label_x,
                            y + (h - line_height) * 0.5,
                            bounds,
                            GlyphonColor::rgba(r, g, b, a),
                        ));
                    }
                }
                NodeKind::Slider => {
                    let pad = 8.0 * scale_factor;
                    let track_x = x + pad;
                    let track_w = (w - pad * 2.0).max(1.0);
                    let track_h = 6.0 * scale_factor;
                    let track_y = y + (h - track_h) * 0.5;
                    let ratio = ((item.value - item.min) / (item.max - item.min).max(0.0001))
                        .clamp(0.0, 1.0);

                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [track_x, track_y, track_w, track_h],
                        Color::from_hex("#1e293b").unwrap(),
                        Color::TRANSPARENT,
                        track_h * 0.5,
                        0.0,
                    );
                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [track_x, track_y, track_w * ratio, track_h],
                        item.accent_color,
                        Color::TRANSPARENT,
                        track_h * 0.5,
                        0.0,
                    );

                    let thumb_sz = 16.0 * scale_factor;
                    let thumb_x = track_x + track_w * ratio - thumb_sz * 0.5;
                    let thumb_y = y + (h - thumb_sz) * 0.5;
                    push_quad(
                        &mut clipped_quads,
                        scissor,
                        [thumb_x, thumb_y, thumb_sz, thumb_sz],
                        Color::WHITE,
                        item.accent_color,
                        thumb_sz * 0.5,
                        2.0 * scale_factor,
                    );
                }
                NodeKind::Progress => {
                    let ratio = ((item.value - item.min) / (item.max - item.min).max(0.0001))
                        .clamp(0.0, 1.0);
                    let fill_w = w * ratio;
                    if fill_w > 0.5 {
                        push_quad(
                            &mut clipped_quads,
                            scissor,
                            [x, y, fill_w, h],
                            item.accent_color,
                            Color::TRANSPARENT,
                            item.border_radius * scale_factor,
                            0.0,
                        );
                    }
                }
                NodeKind::Input => {
                    let raw_text = item.text.as_deref().unwrap_or("");
                    let is_empty = raw_text.is_empty();
                    let display_text: String = if is_empty {
                        item.placeholder.clone().unwrap_or_default()
                    } else if item.secure {
                        "•".repeat(raw_text.chars().count())
                    } else {
                        raw_text.to_string()
                    };

                    let font_size = item.font_size * scale_factor;
                    let line_height = font_size * 1.3;
                    let pad_x = item.padding_x * scale_factor;
                    let inner_w = (w - pad_x * 2.0).max(1.0);

                    let mut buffer = Buffer::new(
                        &mut self.font_system,
                        Metrics::new(font_size, line_height),
                    );
                    buffer.set_size(&mut self.font_system, Some(inner_w), Some(line_height));
                    buffer.set_text(
                        &mut self.font_system,
                        &display_text,
                        Attrs::new().family(Family::SansSerif),
                        Shaping::Advanced,
                    );
                    buffer.shape_until_scroll(&mut self.font_system, false);

                    let measured_w = if is_empty {
                        0.0
                    } else {
                        buffer
                            .layout_runs()
                            .map(|run| run.line_w)
                            .fold(0.0_f32, f32::max)
                    };

                    if item.focused {
                        let caret_x = (x + pad_x + measured_w + 1.0 * scale_factor)
                            .min(x + w - pad_x);
                        let caret_h = font_size * 1.15;
                        let caret_y = y + (h - caret_h) * 0.5;
                        push_quad(
                            &mut clipped_quads,
                            scissor,
                            [caret_x, caret_y, 2.0 * scale_factor, caret_h],
                            Color::from_hex("#38bdf8").unwrap(),
                            Color::TRANSPARENT,
                            1.0,
                            0.0,
                        );
                    }

                    if !display_text.is_empty() {
                        let color = if is_empty {
                            item.placeholder_color
                        } else {
                            item.text_color
                        };
                        let bounds = Self::intersect_text_bounds(
                            TextBounds {
                                left: (x + pad_x * 0.5) as i32,
                                top: y as i32,
                                right: (x + w - pad_x * 0.5) as i32,
                                bottom: (y + h) as i32,
                            },
                            scissor,
                        );
                        let [r, g, b, a] = color.to_rgba_u8();
                        text_buffers.push((
                            buffer,
                            x + pad_x,
                            y + (h - line_height) * 0.5,
                            bounds,
                            GlyphonColor::rgba(r, g, b, a),
                        ));
                    }
                }
                NodeKind::Scroll => {
                    // Draw subtle scrollbar if content overflows
                    if item.content_height > item.height + 1.0 {
                        let bar_w = 5.0 * scale_factor;
                        let track_h = h - 8.0 * scale_factor;
                        let ratio = (item.height / item.content_height).clamp(0.1, 1.0);
                        let thumb_h = (track_h * ratio).max(20.0 * scale_factor);
                        let max_scroll = (item.content_height - item.height).max(1.0);
                        let scroll_frac = (item.scroll_y / max_scroll).clamp(0.0, 1.0);
                        let thumb_y = y + 4.0 * scale_factor + (track_h - thumb_h) * scroll_frac;
                        push_quad(
                            &mut clipped_quads,
                            scissor,
                            [x + w - bar_w - 3.0 * scale_factor, thumb_y, bar_w, thumb_h],
                            Color::from_hex("#475569cc").unwrap(),
                            Color::TRANSPARENT,
                            bar_w * 0.5,
                            0.0,
                        );
                    }
                }
                _ => {
                    if let Some(text) = &item.text {
                        let font_size = item.font_size * scale_factor;
                        let line_height = font_size * 1.35;
                        let mut buffer = Buffer::new(
                            &mut self.font_system,
                            Metrics::new(font_size, line_height),
                        );

                        let pad_x = item.padding_x * scale_factor;
                        let pad_y = item.padding_y * scale_factor;
                        let inner_w = (w - pad_x * 2.0).max(1.0);
                        let inner_h = (h - pad_y * 2.0).max(line_height);

                        buffer.set_size(&mut self.font_system, Some(inner_w), Some(inner_h));
                        buffer.set_text(
                            &mut self.font_system,
                            text,
                            Attrs::new().family(Family::SansSerif),
                            Shaping::Advanced,
                        );
                        buffer.shape_until_scroll(&mut self.font_system, false);

                        let (text_left, text_top) = if item.center_text {
                            let measured_w = buffer
                                .layout_runs()
                                .map(|run| run.line_w)
                                .fold(0.0_f32, f32::max);
                            let left = x + ((w - measured_w) * 0.5).max(pad_x);
                            let top = y + ((h - line_height) * 0.5).max(0.0);
                            (left, top)
                        } else {
                            (x + pad_x, y + pad_y)
                        };

                        let bounds = Self::intersect_text_bounds(
                            TextBounds {
                                left: x as i32,
                                top: y as i32,
                                right: (x + w) as i32,
                                bottom: (y + h) as i32,
                            },
                            scissor,
                        );

                        let [r, g, b, a] = item.text_color.to_rgba_u8();
                        text_buffers.push((
                            buffer,
                            text_left,
                            text_top,
                            bounds,
                            GlyphonColor::rgba(r, g, b, a),
                        ));
                    }
                }
            }
        }

        let instances: Vec<QuadInstance> = clipped_quads.iter().map(|q| q.instance).collect();
        let quad_buffer = if !instances.is_empty() {
            Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("prism-quad-instances"),
                contents: bytemuck::cast_slice(&instances),
                usage: wgpu::BufferUsages::VERTEX,
            }))
        } else {
            None
        };

        let text_areas: Vec<TextArea> = text_buffers
            .iter()
            .map(|(buffer, left, top, bounds, color)| TextArea {
                buffer,
                left: *left,
                top: *top,
                scale: 1.0,
                bounds: *bounds,
                default_color: *color,
                custom_glyphs: &[],
            })
            .collect();

        if let Err(e) = self.text_renderer.prepare(
            &self.device,
            &self.queue,
            &mut self.font_system,
            &mut self.atlas,
            &self.viewport,
            text_areas,
            &mut self.swash_cache,
        ) {
            eprintln!("Text prepare error: {e:?}");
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
            });

            if let Some(buf) = &quad_buffer {
                pass.set_pipeline(&self.quad_pipeline);
                pass.set_bind_group(0, &self.globals_bind_group, &[]);
                pass.set_vertex_buffer(0, buf.slice(..));

                // Batch consecutive quads with identical scissor rects
                let mut start = 0usize;
                while start < clipped_quads.len() {
                    let sc = clipped_quads[start].scissor;
                    let mut end = start + 1;
                    while end < clipped_quads.len() && clipped_quads[end].scissor == sc {
                        end += 1;
                    }
                    pass.set_scissor_rect(sc[0], sc[1], sc[2], sc[3]);
                    pass.draw(0..6, start as u32..end as u32);
                    start = end;
                }
                pass.set_scissor_rect(0, 0, self.config.width, self.config.height);
            }

            if let Err(e) = self
                .text_renderer
                .render(&self.atlas, &self.viewport, &mut pass)
            {
                eprintln!("Text render error: {e:?}");
            }
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();
        self.atlas.trim();
    }
}
