use anyhow::{anyhow, Result};

pub fn missing_state_error() -> anyhow::Error {
    anyhow!(
        "codex-sync is not initialized. Run 'codex-sync init --local <path>' first, or use 'codex-sync init' to create the default repo."
    )
}

pub fn ensure_initialized<T>(result: Result<T>) -> Result<T> {
    result.map_err(|err| {
        if err.to_string().contains("Sync not initialized") {
            missing_state_error()
        } else {
            err
        }
    })
}
