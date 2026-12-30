use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityPolicy {
    pub localhost_only: bool,
    pub redact_sensitive_values: bool,
    pub confirm_destructive_actions: bool,
    pub blocked_url_schemes: Vec<String>,
    pub max_text_input_len: usize,
}

impl Default for SecurityPolicy {
    fn default() -> Self {
        Self {
            localhost_only: true,
            redact_sensitive_values: true,
            confirm_destructive_actions: true,
            blocked_url_schemes: vec![
                "javascript:".to_string(),
                "file://".to_string(),
                "chrome://".to_string(),
            ],
            max_text_input_len: 10_000,
        }
    }
}
