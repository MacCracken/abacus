//! Calculation history: the persistent list and its view.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use egui::{
    Align, Align2, FontId, Label, Layout, Rangef, Rect, Response, Sense, Shape, Ui, UiBuilder, vec2,
};
use jiff::{Timestamp, ZonedDateTime, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::app::AbacusApp;
use crate::storage;
use crate::theme::{self, Grid};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub input: String,
    pub result: String,
    pub timestamp: Timestamp,
}

/// The most recent calculations, oldest first, saved after every change.
#[derive(Debug, Default)]
pub struct History {
    entries: VecDeque<Entry>,
    max_entries: usize,
    path: Option<PathBuf>,
    save_error: Option<String>,
}

impl History {
    /// A history that is not saved.
    #[must_use]
    pub fn in_memory(max_entries: usize) -> Self {
        Self {
            max_entries,
            ..Self::default()
        }
    }

    /// Load `history.json` from `dir`. A file that cannot be parsed is set aside as
    /// `history.json.broken`; one that cannot be read is left alone and not written.
    #[must_use]
    pub fn load(dir: Option<&Path>, max_entries: usize) -> Self {
        let mut history = Self::in_memory(max_entries);
        let Some(path) = dir.map(|d| d.join("history.json")) else {
            return history;
        };

        let parsed = match storage::read(&path) {
            Ok(Some(text)) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Ok(None) => Ok(VecDeque::new()),
            // Not UTF-8, so not a history either.
            Err(e) if e.kind() == std::io::ErrorKind::InvalidData => Err(e.to_string()),
            Err(error) => {
                tracing::warn!("history will not be saved, {}: {error}", path.display());
                return history;
            }
        };
        match parsed {
            Ok(entries) => history.entries = entries,
            Err(error) => {
                tracing::warn!("setting aside {}: {error}", path.display());
                if let Err(error) = std::fs::rename(&path, path.with_extension("json.broken")) {
                    tracing::warn!("history will not be saved: {error}");
                    return history;
                }
            }
        }
        history.path = Some(path);
        if history.trim() && max_entries == 0 {
            // Who keeps no history has none in the file either. Any other limit takes
            // effect with the next entry: it may be the default for one that is broken.
            history.save();
        }
        history
    }

    /// Why the file does not have the latest change.
    #[must_use]
    pub fn save_error(&self) -> Option<&str> {
        self.save_error.as_deref()
    }

    /// Add an entry, unless it only repeats the latest one.
    pub fn push(&mut self, input: &str, result: &str) {
        if self
            .entries
            .back()
            .is_some_and(|e| e.input == input && e.result == result)
        {
            return;
        }
        self.entries.push_back(Entry {
            input: input.to_string(),
            result: result.to_string(),
            timestamp: Timestamp::now(),
        });
        self.trim();
        self.save();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.save();
    }

    /// Entries, oldest first.
    #[must_use]
    pub fn entries(&self) -> &VecDeque<Entry> {
        &self.entries
    }

    /// Keep the newest entries, and none that abacus cannot have written. Returns
    /// whether anything was removed.
    fn trim(&mut self) -> bool {
        let before = self.entries.len();
        let max = crate::engine::MAX_INPUT_LEN;
        self.entries
            .retain(|e| e.input.len() <= max && e.result.len() <= max);
        let excess = self.entries.len().saturating_sub(self.max_entries);
        self.entries.drain(..excess);
        self.entries.len() < before
    }

    fn save(&mut self) {
        let Some(path) = &self.path else { return };
        let saved = serde_json::to_string(&self.entries)
            .map_err(std::io::Error::from)
            .and_then(|text| storage::write(path, &text));
        self.save_error = saved.err().map(|error| error.to_string());
        if let Some(error) = &self.save_error {
            tracing::warn!("could not save {}: {error}", path.display());
        }
    }
}

