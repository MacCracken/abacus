//! Function plotter: sampling of f(x) and the plot panel.

use std::ops::RangeInclusive;
use std::time::{Duration, Instant};

use egui::emath::GuiRounding;
use egui::{FontId, Frame, Label, Margin, Rangef, RichText, Stroke, StrokeKind, Ui, UiBuilder};
use egui_plot::{
    AxisHints, GridInput, GridMark, HLine, Line, PlotPoint, PlotPoints, Points, VLine,
};

use crate::app::AbacusApp;
use crate::engine::{Expression, Variables};
use crate::error::{AbacusError, Result};
use crate::theme::{self, Grid};

/// The range of x that a new expression is shown for.
const HOME: [f64; 2] = [-10.0, 10.0];

/// Intervals of the grid that sampling starts from, at least.
const INTERVALS: f64 = 400.0;

/// How often an interval is halved where f is not straight.
const MAX_LEVEL: u8 = 8;

/// Values of f computed for one graph, about.
const MAX_SAMPLES: usize = 8000;

/// Sampling runs between two frames, whenever the expression or the view changes.
const TIME_LIMIT: Duration = Duration::from_millis(250);

/// So much work, as an [`Expression`] counts it, is done between two looks at the
/// clock. It takes below 0.1 s with the slowest functions, and with others 0.1 ms.
const WORK: f64 = 1e4;

/// Values past this are left out. The height of the plot has to be a number too, and
/// that of the pixels in it.
const Y_LIMIT: f64 = 1e300;

/// A graph as the runs of points to join. A run ends where f(x) is undefined and at a
/// pole or a jump.
pub type Curves = Vec<Vec<[f64; 2]>>;

/// The plotted expression and its graph.
#[derive(Default)]
pub struct Plot {
    /// The expression as it is typed.
    pub expr: String,
    pub curves: Curves,
    pub error: Option<String>,
    /// The range of x that `curves` covers.
    range: [f64; 2],
    /// The range of y to begin with and to return to; `None` with nothing to show.
    home_y: Option<[f64; 2]>,
}

