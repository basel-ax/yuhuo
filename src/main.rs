mod app;
mod config;
mod debug;
mod errors;
mod input;
mod processor;
mod settings;
mod tray;
mod youtube;

use crate::app::YuhuoApp;
use crate::config::Config;
use crate::tray::TrayManager;
use eframe::egui::ViewportBuilder;
use tracing_subscriber::EnvFilter;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    tracing::event!(tracing::Level::INFO, event.name = "app.start",);

    let config = Config::load().unwrap_or_else(|e| {
        tracing::event!(
            tracing::Level::WARN,
            event.name = "config.load_error",
            error.message = e.to_string(),
        );
        Config::default()
    });

    let tray = TrayManager::new()?;

    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([400.0, 300.0]),
        ..Default::default()
    };

    let app = YuhuoApp::new(config, tray);

    eframe::run_native(
        "Yuhuo",
        native_options,
        Box::new(|_cc| Ok(Box::new(app))),
    )
    .map_err(|e| anyhow::anyhow!("eframe error: {e}"))?;

    Ok(())
}
