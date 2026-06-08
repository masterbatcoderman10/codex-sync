use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use crate::config::ConfigManager;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FilterConfig {
    #[serde(default)]
    pub sync_history: bool,
    #[serde(default)]
    pub sync_goals: bool,
    #[serde(default)]
    pub sync_attachments: bool,
    #[serde(default = "default_sync_subdirectory")]
    pub sync_subdirectory: String,
}

const EXCLUDED_PREFIXES: &[&str] = &["process_manager", "shell_snapshots", "tmp", ".tmp"];

const EXCLUDED_NAMES: &[&str] = &["auth.json", "installation_id"];
const INCLUDED_FILES: &[&str] = &["state_5.sqlite", "config.toml"];

fn default_sync_subdirectory() -> String {
    "codex".to_string()
}

impl Default for FilterConfig {
    fn default() -> Self {
        Self {
            sync_history: false,
            sync_goals: false,
            sync_attachments: false,
            sync_subdirectory: default_sync_subdirectory(),
        }
    }
}

impl FilterConfig {
    pub fn load() -> Result<Self> {
        let path = ConfigManager::filter_config_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }

        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        Ok(toml::from_str(&content).context("Failed to parse config.toml")?)
    }

    pub fn save(&self) -> Result<()> {
        let path = ConfigManager::filter_config_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string_pretty(self).context("Failed to serialize filter config")?;
        fs::write(&path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))
    }

    pub fn should_include(&self, relative_path: &Path) -> bool {
        let normalized = relative_path.to_string_lossy().replace('\\', "/");

        if EXCLUDED_NAMES.iter().any(|name| normalized == *name) {
            return false;
        }
        if normalized.starts_with("logs_2.sqlite") {
            return false;
        }
        if EXCLUDED_PREFIXES
            .iter()
            .any(|prefix| normalized == *prefix || normalized.starts_with(&format!("{prefix}/")))
        {
            return false;
        }

        if normalized.starts_with("sessions/") && normalized.ends_with(".jsonl") {
            return true;
        }
        if normalized.starts_with("archived_sessions/") && normalized.ends_with(".jsonl") {
            return true;
        }
        if INCLUDED_FILES.iter().any(|name| normalized == *name) {
            return true;
        }
        if self.sync_history && normalized == "history.jsonl" {
            return true;
        }
        if self.sync_goals && normalized == "goals_1.sqlite" {
            return true;
        }
        if self.sync_attachments && normalized.starts_with("attachments/") {
            return true;
        }

        false
    }
}
