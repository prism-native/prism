struct Globals {
    viewport: vec2<f32>,
    _pad: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> globals: Globals;

struct InstanceInput {
    @location(0) rect: vec4<f32>,         // x, y, w, h (physical px)
    @location(1) bg_color: vec4<f32>,     // rgba top
    @location(2) bg_color_end: vec4<f32>, // rgba bottom (gradient)
    @location(3) border_color: vec4<f32>, // rgba
    @location(4) params: vec4<f32>,       // radius, border_width, blur_softness, 0
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) local_pos: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) bg_color: vec4<f32>,
    @location(3) bg_color_end: vec4<f32>,
    @location(4) border_color: vec4<f32>,
    @location(5) radius: f32,
    @location(6) border_width: f32,
    @location(7) softness: f32,
    @location(8) uv_y: f32,
};

@vertex
fn vs_main(
    @builtin(vertex_index) vertex_index: u32,
    inst: InstanceInput,
) -> VertexOutput {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0),
        vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 1.0),
    );

    let uv = corners[vertex_index];
    let size = inst.rect.zw;
    let pixel_pos = inst.rect.xy + uv * size;

    let ndc_x = (pixel_pos.x / globals.viewport.x) * 2.0 - 1.0;
    let ndc_y = 1.0 - (pixel_pos.y / globals.viewport.y) * 2.0;

    var out: VertexOutput;
    out.clip_position = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.local_pos = uv * size;
    out.size = size;
    out.bg_color = inst.bg_color;
    out.bg_color_end = inst.bg_color_end;
    out.border_color = inst.border_color;
    out.radius = min(inst.params.x, min(size.x, size.y) * 0.5);
    out.border_width = inst.params.y;
    out.softness = inst.params.z;
    out.uv_y = uv.y;
    return out;
}

fn sd_rounded_box(p: vec2<f32>, half_size: vec2<f32>, r: f32) -> f32 {
    let q = abs(p) - half_size + vec2<f32>(r, r);
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2<f32>(0.0, 0.0))) - r;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let half_size = in.size * 0.5;
    let p = in.local_pos - half_size;

    if (in.softness > 0.01) {
        let inset_half = max(half_size - vec2<f32>(in.softness, in.softness), vec2<f32>(1.0, 1.0));
        let dist = sd_rounded_box(p, inset_half, min(in.radius, min(inset_half.x, inset_half.y)));
        let alpha = 1.0 - smoothstep(-in.softness * 0.25, in.softness, dist);
        if (alpha <= 0.001) {
            discard;
        }
        return vec4<f32>(in.bg_color.rgb, in.bg_color.a * alpha);
    }

    let dist = sd_rounded_box(p, half_size, in.radius);
    let aa = max(fwidth(dist), 0.5);
    let outer_alpha = 1.0 - smoothstep(-aa, aa, dist);
    if (outer_alpha <= 0.001) {
        discard;
    }

    var color = mix(in.bg_color, in.bg_color_end, in.uv_y);
    if (in.border_width > 0.0 && in.border_color.a > 0.0) {
        let inner_dist = dist + in.border_width;
        let border_factor = smoothstep(-aa, aa, inner_dist);
        color = mix(color, in.border_color, border_factor);
    }

    return vec4<f32>(color.rgb, color.a * outer_alpha);
}
