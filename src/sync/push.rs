use anyhow::{Context, Result};
use colored::Colorize;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::config::ConfigManager;
use crate::filter::FilterConfig;

use super::discovery::discover_assets;
use super::state::SyncState;

#[derive(Debug, Clone)]
pub struct PushReport {
    pub copied: usize,
    pub committed: bool,
}

pub fn push_history(commit_message: Option<&str>) -> Result<PushReport> {
    let state = SyncState::load()?;
    let codex_root = ConfigManager::codex_dir()?;
    let filter = FilterConfig::load()?;
    let assets = discover_assets(&codex_root, &filter)?;
    let repo_data_dir = state.repo_data_dir();
    fs::create_dir_all(&repo_data_dir)?;

    let mut copied = 0usize;
    for asset in assets {
        let destination = repo_data_dir.join(&asset.relative_path);
        if copy_if_changed(&asset.absolute_path, &destination)? {
            copied += 1;
        }
    }

    let committed = git_commit(&state.sync_repo_path, commit_message)?;
    println!("{} {} file(s)", "Pushed".cyan().bold(), copied);
    Ok(PushReport { copied, committed })
}

fn copy_if_changed(source: &Path, destination: &Path) -> Result<bool> {
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    if destination.exists() {
        let src_bytes = fs::read(source)
            .with_context(|| format!("Failed to read source file: {}", source.display()))?;
        let dst_bytes = fs::read(destination).with_context(|| {
            format!("Failed to read destination file: {}", destination.display())
        })?;
        if src_bytes == dst_bytes {
            return Ok(false);
        }
    }

    fs::copy(source, destination).with_context(|| {
        format!(
            "Failed to copy {} -> {}",
            source.display(),
            destination.display()
        )
    })?;
    Ok(true)
}

fn git_commit(repo_path: &Path, commit_message: Option<&str>) -> Result<bool> {
    run_git(repo_path, &["add", "."])?;

    let status = Command::new("git")
        .args(["status", "--porcelain"])
        .current_dir(repo_path)
        .output()
        .context("Failed to run git status")?;
    if !status.status.success() {
        anyhow::bail!(
            "git status failed: {}",
            String::from_utf8_lossy(&status.stderr).trim()
        );
    }
    if String::from_utf8_lossy(&status.stdout).trim().is_empty() {
        return Ok(false);
    }

    let message = commit_message.unwrap_or("codex-sync snapshot");
    let output = Command::new("git")
        .args([
            "-c",
            "user.name=codex-sync",
            "-c",
            "user.email=codex-sync@example.invalid",
            "commit",
            "-m",
            message,
        ])
        .current_dir(repo_path)
        .output()
        .context("Failed to run git commit")?;
    if !output.status.success() {
        anyhow::bail!(
            "git commit failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(true)
}

fn run_git(repo_path: &Path, args: &[&str]) -> Result<()> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_path)
        .output()
        .with_context(|| format!("Failed to run git {}", args.join(" ")))?;
    if !output.status.success() {
        anyhow::bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(())
}
