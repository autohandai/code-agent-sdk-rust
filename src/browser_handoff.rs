use serde::{Deserialize, Serialize};

/// Optional browser-extension routing used when creating a handoff.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserHandoffCreateParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub install_url: Option<String>,
}

/// Browser handoff metadata returned by the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserHandoffCreateResult {
    pub token: String,
    pub session_id: String,
    pub workspace_root: String,
    pub created_at: String,
    pub expires_at: String,
    pub url: String,
}

/// Token used to attach a browser handoff.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowserHandoffAttachParams {
    pub token: String,
}

/// Result of attaching a browser handoff to its persisted session.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserHandoffAttachResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_root: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_count: Option<u64>,
}

/// Browser extension capability negotiation parameters for `autohand.browserCapabilities.set`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserCapabilitiesParams {
    pub protocol_version: u32,
    pub extension_version: String,
    pub tools: Vec<String>,
}

impl BrowserCapabilitiesParams {
    pub(crate) fn validate(&self) -> Result<(), &'static str> {
        if self.protocol_version == 0 {
            return Err("browser capabilities protocol_version must be positive");
        }
        if self.extension_version.trim().is_empty() {
            return Err("browser capabilities extension_version is required");
        }
        Ok(())
    }
}

/// Negotiated browser extension capabilities returned by CLI-3.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserCapabilitiesResult {
    pub enabled: bool,
    pub protocol_version: u32,
    pub tools: Vec<String>,
}
