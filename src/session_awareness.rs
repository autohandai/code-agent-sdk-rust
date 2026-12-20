use std::{
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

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

impl ActiveAgentRecord {
    /// Parses `updated_at` (RFC-3339) into Unix epoch milliseconds.
    pub fn updated_at_unix_ms(&self) -> Option<u64> {
        parse_rfc3339_unix_ms(&self.updated_at)
    }

    /// Reports whether `updated_at` exceeds [`ACTIVE_AGENT_STALE_THRESHOLD_MS`] relative to `now_unix_ms`.
    pub fn is_stale_at(&self, now_unix_ms: u64) -> bool {
        match self.updated_at_unix_ms() {
            Some(updated_ms) => {
                now_unix_ms.saturating_sub(updated_ms) > ACTIVE_AGENT_STALE_THRESHOLD_MS
            }
            None => false,
        }
    }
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

/// Reads non-stale active-agent JSON records from `dir` relative to `now_unix_ms`
/// using [`ACTIVE_AGENT_STALE_THRESHOLD_MS`].
pub fn read_active_agents_at(dir: &Path, now_unix_ms: u64) -> Result<Vec<ActiveAgentRecord>> {
    let mut records = read_active_agents_from(dir)?;
    records.retain(|record| !record.is_stale_at(now_unix_ms));
    Ok(records)
}

/// Reads non-stale active-agent JSON records from [`active_agents_directory`] relative to [`SystemTime::now`].
pub fn read_active_agents() -> Result<Vec<ActiveAgentRecord>> {
    let Some(dir) = active_agents_directory() else {
        return Ok(Vec::new());
    };
    let now_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| u64::try_from(duration.as_millis()).unwrap_or(u64::MAX))
        .unwrap_or(0);
    read_active_agents_at(&dir, now_unix_ms)
}

fn parse_ascii_digits(bytes: &[u8]) -> Option<u32> {
    let mut acc = 0u32;
    for &b in bytes {
        if !b.is_ascii_digit() {
            return None;
        }
        acc = acc.checked_mul(10)?.checked_add(u32::from(b - b'0'))?;
    }
    Some(acc)
}

fn is_leap_year(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

fn days_in_month(year: i64, month: u32) -> Option<u32> {
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => return None,
    };
    Some(days)
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let doe_days = i64::try_from(doe).unwrap_or(0);
    era * 146_097 + doe_days - 719_468
}

fn parse_rfc3339_unix_ms(value: &str) -> Option<u64> {
    let bytes = value.trim().as_bytes();
    if bytes.len() < 20 {
        return None;
    }
    if bytes[4] != b'-'
        || bytes[7] != b'-'
        || !matches!(bytes[10], b'T' | b't' | b' ')
        || bytes[13] != b':'
        || bytes[16] != b':'
    {
        return None;
    }

    let year = i64::from(parse_ascii_digits(&bytes[0..4])?);
    let month = parse_ascii_digits(&bytes[5..7])?;
    let day = parse_ascii_digits(&bytes[8..10])?;
    let max_day = days_in_month(year, month)?;
    if day == 0 || day > max_day {
        return None;
    }

    let hour = parse_ascii_digits(&bytes[11..13])?;
    let minute = parse_ascii_digits(&bytes[14..16])?;
    let second = parse_ascii_digits(&bytes[17..19])?;
    if hour > 23 || minute > 59 || second > 60 {
        return None;
    }

    let mut idx = 19;
    let mut millis = 0i64;
    if bytes.get(idx) == Some(&b'.') {
        idx += 1;
        let frac_start = idx;
        while idx < bytes.len() && bytes[idx].is_ascii_digit() {
            idx += 1;
        }
        if idx == frac_start {
            return None;
        }
        let frac = &bytes[frac_start..idx];
        let d0 = i64::from(frac[0] - b'0');
        let d1 = frac.get(1).map_or(0, |b| i64::from(b - b'0'));
        let d2 = frac.get(2).map_or(0, |b| i64::from(b - b'0'));
        millis = d0 * 100 + d1 * 10 + d2;
    }

    let tz = bytes.get(idx..)?;
    let offset_secs = match tz {
        [b'Z' | b'z'] => 0i64,
        [sign @ (b'+' | b'-'), h1, h2, b':', m1, m2] => {
            let tz_hour = parse_ascii_digits(&[*h1, *h2])?;
            let tz_min = parse_ascii_digits(&[*m1, *m2])?;
            if tz_hour > 23 || tz_min > 59 {
                return None;
            }
            let total = i64::from(tz_hour) * 3_600 + i64::from(tz_min) * 60;
            if *sign == b'-' {
                -total
            } else {
                total
            }
        }
        [sign @ (b'+' | b'-'), h1, h2, m1, m2] => {
            let tz_hour = parse_ascii_digits(&[*h1, *h2])?;
            let tz_min = parse_ascii_digits(&[*m1, *m2])?;
            if tz_hour > 23 || tz_min > 59 {
                return None;
            }
            let total = i64::from(tz_hour) * 3_600 + i64::from(tz_min) * 60;
            if *sign == b'-' {
                -total
            } else {
                total
            }
        }
        _ => return None,
    };

    let days = days_from_civil(year, month, day);
    let local_secs = days
        .checked_mul(86_400)?
        .checked_add(i64::from(hour) * 3_600)?
        .checked_add(i64::from(minute) * 60)?
        .checked_add(i64::from(second.min(59)))?;
    let utc_secs = local_secs.checked_sub(offset_secs)?;
    let unix_ms = utc_secs.checked_mul(1_000)?.checked_add(millis)?;
    u64::try_from(unix_ms).ok()
}
