//! The application driven without a window: clicks, keys and layout.

use abacus::app::{AbacusApp, View};
use abacus::config::{AbacusConfig, MIN_WINDOW};
use abacus::history::History;
use abacus::{converter, theme};
use egui::accesskit::Role;
use egui::{Key, Rect, Vec2};
use egui_kittest::{Harness, kittest::Queryable};

const DEFAULT_WINDOW: [f32; 2] = [800.0, 560.0];

fn harness(app: AbacusApp, size: [f32; 2]) -> Harness<'static, AbacusApp> {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(|ctx| theme::apply(ctx, theme::DEFAULT))
        .build_ui_state(|ui, app: &mut AbacusApp| app.show(ui), app);
    harness.run();
    harness
}

fn window(size: [f32; 2]) -> Rect {
    Rect::from_min_size(Default::default(), Vec2::from(size))
}

/// As eframe shows it: the root ui has no margin, which that of the test harness has, and
/// between two frames there is less time than between the clicks of a double click.
fn real_window(app: AbacusApp, size: [f32; 2]) -> Harness<'static, AbacusApp> {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_step_dt(1.0 / 60.0)
        .with_context_setup(|ctx| theme::apply(ctx, theme::DEFAULT))
        .build_ui_state(
            |ui, app: &mut AbacusApp| {
                let window = ui.ctx().content_rect();
                ui.set_clip_rect(window);
                app.show(&mut ui.new_child(egui::UiBuilder::new().max_rect(window)));
            },
            app,
        );
    harness.run();
    harness
}

/// Every text of a frame: what it says, where, what is seen of it, and whether all of it
/// has been laid out.
fn texts(harness: &Harness<'_, AbacusApp>) -> Vec<(String, Rect, Rect, bool)> {
    let shapes = harness.output().shapes.iter();
    let texts = shapes.filter_map(|clipped| match &clipped.shape {
        egui::Shape::Text(text) => {
            let place = text.galley.rect.translate(text.pos.to_vec2());
            let said = text.galley.text().to_string();
            let seen = place.intersect(clipped.clip_rect);
            Some((said, place, seen, !text.galley.elided))
        }
        _ => None,
    });
    texts.collect()
}

fn wheel(harness: &mut Harness<'_, AbacusApp>, points: f32) {
    harness.event(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, points),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    // Until a list has come to rest
    harness.run_steps(30);
}

/// The numbers at the y axis: those at the x axis are all at the bottom.
fn y_labels(harness: &Harness<'_, AbacusApp>) -> Vec<String> {
    let title = harness.get_by_label_contains("f(x) = ").rect();
    let mut numbers = texts(harness);
    numbers.retain(|(text, place, ..)| place.min.y > title.max.y && text.parse::<f64>().is_ok());
    let bottom = numbers
        .iter()
        .fold(0.0, |y, (_, place, ..)| place.max.y.max(y));
    numbers.retain(|(_, place, ..)| place.max.y < bottom - 1.0);
    numbers.into_iter().map(|(text, ..)| text).collect()
}

/// Type into the text field that has the focus, one frame to a character.
fn type_slowly(harness: &mut Harness<'_, AbacusApp>, text: &str) {
    for c in text.chars() {
        harness.event(egui::Event::Text(c.to_string()));
        harness.run();
    }
}

fn press(harness: &mut Harness<'_, AbacusApp>, key: Key) {
    harness.key_press(key);
    harness.run();
}

fn with_history(entries: usize) -> AbacusApp {
    let mut app = AbacusApp::default();
    for i in 0..entries {
        app.history.push(&format!("{i} + 1"), &(i + 1).to_string());
    }
    app
}

fn inputs(app: &AbacusApp) -> Vec<&str> {
    app.history
        .entries()
        .iter()
        .map(|e| e.input.as_str())
        .collect()
}

#[test]
fn typing_starts_in_the_calculator_and_enter_keeps_the_focus() {
    let mut harness = harness(AbacusApp::default(), DEFAULT_WINDOW);
    type_slowly(&mut harness, "2+3");
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().calc_result.as_deref(), Some("5"));

    type_slowly(&mut harness, "0");
    assert_eq!(harness.state().calc_input, "2+30");
    assert_eq!(harness.state().calc_result, None, "5 is not 2+30");
}

#[test]
fn the_plot_field_can_be_used_before_the_calculator() {
    let mut harness = harness(AbacusApp::default(), DEFAULT_WINDOW);
    harness
        .get_by_role_and_label(Role::TextInput, "Plot f(x)")
        .click();
    harness.run();
    type_slowly(&mut harness, "x*2");
    assert_eq!(harness.state().plot.expr, "x*2");
    assert_eq!(harness.state().calc_input, "");
    assert_eq!(harness.state().plot.curves.len(), 1);
}

