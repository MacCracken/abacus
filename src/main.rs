//! Entry point: logging, settings, window.

use abacus::app::AbacusApp;
use abacus::config::MIN_WINDOW;
use abacus::{storage, theme};
use eframe::NativeOptions;
use tracing_subscriber::EnvFilter;

fn main() -> eframe::Result {
    let mut filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| "abacus=info".into());
    // abaco logs what it is asked to compute, which does not belong in the journal
    if let Ok(quiet) = "abaco=off".parse() {
        filter = filter.add_directive(quiet);
    }
    tracing_subscriber::fmt().with_env_filter(filter).init();

    tracing::info!("starting abacus v{}", env!("CARGO_PKG_VERSION"));

    let (config, app) = AbacusApp::open(storage::data_dir().as_deref());

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Abacus — Calculator & Unit Converter")
            .with_app_id("abacus")
            .with_inner_size([config.window_width, config.window_height])
            .with_min_inner_size(MIN_WINDOW),
        ..Default::default()
    };

    eframe::run_native(
        "Abacus",
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx, &config.theme);
            Ok(Box::new(app))
        }),
    )
}
