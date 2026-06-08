mod discovery;
mod init;
mod pull;
mod push;
mod state;
mod status;

pub use discovery::{discover_assets, AssetKind, DiscoveredAsset};
pub use init::init_sync_repo;
pub use pull::{pull_history, PullReport};
pub use push::{push_history, PushReport};
pub use state::SyncState;
pub use status::{show_status, StatusReport};

use anyhow::Result;
use colored::Colorize;

pub fn sync_bidirectional(commit_message: Option<&str>) -> Result<()> {
    println!("{}", "=== Codex Sync ===".cyan().bold());
    pull_history()?;
    push_history(commit_message)?;
    println!("{}", "Sync complete".green().bold());
    Ok(())
}