pub fn history_view(ui: &mut Ui, app: &mut AbacusApp) {
    let t = theme::of(ui);
    let count = app.history.entries().len();
    theme::title(ui, "History", |ui| {
        // From the right. Keep is what Clear was, with its place and its focus, so that a
        // second click or Enter deletes nothing.
        if count == 0 {
            app.confirm_clear = false;
        } else if !app.confirm_clear {
            app.confirm_clear = theme::button(ui, "Clear", t.ink).clicked();
            theme::caption(ui, &format!("{count} entries"));
        } else {
            if theme::button(ui, "Keep", t.ink).clicked() {
                app.confirm_clear = false;
            }
            if theme::button(ui, "Delete", t.alert).clicked() {
                app.history.clear();
                app.confirm_clear = false;
            }
            ui.label("Delete all entries?");
        }
    });
    if let Some(error) = app.history.save_error() {
        theme::line(ui, false, |ui, _| {
            theme::mark(ui, ui.max_rect().left_center(), t.alert);
            let font = FontId::proportional(theme::BODY);
            let error = format!("Could not save the history: {error}");
            theme::message(ui, &error, font, t.alert, 1);
        });
    }

    let zone = TimeZone::system();
    let lines = lines(app.history.entries(), &zone);

    theme::line(ui, false, |ui, _| {
        if count == 0 {
            theme::caption(ui, "No history yet");
            return;
        }
        theme::caption(ui, "Input");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            clock(ui, time_name(&zone));
            theme::caption(ui, "Result");
        });
    });
    let mut clicked = None;
    theme::list(ui, "history", lines.len(), |ui, line, i| {
        let (time, entry) = &lines[i];
        if let Some(entry) = entry {
            let row = entry_row(ui, line, entry, Some(time));
            if row.clicked() {
                clicked = Some(entry.input.clone());
            }
            row.has_focus()
        } else {
            // Nearer to its entries than to those above
            let lower = ui.max_rect().translate(vec2(0.0, theme::PAD / 2.0));
            ui.scope_builder(UiBuilder::new().max_rect(lower), |ui| {
                theme::caption(ui, &time.date().to_string());
            });
            false
        }
    });
    if let Some(input) = clicked {
        app.reuse(input);
    }
}

/// The entries, newest first. Each day has a line of its own, above its entries.
fn lines<'a>(
    entries: &'a VecDeque<Entry>,
    zone: &TimeZone,
) -> Vec<(ZonedDateTime, Option<&'a Entry>)> {
    let mut lines = Vec::with_capacity(entries.len() + 1);
    let mut last_day = None;
    for entry in entries.iter().rev() {
        let time = entry.timestamp.to_zoned_datetime(zone.clone());
        if last_day.replace(time.date()) != Some(time.date()) {
            lines.push((time.clone(), None));
        }
        lines.push((time, Some(entry)));
    }
    lines
}

/// What the times are. In a zone that could not be found out they are not those of the
/// clock at the wall.
fn time_name(zone: &TimeZone) -> &'static str {
    if zone.is_unknown() { "UTC" } else { "Time" }
}

/// The text of the last column of the history, from the right.
fn clock(ui: &mut Ui, text: &str) -> Response {
    const WIDTH: f32 = 40.0;
    let text = theme::caption(ui, text);
    ui.add_space(WIDTH - text.rect.width());
    text
}