impl Plot {
    /// Sample the expression from the start, after it or a variable has changed.
    pub fn update(&mut self, variables: &Variables) {
        self.curves.clear();
        self.error = None;
        self.home_y = None;
        if self.expr.trim().is_empty() {
            return;
        }
        match sample(variables, &self.expr, HOME) {
            Ok(curves) => {
                self.home_y = Some(y_range(&curves));
                self.range = HOME;
                self.curves = curves;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    /// Sample the range of x that has come into view.
    fn show_range(&mut self, variables: &Variables, range: [f64; 2]) {
        self.range = range;
        match sample(variables, &self.expr, range) {
            Ok(curves) => self.curves = curves,
            // Too slow to follow the pointer: keep what there is.
            Err(AbacusError::TooExpensive) => {}
            Err(_) => self.curves.clear(),
        }
    }

    #[must_use]
    pub fn is_shown(&self) -> bool {
        self.home_y.is_some()
    }
}

/// One value of f, or `None` where it has none.
#[derive(Clone, Copy)]
struct Sample {
    x: f64,
    y: Option<f64>,
}

/// What is sampled, and whether there is time left for it.
struct Function {
    expression: Expression,
    variables: Variables,
    first_error: Option<AbacusError>,
    deadline: Instant,
    /// Done since the clock was read, which can take longer than ten values of f.
    work: f64,
    is_late: bool,
}

impl Function {
    fn new(expression: Expression, variables: &Variables) -> Self {
        let mut variables = variables.clone();
        variables.insert("x".to_string(), 0.0);
        Self {
            expression,
            variables,
            first_error: None,
            deadline: Instant::now() + TIME_LIMIT,
            work: 0.0,
            is_late: false,
        }
    }

    fn at(&mut self, x: f64) -> Sample {
        if let Some(variable) = self.variables.get_mut("x") {
            *variable = x;
        }
        let y = self
            .expression
            .eval_counting(&self.variables, &mut self.work);
        let y = match y {
            Ok(y) if y.abs() <= Y_LIMIT => Some(y),
            other => {
                let error = other.err().unwrap_or(AbacusError::Overflow);
                self.first_error.get_or_insert(error);
                None
            }
        };
        if self.work >= WORK {
            self.work = 0.0;
            self.is_late = Instant::now() > self.deadline;
        }
        Sample { x, y }
    }
}

/// What lies between two neighbouring samples.
#[derive(Clone, Copy)]
struct Interval {
    /// Not known to be straight: worth halving.
    open: bool,
    level: u8,
    /// Rise over this interval's ancestors, three levels up first.
    rises: [f64; 3],
}

/// Sample `text` over a range of x. Variables other than `x` have the value they have
/// in the calculator.
///
/// Starts from an even grid and halves the intervals in which f is not straight, all of
/// one level before any of the next, so that running out of samples costs detail
/// everywhere and not the right half of the graph.
pub fn sample(variables: &Variables, text: &str, range: [f64; 2]) -> Result<Curves> {
    let mut f = Function::new(Expression::new(text)?, variables);

    let mut samples = Vec::with_capacity(MAX_SAMPLES);
    for x in grid(range) {
        if f.is_late {
            return Err(AbacusError::TooExpensive);
        }
        samples.push(f.at(x));
    }
    let mut intervals: Vec<Interval> = samples
        .windows(2)
        .map(|pair| Interval {
            open: pair[0].y.is_some() || pair[1].y.is_some(),
            level: 0,
            rises: [f64::INFINITY; 3],
        })
        .collect();

    for level in 0..MAX_LEVEL {
        let open = intervals.iter().filter(|i| i.open).count();
        if open == 0 || samples.len() + open > MAX_SAMPLES {
            break;
        }
        let tolerance = height(&samples) / 500.0;
        let mut finer = Vec::with_capacity(samples.len() + open);
        let mut finer_intervals = Vec::with_capacity(intervals.len() + open);

        for (pair, &interval) in samples.windows(2).zip(&intervals) {
            finer.push(pair[0]);
            if !interval.open || f.is_late {
                finer_intervals.push(interval);
                continue;
            }
            // Off the middle at first: a wave may be zero at every half of the grid.
            let at = if level == 0 { 0.382 } else { 0.5 };
            let (a, b) = (pair[0], pair[1]);
            let middle = f.at(a.x + (b.x - a.x) * at);
            finer.push(middle);

            let is_open = match (a.y, middle.y, b.y) {
                (Some(a), Some(m), Some(b)) => (m - (a + (b - a) * at)).abs() > tolerance,
                (None, None, None) => false,
                _ => true,
            };
            let rise = rise(a, b);
            let half = |a: Sample, b: Sample| Interval {
                open: is_open && (a.y.is_some() || b.y.is_some()),
                level: level + 1,
                rises: [interval.rises[1], interval.rises[2], rise],
            };
            finer_intervals.push(half(a, middle));
            finer_intervals.push(half(middle, b));
        }
        finer.extend(samples.last());
        (samples, intervals) = (finer, finer_intervals);
    }

    let mut curves: Curves = Vec::new();
    for (i, sample) in samples.iter().enumerate() {
        let is_joined = i > 0
            && samples[i - 1].y.is_some()
            && !(may_break(intervals[i - 1], samples[i - 1], *sample)
                && is_break(&mut f, samples[i - 1], *sample));
        if let Some(y) = sample.y {
            if !is_joined {
                curves.push(Vec::new());
            }
            if let Some(curve) = curves.last_mut() {
                curve.push([sample.x, y]);
            }
        }
    }

    match f.first_error {
        Some(error) if curves.is_empty() => Err(error),
        _ => Ok(curves),
    }
}

/// Points at a round distance that cover `range`. Whole numbers are among them, so that
/// a function that is only defined there, as x!, is seen.
fn grid([min, max]: [f64; 2]) -> impl Iterator<Item = f64> {
    let least = (max - min) / INTERVALS;
    let power = least.log10().floor() as i32;
    let digit = [1.0, 2.0, 5.0, 10.0]
        .into_iter()
        .find(|digit| digit * 10f64.powi(power) >= least * (1.0 - 1e-9))
        .unwrap_or(10.0);
    // Dividing by 20 is exact where multiplying by 0.05 is not.
    let at = move |i: f64| {
        if power < 0 {
            i * digit / 10f64.powi(-power)
        } else {
            i * digit * 10f64.powi(power)
        }
    };
    let step = at(1.0);
    let (first, last) = ((min / step).floor(), (max / step).ceil());
    (0..=(last - first) as u32).map(move |i| at(first + f64::from(i)))
}

fn rise(a: Sample, b: Sample) -> f64 {
    match (a.y, b.y) {
        (Some(a), Some(b)) => (b - a).abs(),
        _ => f64::INFINITY,
    }
}

/// Whether there is reason to look for a break in an interval: halved three times, the
/// rise of a smooth function is about an eighth.
fn may_break(interval: Interval, a: Sample, b: Sample) -> bool {
    let size = a.y.unwrap_or(0.0).abs().max(b.y.unwrap_or(0.0).abs());
    let rise = rise(a, b);
    interval.open
        && interval.level > 3
        && rise > interval.rises[0] / 2.0
        // Not the steps of the numbers themselves, as in 1e16 + x
        && rise > size * f64::EPSILON * 16.0
}

/// Whether f breaks between two samples. Closing in on where it rises the most, the
/// rise of a continuous function goes to zero, that of a jump stays and that of a pole
/// grows.
fn is_break(f: &mut Function, mut a: Sample, mut b: Sample) -> bool {
    let mut largest = rise(a, b);
    for _ in 0..10 {
        if f.is_late {
            return false;
        }
        let middle = f.at(f64::midpoint(a.x, b.x));
        if middle.y.is_none() {
            return true;
        }
        if rise(a, middle) > rise(middle, b) {
            b = middle;
        } else {
            a = middle;
        }
        largest = largest.max(rise(a, b));
    }
    rise(a, b) > largest / 2.0
}

/// How high the samples reach, without the few that are far out.
fn height(samples: &[Sample]) -> f64 {
    let mut values: Vec<f64> = samples.iter().filter_map(|s| s.y).collect();
    let Some([low, high]) = middle_range(&mut values.clone(), &mut values) else {
        return 0.0;
    };
    high - low
}

/// From the 3rd percentile of `lows` to the 97th of `highs`.
fn middle_range(lows: &mut [f64], highs: &mut [f64]) -> Option<[f64; 2]> {
    if lows.is_empty() || highs.is_empty() {
        return None;
    }
    let low = lows.len() * 3 / 100;
    let high = highs.len() - 1 - highs.len() * 3 / 100;
    Some([
        *lows.select_nth_unstable_by(low, f64::total_cmp).1,
        *highs.select_nth_unstable_by(high, f64::total_cmp).1,
    ])
}

/// The range of y to show: all of the graph, or the part around its middle if it has
/// poles, next to which the rest would be a flat line.
fn y_range(curves: &Curves) -> [f64; 2] {
    let extent = |points: &mut dyn Iterator<Item = &[f64; 2]>| {
        points.fold((f64::MAX, f64::MIN), |(low, high), &[_, y]| {
            (low.min(y), high.max(y))
        })
    };
    let (mut low, mut high) = extent(&mut curves.iter().flatten());

    // A pole with both sides going up does not cut the graph. But it goes up further with
    // every sample, where the top of a smooth function is on the first grid, almost.
    let steps = INTERVALS / (HOME[1] - HOME[0]);
    let is_on_grid = |p: &&[f64; 2]| (p[0] * steps).round() / steps == p[0];
    let (grid_low, grid_high) = extent(&mut curves.iter().flatten().filter(is_on_grid));
    let has_pole = curves.len() > 1 || high - low > (grid_high - grid_low) * 4.0;

    if has_pole {
        // By equal parts of x, because there are more samples at a pole.
        const PARTS: usize = 400;
        let width = HOME[1] - HOME[0];
        let mut lows = vec![f64::INFINITY; PARTS + 1];
        let mut highs = vec![f64::NEG_INFINITY; PARTS + 1];
        for &[x, y] in curves.iter().flatten() {
            let part = ((x - HOME[0]) / width * PARTS as f64) as usize;
            let part = part.min(PARTS);
            lows[part] = lows[part].min(y);
            highs[part] = highs[part].max(y);
        }
        lows.retain(|y| y.is_finite());
        highs.retain(|y| y.is_finite());
        if let Some([middle_low, middle_high]) = middle_range(&mut lows, &mut highs) {
            let spare = (middle_high - middle_low) / 2.0;
            if (middle_high - middle_low) * 4.0 < high - low {
                low = low.max(middle_low - spare);
                high = high.min(middle_high + spare);
            }
        }
    }

    // Neighbouring numbers near 6e23 are 7e7 apart: without a height of that order
    // there is no axis to draw.
    let size = low.abs().max(high.abs());
    let margin = if high - low <= size * f64::EPSILON * 4.0 {
        if size == 0.0 { 1.0 } else { size * 1e-3 }
    } else {
        (high - low) * 0.05
    };
    [low - margin, high + margin]
}

/// The label of a grid line: as many digits as tell it from its neighbour, and an
/// exponent where the zeros would take the room of the graph.
fn axis_label(value: f64, step: f64, largest: f64) -> String {
    if value == 0.0 || step <= 0.0 {
        return "0".to_string();
    }
    let digits = |of: f64| (of.abs().log10() + 1e-9).floor() as i32;
    if (1e-3..1e6).contains(&largest) {
        let decimals = (-digits(step)).clamp(0, 9) as usize;
        format!("{value:.decimals$}")
    } else {
        let decimals = (digits(value) - digits(step)).clamp(0, 15) as usize;
        format!("{value:.decimals$e}")
    }
}

/// The points that `base_step_size` of a [`GridInput`] stands for.
const BASE_STEP: f32 = 8.0;

/// Between lines of the grid in points at least, with room for the labels of both axes.
const SPACING: [f64; 2] = [72.0, 32.0];

/// Lines of the grid at round values, `least` points or more apart.
fn grid_lines(input: &GridInput, least: f64) -> Vec<GridMark> {
    let least = input.base_step_size / f64::from(BASE_STEP) * least;
    let power = 10f64.powf(least.log10().floor());
    let digit = [1.0, 2.0, 5.0].into_iter().find(|d| d * power >= least);
    let step_size = digit.unwrap_or(10.0) * power;
    if !step_size.is_normal() {
        return Vec::new();
    }
    let [first, last] = [input.bounds.0, input.bounds.1].map(|bound| bound / step_size);
    let marks = (first.ceil() as i64..=last.floor() as i64).map(|i| GridMark {
        value: i as f64 * step_size,
        step_size,
    });
    marks.collect()
}

/// The height of the panel in a window of that height.
pub fn panel_height(window: f32) -> f32 {
    (window * 0.355).clamp(144.0, 420.0).round()
}

/// The graph, in a panel below every view while there is something to plot.
pub fn plot_panel(ui: &mut Ui, app: &mut AbacusApp) {
    let plot = &mut app.plot;
    let Some(home_y) = plot.home_y else {
        // What has the focus in the view is counted from here and keeps it
        ui.skip_ahead_auto_ids(1);
        return;
    };
    let margin = Margin {
        top: 0,
        ..Margin::same(Grid::of(ui).gap as i8)
    };
    let visible = egui::Panel::bottom("plot_panel")
        .resizable(false)
        .exact_size(panel_height(ui.available_height()))
        .frame(Frame::NONE.inner_margin(margin))
        .show_separator_line(false)
        .show(ui, |ui| graph(ui, plot, home_y))
        .inner;

    let range = [*visible.start(), *visible.end()];
    let size = range[0].abs().max(range[1].abs());
    if range != plot.range && range[1] - range[0] > size * 1e-9 && size < Y_LIMIT {
        plot.show_range(&app.variables, range);
        ui.ctx().request_repaint();
    }
}

/// Draw the graph in a card and return the range of x that is shown.
fn graph(ui: &mut Ui, plot: &Plot, [low, high]: [f64; 2]) -> RangeInclusive<f64> {
    let t = theme::of(ui);
    let grid = Grid::of(ui);
    let card = theme::card(ui, |ui| {
        let title = RichText::new(format!("f(x) = {}", plot.expr.trim()));
        ui.add(Label::new(title.monospace().color(t.ink)).truncate());
        ui.add_space(grid.gap * 0.75);

        // The labels of the y axis hang in the inset, so that the graph begins at the
        // axis of all text.
        let (_, place) = ui.allocate_space(ui.available_size());
        let hanging = place.with_min_x(place.left() - grid.inset);
        let ui = &mut ui.new_child(UiBuilder::new().max_rect(hanging));

        // In points from the origin of the graph, a label is shown if it ends in `room`.
        let digit = theme::width(ui, "0", FontId::monospace(theme::SMALL));
        let label = |length: f32, digit: f32, room: Rangef| {
            move |mark: GridMark, range: &RangeInclusive<f64>| {
                let (start, end) = (range.start(), range.end());
                let text = axis_label(mark.value, mark.step_size, start.abs().max(end.abs()));
                let at = ((mark.value - start) / (end - start)) as f32 * length;
                let is_shown = room.contains(at + digit * text.len() as f32 / 2.0);
                if is_shown { text } else { String::new() }
            }
        };
        // Not up to the edge of the card, and not in the corner where the axes meet
        let right = place.width() + (grid.inset - theme::PAD) / 2.0;
        let x_label = label(place.width(), digit, Rangef::new(f32::NEG_INFINITY, right));
        let y_label = label(place.height(), 0.0, Rangef::new(BASE_STEP, f32::INFINITY));
        let axis = |axis: AxisHints<'static>| {
            // The grid has room for every label.
            axis.label_spacing(Rangef::new(BASE_STEP, BASE_STEP + 1.0))
                .tick_label_color(t.mute)
                .tick_label_font(FontId::monospace(theme::SMALL))
        };
        let y_axis = axis(AxisHints::new_y().formatter(y_label));

        // A new expression gets a new view, also after this one was dragged, and so does a
        // new value of a variable that moves the graph
        let home = [low, high].map(f64::to_bits);
        egui_plot::Plot::new(("fn_plot", &plot.expr, home))
            .height(place.height())
            .default_x_bounds(HOME[0], HOME[1])
            .default_y_bounds(low, high)
            .custom_x_axes(vec![axis(AxisHints::new_x().formatter(x_label))])
            .custom_y_axes(vec![y_axis.min_thickness(grid.inset)])
            .x_grid_spacer(|input| grid_lines(&input, SPACING[0]))
            .y_grid_spacer(|input| {
                // A round step is less than 2.5 times the least, so that a fifth of the
                // height makes for two labels.
                let steps = (input.bounds.1 - input.bounds.0) / input.base_step_size;
                let fifth = (steps - 1.0) * f64::from(BASE_STEP) / 5.0;
                grid_lines(&input, fifth.min(SPACING[1]))
            })
            .grid_color(t.line)
            .grid_fade(0.0)
            .cursor_color(t.mute)
            .show_background(false)
            .show(ui, |ui| {
                // The axes, on whole pixels as the grid is. Only in sight, or they would count
                // for the view that a double click fits.
                let zero = ui.screen_from_plot(PlotPoint::new(0.0, 0.0));
                let zero = zero.round_to_pixel_center(ui.ctx().pixels_per_point());
                let (zero, bounds) = (ui.plot_from_screen(zero), ui.plot_bounds());
                if bounds.range_y().contains(&zero.y) {
                    ui.hline(HLine::new("", zero.y).color(t.faint).allow_hover(false));
                }
                if bounds.range_x().contains(&zero.x) {
                    ui.vline(VLine::new("", zero.x).color(t.faint).allow_hover(false));
                }
                for curve in &plot.curves {
                    let points: PlotPoints<'_> = curve.iter().copied().collect();
                    if curve.len() == 1 {
                        ui.points(Points::new("f(x)", points).radius(3.0).color(t.accent));
                    } else {
                        ui.line(Line::new("f(x)", points).width(2.0).color(t.accent));
                    }
                }
            })
    });
    if card.inner.response.has_focus() {
        let ring = Stroke::new(2.0, t.accent);
        ui.painter()
            .rect_stroke(card.response.rect, t.radius, ring, StrokeKind::Inside);
    }
    card.inner.transform.bounds().range_x()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curves(expr: &str) -> Curves {
        sample(&Variables::new(), expr, HOME).unwrap_or_else(|e| panic!("{expr}: {e}"))
    }

    fn y_at(curves: &Curves, x: f64) -> f64 {
        let near = |p: &&[f64; 2]| (p[0] - x).abs() < 1e-12;
        curves.iter().flatten().find(near).expect("a sample")[1]
    }

    #[test]
    fn a_line_is_one_curve_from_end_to_end() {
        let curves = curves("x * 2");
        assert_eq!(curves.len(), 1);
        assert_eq!(curves[0].first(), Some(&[-10.0, -20.0]));
        assert_eq!(curves[0].last(), Some(&[10.0, 20.0]));
    }

    #[test]
    fn continuous_functions_are_not_cut() {
        for expr in [
            "5",
            "sin(x)",
            "sin(20x)",
            "x^3 - 1000x",
            "1e6 * x + 1",
            "atan(50x)",
            "abs(x)",
            "exp(x^2)",
            "10x + 1e-9 sin(x)",
            "atan(1e5 * x + 100)",
            "sin(exp(x / 2))",
            "x^2 + 5 sin(199x) + 199",
            "x^20",
            "sin(x^2)",
            "abs(x)^0.5",
            "atan(1000(x - 0.01))",
            "1e16 + x",
        ] {
            assert_eq!(curves(expr).len(), 1, "{expr}");
        }
    }

    /// Also where the samples are too few to follow them.
    #[test]
    fn fast_waves_are_not_cut() {
        for k in [9, 63, 126, 314, 399] {
            for expr in [format!("sin({k}x)"), format!("cos({k}x)")] {
                assert_eq!(curves(&expr).len(), 1, "{expr}");
            }
        }
    }

    #[test]
    fn poles_and_jumps_cut_the_graph() {
        for (expr, parts) in [
            ("1/x", 2),
            ("1/(x - 0.01)", 2),
            ("1/(x - 0.01) + 1000", 2),
            ("sign(x - 0.01)", 2),
            ("2 + sign(x - 0.01)", 2),
            // tan has poles at pi/2 + n pi, six of them within 10 of zero.
            ("tan(x)", 7),
            ("tan(x) + 1000", 7),
            ("1/(x - 0.3)", 2),
            ("10x + tan(x)", 7),
            ("1/(x - pi) + 10x", 2),
            ("x^2 + 1/(x - pi^2)", 2),
            ("floor(x + 0.013)", 21),
        ] {
            assert_eq!(curves(expr).len(), parts, "{expr}");
        }
    }

    #[test]
    fn undefined_ranges_are_left_out_up_to_their_edge() {
        let curves = curves("sqrt(x^2 - 2)");
        assert_eq!(curves.len(), 2);
        let edge = curves[1][0][0];
        assert!((0.0..1e-3).contains(&(edge - 2f64.sqrt())), "{edge}");
    }

    #[test]
    fn functions_of_whole_numbers_are_points() {
        let curves = curves("x!");
        assert_eq!(curves.len(), 11);
        assert!(curves.iter().all(|c| c.len() == 1));
        assert_eq!(y_at(&curves, 5.0), 120.0);

        // Also where the view does not begin at a whole number.
        let moved = sample(&Variables::new(), "x!", [0.313, 7.77]).unwrap();
        assert_eq!(moved.len(), 7);
    }

    /// The grid is 0.05, where these are all zero.
    #[test]
    fn fast_waves_are_not_taken_for_a_line() {
        for expr in ["sin(20 pi * x)", "sin(40 pi * x)", "sin(100 pi * x)"] {
            let highest = curves(expr).concat().iter().fold(0.0, |h, p| p[1].max(h));
            assert!(highest > 0.9, "{expr}: {highest}");
        }
    }

    #[test]
    fn samples_are_bounded() {
        for expr in [
            "sin(1e9 x)",
            "tan(1000x)",
            "x % 0.01",
            "isprime(floor(1e5 abs(x)))",
        ] {
            let samples: usize = curves(expr).iter().map(Vec::len).sum();
            assert!(samples <= MAX_SAMPLES, "{expr}: {samples}");
        }
    }

    #[test]
    fn nothing_to_plot_is_an_error() {
        for expr in ["sqrt(-1)", "y", "sin(", ""] {
            assert!(sample(&Variables::new(), expr, HOME).is_err(), "{expr}");
        }
    }

    #[test]
    fn calculator_variables_are_visible_but_not_x() {
        let variables = Variables::from([("a".to_string(), 3.0), ("x".to_string(), 99.0)]);
        let curves = sample(&variables, "a * x", HOME).unwrap();
        assert_eq!(y_at(&curves, 10.0), 30.0);
    }

    #[test]
    fn slow_expressions_are_given_up() {
        let slowest = "totient(9007199254740881)";
        let start = Instant::now();
        crate::engine::eval(&Variables::new(), slowest).unwrap();
        let one = start.elapsed();

        let long = ["choose(1000, 500)"; 200].join("+");
        for expr in [
            format!("{slowest} + x"),
            format!("{slowest} * (x + 9.97)"),
            format!("{long} + x"),
        ] {
            let start = Instant::now();
            let result = sample(&Variables::new(), &expr, HOME);
            assert!(matches!(result, Err(AbacusError::TooExpensive)), "{expr}");
            assert!(start.elapsed() < TIME_LIMIT + one * 5, "{expr}");
        }
    }

    #[test]
    fn the_grid_is_round_and_covers_the_range() {
        for range in [
            HOME,
            [-0.37, 0.911],
            [1e6, 1e6 + 3.0],
            [-3e9, 7e12],
            [0.0, 1e-7],
        ] {
            let points: Vec<f64> = grid(range).collect();
            assert!(points[0] <= range[0] && points[points.len() - 1] >= range[1]);
            assert!(
                (150..=402).contains(&points.len()),
                "{range:?}: {}",
                points.len()
            );
            assert!(points.is_sorted());
        }
        assert!(grid([-9.7, 10.3]).any(|x| x == 3.0));
    }

    #[test]
    fn poles_do_not_flatten_the_rest() {
        let [low, high] = y_range(&curves("tan(x)"));
        assert!(
            (-60.0..-5.0).contains(&low) && (5.0..60.0).contains(&high),
            "{low} {high}"
        );
        let [low, high] = y_range(&curves("1/(x - 0.01)^2"));
        assert!(low < 0.1 && (1.0..100.0).contains(&high), "{low} {high}");
        let [low, high] = y_range(&curves("sin(100 pi * x)"));
        assert!(low < -0.9 && high > 0.9, "{low} {high}");
        // But the whole of a function without them is shown.
        let [low, high] = y_range(&curves("exp(x)"));
        assert!(low <= 0.0 && high > 22_026.0);
        let [low, high] = y_range(&curves("floor(x)"));
        assert!(low <= -10.0 && high >= 10.0);
    }

    #[test]
    fn axis_labels_are_short() {
        for (value, step, largest, label) in [
            (0.0, 1.0, 10.0, "0"),
            (-5.0, 5.0, 10.0, "-5"),
            (0.25, 0.05, 1.0, "0.25"),
            (1500.0, 500.0, 2000.0, "1500"),
            (2.5e43, 5e42, 3e43, "2.5e43"),
            (1e20, 1e20, 1e20, "1e20"),
            (2e-7, 1e-7, 5e-7, "2e-7"),
        ] {
            assert_eq!(axis_label(value, step, largest), label);
        }
    }
}
