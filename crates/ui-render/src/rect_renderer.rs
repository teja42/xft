use bytemuck::{Pod, Zeroable, bytes_of};

use ui_math::Rgbaf32unorm;
use wgpu::util::DeviceExt;

const MAX_INSTANCES: u64 = 10_000;

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct RectInstance {
    pub scaled_pos_x: f32,
    pub scaled_pos_y: f32,
    pub width: f32,
    pub height: f32,
    pub color: Rgbaf32unorm,
}

pub struct RectRenderer {
    instances: Vec<RectInstance>,
    uniform_buffer: wgpu::Buffer,
    storage_buffer: wgpu::Buffer,
    render_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    bind_group: wgpu::BindGroup,
}

pub enum RemoveRectInstanceError {
    OutOfRange,
}

pub enum AddRectInstanceError {
    MaxInstancesExceeded,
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
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::UNIFORM,
        });

        let storage_buffer = device.create_buffer(&wgpu::BufferDescriptor{
            label: Some("rect-renderer-storage-buffer"),
            size: std::mem::size_of::<RectInstance>() as u64 * MAX_INSTANCES,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor{
            label: Some("rect-renderer-bgl"),
            entries: &[
                wgpu::BindGroupLayoutEntry{
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry{
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage {
                            read_only: true,
                        },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ]
        });

        let shader_module_descriptor = wgpu::include_wgsl!("./shaders/rect.wgsl");
        let shader_module = device.create_shader_module(shader_module_descriptor);

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rect-renderer-pipeline"),
            layout: Some(&device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor{
                label: Some("rect-renderer-pipeline-layout"),
                bind_group_layouts: &[&bind_group_layout],
                push_constant_ranges: &[],
            })),
            vertex: wgpu::VertexState{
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
            multisample: wgpu::MultisampleState{
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            fragment: Some(wgpu::FragmentState{
                module: &shader_module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState{
                    format: color_target,
                    blend: None,
                    write_mask: wgpu::ColorWrites::all(),
                })],
            }),
            multiview: None,
            cache: None,
        });

        let x = Self {
            render_pipeline,
            bind_group: Self::make_bind_group(device, &bind_group_layout, &uniform_buffer, &storage_buffer),
            bind_group_layout,
            storage_buffer,
            uniform_buffer,
            instances: vec![],
        };

        x.update_screen_size(&queue, scaled_width, scaled_height);

        x
    }

    pub fn add_instance(&mut self, ri: RectInstance) -> Result<(), AddRectInstanceError> {
        if self.instances.len() as u64 >= MAX_INSTANCES {
            return Err(AddRectInstanceError::MaxInstancesExceeded);
        }
    
        self.instances.push(ri);
        Ok(())
    }

    pub fn remove_instance(&mut self, index: usize) -> Result<(), RemoveRectInstanceError> {
        if self.instances.len() >= index {
            return Err(RemoveRectInstanceError::OutOfRange);
        }

        self.instances.swap_remove(index);
        Ok(())
    }

    pub fn get_mut_instances(&mut self) -> impl Iterator<Item = &mut RectInstance> {
        self.instances.iter_mut()
    }

    pub fn prepare(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        self.upload_storage_buffer(queue);
        self.bind_group = Self::make_bind_group(device, &self.bind_group_layout, &self.uniform_buffer, &self.storage_buffer);
    }

    fn upload_storage_buffer(&self, queue: &wgpu::Queue) {
        queue.write_buffer(&self.storage_buffer, 0, bytemuck::cast_slice(self.instances.as_slice()));
    }

    pub fn update_screen_size(&self, queue: &wgpu::Queue, scaled_width: f32, scaled_height: f32) {
        let ortho_projection_matrix = ui_math::Transform2D::ortho(scaled_width, scaled_height);

        queue.write_buffer(&self.uniform_buffer, 0, bytes_of(&ortho_projection_matrix));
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
                wgpu::BindGroupEntry{
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry{
                    binding: 1,
                    resource: storage_buffer.as_entire_binding(),
                }
            ],
        })
    }

    pub fn render(&self, pass: &mut wgpu::RenderPass) {
        if self.instances.len() == 0 {
            return;
        }

        let num_instances = self.instances.len() as u32;

        pass.set_pipeline(&self.render_pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.draw(0..6, 0..num_instances);
    }
}
