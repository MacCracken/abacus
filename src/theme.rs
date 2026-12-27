//! The look of the AGNOS desktop: the tokens of [rupa](https://github.com/MacCracken/rupa)
//! and how they map to egui.
//!
//! rupa is a Cyrius library, so its four grounds are written out here, by the names of
//! its tokens. MUDRA, the seal, is square and has one cyan; SHANTA, stillness, is round
//! and has one gold.
//!
//! `accent` is a mark and never a colour to read: on the light grounds text in it has a
//! contrast of 2.3 to 3.6. It fills, underlines and outlines, and what stands on it is
//! `on_accent`. `faint` is below 3.2 everywhere and only for ornament and hints.

use std::sync::Arc;

use egui::epaint::{RectShape, Shape};
use egui::style::ScrollAnimation;
use egui::text::{LayoutJob, TextWrapping};
use egui::text_selection::LabelSelectionState;
use egui::{
    Align, Align2, Atom, AtomExt, Atoms, Color32, CornerRadius, FontId, Frame, Galley,
    InnerResponse, Label, Layout, Margin, Pos2, Rangef, Rect, Response, RichText, Role, ScrollArea,
    Sense, Shadow, Stroke, StrokeKind, Style, TextBuffer, TextEdit, TextStyle, Ui, UiBuilder, Vec2,
    Visuals, WidgetInfo, vec2,
};

/// One ground of rupa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    pub dark: bool,
    /// The window's background.
    pub bg: Color32,
    /// Panels and cards on it.
    pub panel: Color32,
    /// What takes input.
    pub widget: Color32,
    /// Hairlines, dividers, borders.
    pub line: Color32,
    /// Text.
    pub ink: Color32,
    /// Secondary text.
    pub mute: Color32,
    /// Ornament and hints.
    pub faint: Color32,
    /// The one bold hue: what is selected, focused or the answer.
    pub accent: Color32,
    /// Errors, and what deletes.
    pub alert: Color32,
    /// Text on `accent`.
    pub on_accent: Color32,
    /// Of cards; see [`Tokens::corner`] for smaller things.
    pub radius: u8,
}

impl Tokens {
    /// The corner of a button or a field: that of a card is too round for one.
    #[must_use]
    pub fn corner(&self) -> CornerRadius {
        CornerRadius::same(self.radius / 2)
    }

    fn title_bar(&self) -> egui::Theme {
        if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        }
    }

    /// MUDRA parts the lines of a list by hairlines, SHANTA by space alone.
    fn is_ruled(&self) -> bool {
        self.radius == 0
    }
}

