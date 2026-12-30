use serde::{Deserialize, Serialize};
use shared_types::SecurityPolicy;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub chromium_path: Option<String>,
    pub adb_path: Option<String>,
    pub scrcpy_path: Option<String>,
    pub appium_url: String,
    pub mcp_http_port: u16,
    pub mcp_http_enabled: bool,
    pub default_action_timeout_ms: u64,
    pub security: SecurityPolicy,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            chromium_path: None,
            adb_path: None,
            scrcpy_path: None,
            appium_url: "http://127.0.0.1:4723".into(),
            mcp_http_port: 7331,
            mcp_http_enabled: true,
            default_action_timeout_ms: 10_000,
            security: SecurityPolicy::default(),
        }
    }
}

impl AppConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("opencritiq").join("config.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        match std::fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let Some(path) = Self::config_path() else {
            return Ok(());
        };
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)
    }
}
