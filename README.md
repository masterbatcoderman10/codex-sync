# codex-sync

`codex-sync` is a Rust CLI for backing up and restoring *safe* Codex local state with a git repository. It mirrors the structure and dependency style of `claude-code-sync`, but targets `~/.codex`.

## What is synced by default

- `sessions/**/*.jsonl`
- `archived_sessions/*.jsonl`
- `state_5.sqlite`
- `config.toml`

## Optional sync targets

Disabled by default unless enabled in `codex-sync config`:

- `history.jsonl`
- `goals_1.sqlite`
- `attachments/**`

## What is excluded by default

- `auth.json`
- `installation_id`
- `logs_2.sqlite*`
- `process_manager/**`
- `shell_snapshots/**`
- `tmp/**`
- `.tmp/**`
- anything outside `~/.codex`

## Commands

- `codex-sync init`
- `codex-sync push`
- `codex-sync pull`
- `codex-sync sync`
- `codex-sync status`
- `codex-sync config --show`

Running `codex-sync` with no subcommand routes through `sync`.

## State and config

By default, `codex-sync` stores:

- `state.json` in the platform config directory under `codex-sync`
- `config.toml` in the same directory

Test-friendly environment overrides:

- `CODEX_SYNC_CODEX_DIR`: override the Codex root instead of `~/.codex`
- `CODEX_SYNC_CONFIG_DIR`: override the app config directory

## Examples

```bash
codex-sync init --local ~/codex-sync-repo
codex-sync status
codex-sync push -m "backup codex state"
codex-sync pull
codex-sync config --show
```

## Development

```bash
cargo test --verbose
cargo run -- --help
```