/// A line of a list to click, with a calculation at the left and its result at the right,
/// and the time behind that if there is one.
pub fn entry_row(ui: &mut Ui, line: Rect, entry: &Entry, time: Option<&ZonedDateTime>) -> Response {
    let mut row = ui.interact(line, ui.scope_id().with("row"), Sense::click());
    // It is known only once there are the texts, which can be clicked as well
    let ground = ui.painter().add(Shape::Noop);

    let font = FontId::monospace(theme::BODY);
    let left = ui.max_rect().left_center();
    let to_left = Layout::right_to_left(Align::Center);
    let texts = ui.with_layout(to_left, |ui| {
        if let Some(time) = time {
            row = row.union(clock(ui, &time.strftime("%H:%M").to_string()));
        }
        // Without its exponent or unit a result is another one, so the input gives way
        let gap = Grid::of(ui).gap;
        let room = ui.available_width() - gap;
        let result = theme::one_line(ui, theme::short(&entry.result), font.clone(), room - gap);
        let input = theme::one_line(ui, &entry.input, font.clone(), room - result.size().x);
        let is_elided = input.elided || result.elided;
        let result = Label::new(result).show_tooltip_when_elided(false);
        let result = theme::read_as(ui.add(result), &entry.result);
        (input, result, is_elided)
    });
    let (input, result, is_elided) = texts.inner;
    let place = Align2::LEFT_CENTER.anchor_size(left, input.size());
    let is_on_text = result.hovered() || ui.rect_contains_pointer(place);
    let result_left = result.rect.left();
    let row = row.union(result);
    let (shape, color) = theme::backdrop(ui, &row, false);
    ui.painter().set(ground, shape);
    let between = Rangef::new(place.right(), result_left).shrink(theme::PAD);
    theme::leader(ui, line, between);
    ui.painter().galley(place.min, input, color);

    let whole = format!("{} = {}", entry.input, entry.result);
    let (name, hint) = match time {
        Some(_) => (&entry.input, "Click to use in the calculator"),
        None => (&whole, "Click to use again"),
    };
    let row = theme::read_as(row, name);
    ui.ctx()
        .accesskit_node_builder(row.id, |node| node.set_description(hint));
    if !is_on_text {
        return row;
    }
    row.on_hover_ui(|ui| {
        if is_elided {
            theme::message(ui, &whole, font, theme::of(ui).ink, theme::TOOLTIP_ROWS);
        }
        if let Some(time) = time {
            // The heading of its day may be out of sight
            ui.label(time.date().to_string());
        }
        ui.label(hint);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs(history: &History) -> Vec<&str> {
        history.entries().iter().map(|e| e.input.as_str()).collect()
    }

    #[test]
    fn days_and_times_are_those_of_the_zone() {
        let mut history = History::in_memory(3);
        for (input, time) in [
            ("1", "2026-12-25T06:59:00Z"),
            ("2", "2026-12-25T07:00:00Z"),
            ("3", "2026-12-26T00:30:00Z"),
        ] {
            history.push(input, input);
            history.entries.back_mut().unwrap().timestamp = time.parse().unwrap();
        }
        let shown = |zone: &TimeZone| {
            let lines = lines(history.entries(), zone);
            let lines = lines.iter().map(|(time, entry)| match entry {
                Some(entry) => format!("{} {}", entry.input, time.strftime("%H:%M")),
                None => time.date().to_string(),
            });
            lines.collect::<Vec<_>>().join(", ")
        };
        let west = TimeZone::fixed(jiff::tz::offset(-7));
        assert_eq!(
            shown(&west),
            "2026-12-25, 3 17:30, 2 00:00, 2026-12-24, 1 23:59"
        );
        assert_eq!(time_name(&west), "Time");
        let unknown = TimeZone::unknown();
        assert_eq!(
            shown(&unknown),
            "2026-12-26, 3 00:30, 2026-12-25, 2 07:00, 1 06:59"
        );
        assert_eq!(time_name(&unknown), "UTC");
    }

    #[test]
    fn oldest_entries_are_dropped_and_zero_keeps_none() {
        let mut history = History::in_memory(2);
        for input in ["1", "2", "3"] {
            history.push(input, input);
        }
        assert_eq!(inputs(&history), ["2", "3"]);

        let mut none = History::in_memory(0);
        none.push("1", "1");
        assert!(none.entries().is_empty());
    }

    #[test]
    fn repeating_the_latest_entry_adds_nothing() {
        let mut history = History::in_memory(9);
        history.push("x", "1");
        history.push("x", "1");
        history.push("x", "2");
        assert_eq!(history.entries().len(), 2);
    }

    #[test]
    fn survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let mut history = History::load(Some(dir.path()), 10);
        history.push("2 + 3", "5");
        history.push("\"é\" \u{0}", "\n");
        let loaded = History::load(Some(dir.path()), 10);
        assert_eq!(loaded.entries(), history.entries());

        assert_eq!(History::load(Some(dir.path()), 1).entries().len(), 1);
        history.clear();
        assert!(History::load(Some(dir.path()), 10).entries().is_empty());
    }

    #[test]
    fn who_keeps_no_history_has_no_file_with_one() {
        let dir = tempfile::tempdir().unwrap();
        let mut history = History::load(Some(dir.path()), 10);
        history.push("1", "1");
        history.push(&"9+".repeat(5000), "2");
        assert_eq!(inputs(&History::load(Some(dir.path()), 10)), ["1"]);

        assert!(History::load(Some(dir.path()), 0).entries().is_empty());
        let text = std::fs::read_to_string(dir.path().join("history.json")).unwrap();
        assert_eq!(text, "[]");
    }

    #[test]
    fn a_failed_save_is_known() {
        let dir = tempfile::tempdir().unwrap();
        let mut history = History::load(Some(dir.path()), 10);
        history.push("1", "1");
        assert_eq!(history.save_error(), None);

        // The file cannot be replaced by a rename if it is a directory.
        let path = dir.path().join("history.json");
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        history.clear();
        assert!(history.save_error().is_some());
    }

    #[test]
    fn broken_file_is_kept_aside() {
        let dir = tempfile::tempdir().unwrap();
        for broken in [&b"[{"[..], b"\xff\xfe"] {
            std::fs::write(dir.path().join("history.json"), broken).unwrap();
            let mut history = History::load(Some(dir.path()), 10);
            history.push("1", "1");

            let aside = std::fs::read(dir.path().join("history.json.broken")).unwrap();
            assert_eq!(aside, broken);
            assert_eq!(History::load(Some(dir.path()), 10).entries().len(), 1);
        }
    }

    #[test]
    fn a_file_that_is_too_large_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        let size = 33 * 1024 * 1024;
        std::fs::File::create(&path).unwrap().set_len(size).unwrap();
        History::load(Some(dir.path()), 10).push("1", "1");
        assert_eq!(std::fs::metadata(&path).unwrap().len(), size);
    }

    #[test]
    fn unreadable_file_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.json");
        std::fs::create_dir(&path).unwrap();
        let mut history = History::load(Some(dir.path()), 10);
        history.push("1", "1");
        assert!(path.is_dir());
        assert_eq!(history.entries().len(), 1);
    }
}