#[test]
fn the_plot_is_on_screen_in_every_view() {
    for size in [DEFAULT_WINDOW, MIN_WINDOW] {
        for entries in [0, 200] {
            for view in [View::Calculator, View::Converter, View::History] {
                let mut app = with_history(entries);
                app.plot.expr = "x".into();
                app.update_plot();
                app.show_view(view);
                let harness = harness(app, size);
                let title = harness.get_by_label("f(x) = x").rect();
                assert!(
                    window(size).contains_rect(title) && title.max.y < size[1] - 80.0,
                    "{view:?} at {size:?} with {entries} entries: {title:?}"
                );
            }
        }
    }
}

/// The field cuts it. If that is at a space, what is left has a permitted length.
#[test]
fn a_paste_that_is_too_long_is_refused() {
    let mut harness = harness(AbacusApp::default(), DEFAULT_WINDOW);
    let sum = format!("12345.67 + {}", vec!["12.50"; 600].join(" + "));
    harness.event(egui::Event::Paste(sum));
    harness.run();
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().calc_result, None);
    let error = harness.state().calc_error.as_deref();
    assert!(error.is_some_and(|e| e.contains("too long")), "{error:?}");
}

#[test]
fn a_function_that_is_too_long_is_refused() {
    let mut harness = harness(AbacusApp::default(), DEFAULT_WINDOW);
    harness
        .get_by_role_and_label(Role::TextInput, "Plot f(x)")
        .click();
    harness.run();
    let sum = format!("12345.67 + {}", vec!["12.50"; 600].join(" + "));
    harness.event(egui::Event::Paste(sum));
    harness.run();
    assert!(!harness.state().plot.is_shown());
    let error = harness.state().plot.error.as_deref();
    assert!(error.is_some_and(|e| e.contains("too long")), "{error:?}");
}

#[test]
fn without_the_plotter_there_is_no_field_for_it() {
    for plotter_enabled in [true, false] {
        let config = AbacusConfig {
            plotter_enabled,
            ..AbacusConfig::default()
        };
        let app = AbacusApp::new(&config, History::in_memory(1));
        let harness = harness(app, DEFAULT_WINDOW);
        let field = harness.query_by_role_and_label(Role::TextInput, "Plot f(x)");
        assert_eq!(field.is_some(), plotter_enabled);
    }
}

/// egui_plot asserts that the axes have a usable range, and the painter that the
/// points are numbers.
#[test]
fn extreme_functions_can_be_plotted() {
    for expr in [
        "6.02e23",
        "6.02e23*x",
        "1e18 + x",
        "20!",
        "1e300",
        "-1e300",
        "1e307*x",
        "1.7e307*x",
        "1e-300*x",
        "0",
        "5",
        "0.1 + 1e-17*x",
        "tan(x)",
        "x^300",
    ] {
        let mut app = AbacusApp::default();
        app.plot.expr = expr.into();
        app.update_plot();
        assert!(!app.plot.curves.is_empty(), "{expr}: {:?}", app.plot.error);
        let mut harness = harness(app, DEFAULT_WINDOW);
        harness.run();
        let shapes = harness.output().shapes.clone();
        for mesh in harness.ctx.tessellate(shapes, 1.0) {
            if let egui::epaint::Primitive::Mesh(mesh) = mesh.primitive {
                assert!(mesh.vertices.iter().all(|v| v.pos.is_finite()), "{expr}");
            }
        }
    }
}

#[test]
fn typing_goes_on_behind_a_reused_calculation() {
    let mut app = with_history(3);
    app.history.push("1000/8", "125");
    for view in [View::Calculator, View::History] {
        app.show_view(View::Calculator);
        let mut harness = harness(app, DEFAULT_WINDOW);
        harness.state_mut().calc_input.clear();
        harness.run();
        type_slowly(&mut harness, "2+3");
        harness.state_mut().show_view(view);
        harness.run();
        let label = if view == View::History {
            "1000/8"
        } else {
            "1000/8 = 125"
        };
        harness.get_by_label(label).click();
        harness.run();
        type_slowly(&mut harness, "+1");
        assert_eq!(harness.state().calc_input, "1000/8+1", "{view:?}");
        app = harness.into_state();
    }
}

#[test]
fn a_double_click_uses_the_row_it_hit() {
    let mut harness = harness(with_history(5), DEFAULT_WINDOW);
    let row = harness.get_by_label("2 + 1 = 3").rect().center();
    for _ in 0..2 {
        for pressed in [true, false] {
            harness.event(egui::Event::PointerMoved(row));
            harness.event(egui::Event::PointerButton {
                pos: row,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            harness.step();
        }
    }
    harness.run();
    assert_eq!(harness.state().calc_input, "2 + 1");
}

#[test]
fn views_scroll_on_their_own() {
    let mut app = with_history(150);
    app.show_view(View::History);
    let mut harness = harness(app, MIN_WINDOW);
    harness.hover_at(egui::pos2(300.0, 250.0));
    harness.run();
    for _ in 0..5 {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -300.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Default::default(),
        });
        harness.run();
    }
    harness.state_mut().show_view(View::Converter);
    harness.run();
    let heading = harness.get_by_label("Unit Converter").rect();
    assert!(window(MIN_WINDOW).contains_rect(heading), "{heading:?}");
}

