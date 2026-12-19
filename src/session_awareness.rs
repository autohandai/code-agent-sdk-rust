use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Result, TokenUsageStatus, ENV_AUTOHAND_HOME};

/// Staleness threshold (milliseconds) for `~/.autohand/active-agents/*.json`.
pub const ACTIVE_AGENT_STALE_THRESHOLD_MS: u64 = 15_000;
/// Expected CLI heartbeat cadence (milliseconds) for active-agent registry updates.
pub const ACTIVE_AGENT_HEARTBEAT_MS: u64 = 5_000;

/// Peer communication advertisement published in the active-agent registry.
pub type PeerAdvertisement = serde_json::Map<String, Value>;

/// Peer or shared-resource coordination event emitted by CLI-3.
pub type PeerEvent = serde_json::Map<String, Value>;

/// Mode in which an active CLI-3 agent session is executing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ActiveAgentMode {
    Interactive,
    Command,
    Rpc,
    Acp,
    Teammate,
}

/// Git HEAD reference published by an active CLI-3 agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveAgentHeadRef {
    pub branch: Option<String>,
    pub sha: String,
}

/// Live activity, file claims, and repository head reported by an active agent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveAgentActivity {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active_tool: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_ref: Option<ActiveAgentHeadRef>,
}

/// Versioned record published by CLI-3 under `~/.autohand/active-agents/`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveAgentRecord {
    pub version: u32,
    pub pid: u32,
    pub session_id: String,
    pub workspace_root: String,
    pub project_name: String,
    pub provider: String,
    pub model: String,
    pub mode: ActiveAgentMode,
    pub status: String,
    pub started_at: String,
    pub updated_at: String,
    pub message_count: u64,
    pub context_percent: f64,
    pub tokens_used: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tokens_usage_status: Option<TokenUsageStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_tokens_used: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<ActiveAgentActivity>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub communication: Option<PeerAdvertisement>,
}

/// Resolves the CLI-3 active-agents directory (`$AUTOHAND_HOME/active-agents` or `~/.autohand/active-agents`).
pub fn active_agents_directory() -> Option<PathBuf> {
    if let Ok(home) = std::env::var(ENV_AUTOHAND_HOME) {
        let trimmed = home.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed).join("active-agents"));
        }
    }
    let user_home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    Some(
        PathBuf::from(user_home)
            .join(".autohand")
            .join("active-agents"),
    )
}

/// Reads active-agent JSON records from `dir`, ignoring missing directories and unreadable entries.
pub fn read_active_agents_from(dir: &Path) -> Result<Vec<ActiveAgentRecord>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    let mut records = Vec::new();
    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if let Ok(record) = serde_json::from_slice::<ActiveAgentRecord>(&bytes) {
            if !record.session_id.is_empty() && !record.workspace_root.is_empty() {
                records.push(record);
            }
        }
    }
    Ok(records)
}
