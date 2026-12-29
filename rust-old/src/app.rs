//! AbacusApp — application state and the frame around the views.

use std::path::Path;

use abaco::UnitRegistry;
use jiff::Timestamp;

use crate::config::AbacusConfig;
use crate::engine::Variables;
use crate::error::{AbacusError, Result};
use crate::history::History;
use crate::nl::{self, Query};
use crate::plot::{self, Plot};
use crate::theme::{self, Grid};
use crate::{calculator, converter, engine, history, units};

/// Active view in the main panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Calculator,
    Converter,
    History,
}

/// Owns all state; everything runs on the main thread.
pub struct AbacusApp {
    pub view: View,

    // Calculator state
    pub calc_input: String,
    pub calc_result: Option<String>,
    pub calc_error: Option<String>,
    pub variables: Variables,
    /// The expression field takes the keyboard focus in the next frame.
    pub focus_input: bool,
    /// The entry that the recent calculations begin with, from a click on one until the
    /// pointer leaves: the answer adds an entry, which would move all others from under it.
    pub recent_from: Option<Timestamp>,

    // Converter state
    pub registry: UnitRegistry,
    pub conv_value_str: String,
    pub conv_from: String,
    pub conv_to: String,
    pub conv_result: Option<String>,
    pub conv_error: Option<String>,
    pub conv_selected_category: usize,
    /// The displayed conversion is not in the history yet.
    pub conv_unrecorded: bool,

    // History
    pub history: History,
    /// The history view asks whether to delete everything.
    pub confirm_clear: bool,

    // Plotter state
    pub plotter_enabled: bool,
    pub plot: Plot,
}

impl Default for AbacusApp {
    /// Default settings and a history that is not saved.
    fn default() -> Self {
        let config = AbacusConfig::default();
        Self::new(&config, History::in_memory(config.max_history))
    }
}

impl AbacusApp {
    #[must_use]
    pub fn new(config: &AbacusConfig, history: History) -> Self {
        Self {
            view: View::Calculator,

            calc_input: String::new(),
            calc_result: None,
            calc_error: None,
            variables: Variables::new(),
            focus_input: true,
            recent_from: None,

            registry: UnitRegistry::new(),
            conv_value_str: String::new(),
            conv_from: String::new(),
            conv_to: String::new(),
            conv_result: None,
            conv_error: None,
            conv_selected_category: 0,
            conv_unrecorded: false,

            history,
            confirm_clear: false,

            plotter_enabled: config.plotter_enabled,
            plot: Plot::default(),
        }
    }

    /// The application with the settings and the history in `dir`, and the settings,
    /// some of which are for the window.
    #[must_use]
    pub fn open(dir: Option<&Path>) -> (AbacusConfig, Self) {
        let config = AbacusConfig::load(dir);
        let history = History::load(dir, config.max_history);
        let app = Self::new(&config, history);
        (config, app)
    }

    /// Switch to another view.
    pub fn show_view(&mut self, view: View) {
        if self.view == View::Converter && view != View::Converter {
            // The value field may never see that it lost the focus.
            self.record_conversion();
        }
        self.focus_input = view == View::Calculator;
        self.recent_from = None;
        self.confirm_clear = false;
        self.view = view;
    }

    /// Take an entry of the history back into the calculator. An assignment is not
    /// evaluated: `x = x + 1` would change x once more.
    pub fn reuse(&mut self, input: String) {
        self.show_view(View::Calculator);
        self.calc_result = None;
        self.calc_error = None;
        let is_assignment = matches!(nl::parse(&input), Ok(Query::Assignment { .. }));
        self.calc_input = input;
        if !is_assignment {
            self.evaluate();
        }
    }

    /// Evaluate the current calculator input.
    pub fn evaluate(&mut self) {
        self.calc_result = None;
        self.calc_error = None;

        // Before it is trimmed: the field cuts what is longer, maybe at a space, and
        // what is left would be another expression.
        if self.calc_input.len() > engine::MAX_INPUT_LEN {
            let max = engine::MAX_INPUT_LEN;
            self.calc_error = Some(AbacusError::TooLong { max }.to_string());
            return;
        }
        let input = self.calc_input.trim().to_string();
        if input.is_empty() {
            return;
        }
        match self.answer(&input) {
            Ok(result) => {
                self.history.push(&input, &result);
                self.calc_result = Some(result);
            }
            Err(error) => self.calc_error = Some(error.to_string()),
        }
    }

    fn answer(&mut self, input: &str) -> Result<String> {
        match nl::parse(input)? {
            Query::Assignment { name, expr } => {
                let value = engine::eval(&self.variables, &expr)?;
                engine::assign(&mut self.variables, &name, value)?;
                if self.plotter_enabled {
                    self.update_plot();
                }
                Ok(engine::format_number(value))
            }
            Query::Calculation(expr) => {
                engine::eval(&self.variables, &expr).map(engine::format_number)
            }
            Query::Conversion { value, from, to } => {
                units::convert(&self.registry, value, &from, &to)
            }
            Query::Currency { from, to } => Err(AbacusError::NoExchangeRate { from, to }),
        }
    }

