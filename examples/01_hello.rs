use winit::event_loop;

pub fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let el = event_loop::EventLoop::new()?;
    el.run_app(&mut ui_app::app::App::default())?;

    Ok(())
}
