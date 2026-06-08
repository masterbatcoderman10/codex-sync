# codex-sync Implementation Plan

> **For Hermes:** Use subagent-driven-development skill to implement this plan task-by-task.

**Goal:** Build a Rust CLI named `codex-sync` that mirrors the structure, tech stack, and UX style of `claude-code-sync`, but targets local Codex state on macOS/Linux/Windows.

**Architecture:** Keep a single Rust CLI crate with `clap`/`anyhow`/`serde`/`inquire`/`colored` and a library-first module layout. Model Codex session files as JSONL event logs, discover syncable state under `~/.codex`, copy safe artifacts into a git-backed sync repo, and merge pulled sessions back into the local Codex tree using session-id-aware logic. Preserve forward compatibility by flattening unknown JSON fields and keep local tool metadata in a platform config directory.

**Tech Stack:** Rust 2021, Cargo, `clap`, `serde`, `serde_json`, `toml`, `anyhow`, `chrono`, `walkdir`, `colored`, `dirs`, `uuid`, `base64`, `inquire`, `log`, `env_logger`, `atty`, `tempfile`, `serial_test`, `rstest`.

---

## Research Findings

### Source repo: `claude-code-sync`
- Binary crate with Rust 2021 and Cargo.
- Main modules: `config`, `filter`, `parser`, `sync`, `merge`, `conflict`, `report`, `logger`, `onboarding`, `scm`, `history`, `undo`, `handlers`.
- UX conventions to mirror:
  - onboarding/init if state is missing
  - default `sync` command when no subcommand is given
  - `quiet` / `normal` / `verbose` output modes
  - colored section headers and progressive step output
  - CLI-backed git/hg instead of embedded SCM libraries
  - JSONL session parsing with `#[serde(flatten)]` for unknown fields
- Tests are heavily filesystem/integration driven with `tempfile`, `rstest`, `serial_test`.

### Live Codex local state findings
- Primary state root is `~/.codex`.
- High-value sync targets:
  - `~/.codex/sessions/**/*.jsonl`
  - `~/.codex/archived_sessions/*.jsonl`
  - `~/.codex/state_5.sqlite`
  - `~/.codex/config.toml`
  - optional: `~/.codex/history.jsonl`, `~/.codex/goals_1.sqlite`, `~/.codex/attachments/**`
- Must not sync:
  - `~/.codex/auth.json`
  - `~/.codex/installation_id`
  - `~/.codex/process_manager/**`
  - `~/.codex/shell_snapshots/**`
  - `~/.codex/logs_2.sqlite*`
  - Chromium/Electron state under `~/Library/Application Support/Codex/**`
- Codex projects are identified by absolute `cwd` paths in multiple places (`config.toml`, session JSONL, `state_5.sqlite`).
- `state_5.sqlite` table `threads` indexes rollout path, cwd, title, preview, git metadata, archive state, model, and timestamps.
- Session JSONL files are event logs with line types like `session_meta`, `event_msg`, `response_item`, and `turn_context`.

### Scope for first working repo
- Implement core sync for safe/high-value assets first.
- Mirror source repo structure closely, but keep advanced features intentionally smaller where needed.
- Ship working commands: `init`, `push`, `pull`, `sync`, `status`, `config`.
- Add `report` if conflict reporting is already straightforward during implementation.
- Defer `undo`, `history`, `remote`, and Mercurial support unless they become nearly free from the chosen structure.

---

## Task 1: Scaffold crate and metadata

**Objective:** Create the repo skeleton and crate metadata matching the source repo style.

**Files:**
- Create: `Cargo.toml`
- Create: `.gitignore`
- Create: `README.md`
- Create: `src/lib.rs`
- Create: `src/main.rs`
- Create: `.github/workflows/ci.yml`
- Create: `.github/workflows/release.yml`
- Create: `Dockerfile`

**Step 1: Write failing test**
- Add a small smoke test file `tests/test_cli_help.rs` that expects `cargo run -- --help` to mention `codex-sync`.

