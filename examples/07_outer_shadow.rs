use std::{sync::Arc, time::Instant};

use tracing::{error, info, warn};
use wgpu::SurfaceError;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::Window,
};

use ui_math::{Edge, Point, Rgbaf32unorm, ScaledPixel};
use ui_render::{
    Profiler,
    RectRenderer,
    Scene,
    SceneRect,
    SceneRectBorder,
    SceneRectOuline,
    SceneRectShadow,
    SceneRectShadowOffset,
    TIMESTAMP_BUFFER_SIZE,
    get_required_timestamp_features,
};

fn build_scene(_width: f32, _height: f32, _t: u64) -> Vec<SceneRect> {
    let rect_width = 250.0f32;
    let num_cols = 2.0f32;
    let num_rows = 2.0f32;
    // let rect_height = (height / num_rows).max(rect_width);
    let rect_height = 150.0f32;
    let num_instances = num_cols as u32 * num_rows as u32;

    info!("num_instances = {}", num_instances);

    let mut rects: Vec<SceneRect> = vec![];

    // rect 1
    rects.push(SceneRect {
        origin: Point::new(
            ScaledPixel(100.0),
            ScaledPixel(100.0),
        ),
        width: ScaledPixel(rect_width),
        height: ScaledPixel(rect_height),
        color: ui_math::Rgbaf32unorm::from_hex(0x03045e_ff),
        // radii: ui_math::Corner::<ScaledPixel>::new(ScaledPixel(25.0), ScaledPixel(10.0), ScaledPixel(100.0), ScaledPixel(30.0)),
        radii: ui_math::Corner::<ScaledPixel>::uniform(ScaledPixel(0.0)),
        outline: Some(SceneRectOuline{
            size: ScaledPixel(0.0),
            color: Rgbaf32unorm::from_hex(0x0077b6_00),
        }),
        border: Some(SceneRectBorder {
            size: Edge::new(ScaledPixel(0.0), ScaledPixel(0.0), ScaledPixel(0.0), ScaledPixel(0.0)),
            color: Rgbaf32unorm::from_hex(0x00ff00_00),
        }),
        outer_shadow: Some(SceneRectShadow{
            offset: SceneRectShadowOffset { x: ScaledPixel(0.0), y: ScaledPixel(0.0) },
            blur: ScaledPixel(150.0),
            spread: ScaledPixel(0.0),
            color: Rgbaf32unorm::from_hex(0x000000_77),
        }),
    });

    rects
}

struct GpuState {
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    debug_texture: wgpu::Texture,
    rect_renderer: RectRenderer,
}

