use codex_sync::config::{CODEX_DIR_ENV, CONFIG_DIR_ENV};
use codex_sync::filter::FilterConfig;
use codex_sync::sync::{init_sync_repo, pull_history, push_history, sync_bidirectional};
use serial_test::serial;
use std::fs;

#[test]
#[serial]
fn push_pull_and_sync_roundtrip_codex_state() {
    let temp = tempfile::tempdir().unwrap();
    let config_dir = temp.path().join("config");
    let codex_dir = temp.path().join("codex");
    let repo_dir = temp.path().join("repo");
    fs::create_dir_all(codex_dir.join("sessions/2026/06")).unwrap();
    fs::create_dir_all(codex_dir.join("archived_sessions")).unwrap();
    fs::write(codex_dir.join("sessions/2026/06/session.jsonl"), "{\"type\":\"session_meta\",\"payload\":{\"id\":\"s1\",\"timestamp\":\"2026-06-08T00:00:00Z\"}}\n").unwrap();
    fs::write(
        codex_dir.join("archived_sessions/old.jsonl"),
        "{\"type\":\"event_msg\",\"payload\":{}}\n",
    )
    .unwrap();
    fs::write(codex_dir.join("state_5.sqlite"), "db-v1").unwrap();
    fs::write(codex_dir.join("config.toml"), "theme='dark'\n").unwrap();

    std::env::set_var(CONFIG_DIR_ENV, &config_dir);
    std::env::set_var(CODEX_DIR_ENV, &codex_dir);

    let filter = FilterConfig::default();
    init_sync_repo(&repo_dir, &filter).unwrap();
    let push = push_history(Some("initial backup")).unwrap();
    assert!(push.copied >= 4);
    assert!(repo_dir
        .join("codex/sessions/2026/06/session.jsonl")
        .exists());

    fs::remove_dir_all(&codex_dir).unwrap();
    fs::create_dir_all(&codex_dir).unwrap();
    let pull = pull_history().unwrap();
    assert!(pull.restored >= 4);
    assert_eq!(
        fs::read_to_string(codex_dir.join("state_5.sqlite")).unwrap(),
        "db-v1"
    );

    fs::write(codex_dir.join("config.toml"), "theme='light'\n").unwrap();
    sync_bidirectional(Some("sync again")).unwrap();
    assert_eq!(
        fs::read_to_string(repo_dir.join("codex/config.toml")).unwrap(),
        "theme='light'\n"
    );

    std::env::remove_var(CONFIG_DIR_ENV);
    std::env::remove_var(CODEX_DIR_ENV);
}
