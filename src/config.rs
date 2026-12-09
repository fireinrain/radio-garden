//! Persistent user configuration (language + proxy), stored as JSON next to
//! the favorites file in the user data directory.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Preferred interface language.
    pub lang: String,
    /// Explicit proxy URL, or `null` to auto-detect the system proxy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            lang: Lang::detect().as_str().to_string(),
            proxy: None,
        }
    }
}

impl Config {
    fn path() -> PathBuf {
        let dir = ProjectDirs::from("com", "radio-garden", "radio-graden")
            .map(|p| p.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        dir.join("config.json")
    }

    pub fn load() -> Result<Self> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(&path)
            .with_context(|| format!("could not read config file {}", path.display()))?;
        serde_json::from_str(&raw)
            .with_context(|| format!("could not parse {}", path.display()))
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("could not create {}", parent.display()))?;
        }
        let raw = serde_json::to_string_pretty(self)?;
        fs::write(&path, raw)
            .with_context(|| format!("could not write {}", path.display()))
    }

    pub fn lang(&self) -> Lang {
        Lang::parse(&self.lang).unwrap_or_else(Lang::detect)
    }

    pub fn set_lang(&mut self, lang: Lang) {
        self.lang = lang.as_str().to_string();
    }
}
