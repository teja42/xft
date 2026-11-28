struct Outline {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    size: f32,
}

struct Border {
    size: vec4f,
    color: vec4f,
}

struct Shadow {
    offset: vec2f,
    spread: f32,
    blur: f32,
    color: vec4f,
}

struct RectInstance {
    scaled_pos_x: f32,
    scaled_pos_y: f32,
    width: f32,
    height: f32,
    color: vec4f,
    radii: vec4f,
    outline_index: u32,
    border_index: u32,
    outer_shadow_index: u32,
}

@group(0) @binding(0) var<uniform> ortho_projection_matrix: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> rect_instances: array<RectInstance>;
@group(0) @binding(2) var<storage, read> outline_list: array<Outline>;
@group(0) @binding(3) var<storage, read> border_list: array<Border>;
@group(0) @binding(4) var<storage, read> outer_shadow_list: array<Shadow>;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(1) @interpolate(flat) fill_center: vec2f,
    @location(2) @interpolate(flat) outline_and_border_center: vec2f,
    @location(3) @interpolate(flat) outer_shadow_center: vec2f,
    @location(4) @interpolate(flat) instance_index: u32,
    @location(5) @interpolate(flat) vertices1: vec4f,
    @location(6) @interpolate(flat) vertices2: vec4f,
}

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    @builtin(instance_index) ii: u32,
) -> VsOut {
    var rect = rect_instances[ii];
    let outline = outline_list[rect.outline_index];
    let border = border_list[rect.border_index];
    let outer_shadow = outer_shadow_list[rect.outer_shadow_index];

    let outer_shadow_box_size = get_outer_shadow_box_size(rect.width, rect.height, outer_shadow.spread, outer_shadow.blur);

    var vertices = array<vec2f, 4>(
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y), // top-left
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y), // top-right
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y + rect.height), // bottom-right
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y + rect.height), // bottom-left
    );
    let indices = array<u32, 6>(3, 1, 0, 3, 2, 1);

    let outline_center_x = ((rect.scaled_pos_x + 0.5) + (rect.scaled_pos_x + 0.5 + rect.width)) * 0.5;
    let outline_center_y = ((rect.scaled_pos_y + 0.5) + (rect.scaled_pos_y + 0.5 + rect.height)) * 0.5;

    let fill_center_x = outline_center_x - (border.size.y - border.size.w);
    let fill_center_y = outline_center_y - (border.size.z - border.size.x);

    let outer_shadow_center_x = outline_center_x + outer_shadow.offset.x;
    let outer_shadow_center_y = outline_center_y + outer_shadow.offset.y;

    // manipulate vertex positions - end
    vertices[0] += vec2f(
        min(outline_center_x - rect.width - outline.size, outer_shadow_center_x - outer_shadow_box_size.x),
        min(outline_center_y - rect.height - outline.size, outer_shadow_center_y - outer_shadow_box_size.y),
    );

    vertices[1] += vec2f(
        min(outline_center_x + rect.width + outline.size, outer_shadow_center_x + outer_shadow_box_size.x),
        min(outline_center_y - rect.height - outline.size, outer_shadow_center_y - outer_shadow_box_size.y),
    );

    vertices[2] += vec2f(
        min(outline_center_x + rect.width + outline.size, outer_shadow_center_x + outer_shadow_box_size.x),
        min(outline_center_y + rect.height + outline.size, outer_shadow_center_y + outer_shadow_box_size.y),
    );

    vertices[3] += vec2f(
        min(outline_center_x - rect.width - outline.size, outer_shadow_center_x - outer_shadow_box_size.x),
        min(outline_center_y + rect.height + outline.size, outer_shadow_center_y + outer_shadow_box_size.y),
    );
    // manipulate vertex positions - end

    var out: VsOut;

    out.pos = ortho_projection_matrix * vec4f(vertices[indices[vi]], 0.0, 1.0);
    out.fill_center = vec2f(fill_center_x, fill_center_y);
    out.outline_and_border_center = vec2f(outline_center_x, outline_center_y);
    out.outer_shadow_center = vec2f(outer_shadow_center_x, outer_shadow_center_y);
    out.instance_index = ii;
    out.vertices1 = vec4f(
        vertices[0],
        vertices[1],
    );
    out.vertices2 = vec4f(
        vertices[2],
        vertices[3],
    );

    return out;
}