const fn rgb(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

pub const MUDRA_DARK: Tokens = Tokens {
    dark: true,
    bg: rgb(0x0B0C0E),
    panel: rgb(0x14161B),
    widget: rgb(0x1B1E24),
    line: rgb(0x262A32),
    ink: rgb(0xE7E9EF),
    mute: rgb(0x8B92A0),
    faint: rgb(0x565C68),
    accent: rgb(0x00E5FF),
    alert: rgb(0xFF4D4D),
    on_accent: rgb(0x0B0C0E),
    radius: 0,
};

pub const MUDRA_LIGHT: Tokens = Tokens {
    dark: false,
    bg: rgb(0xEFEADD),
    panel: rgb(0xF7F3E9),
    widget: rgb(0xFBF8F0),
    line: rgb(0xD8D2C2),
    ink: rgb(0x17191E),
    mute: rgb(0x5E636D),
    faint: rgb(0x9A947F),
    accent: rgb(0x0090A6),
    alert: rgb(0xC21E1E),
    on_accent: rgb(0x17191E),
    radius: 0,
};

pub const SHANTA_DARK: Tokens = Tokens {
    dark: true,
    bg: rgb(0x14110C),
    panel: rgb(0x1E1A13),
    widget: rgb(0x251F17),
    line: rgb(0x312A20),
    ink: rgb(0xECE4D4),
    mute: rgb(0xA99E8B),
    faint: rgb(0x6C6353),
    accent: rgb(0xE9C46A),
    alert: rgb(0xD98A5B),
    on_accent: rgb(0x14110C),
    radius: 14,
};

pub const SHANTA_LIGHT: Tokens = Tokens {
    dark: false,
    bg: rgb(0xF2ECDD),
    panel: rgb(0xFBF6EA),
    widget: rgb(0xFFFFFF),
    line: rgb(0xE4DCC9),
    ink: rgb(0x2B2620),
    // rupa has 0x847B6C and 0xB06A3E, which are 3.5 on `bg` and below the 4.5 that
    // small text needs.
    mute: rgb(0x6E6658),
    faint: rgb(0xB3A88F),
    accent: rgb(0xC1963A),
    alert: rgb(0x96552D),
    on_accent: rgb(0x2B2620),
    radius: 14,
};

/// The name of the theme without a setting.
pub const DEFAULT: &str = "mudra-dark";

fn by_name(name: &str) -> Option<Tokens> {
    Some(match name {
        "mudra-dark" => MUDRA_DARK,
        "mudra-light" => MUDRA_LIGHT,
        "shanta-dark" => SHANTA_DARK,
        "shanta-light" => SHANTA_LIGHT,
        _ => return None,
    })
}

/// Set up a context for the theme of that name, or the default one if there is none. It
/// does not follow the desktop: winit does not know the theme of one on Linux.
pub fn apply(ctx: &egui::Context, name: &str) {
    let tokens = by_name(name).unwrap_or_else(|| {
        tracing::warn!("no theme is called {name:?}, using {DEFAULT}");
        MUDRA_DARK
    });
    ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, tokens));
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        ctx.set_style_of(theme, style(&tokens));
    }
    // For the title bar, which is not drawn by egui
    ctx.set_theme(tokens.title_bar());
}

/// The tokens of the theme that `ui` is shown in.
#[must_use]
pub fn of(ui: &egui::Ui) -> Tokens {
    let tokens = ui.data(|data| data.get_temp(egui::Id::NULL));
    tokens.unwrap_or(MUDRA_DARK)
}

/// Captions, times and the numbers at an axis.
pub const SMALL: f32 = 12.0;
/// Everything else that is read.
pub const BODY: f32 = 14.0;
/// Titles.
pub const LARGE: f32 = 20.0;

/// From the edge of a button or a choice to its text.
pub const PAD: f32 = 8.0;

/// The width of the cursor, for which there has to be room behind a text.
pub const CURSOR: f32 = 2.0;

/// The distances of the layout, shared by all of it so that the edges meet.
#[derive(Debug, Clone, Copy)]
pub struct Grid {
    /// Between the parts of a view.
    pub gap: f32,
    /// From the left edge of a card or a list to the axis that all text begins at. The
    /// seal and the labels of the y axis hang in it. At the right it is half as much.
    pub inset: f32,
    /// The height of a field, a button and a line of a list.
    pub line: f32,
    /// The size of what is being calculated, with room below it in the height of a field.
    pub field: f32,
    /// The size of the answer to it, at most.
    pub answer: f32,
    /// The width of the sidebar.
    pub sidebar: f32,
    /// The size of text in a table that has to fit into the window.
    pub table: f32,
}

impl Grid {
    /// For the size that the window has.
    pub fn of(ui: &Ui) -> Self {
        let window = ui.ctx().content_rect().size();
        let is_below = |width, height| window.x < width || window.y < height;
        // Near the least size of a window, near that of a new one, and beyond
        let [gap, inset, line, field, answer, sidebar, table] = if is_below(640.0, 500.0) {
            [8.0, 28.0, 24.0, 18.0, 28.0, 104.0, SMALL]
        } else if is_below(1100.0, 680.0) {
            [16.0, 40.0, 28.0, 20.0, 48.0, 152.0, BODY]
        } else {
            [24.0, 56.0, 32.0, 20.0, 64.0, 200.0, BODY]
        };
        Self {
            gap,
            inset,
            line,
            field,
            answer,
            sidebar,
            table,
        }
    }
}