/// A dragged plot shows the function there, and a new expression begins afresh.
#[test]
fn the_plot_follows_the_view() {
    let mut app = AbacusApp::default();
    app.plot.expr = "x".into();
    app.update_plot();
    let mut harness = harness(app, DEFAULT_WINDOW);
    let last_x = |h: &Harness<'_, AbacusApp>| h.state().plot.curves[0].last().unwrap()[0];
    assert_eq!(last_x(&harness), 10.0);

    harness.drag_at(egui::pos2(600.0, 450.0));
    harness.run();
    harness.hover_at(egui::pos2(300.0, 450.0));
    harness.run();
    harness.drop_at(egui::pos2(300.0, 450.0));
    harness.run();
    assert!(last_x(&harness) > 15.0, "{}", last_x(&harness));

    harness.state_mut().plot.expr = "x + 50".into();
    harness.state_mut().update_plot();
    harness.run();
    assert_eq!(last_x(&harness), 10.0);
}

#[test]
fn an_assignment_from_the_history_is_not_repeated() {
    let mut app = AbacusApp::default();
    for input in ["x = 1", "x = x + 1"] {
        app.calc_input = input.into();
        app.evaluate();
    }
    let mut harness = harness(app, DEFAULT_WINDOW);
    harness.get_by_label("x = x + 1 = 2").click();
    harness.run();
    assert_eq!(harness.state().calc_input, "x = x + 1");
    assert_eq!(harness.state().calc_result, None, "that of another input");
    assert_eq!(harness.state().variables["x"], 2.0);
}

#[test]
fn every_category_can_be_chosen() {
    for size in [DEFAULT_WINDOW, MIN_WINDOW] {
        let mut app = AbacusApp::default();
        app.show_view(View::Converter);
        let mut harness = harness(app, size);
        for (i, category) in abaco::UnitCategory::all_categories().iter().enumerate() {
            let label = category.to_string();
            let button = harness.get_by_role_and_label(Role::Button, &label);
            assert!(
                window(size).contains_rect(button.rect()),
                "{category} at {size:?}: {:?}",
                button.rect()
            );
            button.click();
            harness.run();
            assert_eq!(harness.state().conv_selected_category, i);
        }
    }
}

#[test]
fn a_typed_conversion_is_recorded_once() {
    let mut app = AbacusApp::default();
    app.show_view(View::Converter);
    app.conv_from = "meter".into();
    app.conv_to = "kilometer".into();
    let mut harness = harness(app, DEFAULT_WINDOW);
    let field = |h: &mut Harness<'_, AbacusApp>| {
        h.get_by_role_and_label(Role::TextInput, "Value:").click();
        h.run();
    };

    field(&mut harness);
    type_slowly(&mut harness, "1500");
    assert_eq!(
        harness.state().conv_result.as_deref(),
        Some("1500 m = 1.5 km")
    );
    assert!(inputs(harness.state()).is_empty());
    press(&mut harness, Key::Enter);
    assert_eq!(inputs(harness.state()), ["1500 meter to kilometer"]);

    // Leaving for another view counts as well.
    field(&mut harness);
    type_slowly(&mut harness, "0");
    harness.get_by_label("History").click();
    harness.run();
    assert_eq!(harness.state().history.entries().len(), 2);

    // But only once, also if something else was calculated since.
    harness.state_mut().history.push("1", "1");
    for view in ["Converter", "Calculator"] {
        harness.get_by_label(view).click();
        harness.run();
    }
    assert_eq!(harness.state().history.entries().len(), 3);
}

#[test]
fn units_are_chosen_from_the_boxes() {
    for size in [DEFAULT_WINDOW, MIN_WINDOW] {
        let mut app = AbacusApp::default();
        app.show_view(View::Converter);
        app.conv_value_str = "5".into();
        let mut harness = harness(app, size);
        for (label, unit) in [("From:", "kilometer (km)"), ("To:", "mile (mi)")] {
            assert!(inputs(harness.state()).is_empty());
            let unit_box = harness.get_by_role_and_label(Role::ComboBox, label);
            assert!(window(size).contains_rect(unit_box.rect()));
            unit_box.click();
            harness.run();
            harness.get_by_label(unit).click();
            harness.run();
        }
        assert_eq!(
            harness.state().conv_result.as_deref(),
            Some("5 km = 3.10685596118667 mi")
        );
        assert_eq!(inputs(harness.state()), ["5 kilometer to mile"]);
    }
}

