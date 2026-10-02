struct RectInstance {
    scaled_pos_x: f32,
    scaled_pos_y: f32,
    width: f32,
    height: f32,
    color: vec4f,
    radii: vec4f,
}

@group(0) @binding(0) var<uniform> ortho_projection_matrix: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> rect_instances: array<RectInstance>;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) @interpolate(flat) radii: vec4f,
    @location(2) @interpolate(flat) center: vec2f,
    @location(3) @interpolate(flat) size: vec2f,
}

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    @builtin(instance_index) ii: u32,
) -> VsOut {
    let rect = rect_instances[ii];

    let vertices = array<vec2f, 4>(
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y), // top-left
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y), // top-right
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y + rect.height), // bottom-right
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y + rect.height), // bottom-left
    );
    let indices = array<u32, 6>(3, 1, 0, 3, 2, 1);

    let center_x = (rect.scaled_pos_x + (rect.scaled_pos_x + rect.width)) / 2.0;
    let center_y = (rect.scaled_pos_y + (rect.scaled_pos_y + rect.height)) / 2.0;

    var out: VsOut;

    out.pos = ortho_projection_matrix * vec4f(vertices[indices[vi]], 0.0, 1.0);
    out.color = rect.color;
    out.radii = rect.radii;
    out.center = vec2f(center_x, center_y);
    out.size = vec2f(rect.width, rect.height);

    return out;
}

fn sdf_round_percorner(pixel: vec2f, center: vec2f, half_size: vec2f, radii: vec4f) -> f32 {
    let p = pixel - center;

    let r1 = select(radii.z, radii.x, p.y > 0.0);
    let r2 = select(radii.w, radii.y, p.y > 0.0);
    let r = select(r2, r1, p.x > 0.0);

    let d = abs(p) - (half_size - r);
    let is_corner = d.x > 0.0 && d.y > 0.0;
    return select(max(d.x, d.y), length(d), is_corner) - r;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    let sdf = sdf_round_percorner(in.pos.xy, in.center, in.size / 2.0, in.radii);
    let aa_width = max(fwidth(sdf), 0.0001);
    let coverage = 1.0 - smoothstep(-0.5 * aa_width, 0.5 * aa_width, sdf);
    let alpha = in.color.a * coverage;

    return vec4f(in.color.rgb * alpha, alpha);
}
