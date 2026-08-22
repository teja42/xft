mod renderer;
mod frame_timer;

use winit::{
    application::ApplicationHandler, event_loop::{ActiveEventLoop},
};
use tracing::{info};

use std::{sync::Arc};

use renderer::{Renderer, RenderOutcome};

use crate::frame_timer::FrameTimer;

pub struct App {
    state: Option<Renderer>,
    present_mode: wgpu::PresentMode,
    frame_count: u64,
    frame_timer: frame_timer::FrameTimer,
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: None,
            frame_count: 0,
            present_mode: wgpu::PresentMode::AutoVsync,
            frame_timer: FrameTimer::default(),
        }
    }
}

impl App {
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
}

impl ApplicationHandler for App {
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
                let result = self.state.as_mut()
                    .expect("Failed to get GPU")
                    .render(get_color(self.frame_count));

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

fn get_color(fc: u64) -> wgpu::Color {
    let v = f64::abs(f64::sin((fc as f64)/15.0));

    wgpu::Color {
        r: v,
        g: v,
        b: v,
        a: 1.0,
    }
}