#[test]
fn another_category_begins_without_units() {
    let mut app = AbacusApp::default();
    app.show_view(View::Converter);
    app.conv_from = "kilometer".into();
    app.conv_to = "meter".into();
    app.conv_value_str = "5".into();
    app.convert();
    let mut harness = harness(app, DEFAULT_WINDOW);
    // The one that is chosen already changes nothing
    for (label, recorded) in [("Length", 0), ("Mass", 1)] {
        harness.get_by_role_and_label(Role::Button, label).click();
        harness.run();
        assert_eq!(harness.state().history.entries().len(), recorded, "{label}");
        assert_eq!(harness.state().conv_result.is_none(), recorded == 1);
        assert_eq!(harness.state().conv_from.is_empty(), recorded == 1);
    }
    assert_eq!(harness.state().conv_to, "");
    assert_eq!(harness.state().conv_value_str, "5");
}

#[test]
fn units_can_be_swapped() {
    let mut app = AbacusApp::default();
    app.show_view(View::Converter);
    app.conv_value_str = "1".into();
    app.conv_from = "foot".into();
    app.conv_to = "inch".into();
    app.convert();
    let mut harness = harness(app, DEFAULT_WINDOW);
    harness.get_by_label("Swap").click();
    harness.run();
    assert_eq!(harness.state().conv_from, "inch");
    assert_eq!(
        harness.state().conv_result.as_deref(),
        Some("1 in = 0.0833333333333333 ft")
    );
}

#[test]
fn clicking_a_recent_calculation_uses_it_again() {
    let mut harness = harness(with_history(3), DEFAULT_WINDOW);
    harness.get_by_label("1 + 1 = 2").click();
    harness.run();
    assert_eq!(harness.state().calc_input, "1 + 1");
    assert_eq!(harness.state().calc_result.as_deref(), Some("2"));
}

#[test]
fn clicking_in_the_history_goes_to_the_calculator() {
    let mut app = with_history(3);
    app.show_view(View::History);
    let mut harness = harness(app, DEFAULT_WINDOW);
    harness.get_by_label("0 + 1").click();
    harness.run();
    assert_eq!(harness.state().view, View::Calculator);
    assert_eq!(harness.state().calc_result.as_deref(), Some("1"));
}

#[test]
fn typing_starts_in_the_calculator_whenever_it_is_shown() {
    let mut harness = harness(with_history(3), DEFAULT_WINDOW);
    for view in ["History", "Calculator"] {
        harness.get_by_role_and_label(Role::Button, view).click();
        harness.run();
    }
    type_slowly(&mut harness, "7");
    assert_eq!(harness.state().calc_input, "7");
}

/// The file cannot take the place of a directory.
#[test]
fn a_history_that_is_not_saved_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let mut app = AbacusApp::new(&Default::default(), History::load(Some(dir.path()), 10));
    std::fs::create_dir(dir.path().join("history.json")).unwrap();
    app.history.push("1 + 1", "2");
    app.show_view(View::History);
    let mut harness = harness(app, MIN_WINDOW);
    let error = "Could not save the history";
    let place = harness.get_by_label_contains(error).rect();
    assert!(window(MIN_WINDOW).contains_rect(place), "{place:?}");

    std::fs::remove_dir(dir.path().join("history.json")).unwrap();
    harness.state_mut().history.push("2 + 2", "4");
    harness.run();
    assert!(harness.query_by_label_contains(error).is_none());
}

#[test]
fn deleting_the_history_is_confirmed() {
    let mut app = with_history(3);
    app.show_view(View::History);
    let mut harness = harness(app, DEFAULT_WINDOW);
    for (label, left) in [("Clear", 3), ("Keep", 3), ("Clear", 3), ("Delete", 0)] {
        harness.get_by_label(label).click();
        harness.run();
        assert_eq!(harness.state().history.entries().len(), left, "{label}");
    }
}

#[test]
fn long_texts_stay_inside_the_window() {
    let mut app = AbacusApp::default();
    app.history.push(&"9+".repeat(2000), "1");
    app.calc_input = "x".repeat(4000);
    app.evaluate();
    assert!(app.calc_error.is_some());

    for view in [View::Calculator, View::History] {
        app.show_view(view);
        let mut harness = Harness::builder()
            .with_size(MIN_WINDOW)
            .with_context_setup(|ctx| theme::apply(ctx, theme::DEFAULT))
            .build_ui(|ui| app.show(ui));
        harness.run();
        let heading = harness.get_by_role_and_label(Role::Button, "Calculator");
        assert!(window(MIN_WINDOW).contains_rect(heading.rect()));
        for node in harness.get_all_by_role(Role::Label) {
            assert!(
                node.rect().max.x <= MIN_WINDOW[0],
                "{view:?}: {:?}",
                node.rect()
            );
        }
    }
}

/// The harness panics at a character that the fonts do not have, of which units have many.
#[test]
fn the_converter_view_shows_every_category() {
    for i in 0..abaco::UnitCategory::all_categories().len() {
        let mut app = AbacusApp {
            conv_selected_category: i,
            ..AbacusApp::default()
        };
        let mut harness = Harness::builder()
            .with_size(DEFAULT_WINDOW)
            .build_ui(|ui| converter::converter_view(ui, &mut app));
        harness.run();
    }
}

