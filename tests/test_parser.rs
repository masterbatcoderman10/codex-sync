use codex_sync::parser::CodexSession;
use serde_json::json;
use std::fs;

#[test]
fn parses_and_roundtrips_codex_session_without_losing_unknown_fields() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("sessions").join("abc.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();

    let lines = [
        json!({
            "type": "session_meta",
            "payload": {"id": "session-123", "cwd": "/tmp/project", "timestamp": "2026-06-08T00:00:00Z"},
            "unknown_top": {"alpha": 1}
        })
        .to_string(),
        json!({
            "type": "event_msg",
            "payload": {"timestamp": "2026-06-08T00:00:01Z", "message": "hello"},
            "other": true
        })
        .to_string(),
        json!({
            "type": "response_item",
            "payload": {"timestamp": "2026-06-08T00:00:02Z", "kind": "assistant"}
        })
        .to_string(),
    ]
    .join("\n");
    fs::write(&path, format!("{lines}\n")).unwrap();

    let session = CodexSession::from_file(&path).unwrap();
    assert_eq!(session.session_id, "session-123");
    assert_eq!(
        session.latest_timestamp().as_deref(),
        Some("2026-06-08T00:00:02Z")
    );
    assert_eq!(session.cwd().as_deref(), Some("/tmp/project"));
    assert!(!session.content_hash().is_empty());

    let out = temp.path().join("out.jsonl");
    session.write_to_file(&out).unwrap();
    let roundtrip = CodexSession::from_file(&out).unwrap();
    assert_eq!(roundtrip.session_id, "session-123");
    let contents = fs::read_to_string(out).unwrap();
    assert!(contents.contains("unknown_top"));
    assert!(contents.contains("other"));
}

#[test]
fn falls_back_to_filename_for_session_id() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("fallback-id.jsonl");
    fs::write(
        &path,
        serde_json::json!({"type": "event_msg", "payload": {"timestamp": "2026-06-08T00:00:00Z"}})
            .to_string()
            + "\n",
    )
    .unwrap();

    let session = CodexSession::from_file(&path).unwrap();
    assert_eq!(session.session_id, "fallback-id");
}
