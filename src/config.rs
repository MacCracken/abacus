//! AbacusConfig — user-facing configuration for the Abacus calculator.

use std::path::Path;

use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::{storage, theme};

/// Smallest window the layout is made for.
pub const MIN_WINDOW: [f32; 2] = [520.0, 380.0];
const MAX_WINDOW: f32 = 16_384.0;
const MAX_HISTORY: usize = 1000;

/// Settings read from `~/.abacus/config.json`. Abacus never writes that file.
#[derive(Debug, Clone, PartialEq)]
pub struct AbacusConfig {
    /// Maximum number of history entries to retain, up to 1000. 0 keeps none.
    pub max_history: usize,
    /// Initial window width.
    pub window_width: f32,
    /// Initial window height.
    pub window_height: f32,
    /// Whether to show the plotter.
    pub plotter_enabled: bool,
    /// The theme: `mudra-dark`, `mudra-light`, `shanta-dark` or `shanta-light`.
    pub theme: String,
}

impl Default for AbacusConfig {
    fn default() -> Self {
        Self {
            max_history: 200,
            window_width: 800.0,
            window_height: 560.0,
            plotter_enabled: true,
            theme: theme::DEFAULT.to_string(),
        }
    }
}

impl AbacusConfig {
    /// Load `config.json` from `dir`. What is missing or cannot be used has its default
    /// value; the latter is logged.
    #[must_use]
    pub fn load(dir: Option<&Path>) -> Self {
        let Some(path) = dir.map(|d| d.join("config.json")) else {
            return Self::default();
        };
        let settings = match storage::read(&path) {
            Ok(Some(text)) => serde_json::from_str(&text).map_err(|e| e.to_string()),
            Ok(None) => Ok(Map::new()),
            Err(e) => Err(e.to_string()),
        };
        let settings = settings.unwrap_or_else(|error| {
            tracing::warn!("using default settings, {}: {error}", path.display());
            Map::new()
        });

        let mut config = Self::default();
        read(&settings, "max_history", &mut config.max_history);
        read(&settings, "window_width", &mut config.window_width);
        read(&settings, "window_height", &mut config.window_height);
        read(&settings, "plotter_enabled", &mut config.plotter_enabled);
        read(&settings, "theme", &mut config.theme);
        config.bounded()
    }

    fn bounded(mut self) -> Self {
        self.max_history = self.max_history.min(MAX_HISTORY);
        self.window_width = self.window_width.clamp(MIN_WINDOW[0], MAX_WINDOW);
        self.window_height = self.window_height.clamp(MIN_WINDOW[1], MAX_WINDOW);
        self
    }
}

/// Read one setting. One that is wrong does not take the others with it: a slip in the
/// size of the window must not switch the history on again.
fn read<T: DeserializeOwned>(settings: &Map<String, Value>, name: &str, value: &mut T) {
    if let Some(setting) = settings.get(name) {
        match T::deserialize(setting) {
            Ok(setting) => *value = setting,
            Err(error) => tracing::warn!("ignoring the setting {name}: {error}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load(text: &str) -> AbacusConfig {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("config.json"), text).unwrap();
        AbacusConfig::load(Some(dir.path()))
    }

    #[test]
    fn default_config() {
        let config = AbacusConfig::default();
        assert_eq!(config.max_history, 200);
        assert_eq!(config.window_width, 800.0);
        assert_eq!(config, config.clone().bounded());
    }

    #[test]
    fn no_directory_or_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(AbacusConfig::load(None), AbacusConfig::default());
        assert_eq!(
            AbacusConfig::load(Some(dir.path())),
            AbacusConfig::default()
        );
    }

    #[test]
    fn one_setting_keeps_the_others_and_unknown_ones_are_ignored() {
        let config = load(r#"{"max_history": 5, "hoosh_endpoint": null}"#);
        assert_eq!(config.max_history, 5);
        assert_eq!(config.window_width, 800.0);
    }

    #[test]
    fn the_default_theme_has_a_name() {
        assert_eq!(load("{}").theme, theme::DEFAULT);
        assert_eq!(load(r#"{"theme": "shanta-dark"}"#).theme, "shanta-dark");
    }

    #[test]
    fn a_wrong_setting_leaves_the_others() {
        for wrong in [
            r#""window_width": "900""#,
            r#""plotter_enabled": 0"#,
            r#""window_height": null"#,
            r#""theme": 7"#,
        ] {
            let config = load(&format!(r#"{{"max_history": 0, {wrong}}}"#));
            let expected = AbacusConfig {
                max_history: 0,
                ..AbacusConfig::default()
            };
            assert_eq!(config, expected, "{wrong}");
        }
    }

    #[test]
    fn hostile_values_are_bounded() {
        let config = load(
            r#"{"max_history": 18446744073709551615, "window_width": -5, "window_height": 1e38}"#,
        );
        assert_eq!(config.max_history, 1000);
        assert_eq!(config.window_width, MIN_WINDOW[0]);
        assert_eq!(config.window_height, MAX_WINDOW);
    }

    #[test]
    fn broken_file_gives_defaults() {
        for text in ["", "{", "[]", r#"{"max_history": -1}"#] {
            assert_eq!(load(text), AbacusConfig::default(), "{text}");
        }
    }
}
