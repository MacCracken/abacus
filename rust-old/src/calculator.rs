//! Calculator view — expression input and result, with the recent calculations.

use egui::text::{CCursor, CCursorRange};
use egui::{Key, TextEdit, Ui};

use crate::app::AbacusApp;
use crate::{history, theme};

/// Entries of the history that are shown here.
const RECENT: usize = 10;

pub fn calculator_view(ui: &mut Ui, app: &mut AbacusApp) {
    theme::title(ui, "Calculator", |_| ());
    theme::card(ui, |ui| expression(ui, app));
    ui.add_space(theme::Grid::of(ui).gap);
    recent(ui, app);
}

/// What is calculated, and below it the answer.
fn expression(ui: &mut Ui, app: &mut AbacusApp) {
    let hint = "e.g. sqrt(144) * 2, what is 20% of 500, convert 5 km to miles";
    let size = theme::Grid::of(ui).field;
    let response = theme::field(ui, &mut app.calc_input, hint, size);

    if response.changed() {
        // They belong to the text as it was.
        app.calc_result = None;
        app.calc_error = None;
        app.recent_from = None;
    }

    // Evaluate on Enter and stay in the field
    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
        app.evaluate();
        response.request_focus();
    }
    if std::mem::take(&mut app.focus_input) {
        // The text may be another one, with the cursor still where it was in the last
        let mut state = TextEdit::load_state(ui.ctx(), response.id).unwrap_or_default();
        let end = CCursor::new(app.calc_input.chars().count());
        state.cursor.set_char_range(Some(CCursorRange::one(end)));
        state.store(ui.ctx(), response.id);
        response.request_focus();
    }

    let is_wrong = app.calc_error.is_some();
    theme::field_line(ui, &response, response.has_focus(), is_wrong);
    theme::answer(ui, app.calc_result.as_deref(), app.calc_error.as_deref());
}

fn recent(ui: &mut Ui, app: &mut AbacusApp) {
    if !ui.rect_contains_pointer(ui.available_rect_before_wrap()) {
        app.recent_from = None;
    }
    let entries = app.history.entries().iter().rev();
    let entries = entries.skip_while(|e| app.recent_from.is_some_and(|from| e.timestamp > from));
    let entries: Vec<_> = entries.take(RECENT).collect();

    let name = if entries.is_empty() {
        "No calculations yet"
    } else {
        "Recent"
    };
    theme::line(ui, false, |ui, _| drop(theme::caption(ui, name)));
    let mut clicked = None;
    theme::list(ui, "recent", entries.len(), |ui, line, i| {
        let row = history::entry_row(ui, line, entries[i], None);
        if row.double_clicked() || row.triple_clicked() {
            // The second click of two in the history view ends up here, on another entry
            app.focus_input = true;
        } else if row.clicked() {
            clicked = Some((entries[0].timestamp, entries[i].input.clone()));
        }
        row.has_focus()
    });
    if let Some((first, input)) = clicked {
        app.reuse(input);
        app.recent_from = Some(first);
    }
}
