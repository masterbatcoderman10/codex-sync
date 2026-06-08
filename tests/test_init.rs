use codex_sync::config::{CODEX_DIR_ENV, CONFIG_DIR_ENV};
use codex_sync::filter::FilterConfig;
use codex_sync::sync::{init_sync_repo, SyncState};
use serial_test::serial;
use std::fs;

#[test]
#[serial]
fn init_creates_git_repo_and_state_file() {
    let temp = tempfile::tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let codex_dir = temp.path().join("codex");
    let repo_dir = temp.path().join("repo");
    fs::create_dir_all(&codex_dir).unwrap();
    std::env::set_var(CONFIG_DIR_ENV, &config_dir);
    std::env::set_var(CODEX_DIR_ENV, &codex_dir);

    let state = init_sync_repo(&repo_dir, &FilterConfig::default()).unwrap();
    assert!(repo_dir.join(".git").exists());
    assert_eq!(state.sync_repo_path, repo_dir);
    assert!(config_dir.join("state.json").exists());
    assert!(config_dir.join("config.toml").exists());

    let loaded = SyncState::load().unwrap();
    assert_eq!(loaded.sync_subdirectory, "codex");

    std::env::remove_var(CONFIG_DIR_ENV);
    std::env::remove_var(CODEX_DIR_ENV);
}
