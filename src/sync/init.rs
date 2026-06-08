use anyhow::{Context, Result};
use colored::Colorize;
use std::path::Path;
use std::process::Command;

use crate::filter::FilterConfig;

use super::state::SyncState;

pub fn init_sync_repo(repo_path: &Path, filter: &FilterConfig) -> Result<SyncState> {
    crate::config::ConfigManager::ensure_config_dir()?;
    std::fs::create_dir_all(repo_path)
        .with_context(|| format!("Failed to create repo directory: {}", repo_path.display()))?;

    let git_dir = repo_path.join(".git");
    if !git_dir.exists() {
        let output = Command::new("git")
            .arg("init")
            .arg(repo_path)
            .output()
            .context("Failed to run git init")?;
        if !output.status.success() {
            anyhow::bail!(
                "git init failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }

    let data_dir = repo_path.join(&filter.sync_subdirectory);
    std::fs::create_dir_all(&data_dir)?;

    let state = SyncState::from_repo_and_filter(repo_path, filter);
    state.save()?;

    let config_path = crate::config::ConfigManager::filter_config_path()?;
    if !config_path.exists() {
        filter.save()?;
    }

    println!("{} {}", "Initialized".green().bold(), repo_path.display());
    Ok(state)
}
