//! Persistent favorite stations, stored as JSON in the user data directory.

use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use radio_garden_api::models::Channel;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Favorite {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub country: String,
    pub website: String,
}

impl Favorite {
    pub fn from_channel(ch: &Channel) -> Self {
        Self {
            id: ch.id.clone().unwrap_or_default(),
            title: ch
                .title
                .clone()
                .unwrap_or_else(|| "Untitled station".into()),
            subtitle: ch.subtitle.clone().unwrap_or_default(),
            country: ch
                .country
                .as_ref()
                .and_then(|c| c.title.clone())
                .unwrap_or_default(),
            website: ch.website.clone().unwrap_or_default(),
        }
    }
}

pub struct Favorites {
    path: PathBuf,
    items: Vec<Favorite>,
}

impl Favorites {
    fn default_path() -> PathBuf {
        let dir = ProjectDirs::from("com", "radio-garden", "radio-graden")
            .map(|p| p.data_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("."));
        dir.join("favorites.json")
    }

    /// Load favorites from disk, creating an empty store if none exists.
    pub fn load() -> Result<Self> {
        let path = Self::default_path();
        let items = if path.exists() {
            let raw = fs::read_to_string(&path)
                .with_context(|| format!("could not read favorites file {}", path.display()))?;
            serde_json::from_str(&raw)
                .with_context(|| format!("could not parse {}", path.display()))?
        } else {
            Vec::new()
        };
        Ok(Self { path, items })
    }

    fn save(&self) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("could not create {}", parent.display()))?;
        }
        let raw = serde_json::to_string_pretty(&self.items)?;
        fs::write(&self.path, raw)
            .with_context(|| format!("could not write {}", self.path.display()))
    }

    pub fn contains(&self, id: &str) -> bool {
        self.items.iter().any(|f| f.id == id)
    }

    pub fn add(&mut self, fav: Favorite) -> Result<bool> {
        if fav.id.is_empty() {
            anyhow::bail!("station has no id, cannot favorite it");
        }
        if self.contains(&fav.id) {
            return Ok(false);
        }
        self.items.push(fav);
        self.save()?;
        Ok(true)
    }

    pub fn remove(&mut self, id: &str) -> Result<bool> {
        let before = self.items.len();
        self.items.retain(|f| f.id != id);
        if self.items.len() != before {
            self.save()?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn list(&self) -> &[Favorite] {
        &self.items
    }
}