fn sdf_round_percorner(pixel: vec2f, center: vec2f, half_size: vec2f, radii: vec4f) -> f32 {
    let p = pixel - center;

    let tl = radii.x;
    let tr = radii.y;
    let br = radii.z;
    let bl = radii.w;

    let r1 = select(vec2f(tl, bl), vec2f(tr, br), p.x > 0.0);
    let r = select(r1.x, r1.y, p.y > 0.0);

    let d = abs(p) - (half_size - r);
    let is_corner = d.x > 0.0 && d.y > 0.0;
    return select(max(d.x, d.y), length(d), is_corner) - r;
}

fn clamp_radii(r: vec4f, half_size: vec2f) -> vec4f {
    return min(r, vec4f(max(min(half_size.x, half_size.y), 0.0)));
}

fn get_outer_shadow_box_size(
    rect_width: f32,
    rect_height: f32,
    spread: f32,
    blur: f32,
) -> vec2f {
    var outer_shadow_box_size = vec2f(rect_width, rect_height)
        + (spread * 2.0)
        + (blur * 2.0);
    outer_shadow_box_size = max(outer_shadow_box_size, vec2f(0.0));

    return outer_shadow_box_size;
}

const SQRT2: f32 = 1.4142135623730951;

// Abramowitz-Stegun 7.1.26, max error ~1.5e-7
fn erf(x: f32) -> f32 {
    let s = sign(x);
    let a = abs(x);
    let t = 1.0 / (1.0 + 0.3275911 * a);
    let poly = ((((1.061405429 * t - 1.453152027) * t + 1.421413741) * t
                - 0.284496736) * t + 0.254829592) * t;
    return s * (1.0 - poly * exp(-a * a));
}

// Coverage of a Gaussian-blurred shape at a point.
// sdf: signed distance to the shape edge (negative inside), in px
// blur: CSS blur radius in px (CSS defines sigma = blur / 2)
fn shadow_coverage(sdf: f32, blur: f32) -> f32 {
    let sigma = blur * 0.5;
    if (sigma < 1e-4) {
        // blur = 0: hard edge, ~1px antialiased
        return clamp(0.5 - sdf, 0.0, 1.0);
    }
    return 0.5 * (1.0 - erf(sdf / (sigma * SQRT2)));
}

// Premultiplied-alpha shadow color
fn shadow(color: vec4<f32>, blur: f32, sdf: f32) -> vec4<f32> {
    let c = shadow_coverage(sdf, blur) * color.a;
    return vec4<f32>(color.rgb * c, c);
}

struct FragmentOutput {
    @location(0) color: vec4f,
    @location(1) debug: vec4f,
}

