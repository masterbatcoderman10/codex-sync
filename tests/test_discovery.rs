use codex_sync::filter::FilterConfig;
use codex_sync::sync::discover_assets;
use std::fs;

#[test]
fn discovers_safe_default_assets_and_excludes_sensitive_state() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();

    fs::create_dir_all(root.join("sessions/2026/06")).unwrap();
    fs::create_dir_all(root.join("archived_sessions")).unwrap();
    fs::create_dir_all(root.join("process_manager/cache")).unwrap();
    fs::create_dir_all(root.join("shell_snapshots/day1")).unwrap();
    fs::create_dir_all(root.join("tmp/work")).unwrap();
    fs::create_dir_all(root.join(".tmp/work")).unwrap();

    fs::write(root.join("sessions/2026/06/session.jsonl"), "{}\n").unwrap();
    fs::write(root.join("archived_sessions/old.jsonl"), "{}\n").unwrap();
    fs::write(root.join("state_5.sqlite"), "db").unwrap();
    fs::write(root.join("config.toml"), "model = 'gpt'\n").unwrap();
    fs::write(root.join("history.jsonl"), "history").unwrap();
    fs::create_dir_all(root.join("attachments/item1")).unwrap();
    fs::write(root.join("attachments/item1/pasted-text.txt"), "text").unwrap();
    fs::write(root.join("auth.json"), "secret").unwrap();
    fs::write(root.join("installation_id"), "secret").unwrap();
    fs::write(root.join("logs_2.sqlite"), "secret").unwrap();
    fs::write(root.join("logs_2.sqlite-shm"), "secret").unwrap();
    fs::write(root.join("process_manager/cache/pid"), "secret").unwrap();
    fs::write(root.join("shell_snapshots/day1/snap.json"), "secret").unwrap();
    fs::write(root.join("tmp/work/cache.bin"), "secret").unwrap();
    fs::write(root.join(".tmp/work/cache.bin"), "secret").unwrap();

    let assets = discover_assets(root, &FilterConfig::default()).unwrap();
    let rels: Vec<String> = assets
        .into_iter()
        .map(|asset| asset.relative_path.to_string_lossy().replace('\\', "/"))
        .collect();

    assert_eq!(rels.len(), 4);
    assert!(rels.contains(&"sessions/2026/06/session.jsonl".to_string()));
    assert!(rels.contains(&"archived_sessions/old.jsonl".to_string()));
    assert!(rels.contains(&"state_5.sqlite".to_string()));
    assert!(rels.contains(&"config.toml".to_string()));
    assert!(!rels.contains(&"history.jsonl".to_string()));
    assert!(!rels.contains(&"attachments/item1/pasted-text.txt".to_string()));
}