    /// Convert the current converter input. Called while the value is being typed, so
    /// it leaves the history alone; see [`Self::record_conversion`].
    pub fn convert(&mut self) {
        self.conv_unrecorded = false;
        self.conv_result = None;
        self.conv_error = None;

        if self.conv_value_str.trim().is_empty() {
            return;
        }
        let Some(value) = nl::number(&self.conv_value_str) else {
            self.conv_error = Some(AbacusError::InvalidNumber.to_string());
            return;
        };
        if self.conv_from.is_empty() || self.conv_to.is_empty() {
            return;
        }
        match units::convert(&self.registry, value, &self.conv_from, &self.conv_to) {
            Ok(result) => {
                self.conv_result = Some(result);
                self.conv_unrecorded = true;
            }
            Err(error) => self.conv_error = Some(error.to_string()),
        }
    }

    /// Put the displayed conversion into the history, as text the calculator reads.
    pub fn record_conversion(&mut self) {
        if std::mem::take(&mut self.conv_unrecorded)
            && let Some(result) = &self.conv_result
        {
            let value = self.conv_value_str.trim();
            let input = format!("{value} {} to {}", self.conv_from, self.conv_to);
            self.history.push(&input, result);
        }
    }

    /// Sample the plotted expression again.
    pub fn update_plot(&mut self) {
        self.plot.update(&self.variables);
    }

    /// Show the whole application in `ui`.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        theme::page(ui, |ui| {
            let grid = Grid::of(ui);
            egui::Panel::left("sidebar")
                .resizable(false)
                .exact_size(grid.sidebar)
                .frame(egui::Frame::NONE)
                .show_separator_line(false)
                .show(ui, |ui| sidebar(ui, self));

            plot::plot_panel(ui, self);

            egui::CentralPanel::no_frame()
                .frame(egui::Frame::NONE.inner_margin(grid.gap))
                .show(ui, |ui| match self.view {
                    View::Calculator => calculator::calculator_view(ui, self),
                    View::Converter => converter::converter_view(ui, self),
                    View::History => history::history_view(ui, self),
                });
        });
    }
}

impl eframe::App for AbacusApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.record_conversion();
    }
}