/// The whole window: its ground, and in the middle of a wide one the page. eframe clears
/// a window to black, whatever the theme.
pub fn page<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
    // What stands beside the sidebar gets no wider.
    const COLUMN: f32 = 1200.0;
    let grid = Grid::of(ui);
    let window = ui.max_rect();
    ui.painter().rect_filled(window, 0.0, of(ui).bg);
    let spare = window.width() - (grid.sidebar + COLUMN + 2.0 * grid.gap);
    let margin = vec2((spare / 2.0).max(0.0).floor(), 0.0);
    let page = UiBuilder::new().max_rect(window.shrink2(margin));
    ui.scope_builder(page, contents).inner
}

/// The one surface on the ground, for what a view is about.
pub fn card<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> InnerResponse<R> {
    let (t, grid) = (of(ui), Grid::of(ui));
    // The border takes a point of the room inside
    let margin = |distance: f32| distance as i8 - 1;
    Frame::new()
        .fill(t.panel)
        .stroke(Stroke::new(1.0, t.line))
        .corner_radius(t.radius)
        .inner_margin(Margin {
            left: margin(grid.inset),
            right: margin(grid.inset / 2.0),
            top: margin(grid.gap),
            bottom: margin(grid.gap / 2.0),
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            contents(ui)
        })
}

/// A line on the ground like those of a list, and what is on it from the axis of all text
/// on. It is not seen if the view would cut it or, of a heading, the line below it.
pub fn line(ui: &mut Ui, is_heading: bool, contents: impl FnOnce(&mut Ui, Rect)) {
    let height = Grid::of(ui).line;
    let (_, line) = ui.allocate_space(vec2(ui.available_width(), height));
    let view = ui.clip_rect();
    let end = line.bottom() + if is_heading { height } else { 0.0 };
    let mut place = on_line(ui, line);
    if line.top() < view.top() || end > view.bottom() {
        // It is there for who does not see it
        place.set_clip_rect(Rect::NOTHING);
    }
    contents(&mut place, line);
}

fn on_line(ui: &mut Ui, line: Rect) -> Ui {
    let inset = Grid::of(ui).inset;
    let left = line.with_min_x(line.left() + inset);
    in_line(ui, left.with_max_x(line.right() - inset / 2.0))
}

/// What stands side by side in the middle of the height of a place.
fn in_line(ui: &mut Ui, place: Rect) -> Ui {
    let layout = Layout::left_to_right(Align::Center);
    ui.new_child(UiBuilder::new().max_rect(place).layout(layout))
}

/// The title of a view and, from the right, what there is to say or do about it.
pub fn title(ui: &mut Ui, title: &str, more: impl FnOnce(&mut Ui)) {
    line(ui, false, |ui, _| {
        ui.label(RichText::new(title).heading().color(of(ui).mute));
        ui.with_layout(Layout::right_to_left(Align::Center), more);
    });
    ui.add_space(PAD / 2.0);
}

/// The small name of a field or a list. A colon at its end is only read out.
pub fn caption(ui: &mut Ui, name: &str) -> Response {
    let text = RichText::new(name.trim_end_matches(':')).small();
    read_as(ui.label(text.color(of(ui).mute)), name)
}

/// Have another text read out than what a label shows.
pub fn read_as(label: Response, text: &str) -> Response {
    label.widget_info(|| WidgetInfo::labeled(Role::Label, label.enabled(), text));
    label
}

/// Text of a few rows at most. More of it shows when the pointer is there.
pub fn message(ui: &mut Ui, text: &str, font: FontId, color: Color32, max_rows: usize) {
    let mut job = LayoutJob::simple(text.to_string(), font.clone(), color, ui.available_width());
    job.wrap.max_rows = max_rows;
    let galley = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let is_elided = galley.elided;
    let label = ui.add(Label::new(galley).show_tooltip_when_elided(false));
    if is_elided {
        label.on_hover_ui(|ui| message(ui, text, font, color, TOOLTIP_ROWS));
    }
}

/// So many of a text of 4096 characters do not cover the window.
pub const TOOLTIP_ROWS: usize = 8;

