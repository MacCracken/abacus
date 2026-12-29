//! Converter view — unit conversion with category browser.

use abaco::UnitCategory;
use egui::{Align, ComboBox, FontId, Layout, RichText, ScrollArea, TextStyle, Ui, vec2};

use crate::app::AbacusApp;
use crate::theme::{self, Grid};

/// The width of the button between the units.
const SWAP: f32 = 50.0;
/// The least width of the box for a unit, by its symbol.
const UNIT_BOX: f32 = 61.0;
/// The least width of the view. A window that is zoomed in may have less.
const VIEW: f32 = 376.0;

pub fn converter_view(ui: &mut Ui, app: &mut AbacusApp) {
    let width = ui.available_width();
    ScrollArea::new([width < VIEW, true])
        .id_salt("converter")
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(width.max(VIEW));
            converter(ui, app);
        });
}

fn converter(ui: &mut Ui, app: &mut AbacusApp) {
    let categories = UnitCategory::all_categories();
    let category = categories[app.conv_selected_category];

    // Collect unit data upfront to avoid borrow conflicts
    let units: Vec<(String, String)> = app
        .registry
        .list_units(category)
        .iter()
        .map(|u| (u.name.clone(), u.symbol.clone()))
        .collect();

    theme::title(ui, "Unit Converter", |_| ());
    theme::card(ui, |ui| conversion(ui, app, &units));
    ui.add_space(Grid::of(ui).gap);
    category_table(ui, app, categories);
    ui.add_space(theme::PAD);

    // Unit reference for selected category
    theme::line(ui, true, |ui, _| {
        theme::caption(ui, &format!("{category} units"));
    });
    unit_table(ui, &units);
}

/// The value and its units, and below them the result.
fn conversion(ui: &mut Ui, app: &mut AbacusApp, units: &[(String, String)]) {
    let gap = Grid::of(ui).gap;
    let room = ui.available_width() - SWAP - 3.0 * gap;
    // A long number may take of the units what they can do without
    let number = theme::width(ui, &app.conv_value_str, FontId::monospace(theme::SMALL));
    let value_width = (number + theme::CURSOR).clamp(0.4 * room, room - 2.0 * UNIT_BOX);
    let unit_width = (room - value_width) / 2.0;

    // By their names if there is room for both, and else by their symbols
    let names = [&app.conv_from, &app.conv_to].map(|name| {
        let width = theme::width(ui, &readable(name), FontId::proportional(theme::BODY));
        width + ui.spacing().icon_width + ui.spacing().icon_spacing
    });
    let by_name = names.into_iter().all(|width| width <= unit_width);

    let mut changed = false;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        part(ui, value_width, |ui| value_field(ui, app));
        part(ui, unit_width, |ui| {
            changed |= unit_box(ui, "From:", units, &mut app.conv_from, by_name);
        });
        part(ui, SWAP, |ui| {
            // Beside the fields, not their captions
            ui.add_space(ui.text_style_height(&TextStyle::Small));
            if theme::button(ui, "Swap", theme::of(ui).ink).clicked() {
                std::mem::swap(&mut app.conv_from, &mut app.conv_to);
                changed = true;
            }
        });
        part(ui, unit_width, |ui| {
            changed |= unit_box(ui, "To:", units, &mut app.conv_to, by_name);
        });
    });
    if changed {
        app.convert();
        app.record_conversion();
    }
    theme::answer(ui, app.conv_result.as_deref(), app.conv_error.as_deref());
}

/// One of several things side by side, from the top down in a certain width.
fn part(ui: &mut Ui, width: f32, contents: impl FnOnce(&mut Ui)) {
    let layout = Layout::top_down(Align::Min);
    ui.allocate_ui_with_layout(vec2(width, 0.0), layout, |ui| {
        ui.set_width(width);
        contents(ui);
    });
}

fn value_field(ui: &mut Ui, app: &mut AbacusApp) {
    let label = theme::caption(ui, "Value:");
    let room = ui.available_width() - theme::CURSOR;
    let size = theme::fitting(ui, &app.conv_value_str, room, Grid::of(ui).field);
    let field = theme::field(ui, &mut app.conv_value_str, "Enter number", size);
    let field = field.labelled_by(label.id);
    if field.changed() {
        app.convert();
    }
    // Recorded once the number is complete, not at every digit
    if field.lost_focus() {
        app.record_conversion();
    }
    theme::field_line(ui, &field, field.has_focus(), app.conv_error.is_some());
}