/// Sidebar — left nav panel for view switching.
fn sidebar(ui: &mut egui::Ui, app: &mut AbacusApp) {
    let grid = Grid::of(ui);
    let place = ui.max_rect().with_min_x(ui.max_rect().left() + grid.gap);
    let entries = [
        (View::Calculator, "Calculator"),
        (View::Converter, "Converter"),
        (View::History, "History"),
    ];
    let nav = egui::UiBuilder::new().max_rect(place.with_min_y(place.top() + grid.gap));
    ui.scope_builder(nav, |ui| {
        for (view, label) in entries {
            let is_shown = app.view == view;
            if theme::choice(ui, is_shown, label, theme::BODY, place.width()).clicked() {
                app.show_view(view);
            }
        }
    });

    if !app.plotter_enabled {
        return;
    }
    // Plotter input — always accessible from sidebar, beside the title of the plot
    let top = place.bottom() - plot::panel_height(place.height()) + grid.gap;
    let place = place.with_min_y(top).with_min_x(place.left() + theme::PAD);
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
        let label = theme::caption(ui, "Plot f(x)");
        let field = theme::field(ui, &mut app.plot.expr, "e.g. sin(x)", theme::BODY);
        let field = field.labelled_by(label.id);
        if field.changed() {
            app.update_plot();
        }
        theme::field_line(ui, &field, field.has_focus(), app.plot.error.is_some());
        if let Some(error) = &app.plot.error {
            ui.add_space(theme::PAD / 2.0);
            let font = egui::FontId::proportional(theme::SMALL);
            theme::message(ui, error, font, theme::of(ui).alert, 3);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn evaluate(app: &mut AbacusApp, input: &str) -> std::result::Result<String, String> {
        app.calc_input = input.to_string();
        app.evaluate();
        match (app.calc_result.clone(), app.calc_error.clone()) {
            (Some(result), None) => Ok(result),
            (None, Some(error)) => Err(error),
            other => panic!("{input}: {other:?}"),
        }
    }

    fn answer(input: &str) -> String {
        evaluate(&mut AbacusApp::default(), input).unwrap_or_else(|e| panic!("{input}: {e}"))
    }

    #[test]
    fn app_creates() {
        let app = AbacusApp::default();
        assert_eq!(app.view, View::Calculator);
        assert!(app.calc_input.is_empty());
    }

    #[test]
    fn app_evaluates() {
        let mut app = AbacusApp::default();
        assert_eq!(evaluate(&mut app, "2 + 3"), Ok("5".into()));
        assert_eq!(app.history.entries().len(), 1);
    }

    #[test]
    fn settings_and_history_are_there_after_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let settings = r#"{"max_history": 2, "plotter_enabled": false, "theme": "shanta-light"}"#;
        std::fs::write(dir.path().join("config.json"), settings).unwrap();

        let (_, mut app) = AbacusApp::open(Some(dir.path()));
        for input in ["1 + 1", "2 + 2", "3 + 3"] {
            evaluate(&mut app, input).unwrap();
        }
        let (config, app) = AbacusApp::open(Some(dir.path()));
        let inputs: Vec<&str> = app.history.entries().iter().map(|e| &*e.input).collect();
        assert_eq!(inputs, ["2 + 2", "3 + 3"]);
        assert_eq!(config.theme, "shanta-light");
        assert!(!app.plotter_enabled);
    }

    #[test]
    fn examples_from_the_readme_and_the_hint() {
        for (input, result) in [
            ("sqrt(144) + 15%", "12.15"),
            ("sqrt(144) * 2", "24"),
            ("what is 20% of 500", "100"),
            ("x = 15% of 200", "30"),
            ("what's 15% of 847?", "127.05"),
            ("convert 5 miles to km", "5 mi = 8.04672 km"),
            ("convert 5 km to miles", "5 km = 3.10685596118667 mi"),
        ] {
            assert_eq!(answer(input), result, "{input}");
        }
    }

    #[test]
    fn capitals_in_variables_and_units_count() {
        let mut app = AbacusApp::default();
        assert_eq!(evaluate(&mut app, "Rate = 42"), Ok("42".into()));
        assert_eq!(evaluate(&mut app, "Rate + 1"), Ok("43".into()));
        assert_eq!(evaluate(&mut app, "what is Rate / 2"), Ok("21".into()));
        assert_eq!(
            evaluate(&mut app, "5 MW to kW"),
            Ok("5 MW = 5000 kW".into())
        );
        assert_eq!(evaluate(&mut app, "5 mW to W"), Ok("5 mW = 0.005 W".into()));
    }

    #[test]
    fn failures_are_errors_and_not_history() {
        let mut app = AbacusApp::default();
        for input in [
            "1/0",
            "10^400",
            "pi = 3",
            "hello",
            "5 Mb to B",
            "100 usd to eur",
            "5 km to kg",
            "x == 5",
        ] {
            assert!(evaluate(&mut app, input).is_err(), "{input}");
        }
        assert!(evaluate(&mut app, &"-".repeat(300_000)).is_err());
        assert!(app.history.entries().is_empty());
    }

    #[test]
    fn a_failed_assignment_changes_nothing() {
        let mut app = AbacusApp::default();
        evaluate(&mut app, "x = 42").unwrap();
        evaluate(&mut app, "x = 1/0").unwrap_err();
        assert_eq!(app.variables.get("x"), Some(&42.0));
    }

    fn converter(value: &str, from: &str, to: &str) -> AbacusApp {
        let mut app = AbacusApp {
            conv_value_str: value.into(),
            conv_from: from.into(),
            conv_to: to.into(),
            ..AbacusApp::default()
        };
        app.convert();
        app
    }

    #[test]
    fn app_converts() {
        let mut app = converter(" 100 ", "celsius", "fahrenheit");
        assert_eq!(app.conv_result.as_deref(), Some("100 °C = 212 °F"));
        assert!(app.conv_error.is_none());
        assert!(app.history.entries().is_empty(), "nothing recorded yet");

        app.record_conversion();
        let entry = app.history.entries()[0].clone();
        assert_eq!(evaluate(&mut app, &entry.input), Ok(entry.result));
    }

    #[test]
    fn a_conversion_is_recorded_on_exit() {
        let mut app = converter("5", "kilometer", "meter");
        eframe::App::on_exit(&mut app, None);
        assert_eq!(app.history.entries()[0].input, "5 kilometer to meter");
    }

    #[test]
    fn converter_refuses_what_is_not_a_number() {
        for value in ["nan", "inf", "1e999", "1,5", "abc"] {
            let app = converter(value, "meter", "foot");
            assert_eq!(app.conv_error.as_deref(), Some("Invalid number"), "{value}");
            assert!(app.conv_result.is_none());
        }
        let app = converter("1e308", "kilometer", "millimeter");
        assert!(app.conv_error.is_some());
    }

    #[test]
    fn plot_follows_the_variables() {
        let mut app = AbacusApp::default();
        app.plot.expr = "a * x".into();
        app.update_plot();
        assert!(app.plot.curves.is_empty() && app.plot.error.is_some());

        evaluate(&mut app, "a = 2").unwrap();
        assert!(app.plot.error.is_none());
        assert_eq!(app.plot.curves[0][0], [-10.0, -20.0]);
    }
}
