use serde_json::json;
use shared_types::{OcResult, OpenCritiqError};

/// Lightweight REST client for an optional external Appium UiAutomator2 server.
pub struct AppiumClient {
    base_url: String,
    http: reqwest::Client,
    session_id: Option<String>,
}

impl AppiumClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
            session_id: None,
        }
    }

    pub async fn create_session(
        &mut self,
        serial: &str,
        app_package: Option<&str>,
    ) -> OcResult<String> {
        let mut caps = serde_json::Map::new();
        caps.insert("platformName".into(), json!("Android"));
        caps.insert("appium:automationName".into(), json!("UiAutomator2"));
        caps.insert("appium:udid".into(), json!(serial));
        if let Some(pkg) = app_package {
            caps.insert("appium:appPackage".into(), json!(pkg));
        }

        let resp = self
            .http
            .post(format!("{}/session", self.base_url))
            .json(&json!({ "capabilities": { "alwaysMatch": caps } }))
            .send()
            .await
            .map_err(|e| OpenCritiqError::ConnectionLost(format!("Appium unreachable: {}", e)))?;

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| OpenCritiqError::Adapter(format!("Invalid Appium response: {}", e)))?;

        let sid = body
            .pointer("/value/sessionId")
            .and_then(|v| v.as_str())
            .ok_or_else(|| OpenCritiqError::Adapter("Appium did not return a sessionId".into()))?
            .to_string();
        self.session_id = Some(sid.clone());
        Ok(sid)
    }

    pub async fn page_source(&self) -> OcResult<String> {
        let sid = self
            .session_id
            .as_deref()
            .ok_or_else(|| OpenCritiqError::SessionNotFound("No Appium session active".into()))?;
        let resp = self
            .http
            .get(format!("{}/session/{}/source", self.base_url, sid))
            .send()
            .await
            .map_err(|e| OpenCritiqError::Adapter(e.to_string()))?;
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| OpenCritiqError::Adapter(e.to_string()))?;
        body.get("value")
            .and_then(|v| v.as_str())
            .map(Into::into)
            .ok_or_else(|| OpenCritiqError::Adapter("Empty Appium page source".into()))
    }
}
