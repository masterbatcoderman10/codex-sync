use anyhow::{Context, Result};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::filter::FilterConfig;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssetKind {
    Session,
    ArchivedSession,
    StateDb,
    Config,
    History,
    GoalsDb,
    Attachment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredAsset {
    pub kind: AssetKind,
    pub absolute_path: PathBuf,
    pub relative_path: PathBuf,
}

pub fn discover_assets(codex_root: &Path, filter: &FilterConfig) -> Result<Vec<DiscoveredAsset>> {
    let mut assets = Vec::new();

    for entry in WalkDir::new(codex_root)
        .follow_links(false)
        .into_iter()
        .filter_map(|entry| entry.ok())
    {
        let path = entry.path();
        if path.is_dir() {
            continue;
        }

        let relative_path = path
            .strip_prefix(codex_root)
            .with_context(|| format!("Failed to strip prefix for {}", path.display()))?
            .to_path_buf();

        if !filter.should_include(&relative_path) {
            continue;
        }

        let kind = classify(&relative_path);
        assets.push(DiscoveredAsset {
            kind,
            absolute_path: path.to_path_buf(),
            relative_path,
        });
    }

    assets.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(assets)
}

fn classify(relative_path: &Path) -> AssetKind {
    let normalized = relative_path.to_string_lossy().replace('\\', "/");
    if normalized.starts_with("sessions/") {
        AssetKind::Session
    } else if normalized.starts_with("archived_sessions/") {
        AssetKind::ArchivedSession
    } else if normalized == "state_5.sqlite" {
        AssetKind::StateDb
    } else if normalized == "config.toml" {
        AssetKind::Config
    } else if normalized == "history.jsonl" {
        AssetKind::History
    } else if normalized == "goals_1.sqlite" {
        AssetKind::GoalsDb
    } else {
        AssetKind::Attachment
    }
}