/// A box to choose one of `units`, given as name and symbol. Returns whether one was.
fn unit_box(
    ui: &mut Ui,
    label: &str,
    units: &[(String, String)],
    selected: &mut String,
    by_name: bool,
) -> bool {
    let t = theme::of(ui);
    let line = Grid::of(ui).line;
    let label = theme::caption(ui, label);
    let name = readable(selected);
    let text = match units.iter().find(|(name, _)| name == selected) {
        None => RichText::new("Select unit").color(t.mute),
        Some(_) if by_name => RichText::new(&name).color(t.ink),
        Some((_, symbol)) => RichText::new(symbol).color(t.ink),
    };

    let mut changed = false;
    ui.spacing_mut().interact_size.y = line;
    let unit = ComboBox::from_id_salt(label.id)
        .selected_text(text)
        .width(ui.available_width())
        .height(units.len() as f32 * line)
        .truncate()
        .show_ui(ui, |ui| {
            for (name, symbol) in units {
                let text = format!("{} ({symbol})", readable(name));
                if theme::choice(ui, selected == name, &text, theme::BODY, 0.0).clicked() {
                    selected.clone_from(name);
                    changed = true;
                }
            }
        });
    let unit = unit.response.labelled_by(label.id);
    theme::field_line(ui, &unit, unit.has_focus(), false);
    if !by_name && !name.is_empty() {
        unit.on_hover_text(name);
    }
    changed
}

/// The name of a unit without the underscores it is looked up with.
fn readable(name: &str) -> String {
    name.replace('_', " ")
}

fn category_table(ui: &mut Ui, app: &mut AbacusApp, categories: &[UnitCategory]) {
    const COLUMNS: usize = 6;
    let grid = Grid::of(ui);
    let names: Vec<String> = categories.iter().map(ToString::to_string).collect();
    // Each column has the width of its longest name and a part of what is left
    let mut widths = [0.0f32; COLUMNS];
    for (i, name) in names.iter().enumerate() {
        let width = theme::PAD + theme::width(ui, name, FontId::proportional(grid.table));
        widths[i % COLUMNS] = widths[i % COLUMNS].max(width);
    }
    // The names begin at the axis of all text
    let left = grid.inset - theme::PAD;
    let spare = ui.available_width() - left - widths.iter().sum::<f32>();

    for (row, names) in names.chunks(COLUMNS).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(left);
            for (column, name) in names.iter().enumerate() {
                let i = row * COLUMNS + column;
                let is_chosen = app.conv_selected_category == i;
                let width = widths[column] + spare / COLUMNS as f32;
                let choice = theme::choice(ui, is_chosen, name, grid.table, width);
                if choice.clicked() && !is_chosen {
                    app.record_conversion();
                    app.conv_selected_category = i;
                    app.conv_from.clear();
                    app.conv_to.clear();
                    app.conv_result = None;
                    app.conv_error = None;
                }
            }
        });
    }
}

/// The symbols and names of units, in columns.
fn unit_table(ui: &mut Ui, units: &[(String, String)]) {
    // The width of a symbol, and of it and the name
    const SYMBOL: f32 = 72.0;
    const UNIT: f32 = 264.0;
    let t = theme::of(ui);
    // Between the insets at the left and at the right
    let columns = ((ui.available_width() - 1.5 * Grid::of(ui).inset) / UNIT) as usize;
    for units in units.chunks(columns.max(1)) {
        theme::line(ui, false, |ui, line| {
            theme::hairline(ui, line);
            for (name, symbol) in units {
                let left = ui.cursor().left();
                ui.label(RichText::new(symbol).monospace());
                ui.add_space(left + SYMBOL - ui.cursor().left());
                ui.label(RichText::new(readable(name)).color(t.mute));
                ui.add_space(left + UNIT - ui.cursor().left());
            }
        });
    }
}