**Step 2: Run test to verify failure**
- Run: `cargo test test_cli_help -- --nocapture`
- Expected: FAIL because crate and binary do not exist yet.

**Step 3: Write minimal implementation**
- Add crate metadata with the same dependency set as the source repo.
- Add a minimal Clap binary that exposes the command surface and help text.
- Add workflow and Docker scaffolding adapted to `codex-sync` naming.

**Step 4: Run test to verify pass**
- Run: `cargo test test_cli_help -- --nocapture`
- Expected: PASS.

**Step 5: Commit**
- `git add Cargo.toml .gitignore README.md src/lib.rs src/main.rs .github/workflows/ci.yml .github/workflows/release.yml Dockerfile tests/test_cli_help.rs`
- `git commit -m "feat: scaffold codex-sync crate and CLI"`

### Task 2: Implement Codex path/config primitives

**Objective:** Add stable config-dir and Codex root path discovery.

**Files:**
- Create: `src/config.rs`
- Test: `tests/test_config_paths.rs`

**Step 1: Write failing test**
- Test platform config directory resolution and default Codex root path helpers.
- Test env override behavior for a custom Codex root used during tests.

**Step 2: Run test to verify failure**
- Run: `cargo test test_config_paths -- --nocapture`
- Expected: FAIL because helper functions do not exist.

**Step 3: Write minimal implementation**
- Add helpers for:
  - platform-native `codex-sync` config directory
  - local `state.json` path
  - default Codex root `~/.codex`
  - env override like `CODEX_SYNC_CODEX_DIR`

**Step 4: Run test to verify pass**
- Run: `cargo test test_config_paths -- --nocapture`

**Step 5: Commit**
- `git add src/config.rs tests/test_config_paths.rs`
- `git commit -m "feat: add config and path helpers"`

### Task 3: Implement parser for Codex session JSONL

**Objective:** Parse and rewrite Codex rollout files without losing unknown fields.

**Files:**
- Create: `src/parser.rs`
- Test: `tests/test_parser.rs`

**Step 1: Write failing test**
- Test parsing a multi-line rollout file with `session_meta`, `event_msg`, and `response_item` entries.
- Test session ID extraction from `session_meta.payload.id` and filename fallback.
- Test round-trip write/read preserving unknown fields.

**Step 2: Run test to verify failure**
- Run: `cargo test test_parser -- --nocapture`
- Expected: FAIL.

**Step 3: Write minimal implementation**
- Add event model with `entry_type` + generic `payload: Value` + flattened extras.
- Add `CodexSession` with `from_file`, `write_to_file`, `latest_timestamp`, `content_hash`, `project_root`/`cwd` extraction.

**Step 4: Run test to verify pass**
- Run: `cargo test test_parser -- --nocapture`

**Step 5: Commit**
- `git add src/parser.rs tests/test_parser.rs`
- `git commit -m "feat: add Codex session parser"`

### Task 4: Implement sync filtering and discovery

**Objective:** Discover syncable Codex assets and exclude sensitive or low-value artifacts.

**Files:**
- Create: `src/filter.rs`
- Create: `src/sync/discovery.rs`
- Test: `tests/test_discovery.rs`

**Step 1: Write failing test**
- Build a temp fake `~/.codex` tree.
- Verify discovery includes session JSONL, archived session JSONL, `state_5.sqlite`, `config.toml`.
- Verify discovery excludes `auth.json`, `installation_id`, `logs_2.sqlite`, `process_manager/**`, `shell_snapshots/**`.

**Step 2: Run test to verify failure**
- Run: `cargo test test_discovery -- --nocapture`

**Step 3: Write minimal implementation**
- Add filter config with include/exclude patterns and optional sync of `history.jsonl`, `goals_1.sqlite`, attachments.
- Add discovery logic returning typed asset manifests.

**Step 4: Run test to verify pass**
- Run: `cargo test test_discovery -- --nocapture`

**Step 5: Commit**
- `git add src/filter.rs src/sync/discovery.rs tests/test_discovery.rs`
- `git commit -m "feat: discover safe Codex sync assets"`