impl GpuState {
    fn new(window: Arc<Window>, scene: &mut Scene) -> Option<Self> {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            // backends: wgpu::Backends::all(),
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        });

        let surface = instance
            .create_surface(Arc::clone(&window))
            .map_err(|e| error!("surface creation failed: {e}"))
            .ok()?;

        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        }))?;

        let all_features = adapter.features();
        let mut features_to_request = wgpu::Features::empty();
        let timestamp_feature_set = get_required_timestamp_features();

        if all_features.contains(timestamp_feature_set) {
            features_to_request.insert(timestamp_feature_set);
        }

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("02_quads-device"),
                required_features: features_to_request,
                required_limits: wgpu::Limits::default(),
                memory_hints: wgpu::MemoryHints::Performance,
            },
            None,
        ))
        .map_err(|e| error!("device request failed: {e}"))
        .ok()?;

        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(caps.formats[0]);

        let surface_config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 1,
        };
        surface.configure(&device, &surface_config);

        let debug_texture = device.create_texture(&wgpu::TextureDescriptor{
            label: Some("debug-texture"),
            size: wgpu::Extent3d { width: 1280, height: 699, depth_or_array_layers: 1 },
            view_formats: &[wgpu::TextureFormat::Rgba32Float],
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        });

        let rect_renderer = RectRenderer::new(
            &device,
            &queue,
            size.width as f32,
            size.height as f32,
            format,
        );
        let instances = build_scene(size.width as f32, size.height as f32, 0u64);

        instances.into_iter().for_each(|ri| {
            scene.rect(ri);
        });

        Some(Self {
            window,
            device,
            queue,
            surface,
            surface_config,
            debug_texture,
            rect_renderer,
        })
    }

    fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width == 0 || new_size.height == 0 {
            return;
        }
        self.surface_config.width = new_size.width;
        self.surface_config.height = new_size.height;
        self.surface.configure(&self.device, &self.surface_config);
        self.rect_renderer.update_screen_size(
            &self.queue,
            new_size.width as f32,
            new_size.height as f32,
        );
    }

    /// Returns `false` on a fatal error (caller should exit the event loop).
    fn render(&mut self, scene: &mut Scene, profiler: &mut Profiler, t: f64) -> bool {
        scene.clear();

        let size = (
            self.surface_config.width as f32,
            self.surface_config.height as f32,
        );
        let instances = build_scene(size.0, size.1, t as u64);
        instances.into_iter().for_each(|i| {
            scene.rect(i);
        });

        self.rect_renderer.prepare(&self.device, &self.queue, scene);

        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(e @ (SurfaceError::Lost | SurfaceError::Outdated)) => {
                warn!("surface {e}; reconfiguring");
                self.surface.configure(&self.device, &self.surface_config);
                return true; // skip this frame
            }
            Err(SurfaceError::Timeout) => {
                warn!("surface timeout; skipping frame");
                return true;
            }
            Err(e) => {
                error!("fatal surface error: {e}");
                return false;
            }
        };

        profiler.cpu_frame_begin();

        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("quads-enc"),
            });

        profiler.update_gpu_timestamps(&self.queue);

        let has_timestamp_feature = profiler.has_timestamp_feature();
        let timestamp_write_data = profiler.get_timestamp_write_data();
        let has_timestamp_write_data = if let None = timestamp_write_data {
            false
        } else {
            true
        };
        let use_timestamp = has_timestamp_feature && has_timestamp_write_data;

        if use_timestamp {
            encoder.write_timestamp(timestamp_write_data.as_ref().unwrap().query_set, 0);
        }

        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("quads-pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                }), Some(wgpu::RenderPassColorAttachment {
                    view: &self.debug_texture.create_view(&wgpu::TextureViewDescriptor{
                        label: Some("debug-texture-view"),
                        format: Some(wgpu::TextureFormat::Rgba32Float),
                        dimension: Some(wgpu::TextureViewDimension::D2),
                        usage: Some(wgpu::TextureUsages::RENDER_ATTACHMENT),
                        aspect: wgpu::TextureAspect::All,
                        base_array_layer: 0,
                        base_mip_level: 0,
                        mip_level_count: Some(1),
                        array_layer_count: Some(1),
                    }),
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::WHITE),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            self.rect_renderer.render(&mut pass);
        }

        if use_timestamp {
            let data = timestamp_write_data.as_ref().unwrap();

            encoder.write_timestamp(data.query_set, 1);
            encoder.resolve_query_set(data.query_set, 0..2, data.resolve_buffer, 0);

            encoder.copy_buffer_to_buffer(
                data.resolve_buffer,
                0,
                data.readback_buffer,
                0,
                TIMESTAMP_BUFFER_SIZE,
            );
        }

        self.queue.submit([encoder.finish()]);

        if use_timestamp {
            let data = timestamp_write_data.unwrap();

            data.readback_buffer
                .slice(..)
                .map_async(wgpu::MapMode::Read, move |_| {
                    _ = data.sender.send(data.readback_slot_index);
                });
        }

        profiler.cpu_frame_end();
        frame.present();
        self.device.poll(wgpu::Maintain::Poll);
        true
    }
}

struct QuadsApp {
    state: Option<GpuState>,
    scene: Scene,
    start: Instant,
    profiler: Option<Profiler>,
    frame: u64,
}

impl Default for QuadsApp {
    fn default() -> Self {
        Self {
            state: None,
            scene: Scene::new(),
            start: Instant::now(),
            profiler: None,
            frame: 0,
        }
    }
}

impl ApplicationHandler for QuadsApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window = event_loop
            .create_window(
                Window::default_attributes()
                    .with_title("02_quads - 10 000 rects")
                    .with_inner_size(PhysicalSize::new(1280u32, 800u32)),
            )
            .expect("window creation failed");
        let window = Arc::new(window);

        match GpuState::new(Arc::clone(&window), &mut self.scene) {
            Some(s) => {
                self.profiler = Some(Profiler::new(&s.device));
                self.state = Some(s);
            }
            None => event_loop.exit(),
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),

            WindowEvent::Resized(new_size) => {
                if let Some(s) = self.state.as_mut() {
                    s.resize(new_size);
                }
            }

            WindowEvent::RedrawRequested => {
                self.frame = self.frame.wrapping_add(1);
                let t = self.start.elapsed().as_secs_f64();

                let alive = self.state.as_mut().map_or(false, |s| {
                    s.render(&mut self.scene, self.profiler.as_mut().unwrap(), t)
                });
                if !alive {
                    event_loop.exit();
                    return;
                }

                // tick() every frame so it measures real per-frame deltas.
                // Only update the window title every 30 frames to avoid thrash.
                let profile_msg = self.profiler.as_ref().unwrap().format();
                if self.frame % 30 == 0 {
                    if let Some(s) = self.state.as_ref() {
                        s.window
                            .set_title(&format!("Outer box shadow | {profile_msg}"));
                    }
                }
            }

            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(s) = self.state.as_ref() {
            s.window.request_redraw();
        }
    }
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let el = EventLoop::new()?;
    el.run_app(&mut QuadsApp::default())?;
    Ok(())
}
