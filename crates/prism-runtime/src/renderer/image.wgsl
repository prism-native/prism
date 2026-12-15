struct ImageUniform {
    viewport: vec2<f32>,
    radius: f32,
    opacity: f32,
    rect: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> info: ImageUniform;

@group(1) @binding(0)
var img_tex: texture_2d<f32>;
@group(1) @binding(1)
var img_sampler: sampler;

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) local_pos: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vertex_index: u32) -> VertexOutput {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );

    let uv = corners[vertex_index];
    let size = info.rect.zw;
    let pixel_pos = info.rect.xy + uv * size;

    let ndc_x = (pixel_pos.x / info.viewport.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (pixel_pos.y / info.viewport.y) * 2.0;

    var out: VertexOutput;
    out.clip_position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.uv = uv;
    out.local_pos = uv * size;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let half_size = info.rect.zw * 0.5;
    let r = min(info.radius, min(half_size.x, half_size.y));
    let dist = sd_rounded_box(in.local_pos - half_size, half_size, r);
    let aa = max(fwidth(dist), 0.5);
    let mask = 1.0 - smoothstep(-aa, aa, dist);
    if (mask <= 0.001) {
        discard;
    }

    let sample = textureSample(img_tex, img_sampler, in.uv);
    return vec4<f32>(sample.rgb, sample.a * info.opacity * mask);
}