/// eframe clears a window to black. The harness hides that behind a ground of its own.
#[test]
fn every_theme_paints_its_ground() {
    for (name, tokens) in [
        ("mudra-dark", theme::MUDRA_DARK),
        ("mudra-light", theme::MUDRA_LIGHT),
        ("shanta-dark", theme::SHANTA_DARK),
        ("shanta-light", theme::SHANTA_LIGHT),
    ] {
        for size in [MIN_WINDOW, [1920.0, 1080.0]] {
            let ctx = egui::Context::default();
            theme::apply(&ctx, name);
            let input = egui::RawInput {
                screen_rect: Some(window(size)),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| AbacusApp::default().show(ui));
            output.textures_delta.clear();
            let egui::Shape::Rect(ground) = &output.shapes[0].shape else {
                panic!("{name}: {:?}", output.shapes[0]);
            };
            assert_eq!(ground.fill, tokens.bg, "{name}");
            let seen = ground.rect.intersect(output.shapes[0].clip_rect);
            assert!(seen.contains_rect(window(size)), "{name}: {seen:?}");
        }
    }
}

/// As long as a result gets.
const LONG: &str = "-1.23456789012345e-100";

#[test]
fn no_text_is_cut_or_leaves_the_window() {
    for size in [
        MIN_WINDOW,
        DEFAULT_WINDOW,
        [1100.0, 680.0],
        [1920.0, 1080.0],
    ] {
        for expr in ["sin(x) * x", "x + 1000", "1e-300*x", "tan(x)", "x^2 * 1234"] {
            for view in [View::Calculator, View::Converter, View::History] {
                let mut app = with_history(40);
                app.history.push(&"9+".repeat(200), LONG);
                app.plot.expr = expr.into();
                app.update_plot();
                app.show_view(view);
                let mut harness = real_window(app, size);
                let texts_before = texts(&harness);
                // Without its exponent a result is another one: the input gives way
                let is_whole = |(text, .., is_whole): &(_, _, _, bool)| text == LONG && *is_whole;
                assert!(view == View::Converter || texts_before.iter().any(is_whole));
                harness.hover_at(egui::pos2(size[0] / 2.0, size[1] / 2.0));
                wheel(&mut harness, -37.0);
                for (text, place, seen, _) in texts(&harness) {
                    // The lines of a list beyond its ends are there for the focus only
                    let is_whole = seen.expand(1.0).contains_rect(place);
                    assert!(
                        is_whole && window(size).contains_rect(place) || !seen.is_positive(),
                        "{text:?} at {place:?} in {view:?} at {size:?}, {expr}"
                    );
                }
                let labels = y_labels(&harness);
                assert!(labels.len() >= 2, "{expr} at {size:?}: {labels:?}");
            }
        }
    }
}

/// Wherever the plot is dragged to, with long numbers at both axes.
#[test]
fn labels_do_not_leave_the_card_of_the_plot() {
    let mut app = AbacusApp::default();
    app.plot.expr = "x".into();
    app.update_plot();
    let mut harness = real_window(app, MIN_WINDOW);
    let title = harness.get_by_label("f(x) = x").rect();
    let shapes = harness.output().shapes.iter();
    let mut cards = shapes.filter_map(|clipped| match &clipped.shape {
        egui::Shape::Rect(card) if card.rect.contains_rect(title) => Some(card.rect),
        _ => None,
    });
    let card = cards.next_back().expect("a card");
    harness.hover_at(card.center());
    harness.run();
    harness.event(egui::Event::Zoom(2e-5));
    harness.run();
    harness.drag_at(card.center());
    for i in 0..12 {
        harness.hover_at(card.center() + egui::vec2(-8.0, 3.0) * i as f32);
        harness.run();
        let mut labels = texts(&harness);
        labels.retain(|(_, place, ..)| card.intersects(*place));
        assert!(labels.iter().any(|(text, ..)| text.len() > 6), "{labels:?}");
        for (text, place, seen, _) in labels {
            let is_inside = card.contains_rect(place) && seen.contains_rect(place);
            assert!(is_inside, "{text} at {place:?} in {card:?}");
        }
    }
}

/// A name with underscores is another one without them.
#[test]
fn the_line_of_a_field_does_not_cover_its_text() {
    for size in [MIN_WINDOW, DEFAULT_WINDOW, [1100.0, 680.0]] {
        for view in [View::Calculator, View::Converter] {
            let mut app = AbacusApp {
                calc_input: "7 meters_per_second".into(),
                conv_value_str: "7_j".into(),
                ..AbacusApp::default()
            };
            app.show_view(view);
            let mut harness = real_window(app, size);
            if view == View::Converter {
                harness.get_by_label("Value:").focus();
                harness.run();
            }
            let shapes = || harness.output().shapes.iter().map(|clipped| &clipped.shape);
            let mut lines = shapes().filter_map(|shape| match shape {
                // Not the cursor, which is as wide
                egui::Shape::LineSegment { points, stroke }
                    if stroke.width > 1.0 && points[0].x < points[1].x =>
                {
                    Some(points[0].y - stroke.width / 2.0)
                }
                _ => None,
            });
            let mut texts = shapes().filter_map(|shape| match shape {
                egui::Shape::Text(text) if text.galley.text().starts_with('7') => {
                    Some(text.pos.y + text.galley.mesh_bounds.max.y)
                }
                _ => None,
            });
            let (line, text) = (lines.next().unwrap(), texts.next().unwrap());
            assert!(line - text >= 2.0, "{view:?} at {size:?}: {text} on {line}");
        }
    }
}

