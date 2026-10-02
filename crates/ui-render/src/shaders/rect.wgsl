struct OutlineColor {
    top: vec4f,
    right: vec4f,
    bottom: vec4f,
    left: vec4f,
}

struct Outline {
    color: OutlineColor,
    size: vec4f,
}

struct RectInstance {
    scaled_pos_x: f32,
    scaled_pos_y: f32,
    width: f32,
    height: f32,
    color: vec4f,
    radii: vec4f,
    outline_index: u32,
}

@group(0) @binding(0) var<uniform> ortho_projection_matrix: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> rect_instances: array<RectInstance>;
@group(0) @binding(2) var<storage, read> outline_list: array<Outline>;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
    @location(1) @interpolate(flat) radii: vec4f,
    @location(2) @interpolate(flat) center: vec2f,
    @location(3) @interpolate(flat) size: vec2f,
    @location(4) @interpolate(flat) outline_index: u32,
}

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    @builtin(instance_index) ii: u32,
) -> VsOut {
    var rect = rect_instances[ii];
    let outline = outline_list[rect.outline_index];

    rect.width += (outline.size.y + outline.size.w) * 2.0;
    rect.height += (outline.size.x + outline.size.z) * 2.0;

    let vertices = array<vec2f, 4>(
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y), // top-left
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y), // top-right
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y + rect.height), // bottom-right
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y + rect.height), // bottom-left
    );
    let indices = array<u32, 6>(3, 1, 0, 3, 2, 1);

    var center_x = (rect.scaled_pos_x + (rect.scaled_pos_x + rect.width)) / 2.0;
    var center_y = (rect.scaled_pos_y + (rect.scaled_pos_y + rect.height)) / 2.0;

    center_x -= (outline.size.y - outline.size.w);
    center_y -= (outline.size.z - outline.size.x);

    var out: VsOut;

    out.pos = ortho_projection_matrix * vec4f(vertices[indices[vi]], 0.0, 1.0);
    out.color = rect.color;
    out.radii = rect.radii;
    out.center = vec2f(center_x, center_y);
    out.size = vec2f(rect.width, rect.height);
    out.outline_index = rect.outline_index;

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
    let outline = outline_list[in.outline_index];

    let outer_half_size = in.size / 2.0;
    let outer_sdf = sdf_round_percorner(in.pos.xy, in.center, outer_half_size, in.radii);

    let inner_half_size = outer_half_size - vec2f((outline.size.y + outline.size.w)/2.0, (outline.size.x + outline.size.z)/2.0);
    let inner_sdf = sdf_round_percorner(in.pos.xy, in.center, inner_half_size, in.radii);

    let outer_aa_width = max(fwidth(outer_sdf), 0.0001);
    let outer_coverage_bounds = vec2f(-0.5 * outer_aa_width, 0.5 * outer_aa_width);
    let outer_coverage = 1.0 - smoothstep(outer_coverage_bounds.x, outer_coverage_bounds.y, outer_sdf);

    let inner_aa_width = max(fwidth(inner_sdf), 0.0001);
    let inner_coverage_bounds = vec2f(-0.5 * inner_aa_width, 0.5 * inner_aa_width);
    let inner_coverage = 1.0 - smoothstep(inner_coverage_bounds.x, inner_coverage_bounds.y, inner_sdf);

    // premultiply each layer, then blend between them at the inner edge
    let fill   = vec4f(in.color.rgb * in.color.a, in.color.a);
    let border = vec4f(outline.color.top.rgb * outline.color.top.a, outline.color.top.a);
    let blended = mix(border, fill, inner_coverage);

    // the outer edge fades the whole thing out
    return blended * outer_coverage;
}
