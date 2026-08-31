use wgpu::{Device, Queue, Surface, SurfaceConfiguration};
use tracing::{error, info, warn, info_span};
use winit::{dpi::PhysicalSize, window::{Window}};

use std::sync::Arc;

use crate::renderer::RenderOutcome::{FATAL, SKIPPED};

pub enum RenderOutcome {
    OK,
    SKIPPED,
    FATAL,
}

pub struct Renderer {
    pub window: Arc<Window>,
    device: Device,
    queue: Queue,
    surface: Surface<'static>,
    surface_config: SurfaceConfiguration,
}

impl Renderer {
    pub fn new(window: Arc<Window>, present_mode: wgpu::PresentMode) -> Option<Self> {
        let size = window.inner_size();
    
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor{
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance.create_surface(Arc::clone(&window))
            .map_err(|err| error!("An error occured while creating surface: {err}"))
            .ok()?;

        let adapter = match pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions{
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        })) {
            Some(x) => x,
            None => {
                error!("Failed to create an adapter");

                return None;
            }
        };

        let formats = surface.get_capabilities(&adapter).formats;

        let format = formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(formats[0]);

        let has_timestamp_feature = adapter.features().contains(wgpu::Features::TIMESTAMP_QUERY);
        let mut features = wgpu::Features::default();

        if has_timestamp_feature {
            features = features.union(wgpu::Features::TIMESTAMP_QUERY);
        }

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor{
            label: Some(&String::from("default-device")),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: wgpu::MemoryHints::Performance,
        }, None))
            .map_err(|err| error!("Failed to create device: {err}"))
            .ok()?;

        let adapter_info = adapter.get_info();
        
        info!("Adapter info: {adapter_info :?}");

        let default_surface_config = match surface.get_default_config(&adapter, size.width, size.height) {
            Some(x) => x,
            None => {
                error!("Failed to create default surface config");

                return None;
            }
        };

        let surface_config = wgpu::SurfaceConfiguration{
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            width: size.width,
            height: size.height,
            format,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            present_mode,
            view_formats: vec![default_surface_config.format],
            desired_maximum_frame_latency: 2,
        };

        Some(Self {
            window: Arc::clone(&window),
            device,
            queue,
            surface,
            surface_config,
        })
    }

    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        self.surface_config.width = new_size.width;
        self.surface_config.height = new_size.height;

        self.surface.configure(&self.device, &self.surface_config);
    }

    pub fn render(&mut self, color: wgpu::Color) -> RenderOutcome {
        let current_texture = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(e @ (wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated)) => {
                warn!("skipping render for this frame. wgpu surface is {e}");
                self.surface.configure(&self.device, &self.surface_config);
                return SKIPPED;
            }
            Err(wgpu::SurfaceError::Timeout) => {
                warn!("skipping render for this frame. wgpu surface timeout!");
                return SKIPPED;
            }
            Err(e @ (wgpu::SurfaceError::OutOfMemory | wgpu::SurfaceError::Other)) => {
                error!("Fatal error occured. Application will exit. {e}");
                return FATAL;
            },
        };

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor{
            label: Some("default-render-loop-command-encoder"),
        });

        let render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("default-render-pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment{
                view: &current_texture.texture.create_view(&wgpu::TextureViewDescriptor{
                    ..Default::default()
                }),
                ops: wgpu::Operations{
                    load: wgpu::LoadOp::Clear(color),
                    store: wgpu::StoreOp::Store,
                },
                resolve_target: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        drop(render_pass);

        {
            let _submit_span = info_span!("render-submit").entered();
            self.queue.submit([encoder.finish()]);
        }

        {
            let _present = info_span!("render-present").entered();
            current_texture.present();
        }

        return RenderOutcome::OK;
    }
}
