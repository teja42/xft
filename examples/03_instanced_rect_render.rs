use std::{sync::Arc, time::Instant};

use rand::{self};
use tracing::{error, info, warn};
use wgpu::SurfaceError;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::Window,
};

use ui_math::{Corner, Point, ScaledPixel};
use ui_render::{RectRenderer, Scene, SceneRect};

// ── Tiny inline FPS smoother ──────────────────────────────────────────────────

struct FpsCounter {
    last: Instant,
    smoothed: f32,
}

impl FpsCounter {
    fn new() -> Self {
        Self {
            last: Instant::now(),
            smoothed: 0.0,
        }
    }

    /// Returns the current smoothed FPS estimate.
    fn tick(&mut self) -> f32 {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        self.last = now;
        let raw = if dt > 0.0 { 1.0 / dt } else { 0.0 };
        if self.smoothed == 0.0 {
            self.smoothed = raw;
        } else {
            self.smoothed = 0.05 * raw + 0.95 * self.smoothed;
        }
        self.smoothed
    }
}

fn build_scene(width: f32, height: f32, _t: u64) -> Vec<SceneRect> {
    let rect_width = 5.0f32;
    let num_cols = (width / rect_width).floor();
    let num_rows = (2_000.0f32 / num_cols).floor();
    let rect_height = (height / num_rows).max(rect_width);
    let num_instances = num_cols as u32 * num_rows as u32;

    info!("num_instances = {}", num_instances);

    let cols = num_cols as u32;
    (0..num_instances)
        .map(|i| {
            let col = i % cols;
            let row = i / cols;
            SceneRect {
                origin: Point::new(
                    ScaledPixel(col as f32 * rect_width),
                    ScaledPixel(row as f32 * rect_height),
                ),
                width: ScaledPixel(rect_width),
                height: ScaledPixel(rect_height),
                color: ui_math::Rgbaf32unorm {
                    r: rand::random_range(0.0..1.0),
                    g: rand::random_range(0.0..1.0),
                    b: rand::random_range(0.0..1.0),
                    a: 1.0,
                },
                radii: Corner::<ScaledPixel>::uniform(ScaledPixel(0.0)),
                outline: None,
                border: None,
                outer_shadow: None,
            }
        })
        .collect()
}

struct GpuState {
    window: Arc<Window>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    rect_renderer: RectRenderer,
}

impl GpuState {
    fn new(window: Arc<Window>, scene: &mut Scene) -> Option<Self> {
        let size = window.inner_size();

        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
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

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: Some("02_quads-device"),
                required_features: wgpu::Features::empty(),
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
    fn render(&mut self, scene: &mut Scene, t: f64) -> bool {
        // scene.get_mut_rect_iter().for_each(|ri: &mut SceneRect| {
        //     let color = ri.color;

        //     ri.color.r = color.r + (t.cos() / 500.0) as f32;
        //     ri.color.g = color.g + (t.cos() / 300.0) as f32;
        //     ri.color.b = color.b + (t.cos() / 100.0) as f32;
        //     // ri.color.g = (color.g + (((t.cos() / 100.0) + rand::random_range(0.0001f64..0.0003f64)) as f32)).clamp(-0.5, 0.5);
        //     // ri.color.b = (color.b + (((t.cos() / 100.0) + rand::random_range(0.0001f64..0.0002f64)) as f32)).clamp(-0.5, 0.5);
        //     // ri.color.a = (color.a + (((t.cos() / 100.0) + rand::random_range(0.0001f64..0.0002f64)) as f32)).clamp(0.5, 1.0);
        // });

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

        let view = frame.texture.create_view(&Default::default());
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("quads-enc"),
            });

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
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });

            self.rect_renderer.render(&mut pass);
        }

        self.queue.submit([encoder.finish()]);
        frame.present();
        true
    }
}

struct QuadsApp {
    state: Option<GpuState>,
    scene: Scene,
    start: Instant,
    fps: FpsCounter,
    frame: u64,
}

impl Default for QuadsApp {
    fn default() -> Self {
        Self {
            state: None,
            scene: Scene::new(),
            start: Instant::now(),
            fps: FpsCounter::new(),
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
            Some(s) => self.state = Some(s),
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

                let alive = self
                    .state
                    .as_mut()
                    .map_or(false, |s| s.render(&mut self.scene, t));
                if !alive {
                    event_loop.exit();
                    return;
                }

                // tick() every frame so it measures real per-frame deltas.
                // Only update the window title every 30 frames to avoid thrash.
                let fps = self.fps.tick();
                if self.frame % 30 == 0 {
                    if let Some(s) = self.state.as_ref() {
                        s.window.set_title(&format!("10 000 rects | {fps:.0} FPS"));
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

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let el = EventLoop::new()?;
    el.run_app(&mut QuadsApp::default())?;
    Ok(())
}