/// Text in one line, elided at `width`. Its colour is up to who paints it.
pub fn one_line(ui: &Ui, text: &str, font: FontId, width: f32) -> Arc<Galley> {
    // The layout of thousands of characters takes time, and none is narrower than this
    const NARROWEST: f32 = 2.0;
    let text = text.chars().take((width / NARROWEST) as usize).collect();
    let mut job = LayoutJob::simple_singleline(text, font, Color32::PLACEHOLDER);
    job.wrap = TextWrapping::truncate_at_width(width);
    job.keep_trailing_whitespace = true;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

/// How wide a text is in one line.
pub fn width(ui: &Ui, text: &str, font: FontId) -> f32 {
    one_line(ui, text, font, f32::INFINITY).size().x
}

/// The size at which a text of the monospace font fits into `width`, down to [`SMALL`].
pub fn fitting(ui: &Ui, text: &str, width: f32, most: f32) -> f32 {
    let size = SMALL * width / self::width(ui, text, FontId::monospace(SMALL));
    // In steps, not to change with every digit
    ((size / 2.0).floor() * 2.0).clamp(SMALL, most)
}

/// A field to write in: no box, only a [`field_line`] to write on.
pub fn field(ui: &mut Ui, text: &mut String, hint: &str, size: f32) -> Response {
    let id = ui.next_auto_id();
    let is_active = ui.memory(|memory| memory.has_focus(id));
    let mut hint = Atoms::new(RichText::new(hint).size(BODY));
    if is_active {
        // The cursor stands in this and not on the hint
        hint.push_left(Atom::default().atom_size(vec2(0.0, size)));
    }
    // Without a cursor to go there, it has to be seen that there is more
    let font = FontId::monospace(size);
    let mut layout = |ui: &Ui, text: &dyn TextBuffer, width: f32| {
        let width = if is_active { f32::INFINITY } else { width };
        one_line(ui, text.as_str(), font.clone(), width)
    };
    let before = TextEdit::load_state(ui.ctx(), id).map(|state| state.cursor.char_range());
    let edit = TextEdit::singleline(text)
        .hint_text(hint)
        // One byte over the limit still fits, so that a longer paste is refused with a
        // message and not cut to a different expression.
        .char_limit(crate::engine::MAX_INPUT_LEN + 1)
        .font(font.clone())
        .layouter(&mut layout)
        .text_color(of(ui).ink)
        .frame(Frame::NONE)
        .align(Align2::LEFT_CENTER)
        .desired_width(f32::INFINITY)
        .min_size(vec2(0.0, Grid::of(ui).line))
        .show(ui);
    if is_active && before != Some(edit.state.cursor.char_range()) {
        // Or what is selected in a list would be copied in place of what is selected here
        ui.ctx()
            .with_plugin(|labels: &mut LabelSelectionState| labels.clear_selection());
    }
    edit.response.response
}

/// The line below a field, which shows its state.
pub fn field_line(ui: &mut Ui, field: &Response, is_active: bool, is_wrong: bool) {
    // For the wider one of them, and space without which an underscore would be a part of it
    const HEIGHT: f32 = 3.0;
    let t = of(ui);
    let color = match (is_wrong, is_active, field.hovered()) {
        (true, ..) => t.alert,
        (_, true, _) => t.accent,
        (_, _, true) => t.ink,
        _ => t.mute,
    };
    let stroke = Stroke::new(if is_active { 2.0 } else { 1.0 }, color);
    let y = field.rect.bottom() + HEIGHT - stroke.width / 2.0;
    ui.painter().hline(field.rect.x_range(), y, stroke);
    ui.add_space(HEIGHT);
}

/// What shows the state of something to click: its ground, and the colour of text on it.
/// Buttons and what is chosen have one at rest too.
pub fn backdrop(ui: &Ui, place: &Response, is_raised: bool) -> (Shape, Color32) {
    let t = of(ui);
    let is_lit = place.hovered() || place.has_focus();
    let is_pressed = place.is_pointer_button_down_on();
    let (fill, border) = match (is_pressed, place.hovered(), is_raised) {
        (true, ..) => (t.line, t.line),
        (_, true, true) => (t.widget, t.ink),
        (_, false, false) => (Color32::TRANSPARENT, Color32::TRANSPARENT),
        _ => (t.widget, t.line),
    };
    let border = if place.has_focus() {
        Stroke::new(2.0, t.accent)
    } else {
        Stroke::new(1.0, border)
    };
    let ground = RectShape::new(place.rect, t.corner(), fill, border, StrokeKind::Inside);
    (ground.into(), if is_lit { t.ink } else { t.mute })
}

/// A button with a text of this colour.
pub fn button(ui: &mut Ui, text: &str, color: Color32) -> Response {
    let galley = one_line(ui, text, FontId::proportional(BODY), f32::INFINITY);
    let size = vec2(galley.size().x + 2.0 * PAD, Grid::of(ui).line);
    let button = ui.allocate_response(size, Sense::click());
    button.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), text));
    ui.painter().add(backdrop(ui, &button, true).0);
    let place = Align2::CENTER_CENTER.align_size_within_rect(galley.size(), button.rect);
    ui.painter().galley(place.min, galley, color);
    button
}

