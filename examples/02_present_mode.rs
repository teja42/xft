pub fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let mut app = ui_app::app::App::default()
        .with_frame_timer_alpha(0.85)
        .with_present_mode(wgpu::PresentMode::AutoVsync);

    let el = winit::event_loop::EventLoop::new()?;
    el.run_app(&mut app)?;

    Ok(())
}