@fragment
fn fs_main(in: VsOut) -> FragmentOutput {
    var output: FragmentOutput;

    let rect = rect_instances[in.instance_index];
    let border = border_list[rect.border_index];
    let outline = outline_list[rect.outline_index];
    let outer_shadow = outer_shadow_list[rect.outer_shadow_index];

    let outer_shadow_box_size = get_outer_shadow_box_size(rect.width, rect.height, outer_shadow.spread, outer_shadow.blur);
    let outer_shadow_half_size = outer_shadow_box_size * 0.5;

    var outline_color = vec4f(outline.r, outline.g, outline.b, outline.a);
    var border_color: vec4f;
    var fill_color: vec4f;
    var outer_shadow_color: vec4f;

    let outline_radii = vec4f(
        rect.radii.x + select(0.0, border.size.x + outline.size, rect.radii.x != 0),
        select(rect.radii.y, rect.radii.y + border.size.y + outline.size, rect.radii.y != 0),
        select(rect.radii.z, rect.radii.z + border.size.z + outline.size, rect.radii.z != 0),
        select(rect.radii.w, rect.radii.w + border.size.w + outline.size, rect.radii.w != 0),
    );
    let outline_half_size =  (vec2f(rect.width, rect.height) + (outline.size * 2.0)) * 0.5;
    let outline_sdf = sdf_round_percorner(in.pos.xy, in.outline_and_border_center, outline_half_size, clamp_radii(outline_radii, outline_half_size));

    let fill_half_size = vec2f(
        rect.width - (border.size.y + border.size.w),
        rect.height - (border.size.x + border.size.z),
    ) * 0.5;
    let fill_sdf = sdf_round_percorner(in.pos.xy, in.fill_center, fill_half_size, clamp_radii(rect.radii, fill_half_size));

    let border_radii = vec4f(
        select(rect.radii.x, rect.radii.x + border.size.x, rect.radii.x != 0),
        select(rect.radii.y, rect.radii.y + border.size.y, rect.radii.y != 0),
        select(rect.radii.z, rect.radii.z + border.size.z, rect.radii.z != 0),
        select(rect.radii.w, rect.radii.w + border.size.w, rect.radii.w != 0),
    );
    let border_half_size = outline_half_size - outline.size;
    let border_sdf = sdf_round_percorner(in.pos.xy, in.outline_and_border_center, border_half_size, clamp_radii(border_radii, border_half_size));

    let delta = max(outer_shadow.spread + outer_shadow.blur, 0.0);
    let outer_shadow_radii = vec4f(
        rect.radii.x + select(0.0, delta, rect.radii.x != 0),
        select(rect.radii.y, rect.radii.y + delta, rect.radii.y != 0),
        select(rect.radii.z, rect.radii.z + delta, rect.radii.z != 0),
        select(rect.radii.w, rect.radii.w + delta, rect.radii.w != 0),
    );
    let outer_shadow_sdf = sdf_round_percorner(in.pos.xy, in.outer_shadow_center, outer_shadow_half_size, clamp_radii(outer_shadow_radii, outer_shadow_half_size));

    var color: vec4f;

    let fill_coverage = clamp(0.5 - fill_sdf, 0.0, 1.0);
    let border_coverage = clamp(0.5 - border_sdf, 0.0, 1.0);
    let outline_coverage = clamp(0.5 - outline_sdf, 0.0, 1.0);
    let shadow_blur = max(outer_shadow.blur, 1e-4);
    let outer_shadow_coverage = select(shadow_coverage(outer_shadow_sdf, outer_shadow.blur), 1.0, outer_shadow_sdf <= 0 && outer_shadow_sdf >= -3.0);
    // let outer_shadow_coverage = clamp(0.5 - outer_shadow_sdf / (2.0 * outer_shadow.blur), 0.0, 1.0);
    // let outer_shadow_coverage = 1.0 - smoothstep(-outer_shadow.blur, 0.0, outer_shadow_sdf);
    // let outer_shadow_coverage = 0.5 * (1.0 - erf_approx(outer_shadow_sdf / (outer_shadow.blur * 0.45 * 1.41421356)));

    fill_color = vec4f(rect.color.rgb * rect.color.a, rect.color.a);
    border_color = vec4f(border.color.rgb * border.color.a, border.color.a);
    outline_color = vec4f(outline_color.rgb * outline_color.a, outline_color.a);
    outer_shadow_color = vec4f(outer_shadow.color.rgb * outer_shadow.color.a, outer_shadow.color.a);

    color = mix(border_color, fill_color, fill_coverage);
    color = mix(outline_color, color, border_coverage);
    color = mix(outer_shadow_color, color, outline_coverage) * outer_shadow_coverage;

    output.color = color;
    // output.debug = vec4f(outline_half_size, outer_shadow_sdf, outer_shadow_coverage);
    output.debug = vec4f(in.fill_center, in.outline_and_border_center);

    return output;
}