/// One of several things to choose from, `width` wide or more. A bar marks the chosen one.
pub fn choice(ui: &mut Ui, is_chosen: bool, text: &str, size: f32, width: f32) -> Response {
    let galley = one_line(ui, text, FontId::proportional(size), f32::INFINITY);
    let size = vec2(width.max(PAD + galley.size().x), Grid::of(ui).line);
    let choice = ui.allocate_response(size, Sense::click());
    choice.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), is_chosen, text));
    let (ground, mut color) = backdrop(ui, &choice, is_chosen);
    ui.painter().add(ground);
    let axis = choice.rect.left_center() + vec2(PAD, 0.0);
    if is_chosen {
        color = of(ui).ink;
        mark(ui, axis, of(ui).accent);
    }
    let place = Align2::LEFT_CENTER.anchor_size(axis, galley.size());
    ui.painter().galley(place.min, galley, color);
    choice
}

/// The bar before a text that stands out from others.
pub fn mark(ui: &Ui, text: Pos2, color: Color32) {
    let bar = Rect::from_center_size(text - vec2(PAD / 2.0 + 1.0, 0.0), vec2(2.0, BODY));
    ui.painter().rect_filled(bar, 0.0, color);
}

/// The part of a result that the question does not say already: "3.1 mi" of
/// "5 km = 3.1 mi".
pub fn short(result: &str) -> &str {
    result.rsplit_once(" = ").map_or(result, |(_, short)| short)
}

/// Below a question its answer, or why there is none, and before it an equals sign as
/// the seal. The place is as high without either, so that nothing below it ever moves.
pub fn answer(ui: &mut Ui, answer: Option<&str>, error: Option<&str>) {
    // How high a line of the monospace font is, and a little more
    const HEIGHT: f32 = 1.2;
    let (t, grid) = (of(ui), Grid::of(ui));
    ui.add_space(grid.gap / 2.0);
    let size = vec2(ui.available_width(), (HEIGHT * grid.answer).ceil());
    let (_, place) = ui.allocate_space(size);
    let seal = match (answer, error) {
        (_, Some(_)) => t.alert,
        (Some(_), _) => t.accent,
        (None, None) => t.line,
    };
    // It hangs in the inset and is measured by it: the bars, and the space behind them
    let [bar, space] = [vec2(0.4, 0.075), vec2(0.2, 0.0)].map(|part| part * grid.inset);
    let bar = bar.round();
    let middle = place.left_center() - space - vec2(bar.x / 2.0, 0.0);
    let up = vec2(0.0, 1.5 * bar.y + 1.0);
    for middle in [middle - up, middle + up] {
        let bar = Rect::from_center_size(middle, bar);
        ui.painter().rect_filled(bar, 0.0, seal);
    }

    let ui = &mut in_line(ui, place);
    if let Some(error) = error {
        let font = FontId::proportional(BODY);
        let rows = place.height() / ui.fonts_mut(|fonts| fonts.row_height(&font));
        message(ui, error, font, t.alert, rows.min(3.0) as usize);
    } else if let Some(answer) = answer {
        let size = fitting(ui, short(answer), place.width(), grid.answer);
        let text = RichText::new(short(answer)).monospace().size(size);
        read_as(ui.add(Label::new(text).truncate()), answer);
    }
}

