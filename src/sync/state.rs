use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::config::ConfigManager;
use crate::filter::FilterConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SyncState {
    pub sync_repo_path: PathBuf,
    pub has_remote: bool,
    #[serde(default)]
    pub is_cloned_repo: bool,
    #[serde(default = "default_sync_subdirectory")]
    pub sync_subdirectory: String,
    #[serde(default)]
    pub sync_history: bool,
    #[serde(default)]
    pub sync_goals: bool,
    #[serde(default)]
    pub sync_attachments: bool,
}

fn default_sync_subdirectory() -> String {
    "codex".to_string()
}

impl SyncState {
    pub fn from_repo_and_filter(repo_path: &Path, filter: &FilterConfig) -> Self {
        Self {
            sync_repo_path: repo_path.to_path_buf(),
            has_remote: false,
            is_cloned_repo: false,
            sync_subdirectory: filter.sync_subdirectory.clone(),
            sync_history: filter.sync_history,
            sync_goals: filter.sync_goals,
            sync_attachments: filter.sync_attachments,
        }
    }

    pub fn load() -> Result<Self> {
        let path = ConfigManager::state_file_path()?;
        if !path.exists() {
            anyhow::bail!("Sync not initialized. Run 'codex-sync init' first.");
        }
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read sync state: {}", path.display()))?;
        Ok(serde_json::from_str(&content).context("Failed to parse sync state")?)
    }

    pub fn save(&self) -> Result<()> {
        let path = ConfigManager::state_file_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content =
            serde_json::to_string_pretty(self).context("Failed to serialize sync state")?;
        fs::write(&path, content)
            .with_context(|| format!("Failed to write sync state: {}", path.display()))
    }

    pub fn repo_data_dir(&self) -> PathBuf {
        self.sync_repo_path.join(&self.sync_subdirectory)
    }
}
