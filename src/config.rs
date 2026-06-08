use anyhow::{Context, Result};
use std::path::PathBuf;

pub const CODEX_DIR_ENV: &str = "CODEX_SYNC_CODEX_DIR";
pub const CONFIG_DIR_ENV: &str = "CODEX_SYNC_CONFIG_DIR";

pub struct ConfigManager;

impl ConfigManager {
    pub fn config_dir() -> Result<PathBuf> {
        if let Ok(dir) = std::env::var(CONFIG_DIR_ENV) {
            return Ok(PathBuf::from(dir));
        }

        dirs::config_dir()
            .map(|dir| dir.join("codex-sync"))
            .context("Failed to determine platform config directory")
    }

    pub fn ensure_config_dir() -> Result<PathBuf> {
        let dir = Self::config_dir()?;
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("Failed to create config directory: {}", dir.display()))?;
        Ok(dir)
    }

    pub fn state_file_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("state.json"))
    }

    pub fn filter_config_path() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.toml"))
    }

    pub fn default_repo_dir() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("repo"))
    }

    pub fn codex_dir() -> Result<PathBuf> {
        if let Ok(dir) = std::env::var(CODEX_DIR_ENV) {
            return Ok(PathBuf::from(dir));
        }

        dirs::home_dir()
            .map(|dir| dir.join(".codex"))
            .context("Failed to determine home directory for ~/.codex")
    }
}