/// Also what has nothing to break at, and the tooltip with more of it.
#[test]
fn an_error_is_seen_where_the_answer_would_be() {
    for size in [MIN_WINDOW, DEFAULT_WINDOW] {
        let mut app = AbacusApp {
            calc_input: "x".repeat(4000),
            ..AbacusApp::default()
        };
        app.evaluate();
        let mut harness = real_window(app, size);
        let fields = harness.get_all_by_role(Role::TextInput);
        let field = fields.last().unwrap().rect();
        let is_error = |(text, ..): &(String, _, _, _)| text.starts_with("Unknown variable");
        let mut texts_before = texts(&harness);
        texts_before.retain(is_error);
        let [(_, error, seen, _)] = texts_before[..] else {
            panic!("{texts_before:?}");
        };
        assert!(seen.contains_rect(error) && error.min.y > field.max.y);
        harness.hover_at(error.center());
        harness.run_steps(60);
        let mut texts = texts(&harness);
        texts.retain(is_error);
        assert_eq!(texts.len(), 2, "with the tooltip");
        let tooltip = texts[1].1;
        assert!(window(size).contains_rect(tooltip) && tooltip.min.y > field.max.y);
    }
}

/// Of every unit, with 15 digits and beside a plot, together with all categories.
#[test]
fn a_conversion_is_seen_whole_in_the_smallest_window() {
    let mut app = AbacusApp::default();
    app.plot.expr = "x".into();
    app.update_plot();
    app.show_view(View::Converter);
    let mut harness = real_window(app, MIN_WINDOW);
    for (i, category) in abaco::UnitCategory::all_categories().iter().enumerate() {
        let app = harness.state_mut();
        app.conv_selected_category = i;
        let units = app.registry.list_units(*category);
        let units: Vec<String> = units.iter().map(|unit| unit.name.clone()).collect();
        // The second is as long as the numbers that are results
        let values = ["123456.789012345", "123456789012345.5e-100"];
        for (to, value) in units.iter().zip(values.into_iter().cycle()) {
            let app = harness.state_mut();
            app.conv_value_str = value.into();
            app.conv_from.clone_from(&units[units.len() - 1]);
            app.conv_to.clone_from(to);
            app.convert();
            let result = app.conv_result.clone().expect("a conversion");
            harness.run();

            let short = result.rsplit(" = ").next().unwrap();
            let end = harness.get_by_label("f(x) = x").rect().min.y;
            let texts = texts(&harness);
            // The symbol of litres per 100 km gives way to a number of the greatest length
            let elided = texts
                .iter()
                .find(|(text, .., is_whole)| !is_whole && text != "L/100km");
            assert!(elided.is_none(), "{elided:?} in {result}");
            for wanted in [value, short, "Viscosity", "Fuel Economy"] {
                let is_seen = texts.iter().any(|(text, place, seen, _)| {
                    text == wanted && seen.expand(1.0).contains_rect(*place) && place.max.y < end
                });
                assert!(is_seen, "{wanted} of {result}");
            }
        }
    }
}

