//! What runs between a key press and the next frame.

use std::hint::black_box;

use abacus::app::{AbacusApp, View};
use abacus::engine::{self, Variables};
use abacus::history::History;
use abacus::{nl, plot, theme};
use criterion::{Criterion, criterion_group, criterion_main};

fn evaluation(c: &mut Criterion) {
    let variables = Variables::new();
    for (name, text) in [
        ("eval/arithmetic", "2 + 3 * 4 - 5 / 6"),
        ("eval/functions", "sqrt(144) + sin(pi / 4) * max(2, 3)"),
        ("eval/percent_of", "15% of 230"),
    ] {
        c.bench_function(name, |b| {
            b.iter(|| engine::eval(&variables, black_box(text)))
        });
    }
    let sum = vec!["12.5"; 800].join("+");
    c.bench_function("eval/800_terms", |b| {
        b.iter(|| engine::eval(&variables, black_box(&sum)))
    });
    c.bench_function("nl/conversion", |b| {
        b.iter(|| nl::parse(black_box("convert 5 miles per hour to km/h")))
    });
}

fn application(c: &mut Criterion) {
    let mut app = AbacusApp {
        conv_value_str: "26.2188".into(),
        conv_from: "mile".into(),
        conv_to: "kilometer".into(),
        ..AbacusApp::default()
    };
    c.bench_function("app/convert", |b| b.iter(|| app.convert()));

    let variables = Variables::new();
    for (name, text) in [
        ("plot/polynomial", "x^2 - 3x + 1"),
        ("plot/sin", "sin(x)"),
        ("plot/tan", "tan(x)"),
    ] {
        c.bench_function(name, |b| {
            b.iter(|| plot::sample(&variables, black_box(text), [-10.0, 10.0]))
        });
    }
}

fn history(c: &mut Criterion) {
    let dir = tempfile::tempdir().expect("temporary directory");
    let mut history = History::load(Some(dir.path()), 200);
    let mut i = 0u64;
    c.bench_function("history/push_and_save_200", |b| {
        b.iter(|| {
            i += 1;
            history.push("sqrt(144) + 15%", &i.to_string());
        })
    });
}

fn frames(c: &mut Criterion) {
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 560.0));
    for (name, view) in [
        ("frame/calculator", View::Calculator),
        ("frame/converter", View::Converter),
        ("frame/history_200", View::History),
    ] {
        let mut app = AbacusApp::default();
        for i in 0..200 {
            app.history.push(&format!("{i} + 1"), &(i + 1).to_string());
        }
        app.plot.expr = "sin(x)".into();
        app.update_plot();
        app.show_view(view);

        let ctx = egui::Context::default();
        theme::apply(&ctx, theme::DEFAULT);
        c.bench_function(name, |b| {
            b.iter(|| {
                let input = egui::RawInput {
                    screen_rect: Some(window),
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| app.show(ui));
                output.textures_delta.clear();
                output
            })
        });
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(std::time::Duration::from_millis(500))
        .measurement_time(std::time::Duration::from_secs(2));
    targets = evaluation, application, history, frames
}
criterion_main!(benches);