/// The hairline above a line of a list.
pub fn hairline(ui: &Ui, line: Rect) {
    let t = of(ui);
    if t.is_ruled() {
        let stroke = Stroke::new(1.0, t.line);
        ui.painter().hline(line.x_range(), line.top(), stroke);
    }
}

/// What leads the eye through a wide line where no hairline does. It is at the foot of the
/// texts, because between them it would be a minus.
pub fn leader(ui: &Ui, line: Rect, x: Rangef) {
    const WIDE: f32 = 800.0;
    let t = of(ui);
    if !t.is_ruled() && line.width() > WIDE {
        let foot = line.center().y + 5.0;
        ui.painter().hline(x, foot, Stroke::new(1.0, t.line));
    }
}

/// A list of `count` lines, which begins and ends with a whole one. `line` draws one from
/// the axis of all text on, is given the whole of its place, and tells if it has the focus.
pub fn list(
    ui: &mut Ui,
    name: &str,
    count: usize,
    mut line: impl FnMut(&mut Ui, Rect, usize) -> bool,
) {
    let height = Grid::of(ui).line;
    let room = (ui.available_height() / height) as usize;
    let id = ui.scope_id().with(name);
    let before: Option<usize> = ui.data(|data| data.get_temp(id)).flatten();
    let mut focused = None;
    ScrollArea::vertical()
        .id_salt(name)
        .auto_shrink([false, true])
        .min_scrolled_height(0.0)
        .max_height(room as f32 * height)
        .show_viewport(ui, |ui, viewport| {
            ui.set_height(count as f32 * height);
            let mut first = viewport.top() / height;
            if ui.input(|i| i.is_scrolling()) {
                // It follows the finger, and comes to rest on a whole line
                ui.ctx().request_repaint_after_secs(0.2);
            } else {
                first = first.round();
            }
            let area = ui.max_rect();
            let seen = first as usize..=first as usize + room;
            for i in 0..count {
                // For the focus to go on to, there are those around what has it, and the ends.
                // One of them may be the heading of a day, which does not take it.
                let is_next = before.is_some_and(|focused| i.abs_diff(focused) <= 2);
                if !seen.contains(&i) && !is_next && i > 1 && i + 1 < count {
                    continue;
                }
                let top = area.top() + viewport.top() + (i as f32 - first) * height;
                let place = Rect::from_x_y_ranges(area.x_range(), top..=top + height);
                hairline(ui, place);
                let has_focus = ui.push_id(i, |ui| line(&mut on_line(ui, place), place, i));
                if has_focus.inner {
                    focused = Some(i);
                    if focused != before {
                        // At once, because the focus may go on in the next frame
                        ui.scroll_to_rect_animation(place, None, ScrollAnimation::none());
                    }
                }
            }
        });
    ui.data_mut(|data| data.insert_temp(id, focused));
}

