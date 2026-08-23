struct RectInstance {
    scaled_pos_x: f32,
    scaled_pos_y: f32,
    width: f32,
    height: f32,
    color: vec4f,
}

@group(0) @binding(0) var<uniform> ortho_projection_matrix: mat4x4<f32>;
@group(0) @binding(1) var<storage, read> rect_instances: array<RectInstance>;

struct VsOut {
    @builtin(position) pos: vec4f,
    @location(0) color: vec4f,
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

    var out: VsOut;

    out.pos = ortho_projection_matrix * vec4f(vertices[indices[vi]], 0.0, 1.0);
    out.color = rect.color;

    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4f {
    return vec4f(in.color.rgb * in.color.a, in.color.a);
}