### Task 5: Implement sync state and repo initialization

**Objective:** Persist sync repo metadata and create/open the local sync repository.

**Files:**
- Create: `src/sync/state.rs`
- Create: `src/sync/init.rs`
- Test: `tests/test_init.rs`

**Step 1: Write failing test**
- Verify `init` stores a state file and creates a local git repo.
- Verify config-driven init can use a temp directory.

**Step 2: Run test to verify failure**
- Run: `cargo test test_init -- --nocapture`

**Step 3: Write minimal implementation**
- Add persisted state with repo path, remote flag, cloned flag, sync subdirectory, and selected asset toggles.
- Initialize git repo via shell commands to match source repo style.

**Step 4: Run test to verify pass**
- Run: `cargo test test_init -- --nocapture`

**Step 5: Commit**
- `git add src/sync/state.rs src/sync/init.rs tests/test_init.rs`
- `git commit -m "feat: add sync repo initialization"`

### Task 6: Implement push/sync/pull/status core

**Objective:** Make the repo actually usable for backup and restore.

**Files:**
- Create: `src/sync/mod.rs`
- Create: `src/sync/push.rs`
- Create: `src/sync/pull.rs`
- Create: `src/sync/status.rs`
- Test: `tests/test_sync_roundtrip.rs`

**Step 1: Write failing test**
- Simulate local Codex state and a sync repo.
- Verify `push` copies discovered assets to the repo, preserving relative layout.
- Verify `pull` restores repo files back into a fresh local Codex tree.
- Verify `sync` performs pull then push.

**Step 2: Run test to verify failure**
- Run: `cargo test test_sync_roundtrip -- --nocapture`

**Step 3: Write minimal implementation**
- Implement asset copy + hash comparison.
- Commit changes in the sync repo using git CLI.
- Add a simple conflict rule for session files: if same relative path differs, prefer the newer content by mtime/hash and report the replacement.
- Add status summary counting local vs repo assets.

**Step 4: Run test to verify pass**
- Run: `cargo test test_sync_roundtrip -- --nocapture`
- Run: `cargo test --verbose`

**Step 5: Commit**
- `git add src/sync/mod.rs src/sync/push.rs src/sync/pull.rs src/sync/status.rs tests/test_sync_roundtrip.rs`
- `git commit -m "feat: implement core Codex sync operations"`

### Task 7: Polish CLI UX and docs

**Objective:** Match the source repo’s ergonomics and make the repo understandable.

**Files:**
- Create: `src/logger.rs`
- Create: `src/onboarding.rs`
- Update: `src/main.rs`
- Update: `README.md`
- Optional: `src/report.rs`
- Test: `tests/test_cli_behavior.rs`

**Step 1: Write failing test**
- Test default no-subcommand behavior invokes `sync` command wiring.
- Test missing state routes users to init/onboarding guidance.
- Test `status` and `config --show` produce useful output.

**Step 2: Run test to verify failure**
- Run: `cargo test test_cli_behavior -- --nocapture`

**Step 3: Write minimal implementation**
- Add verbosity enum in `lib.rs`.
- Add logger initialization and human-friendly colored output.
- Add onboarding/config guidance and finish README with research-based exclusions.

**Step 4: Run test to verify pass**
- Run: `cargo test test_cli_behavior -- --nocapture`
- Run: `cargo test --verbose`

**Step 5: Commit**
- `git add src/logger.rs src/onboarding.rs src/main.rs README.md tests/test_cli_behavior.rs`
- `git commit -m "feat: polish codex-sync CLI and docs"`

---

## Review checklist
- [ ] Command names, layout, and dependency stack clearly mirror `claude-code-sync`
- [ ] No sensitive Codex auth or machine-specific secrets are synced by default
- [ ] Session parser round-trips unknown JSON fields
- [ ] Core sync works in temp-dir integration tests
- [ ] README documents what is and is not synced
- [ ] CI builds/tests the project with Cargo
- [ ] Local verification run completed on this machine
