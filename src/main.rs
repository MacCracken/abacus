//! Abacus — Desktop Calculator & Unit Converter
//!
//! AI-native GUI for the abaco math engine. Expression evaluation,
//! unit conversion, NL math parsing, and inline function plotting.

mod app;
mod calculator;
mod config;
mod converter;
mod error;
mod history;
mod theme;

use eframe::NativeOptions;

fn main() -> eframe::Result {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "abacus=info".into()),
        )
        .init();

    tracing::info!("starting abacus v{}", env!("CARGO_PKG_VERSION"));

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Abacus — Calculator & Unit Converter")
            .with_inner_size([800.0, 560.0])
            .with_min_inner_size([520.0, 380.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Abacus",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            Ok(Box::new(app::AbacusApp::new()))
        }),
    )
}
