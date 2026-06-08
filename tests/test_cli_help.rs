use std::process::Command;

#[test]
fn help_mentions_codex_sync() {
    let exe = env!("CARGO_BIN_EXE_codex-sync");
    let output = Command::new(exe)
        .arg("--help")
        .output()
        .expect("failed to run codex-sync --help");

    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("codex-sync"));
    assert!(stdout.contains("Sync Codex local state"));
}