fn style(t: &Tokens) -> Style {
    let mut visuals = if t.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.panel_fill = t.bg;
    visuals.window_fill = t.bg;
    visuals.window_stroke = Stroke::new(1.0, t.mute);
    visuals.menu_corner_radius = t.corner();
    visuals.window_shadow = Shadow::NONE;
    visuals.popup_shadow = Shadow::NONE;
    visuals.weak_text_color = Some(t.mute);
    visuals.selection.bg_fill = t.accent;
    visuals.selection.stroke = Stroke::new(1.0, t.on_accent);
    visuals.text_cursor.stroke = Stroke::new(CURSOR, t.accent);

    // What egui draws by itself: labels, scroll bars and the triangle of a box to choose
    // from, which stands on a [`field_line`] as the other fields do.
    let widgets = &mut visuals.widgets;
    for (state, color) in [
        (&mut widgets.noninteractive, t.ink),
        (&mut widgets.inactive, t.mute),
        (&mut widgets.hovered, t.ink),
        (&mut widgets.active, t.ink),
        (&mut widgets.open, t.ink),
    ] {
        state.weak_bg_fill = Color32::TRANSPARENT;
        state.bg_stroke = Stroke::NONE;
        state.fg_stroke = Stroke::new(1.0, color);
        state.corner_radius = t.corner();
        state.expansion = 0.0;
    }

    let mut style = Style {
        visuals,
        ..Style::default()
    };
    for (name, font) in &mut style.text_styles {
        font.size = match name {
            TextStyle::Small => SMALL,
            TextStyle::Heading => LARGE,
            _ => BODY,
        };
    }
    let spacing = &mut style.spacing;
    spacing.item_spacing = vec2(PAD, 0.0);
    spacing.button_padding = Vec2::ZERO;
    spacing.icon_width = 10.0;
    spacing.icon_spacing = 3.0;
    spacing.menu_margin = Margin::same(6);
    spacing.scroll.fade.strength = 0.0;
    // Shows that there is more, beside the cards and the lists
    spacing.scroll.dormant_handle_opacity = 0.4;
    spacing.scroll.active_background_opacity = 0.0;
    spacing.scroll.bar_outer_margin = -6.0;
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Tokens; 4] = [MUDRA_DARK, MUDRA_LIGHT, SHANTA_DARK, SHANTA_LIGHT];

    /// The contrast of WCAG 2.
    fn contrast(a: Color32, b: Color32) -> f64 {
        let luminance = |c: Color32| {
            let [r, g, b] = [c.r(), c.g(), c.b()].map(|v| {
                let v = f64::from(v) / 255.0;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            });
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let (a, b) = (luminance(a) + 0.05, luminance(b) + 0.05);
        a.max(b) / a.min(b)
    }

    #[test]
    fn what_is_to_be_read_can_be_read() {
        for t in ALL {
            for ground in [t.bg, t.panel, t.widget] {
                for text in [t.ink, t.mute, t.alert] {
                    let contrast = contrast(text, ground);
                    assert!(contrast >= 4.5, "{text:?} on {ground:?}: {contrast:.2}");
                }
            }
            assert!(contrast(t.on_accent, t.accent) >= 4.5);
        }
    }

    /// Whatever the theme of the desktop is, or if there is none.
    #[test]
    fn a_name_selects_its_theme() {
        for (name, tokens) in [
            ("mudra-dark", MUDRA_DARK),
            ("mudra-light", MUDRA_LIGHT),
            ("shanta-dark", SHANTA_DARK),
            ("shanta-light", SHANTA_LIGHT),
            ("no such theme", MUDRA_DARK),
        ] {
            for desktop in [None, Some(egui::Theme::Dark), Some(egui::Theme::Light)] {
                let ctx = egui::Context::default();
                apply(&ctx, name);
                let mut commands = Vec::new();
                // That of the desktop takes effect in the frame after it is known.
                for _ in 0..2 {
                    let input = egui::RawInput {
                        system_theme: desktop,
                        ..Default::default()
                    };
                    let mut output = ctx.run_ui(input, |ui| {
                        assert_eq!(of(ui), tokens, "{name} {desktop:?}");
                        let visuals = ui.visuals();
                        let shown = (visuals.dark_mode, visuals.panel_fill);
                        assert_eq!(shown, (tokens.dark, tokens.bg), "{name} {desktop:?}");
                    });
                    output.textures_delta.clear();
                    let windows = output.viewport_output.into_values();
                    commands.extend(windows.flat_map(|window| window.commands));
                }
                let title_bar = if tokens.dark {
                    egui::SystemTheme::Dark
                } else {
                    egui::SystemTheme::Light
                };
                let title_bar = egui::ViewportCommand::SetTheme(title_bar);
                assert_eq!(commands, [title_bar], "{name} {desktop:?}");
            }
        }
    }
}
