use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;
use std::path::Path;

use crate::config::ConfigManager;

use super::state::SyncState;

#[derive(Debug, Clone)]
pub struct PullReport {
    pub restored: usize,
}

pub fn pull_history() -> Result<PullReport> {
    let state = SyncState::load()?;
    let codex_root = ConfigManager::codex_dir()?;
    let repo_data_dir = state.repo_data_dir();

    let mut restored = 0usize;
    if repo_data_dir.exists() {
        for entry in walkdir::WalkDir::new(&repo_data_dir)
            .follow_links(false)
            .into_iter()
            .filter_map(|entry| entry.ok())
        {
            let path = entry.path();
            if path.is_dir() {
                continue;
            }
            let relative = path.strip_prefix(&repo_data_dir).with_context(|| {
                format!("Failed to strip repo data prefix from {}", path.display())
            })?;
            let destination = codex_root.join(relative);
            if restore_file(path, &destination)? {
                restored += 1;
            }
        }
    }

    println!("{} {} file(s)", "Pulled".cyan().bold(), restored);
    Ok(PullReport { restored })
}

fn restore_file(source: &Path, destination: &Path) -> Result<bool> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    if !destination.exists() {
        fs::copy(source, destination)?;
        return Ok(true);
    }

    let src_bytes = fs::read(source)?;
    let dst_bytes = fs::read(destination)?;
    if src_bytes == dst_bytes {
        return Ok(false);
    }

    let src_mtime = fs::metadata(source)?.modified()?;
    let dst_mtime = fs::metadata(destination)?.modified()?;
    let should_replace = src_mtime >= dst_mtime;

    if should_replace {
        fs::copy(source, destination).with_context(|| {
            format!(
                "Failed to copy {} -> {}",
                source.display(),
                destination.display()
            )
        })?;
        Ok(true)
    } else {
        Ok(false)
    }
}
