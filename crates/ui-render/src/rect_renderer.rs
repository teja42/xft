use bytemuck::{Pod, Zeroable, bytes_of};
use wgpu::util::DeviceExt;

use crate::Scene;
use ui_math::Rgbaf32unorm;

const MAX_INSTANCES: u64 = 10_000;

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct RectInstance {
    pub scaled_pos_x: f32,
    pub scaled_pos_y: f32,
    pub width: f32,
    pub height: f32,
    pub color: Rgbaf32unorm,
    pub radii: [f32; 4],
}

pub struct RectRenderer {
    uniform_buffer: wgpu::Buffer,
    storage_buffer: wgpu::Buffer,
    render_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
    rect_instances: Vec<RectInstance>,
    instance_count: usize,
}

impl RectRenderer {
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        scaled_width: f32,
        scaled_height: f32,
        color_target: wgpu::TextureFormat,
    ) -> Self {
        let ortho_projection_matrix = ui_math::Transform2D::ortho(scaled_width, scaled_height);

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("rect-renderer-uni-buffer"),
            contents: bytemuck::bytes_of(&ortho_projection_matrix),
            usage: wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::UNIFORM,
        });

        let storage_buffer = Self::make_storage_buffer(
            device,
            std::mem::size_of::<RectInstance>() as u64 * MAX_INSTANCES,
        );

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("rect-renderer-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let shader_module_descriptor = wgpu::include_wgsl!("./shaders/rect.wgsl");
        let shader_module = device.create_shader_module(shader_module_descriptor);

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rect-renderer-pipeline"),
            layout: Some(
                &device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                    label: Some("rect-renderer-pipeline-layout"),
                    bind_group_layouts: &[&bind_group_layout],
                    push_constant_ranges: &[],
                }),
            ),
            vertex: wgpu::VertexState {
                module: &shader_module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader_module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: color_target,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::all(),
                })],
            }),
            multiview: None,
            cache: None,
        });

        let x = Self {
            render_pipeline,
            bind_group: Self::make_bind_group(
                device,
                &bind_group_layout,
                &uniform_buffer,
                &storage_buffer,
            ),
            bind_group_layout,
            storage_buffer,
            uniform_buffer,
            rect_instances: Vec::new(),
            instance_count: 0,
        };

        x.update_screen_size(&queue, scaled_width, scaled_height);

        x
    }

    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene: &Scene) {
        self.upload_storage_buffer(device, queue, scene);
        self.instance_count = scene.get_rect_iter().len();
    }

    fn upload_storage_buffer(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, scene: &Scene) {
        self.rect_instances.clear();

        scene.get_rect_iter().for_each(|sr| {
            let ri = RectInstance {
                scaled_pos_x: sr.origin.x.into(),
                scaled_pos_y: sr.origin.y.into(),
                width: sr.width.into(),
                height: sr.height.into(),
                color: sr.color,
                radii: [
                    sr.radii.top_left.0,
                    sr.radii.top_right.0,
                    sr.radii.bottom_right.0,
                    sr.radii.bottom_left.0,
                ],
            };

            self.rect_instances.push(ri);
        });

        let obj_size = self.rect_instances.len() * std::mem::size_of::<RectInstance>();
        let obj_size = obj_size as u64;
        let buffer_size = self.storage_buffer.size();

        if obj_size > buffer_size {
            let new_size = (obj_size as f64 * 1.5).ceil() as u64;

            self.storage_buffer = Self::make_storage_buffer(device, new_size);
            self.bind_group = Self::make_bind_group(
                device,
                &self.bind_group_layout,
                &self.uniform_buffer,
                &self.storage_buffer,
            );
        }

        queue.write_buffer(
            &self.storage_buffer,
            0,
            bytemuck::cast_slice(self.rect_instances.as_slice()),
        );
    }

    pub fn update_screen_size(&self, queue: &wgpu::Queue, scaled_width: f32, scaled_height: f32) {
        let ortho_projection_matrix = ui_math::Transform2D::ortho(scaled_width, scaled_height);

        queue.write_buffer(&self.uniform_buffer, 0, bytes_of(&ortho_projection_matrix));
    }

    fn make_storage_buffer(device: &wgpu::Device, size: u64) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rect-renderer-storage-buffer"),
            size,
            usage: wgpu::BufferUsages::VERTEX
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        })
    }

    fn make_bind_group(
        device: &wgpu::Device,
        bgl: &wgpu::BindGroupLayout,
        uniform_buffer: &wgpu::Buffer,
        storage_buffer: &wgpu::Buffer,
    ) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("rect-renderer-bg"),
            layout: bgl,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: storage_buffer.as_entire_binding(),
                },
            ],
        })
    }

    pub fn render(&self, pass: &mut wgpu::RenderPass) {
        if self.instance_count == 0 {
            return;
        }

        pass.set_pipeline(&self.render_pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..6, 0..self.instance_count as u32);
    }
}
