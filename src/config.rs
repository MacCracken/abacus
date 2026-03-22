//! AbacusConfig — user-facing configuration for the Abacus calculator.

use serde::{Deserialize, Serialize};

/// Persistent configuration for the Abacus desktop app.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbacusConfig {
    /// Maximum number of history entries to retain.
    pub max_history: usize,
    /// Initial window width.
    pub window_width: f32,
    /// Initial window height.
    pub window_height: f32,
    /// Whether to enable the plotter panel by default.
    pub plotter_enabled: bool,
    /// Hoosh (LLM gateway) endpoint for AI-powered NL math.
    pub hoosh_endpoint: Option<String>,
}

impl Default for AbacusConfig {
    fn default() -> Self {
        Self {
            max_history: 200,
            window_width: 800.0,
            window_height: 560.0,
            plotter_enabled: true,
            hoosh_endpoint: None,
        }
    }
}

#[allow(dead_code)]
impl AbacusConfig {
    /// Load configuration from the standard path (~/.abacus/config.json).
    pub fn load() -> Self {
        let path = config_path();
        match std::fs::read_to_string(&path) {
            Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    /// Save configuration to the standard path.
    pub fn save(&self) -> anyhow::Result<()> {
        let path = config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }
}

fn config_path() -> std::path::PathBuf {
    dirs_next_or_fallback().join("config.json")
}

fn dirs_next_or_fallback() -> std::path::PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        std::path::PathBuf::from(home).join(".abacus")
    } else {
        std::path::PathBuf::from(".abacus")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config() {
        let config = AbacusConfig::default();
        assert_eq!(config.max_history, 200);
        assert_eq!(config.window_width, 800.0);
        assert!(config.hoosh_endpoint.is_none());
    }
}
