use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::dto::ModeDto;
use crate::error::AppError;

const FILE_NAME: &str = "settings.toml";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub target: ModeDto,
    pub auto_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            target: if cfg!(target_os = "macos") {
                ModeDto::Mac
            } else {
                ModeDto::Windows
            },
            auto_enabled: true,
        }
    }
}

pub struct Store {
    path: PathBuf,
}

impl Store {
    pub fn new(config_dir: &Path) -> Self {
        Self {
            path: config_dir.join(FILE_NAME),
        }
    }

    /// A missing or unreadable file falls back to defaults; it is never fatal.
    pub fn load(&self) -> Settings {
        let Ok(text) = fs::read_to_string(&self.path) else {
            return Settings::default();
        };
        toml::from_str(&text).unwrap_or_else(|err| {
            warn!(%err, path = %self.path.display(), "ignoring invalid settings file");
            Settings::default()
        })
    }

    pub fn save(&self, settings: Settings) -> Result<(), AppError> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(AppError::settings)?;
        }
        let text = toml::to_string(&settings).map_err(AppError::settings)?;
        fs::write(&self.path, text).map_err(AppError::settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_through_toml() {
        let s = Settings {
            target: ModeDto::Mac,
            auto_enabled: false,
        };
        let text = toml::to_string(&s).expect("serialize");
        assert_eq!(toml::from_str::<Settings>(&text).expect("parse"), s);
    }

    #[test]
    fn rejects_unknown_fields() {
        assert!(
            toml::from_str::<Settings>("target = \"mac\"\nauto_enabled = true\nx = 1").is_err()
        );
    }
}
