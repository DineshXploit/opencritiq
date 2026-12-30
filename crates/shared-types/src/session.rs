use crate::node::Platform;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    Connecting,
    Connected,
    Loading,
    Disconnected,
    Error,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionPermissions {
    pub allow_navigation: bool,
    pub allow_interaction: bool,
    pub allow_text_input: bool,
    pub allow_destructive_actions: bool,
    pub require_confirmation_for_sensitive: bool,
}

impl Default for SessionPermissions {
    fn default() -> Self {
        Self {
            allow_navigation: true,
            allow_interaction: true,
            allow_text_input: true,
            allow_destructive_actions: false,
            require_confirmation_for_sensitive: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub label: String,
    pub platform: Platform,
    pub status: SessionStatus,
    pub target: Option<String>,
    pub title: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub permissions: SessionPermissions,
    pub is_mock: bool,
    pub metadata: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectSessionRequest {
    pub platform: Platform,
    pub label: Option<String>,
    /// URL to open (Web) or package name (Android).
    pub target: Option<String>,
    /// Existing CDP WebSocket / HTTP endpoint (Web) or device serial (Android).
    pub endpoint: Option<String>,
    /// Headless flag for launched Chromium sessions.
    pub headless: Option<bool>,
    /// Use mock adapter (explicitly flagged, intended for tests/CI/demos).
    pub use_mock: Option<bool>,
    pub permissions: Option<SessionPermissions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub serial: String,
    pub state: String,
    pub model: Option<String>,
    pub manufacturer: Option<String>,
    pub android_version: Option<String>,
    pub sdk_level: Option<u32>,
    pub screen_width: Option<u32>,
    pub screen_height: Option<u32>,
    pub is_emulator: bool,
    pub current_package: Option<String>,
    pub current_activity: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyStatus {
    pub name: String,
    pub installed: bool,
    pub version: Option<String>,
    pub path: Option<String>,
    pub guidance: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveFrame {
    pub session_id: String,
    pub platform: Platform,
    pub mime_type: String,
    /// Base64 encoded PNG or JPEG frame.
    pub data_base64: String,
    pub width: u32,
    pub height: u32,
    pub captured_at: String,
}
