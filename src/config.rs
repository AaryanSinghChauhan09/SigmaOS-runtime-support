use crate::error::{ComponentError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub enabled: bool,
    pub log_level: String,
    pub max_processes: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            log_level: "info".to_string(),
            max_processes: 1024,
        }
    }
}

impl Config {
    pub fn validate(&self) -> Result<()> {
        if self.log_level.is_empty() {
            return Err(ComponentError::Config(
                "log_level cannot be empty".to_string(),
            ));
        }
        if self.max_processes == 0 {
            return Err(ComponentError::Config(
                "max_processes must be > 0".to_string(),
            ));
        }
        Ok(())
    }

    /// Load config from a TOML file.
    pub fn from_file(path: &str) -> Result<Self> {
        let text = std::fs::read_to_string(path)?;
        let cfg: Self =
            toml::from_str(&text).map_err(|e| ComponentError::Config(format!("{path}: {e}")))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Save config to a TOML file.
    pub fn to_file(&self, path: &str) -> Result<()> {
        self.validate()?;
        let text =
            toml::to_string_pretty(self).map_err(|e| ComponentError::Config(e.to_string()))?;
        std::fs::write(path, text)?;
        Ok(())
    }
}
