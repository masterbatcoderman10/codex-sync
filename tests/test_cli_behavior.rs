use serial_test::serial;
use std::fs;
use std::process::Command;

fn exe() -> &'static str {
    env!("CARGO_BIN_EXE_codex-sync")
}

#[test]
#[serial]
fn default_command_routes_through_sync_and_missing_state_guides_init() {
    let temp = tempfile::tempdir().unwrap();
    let output = Command::new(exe())
        .env("CODEX_SYNC_CONFIG_DIR", temp.path().join("config"))
        .env("CODEX_SYNC_CODEX_DIR", temp.path().join("codex"))
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("codex-sync is not initialized"));
    assert!(stderr.contains("codex-sync init"));
}

#[test]
#[serial]
fn status_and_config_show_useful_output() {
    let temp = tempfile::tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let codex_dir = temp.path().join("codex");
    let repo_dir = temp.path().join("repo");
    fs::create_dir_all(codex_dir.join("sessions")).unwrap();
    fs::write(
        codex_dir.join("sessions/test.jsonl"),
        "{\"type\":\"session_meta\",\"payload\":{\"id\":\"s1\"}}\n",
    )
    .unwrap();
    fs::write(codex_dir.join("state_5.sqlite"), "db").unwrap();
    fs::write(codex_dir.join("config.toml"), "x=1\n").unwrap();

    let init = Command::new(exe())
        .args(["init", "--local"])
        .arg(&repo_dir)
        .env("CODEX_SYNC_CONFIG_DIR", &config_dir)
        .env("CODEX_SYNC_CODEX_DIR", &codex_dir)
        .output()
        .unwrap();
    assert!(init.status.success());

    let status = Command::new(exe())
        .arg("status")
        .env("CODEX_SYNC_CONFIG_DIR", &config_dir)
        .env("CODEX_SYNC_CODEX_DIR", &codex_dir)
        .output()
        .unwrap();
    assert!(status.status.success());
    let stdout = String::from_utf8_lossy(&status.stdout);
    assert!(stdout.contains("Local assets:"));
    assert!(stdout.contains("Repo assets:"));

    let config = Command::new(exe())
        .args(["config", "--show"])
        .env("CODEX_SYNC_CONFIG_DIR", &config_dir)
        .env("CODEX_SYNC_CODEX_DIR", &codex_dir)
        .output()
        .unwrap();
    assert!(config.status.success());
    let stdout = String::from_utf8_lossy(&config.stdout);
    assert!(stdout.contains("sync_history"));
    assert!(stdout.contains("sync_subdirectory"));
}
