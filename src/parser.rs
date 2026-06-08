use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::hash_map::DefaultHasher;
use std::fs::File;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CodexEvent {
    #[serde(rename = "type")]
    pub entry_type: String,
    #[serde(default)]
    pub payload: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone)]
pub struct CodexSession {
    pub session_id: String,
    pub entries: Vec<CodexEvent>,
    pub file_path: PathBuf,
}

impl CodexSession {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        let file = File::open(path)
            .with_context(|| format!("Failed to open session file: {}", path.display()))?;
        let reader = BufReader::new(file);

        let mut entries = Vec::new();
        for (idx, line) in reader.lines().enumerate() {
            let line = line.with_context(|| {
                format!("Failed to read line {} from {}", idx + 1, path.display())
            })?;
            if line.trim().is_empty() {
                continue;
            }
            let entry: CodexEvent = serde_json::from_str(&line).with_context(|| {
                format!(
                    "Failed to parse JSON on line {} in {}",
                    idx + 1,
                    path.display()
                )
            })?;
            entries.push(entry);
        }

        let session_id = entries
            .iter()
            .find_map(Self::extract_session_id_from_event)
            .or_else(|| {
                path.file_stem()
                    .and_then(|name| name.to_str())
                    .map(|s| s.to_string())
            })
            .context("Failed to determine session ID")?;

        Ok(Self {
            session_id,
            entries,
            file_path: path.to_path_buf(),
        })
    }

    pub fn write_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = File::create(path)
            .with_context(|| format!("Failed to create session file: {}", path.display()))?;
        for entry in &self.entries {
            let line = serde_json::to_string(entry).context("Failed to serialize session entry")?;
            writeln!(file, "{line}")?;
        }
        Ok(())
    }

    pub fn latest_timestamp(&self) -> Option<String> {
        self.entries
            .iter()
            .filter_map(Self::extract_timestamp_from_event)
            .max()
    }

    pub fn content_hash(&self) -> String {
        let mut hasher = DefaultHasher::new();
        for entry in &self.entries {
            if let Ok(json) = serde_json::to_string(entry) {
                json.hash(&mut hasher);
            }
        }
        format!("{:x}", hasher.finish())
    }

    pub fn project_root(&self) -> Option<String> {
        self.entries.iter().find_map(Self::extract_cwd_from_event)
    }

    pub fn cwd(&self) -> Option<String> {
        self.project_root()
    }

    fn extract_session_id_from_event(event: &CodexEvent) -> Option<String> {
        event
            .payload
            .get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                event
                    .extra
                    .get("session_id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }

    fn extract_timestamp_from_event(event: &CodexEvent) -> Option<String> {
        event
            .payload
            .get("timestamp")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                event
                    .extra
                    .get("timestamp")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }

    fn extract_cwd_from_event(event: &CodexEvent) -> Option<String> {
        event
            .payload
            .get("cwd")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                event
                    .extra
                    .get("cwd")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    }
}