/// Only a part of a long history is drawn, here with a heading for every two entries.
#[test]
fn keys_reach_every_entry_and_go_back() {
    let dir = tempfile::tempdir().unwrap();
    let entries = (0..60).map(|i| {
        let time = format!(
            "2026-{:02}-{:02}T12:00:0{}Z",
            i / 40 + 1,
            i / 2 % 20 + 1,
            i % 2
        );
        format!(
            r#"{{"input":"{i} + 1","result":"{}","timestamp":"{time}"}}"#,
            i + 1
        )
    });
    let entries = entries.collect::<Vec<_>>().join(",");
    std::fs::write(dir.path().join("history.json"), format!("[{entries}]")).unwrap();
    let mut app = AbacusApp::new(&Default::default(), History::load(Some(dir.path()), 60));
    app.show_view(View::History);
    let mut harness = real_window(app, MIN_WINDOW);
    let first = harness.get_by_label("59 + 1").rect();
    // Below the heads, with the day above the first entry
    let list = first.min.y - first.height()..MIN_WINDOW[1];
    let assert_focused = |harness: &Harness<'_, AbacusApp>, i: usize| {
        let entry = format!("{i} + 1");
        let row = harness.get_by_label(&entry);
        assert!(row.is_focused(), "{entry}");
        let row = row.rect();
        assert!(list.start <= row.min.y && row.max.y <= list.end, "{row:?}");
    };
    // With nothing in the focus, the end is the last entry and not the last one drawn
    let up = (0..60).map(|i| (egui::Modifiers::SHIFT, Key::Tab, i));
    let down = (0..59).rev().map(|i| (egui::Modifiers::NONE, Key::Tab, i));
    let arrow_up = (1..60).map(|i| (egui::Modifiers::NONE, Key::ArrowUp, i));
    let arrow_down = (0..59).rev();
    let arrow_down = arrow_down.map(|i| (egui::Modifiers::NONE, Key::ArrowDown, i));
    for (modifiers, key, i) in up.chain(down).chain(arrow_up).chain(arrow_down) {
        harness.key_press_modifiers(modifiers, key);
        // Another key may be next before the list has settled
        harness.run_steps(2);
        assert_focused(&harness, i);
    }

    // Out of sight it keeps the focus, for the keys to go on from there.
    harness.hover_at(egui::pos2(300.0, 200.0));
    wheel(&mut harness, 900.0);
    assert!(harness.get_by_label("0 + 1").rect().min.y > list.end);
    press(&mut harness, Key::ArrowUp);
    assert_focused(&harness, 1);
}

#[test]
fn the_menu_shows_every_unit() {
    let mut app = AbacusApp::default();
    app.show_view(View::Converter);
    let categories = abaco::UnitCategory::all_categories();
    let bytes = categories.iter().position(|c| c.to_string() == "Data Size");
    app.conv_selected_category = bytes.unwrap();
    let mut harness = real_window(app, MIN_WINDOW);
    let to = harness.get_by_role_and_label(Role::ComboBox, "To:");
    to.click();
    harness.run();
    let texts = texts(&harness);
    let last = texts.iter().find(|(text, ..)| text == "pebibyte (PiB)");
    assert!(last.is_some_and(|(_, place, seen, _)| seen.contains_rect(*place)));
}

#[test]
fn scrolling_does_not_take_the_focus() {
    for size in [DEFAULT_WINDOW, MIN_WINDOW] {
        let mut app = AbacusApp::default();
        app.show_view(View::Converter);
        app.conv_from = "meter".into();
        app.conv_to = "kilometer".into();
        app.plot.expr = "x".into();
        app.update_plot();
        let mut harness = real_window(app, size);
        harness.get_by_label("Value:").click();
        harness.run();
        type_slowly(&mut harness, "15");
        wheel(&mut harness, -12.0);
        type_slowly(&mut harness, "00");
        press(&mut harness, Key::Enter);
        assert_eq!(inputs(harness.state()), ["1500 meter to kilometer"]);
    }
}

#[test]
fn lists_can_be_scrolled_to_their_ends() {
    for (view, last) in [
        (View::Calculator, "5 + 1"),
        (View::Converter, "nautical mile"),
        (View::History, "0 + 1"),
    ] {
        let mut app = with_history(15);
        app.plot.expr = "x".into();
        app.update_plot();
        app.show_view(view);
        let mut harness = real_window(app, MIN_WINDOW);
        let is_seen = |harness: &Harness<'_, AbacusApp>| {
            let texts = texts(harness);
            let mut seen = texts.iter().filter(|(text, ..)| text == last);
            seen.any(|(_, place, seen, _)| seen.contains_rect(*place))
        };
        assert!(!is_seen(&harness), "{view:?}");
        let plot = harness.get_by_label("f(x) = x").rect();
        harness.hover_at(egui::pos2(300.0, plot.min.y - 40.0));
        harness.run();
        wheel(&mut harness, -2000.0);
        assert!(is_seen(&harness), "{view:?}");
    }
}

/// And not the view it was first shown in, where the graph is no more.
#[test]
fn the_plot_shows_the_new_value_of_a_variable() {
    let mut app = AbacusApp::default();
    app.plot.expr = "x + a".into();
    let mut harness = harness(app, DEFAULT_WINDOW);
    for (assignment, wanted) in [("a = 0", "0"), ("a = 1000", "1000")] {
        harness.state_mut().calc_input = assignment.into();
        harness.state_mut().evaluate();
        harness.run();
        let labels = y_labels(&harness);
        assert!(labels.iter().any(|label| label == wanted), "{labels:?}");
    }
}

#[test]
fn a_plot_that_appears_does_not_take_the_focus() {
    let mut app = AbacusApp::default();
    app.plot.expr = "a * x".into();
    app.update_plot();
    let mut harness = real_window(app, DEFAULT_WINDOW);
    type_slowly(&mut harness, "a = 2");
    press(&mut harness, Key::Enter);
    assert!(harness.state().plot.is_shown());
    type_slowly(&mut harness, "0");
    assert_eq!(harness.state().calc_input, "a = 20");
}

