use anyhow::Result;

use crate::config::ConfigManager;
use crate::filter::FilterConfig;

use super::discovery::discover_assets;
use super::state::SyncState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusReport {
    pub local_assets: usize,
    pub repo_assets: usize,
    pub repo_path: std::path::PathBuf,
    pub codex_path: std::path::PathBuf,
}

pub fn show_status() -> Result<StatusReport> {
    let state = SyncState::load()?;
    let filter = FilterConfig::load()?;
    let codex_path = ConfigManager::codex_dir()?;
    let local_assets = discover_assets(&codex_path, &filter)?.len();

    let repo_path = state.repo_data_dir();
    let repo_assets = if repo_path.exists() {
        walkdir::WalkDir::new(&repo_path)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.path().is_file())
            .count()
    } else {
        0
    };

    Ok(StatusReport {
        local_assets,
        repo_assets,
        repo_path,
        codex_path,
    })
}
