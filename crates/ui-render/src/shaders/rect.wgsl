struct Outline {
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    size: f32,
}

struct BorderColor {
    top_left: vec4f,
    top_right: vec4f,
    bottom_right: vec4f,
    bottom_left: vec4f,
}

struct Border {
    size: vec4f,
    color: BorderColor,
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
}

@group(0) @binding(0) var<uniform> ortho_projection_matrix: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> rect_instances: array<RectInstance>;
@group(0) @binding(2) var<storage, read> outline_list: array<Outline>;
@group(0) @binding(3) var<storage, read> border_list: array<Border>;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(1) @interpolate(flat) fill_center: vec2f,
    @location(2) @interpolate(flat) border_center: vec2f,
    @location(3) @interpolate(flat) outline_center: vec2f,
    @location(4) @interpolate(flat) bounding_box_size: vec2f,
    @location(5) @interpolate(flat) instance_index: u32,
}

@vertex
fn vs_main(
    @builtin(vertex_index) vi: u32,
    @builtin(instance_index) ii: u32,
) -> VsOut {
    var rect = rect_instances[ii];
    let outline = outline_list[rect.outline_index];
    let border = border_list[rect.border_index];

    rect.width += outline.size * 2.0;
    rect.height += outline.size * 2.0;

    let vertices = array<vec2f, 4>(
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y), // top-left
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y), // top-right
        vec2f(rect.scaled_pos_x + rect.width, rect.scaled_pos_y + rect.height), // bottom-right
        vec2f(rect.scaled_pos_x, rect.scaled_pos_y + rect.height), // bottom-left
    );
    let indices = array<u32, 6>(3, 1, 0, 3, 2, 1);

    let outline_center_x = (rect.scaled_pos_x + (rect.scaled_pos_x + rect.width)) / 2.0;
    let outline_center_y = (rect.scaled_pos_y + (rect.scaled_pos_y + rect.height)) / 2.0;

    let border_center_x = outline_center_x;
    let border_center_y = outline_center_y;

    let fill_center_x = outline_center_x - (border.size.y - border.size.w);
    let fill_center_y = outline_center_y - (border.size.z - border.size.x);

    var out: VsOut;

    out.pos = ortho_projection_matrix * vec4f(vertices[indices[vi]], 0.0, 1.0);
    out.fill_center = vec2f(fill_center_x, fill_center_y);
    out.border_center = vec2f(border_center_x, border_center_y);
    out.outline_center = vec2f(outline_center_x, outline_center_y);
    out.bounding_box_size = vec2f(rect.width, rect.height);
    out.instance_index = ii;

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

struct FragmentOutput {
    @location(0) color: vec4f,
    @location(1) debug: vec4f,
}

@fragment
fn fs_main(in: VsOut) -> FragmentOutput {
    var output: FragmentOutput;

    let rect = rect_instances[in.instance_index];
    let outline = outline_list[rect.outline_index];
    var outline_color = vec4f(outline.r, outline.g, outline.b, outline.a);
    let outline_center = in.fill_center;

    let outline_radii = rect.radii + outline.size;
    let outline_half_size = in.bounding_box_size / 2.0;
    let outline_sdf = sdf_round_percorner(in.pos.xy, outline_center, outline_half_size, outline_radii);

    let fill_half_size = vec2f(
        in.bounding_box_size.x - (outline.size * 2.0),
        in.bounding_box_size.y - (outline.size * 2.0),
    ) / 2.0;
    let fill_sdf = sdf_round_percorner(in.pos.xy, in.fill_center, fill_half_size, rect.radii);

    var color: vec4f;

    let fill_coverage = clamp(0.5 - fill_sdf, 0.0, 1.0);
    let outline_coverage = clamp(0.5 - outline_sdf, 0.0, 1.0);

    let fill_color = vec4f(rect.color.rgb * rect.color.a, rect.color.a);
    outline_color = vec4f(outline_color.rgb * outline_color.a, outline_color.a);

    color = mix(outline_color, fill_color, fill_coverage) * outline_coverage;

    output.color = color;
    output.debug = vec4f(fill_sdf, fill_coverage, outline_sdf, outline_coverage);

    return output;
}
