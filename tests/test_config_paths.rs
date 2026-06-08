use codex_sync::config::{ConfigManager, CODEX_DIR_ENV, CONFIG_DIR_ENV};
use serial_test::serial;
use std::path::PathBuf;

#[test]
#[serial]
fn resolves_codex_and_config_paths_with_env_override() {
    let temp = tempfile::tempdir().unwrap();
    let custom_codex = temp.path().join("codex-root");
    let custom_config = temp.path().join("config-root");

    std::env::set_var(CODEX_DIR_ENV, &custom_codex);
    std::env::set_var(CONFIG_DIR_ENV, &custom_config);

    assert_eq!(ConfigManager::codex_dir().unwrap(), custom_codex);
    assert_eq!(ConfigManager::config_dir().unwrap(), custom_config);
    assert_eq!(
        ConfigManager::state_file_path().unwrap(),
        custom_config.join("state.json")
    );
    assert_eq!(
        ConfigManager::filter_config_path().unwrap(),
        custom_config.join("config.toml")
    );

    std::env::remove_var(CODEX_DIR_ENV);
    std::env::remove_var(CONFIG_DIR_ENV);
}

#[test]
fn default_codex_dir_ends_in_dot_codex() {
    let path: PathBuf = ConfigManager::codex_dir().unwrap();
    assert!(path.to_string_lossy().ends_with(".codex"));
}
