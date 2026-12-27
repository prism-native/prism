use std::collections::HashMap;
use std::path::{Path, PathBuf};

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
struct ImageUniform {
    viewport: [f32; 2],
    radius: f32,
    opacity: f32,
    rect: [f32; 4],
}

pub struct ImageDraw {
    pub src: String,
    pub rect: [f32; 4],
    pub radius: f32,
    pub opacity: f32,
    pub scissor: [u32; 4],
}

const MAX_IMAGE_CACHE_BYTES: usize = 32 * 1024 * 1024;

struct CachedTexture {
    bind_group: wgpu::BindGroup,
    bytes: usize,
    last_used: u64,
}

pub struct PreparedImageDraw {
    uniform_bind_group: wgpu::BindGroup,
    src: String,
    scissor: [u32; 4],
}

pub struct ImagePipeline {
    pipeline: wgpu::RenderPipeline,
    uniform_layout: wgpu::BindGroupLayout,
    texture_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    cache: HashMap<String, Option<CachedTexture>>,
    cache_bytes: usize,
    frame_counter: u64,
    base_dir: Option<PathBuf>,
}

impl ImagePipeline {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        base_dir: Option<PathBuf>,
    ) -> Self {
        let uniform_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("prism-img-uniform-layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("prism-img-tex-layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        multisampled: false,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("prism-image-shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("image.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("prism-img-pipeline-layout"),
            bind_group_layouts: &[Some(&uniform_layout), Some(&texture_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("prism-img-pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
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
            multiview_mask: None,
            cache: None,
        });

        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("prism-img-sampler"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });

        Self {
            pipeline,
            uniform_layout,
            texture_layout,
            sampler,
            cache: HashMap::new(),
            cache_bytes: 0,
            frame_counter: 0,
            base_dir,
        }
    }

    fn resolve_path(&self, src: &str) -> PathBuf {
        let p = Path::new(src);
        if p.is_absolute() {
            p.to_path_buf()
        } else if let Some(base) = &self.base_dir {
            base.join(p)
        } else {
            p.to_path_buf()
        }
    }

    fn ensure_loaded(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, src: &str) {
        if let Some(entry) = self.cache.get_mut(src) {
            if let Some(tex) = entry {
                tex.last_used = self.frame_counter;
            }
            return;
        }

        let resolved = self.resolve_path(src);
        let mut tex_bytes = 0usize;
        let loaded = image::open(&resolved).ok().map(|img| {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            tex_bytes = (width as usize) * (height as usize) * 4;
            let size = wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            };
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("prism-img-texture"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8UnormSrgb,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &rgba,
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * width),
                    rows_per_image: Some(height),
                },
                size,
            );
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("prism-img-tex-bg"),
                layout: &self.texture_layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                ],
            });
            CachedTexture {
                bind_group,
                bytes: tex_bytes,
                last_used: self.frame_counter,
            }
        });

        self.cache_bytes += tex_bytes;
        self.cache.insert(src.to_string(), loaded);
        self.evict_if_over_budget();
    }

    fn evict_if_over_budget(&mut self) {
        while self.cache_bytes > MAX_IMAGE_CACHE_BYTES {
            let lru_key = self
                .cache
                .iter()
                .filter_map(|(k, v)| v.as_ref().map(|tex| (k.clone(), tex.last_used)))
                .min_by_key(|(_, used)| *used)
                .map(|(k, _)| k);
            let Some(key) = lru_key else {
                break;
            };
            if let Some(Some(removed)) = self.cache.remove(&key) {
                self.cache_bytes = self.cache_bytes.saturating_sub(removed.bytes);
            }
        }
    }

    pub fn trim_memory(&mut self) {
        self.cache.clear();
        self.cache_bytes = 0;
    }

    pub fn cache_stats(&self) -> (usize, usize) {
        (self.cache_bytes, self.cache.len())
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        draws: &[ImageDraw],
        viewport_w: u32,
        viewport_h: u32,
    ) -> Vec<PreparedImageDraw> {
        self.frame_counter = self.frame_counter.wrapping_add(1);
        let mut prepared = Vec::new();
        for d in draws {
            if d.scissor[2] == 0 || d.scissor[3] == 0 || d.rect[2] <= 0.0 || d.rect[3] <= 0.0 {
                continue;
            }
            self.ensure_loaded(device, queue, &d.src);
            if self.cache.get(&d.src).and_then(|o| o.as_ref()).is_none() {
                continue;
            }

            let uniform = ImageUniform {
                viewport: [viewport_w as f32, viewport_h as f32],
                radius: d.radius,
                opacity: d.opacity,
                rect: d.rect,
            };
            let buf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("prism-img-uniform"),
                contents: bytemuck::bytes_of(&uniform),
                usage: wgpu::BufferUsages::UNIFORM,
            });
            let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("prism-img-uniform-bg"),
                layout: &self.uniform_layout,
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: buf.as_entire_binding(),
                }],
            });
            prepared.push(PreparedImageDraw {
                uniform_bind_group,
                src: d.src.clone(),
                scissor: d.scissor,
            });
        }
        prepared
    }

    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        prepared: &'a [PreparedImageDraw],
        viewport_w: u32,
        viewport_h: u32,
    ) {
        if prepared.is_empty() {
            return;
        }
        pass.set_pipeline(&self.pipeline);
        for item in prepared {
            if let Some(Some(tex)) = self.cache.get(&item.src) {
                pass.set_scissor_rect(
                    item.scissor[0],
                    item.scissor[1],
                    item.scissor[2],
                    item.scissor[3],
                );
                pass.set_bind_group(0, &item.uniform_bind_group, &[]);
                pass.set_bind_group(1, &tex.bind_group, &[]);
                pass.draw(0..6, 0..1);
            }
        }
        pass.set_scissor_rect(0, 0, viewport_w, viewport_h);
    }
}
