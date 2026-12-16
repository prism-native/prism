use bytemuck::{Pod, Zeroable};
use prism_core::Color;
use wgpu::util::DeviceExt;

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct GlobalsUniform {
    pub viewport: [f32; 2],
    pub _pad: [f32; 2],
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct QuadInstance {
    pub rect: [f32; 4],
    pub bg_color: [f32; 4],
    pub bg_color_end: [f32; 4],
    pub border_color: [f32; 4],
    pub params: [f32; 4],
}

impl QuadInstance {
    const ATTRIBS: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
        0 => Float32x4,
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
        4 => Float32x4,
    ];

    fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<QuadInstance>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBS,
        }
    }
}

pub struct ClippedQuad {
    pub instance: QuadInstance,
    pub scissor: [u32; 4],
}

impl ClippedQuad {
    pub fn push_if_visible(
        list: &mut Vec<Self>,
        scissor: [u32; 4],
        rect: [f32; 4],
        bg: Color,
        border: Color,
        radius: f32,
        border_w: f32,
    ) {
        Self::push_gradient(list, scissor, rect, bg, bg, border, radius, border_w, 0.0);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push_gradient(
        list: &mut Vec<Self>,
        scissor: [u32; 4],
        rect: [f32; 4],
        bg_top: Color,
        bg_bottom: Color,
        border: Color,
        radius: f32,
        border_w: f32,
        softness: f32,
    ) {
        if scissor[2] == 0 || scissor[3] == 0 || rect[2] <= 0.0 || rect[3] <= 0.0 {
            return;
        }
        list.push(Self {
            instance: QuadInstance {
                rect,
                bg_color: bg_top.to_array(),
                bg_color_end: bg_bottom.to_array(),
                border_color: border.to_array(),
                params: [radius, border_w, softness, 0.0],
            },
            scissor,
        });
    }
}

pub struct QuadPipeline {
    pipeline: wgpu::RenderPipeline,
    globals_buffer: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,
}

impl QuadPipeline {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        width: u32,
        height: u32,
    ) -> Self {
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
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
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
            multiview_mask: None,
            cache: None,
        });

        Self {
            pipeline,
            globals_buffer,
            globals_bind_group,
        }
    }

    pub fn update_viewport(&self, queue: &wgpu::Queue, width: u32, height: u32) {
        let globals = GlobalsUniform {
            viewport: [width as f32, height as f32],
            _pad: [0.0, 0.0],
        };
        queue.write_buffer(&self.globals_buffer, 0, bytemuck::bytes_of(&globals));
    }

    pub fn create_instance_buffer(
        &self,
        device: &wgpu::Device,
        quads: &[ClippedQuad],
    ) -> Option<wgpu::Buffer> {
        if quads.is_empty() {
            return None;
        }
        let instances: Vec<QuadInstance> = quads.iter().map(|q| q.instance).collect();
        Some(
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("prism-quad-instances"),
                contents: bytemuck::cast_slice(&instances),
                usage: wgpu::BufferUsages::VERTEX,
            }),
        )
    }

    pub fn draw<'a>(
        &'a self,
        pass: &mut wgpu::RenderPass<'a>,
        buffer: &'a wgpu::Buffer,
        quads: &[ClippedQuad],
        viewport_w: u32,
        viewport_h: u32,
    ) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.globals_bind_group, &[]);
        pass.set_vertex_buffer(0, buffer.slice(..));

        let mut start = 0usize;
        while start < quads.len() {
            let sc = quads[start].scissor;
            let mut end = start + 1;
            while end < quads.len() && quads[end].scissor == sc {
                end += 1;
            }
            pass.set_scissor_rect(sc[0], sc[1], sc[2], sc[3]);
            pass.draw(0..6, start as u32..end as u32);
            start = end;
        }
        pass.set_scissor_rect(0, 0, viewport_w, viewport_h);
    }
}