/// The first click in the history shows the calculator, with other entries below it.
#[test]
fn the_second_click_of_two_uses_nothing_else() {
    for view in [View::Calculator, View::History] {
        for i in 5..12 {
            let mut app = with_history(12);
            app.show_view(view);
            let mut harness = real_window(app, DEFAULT_WINDOW);
            let input = format!("{i} + 1");
            let place = harness.get_by_label_contains(&input).rect().center();
            for pressed in [true, false, true, false] {
                harness.event(egui::Event::PointerMoved(place));
                harness.event(egui::Event::PointerButton {
                    pos: place,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
                harness.step();
            }
            harness.run();
            assert_eq!(harness.state().calc_input, input, "{view:?}");
            if view == View::Calculator {
                type_slowly(&mut harness, "0");
                assert_eq!(harness.state().calc_input, format!("{input}0"));
            }
        }
    }
}

/// The keys to zoom make a window smaller than it can be made otherwise.
#[test]
fn a_tiny_window_can_be_shown() {
    for size in [[350.0, 260.0], [100.0, 100.0], [1.0, 1.0]] {
        for view in [View::Calculator, View::Converter, View::History] {
            let mut app = with_history(3);
            app.plot.expr = "x".into();
            app.update_plot();
            app.show_view(view);
            real_window(app, size).run();
        }
    }
}

#[test]
fn a_click_moves_no_entry_from_under_the_pointer() {
    let mut app = with_history(15);
    app.history.push("7 / 0.5", "14");
    let mut harness = harness(app, DEFAULT_WINDOW);
    // Without an answer at first, then beside one, and in a list that has gained entries
    for clicked in ["12 + 1 = 13", "9 + 1 = 10", "12 + 1 = 13", "7 / 0.5 = 14"] {
        let places = |harness: &Harness<'_, AbacusApp>| {
            let entries = ["7 / 0.5 = 14", "12 + 1 = 13", "9 + 1 = 10"];
            entries.map(|entry| harness.get_by_label(entry).rect())
        };
        let before = places(&harness);
        harness.get_by_label(clicked).click();
        harness.run();
        assert_eq!(places(&harness), before, "{clicked}");
        assert!(clicked.starts_with(&harness.state().calc_input));
    }
    // They are on top as soon as the pointer has left.
    harness.hover_at(egui::pos2(300.0, 20.0));
    harness.run();
    assert_eq!(harness.get_all_by_label("12 + 1 = 13").count(), 3);

    // Or the calculator, by the keys.
    harness.get_by_label("9 + 1 = 10").click();
    harness.run();
    for view in [View::History, View::Calculator] {
        harness.state_mut().show_view(view);
        harness.run();
    }
    assert_eq!(harness.get_all_by_label("9 + 1 = 10").count(), 2);
}

#[test]
fn a_result_in_a_list_can_be_copied_and_clicked() {
    for view in [View::Calculator, View::History] {
        let mut app = AbacusApp::default();
        app.history.push("convert 5 MW to kW", "5 MW = 5000 kW");
        app.show_view(view);
        let mut harness = harness(app, DEFAULT_WINDOW);
        let result = harness.get_by_label("5 MW = 5000 kW").rect();
        harness.drag_at(result.left_center() + egui::vec2(1.0, 0.0));
        harness.run();
        harness.hover_at(result.right_center() + egui::vec2(9.0, 0.0));
        harness.run();
        harness.event(egui::Event::Copy);
        harness.step();
        let commands = &harness.output().platform_output.commands;
        let copied = egui::OutputCommand::CopyText("5000 kW".into());
        assert!(commands.contains(&copied), "{view:?}: {commands:?}");
        harness.drop_at(result.right_center());
        harness.run();
        assert_eq!(harness.state().calc_input, "", "{view:?}");

        if view == View::Calculator {
            // From then on what is written is copied, but not because Ctrl is pressed.
            for (key, copied) in [(Key::ControlLeft, "5000 kW"), (Key::A, "7*6")] {
                harness.key_press_modifiers(egui::Modifiers::COMMAND, key);
                harness.event(egui::Event::Copy);
                harness.step();
                let commands = &harness.output().platform_output.commands;
                assert_eq!(*commands, [egui::OutputCommand::CopyText(copied.into())]);
                harness.event(egui::Event::Text("7*6".into()));
                harness.run();
            }
            harness.state_mut().calc_input.clear();
            harness.run();
        }

        harness.get_by_label("5 MW = 5000 kW").click();
        harness.run();
        assert_eq!(harness.state().calc_input, "convert 5 MW to kW");
    }
}

#[test]
fn a_second_enter_does_not_delete_the_history() {
    let mut app = with_history(3);
    app.show_view(View::History);
    let mut harness = harness(app, DEFAULT_WINDOW);
    harness.get_by_label("Clear").focus();
    press(&mut harness, Key::Enter);
    assert!(harness.get_by_label("Keep").is_focused());
    press(&mut harness, Key::Enter);
    assert_eq!(harness.state().history.entries().len(), 3);
}
