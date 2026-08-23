use winit::{
    application::ApplicationHandler,
    event_loop::{ActiveEventLoop},
    dpi::PhysicalSize,
    window::{Window},
};
use wgpu::{
    Device,
    Queue,
    Surface,
    SurfaceConfiguration,
    RenderPass,
};
use tracing::{error, info, warn, info_span};

use crate::frame_timer::FrameTimer;

use std::sync::Arc;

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

        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor{
            label: Some(&String::from("default-device")),
            required_features: wgpu::Features::default(),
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

    pub fn render<F>(
        &mut self,
        color: wgpu::Color,
        cb: F,
    ) -> RenderOutcome
    where F: Fn(RenderPass) {
        let current_texture = match self.surface.get_current_texture() {
            Ok(t) => t,
            Err(e @ (wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated)) => {
                warn!("skipping render for this frame. wgpu surface is {e}");
                self.surface.configure(&self.device, &self.surface_config);
                return RenderOutcome::SKIPPED;
            }
            Err(wgpu::SurfaceError::Timeout) => {
                warn!("skipping render for this frame. wgpu surface timeout!");
                return RenderOutcome::SKIPPED;
            }
            Err(e @ (wgpu::SurfaceError::OutOfMemory | wgpu::SurfaceError::Other)) => {
                error!("Fatal error occured. Application will exit. {e}");
                return RenderOutcome::FATAL;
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

        cb(render_pass);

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

pub trait DebugAppHooks {
    fn resumed(&self, debug_app: &DebugApp);
    fn redraw_requested(&self);
    fn render(&self, rp: RenderPass);
}

pub struct DebugApp {
    pub state: Option<Renderer>,
    pub frame_count: u64,
    frame_timer: FrameTimer,
    present_mode: wgpu::PresentMode,
    hook: Box<dyn DebugAppHooks>,
}

struct Hook;

impl DebugAppHooks for Hook {
    fn resumed(&self, _da: &DebugApp) {
        println!("resumed!");
    }

    fn redraw_requested(&self) {}

    fn render(&self, _rp: RenderPass) {}
}

impl Default for DebugApp {
    fn default() -> Self {
        let h = Hook{};

        Self {
            state: None,
            frame_count: 0,
            present_mode: wgpu::PresentMode::AutoVsync,
            frame_timer: FrameTimer::default(),
            hook: Box::new(h),
        }
    }
}

impl DebugApp {
    pub fn with_present_mode(self, mode: wgpu::PresentMode) -> Self {
        Self {
            present_mode: mode,
            ..self
        }
    }

    pub fn with_frame_timer_alpha(self, alpha: f32) -> Self {
        Self {
            frame_timer: FrameTimer::new(alpha),
            ..self
        }
    }

    pub fn with_hook(self, hook: Box<dyn DebugAppHooks>) -> Self {
        Self {
            hook,
            ..self
        }
    }
}

impl ApplicationHandler for DebugApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop.create_window(
            winit::window::Window::default_attributes()
            .with_title("XFT Main Window")
            .with_inner_size(winit::dpi::PhysicalSize::new(800, 600))
        ).expect("Failed to create window");

        match Renderer::new(Arc::new(window), self.present_mode) {
            None => {
                event_loop.exit();
            },
            Some(x) => {
                self.state = Some(x);
            }
        }

        self.hook.resumed(&self);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: winit::event::WindowEvent,
    )
    {
        match event {
            winit::event::WindowEvent::Resized(new_size) => {
                self.state.as_mut().expect("failed to get GPU").resize(new_size);
            },
            winit::event::WindowEvent::CloseRequested => {
                info!("close requested. exiting...");
                event_loop.exit();
            },
            winit::event::WindowEvent::RedrawRequested => {
                self.frame_count = self.frame_count.overflowing_add(1).0;
                let cb = |rp: RenderPass| {
                    self.hook.render(rp);
                };
                let result = self.state.as_mut()
                    .expect("Failed to get GPU")
                    .render(wgpu::Color::WHITE, cb);

                match result {
                    RenderOutcome::OK | RenderOutcome::SKIPPED => {
                        let frame_rate = self.frame_timer.tick();
                        let fc = self.frame_count;
        
                        if fc % 30 == 0 {
                            self.state.as_mut()
                                .unwrap()
                                .window
                                .set_title(&format!("XFT Main Window | {frame_rate} FPS"));   
                        }
                    },
                    RenderOutcome::FATAL => {
                        event_loop.exit();
                    },
                }
            },
            _ => {},
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        self.state.as_ref().expect("Failed to get GPU").window.request_redraw();
    }
}
