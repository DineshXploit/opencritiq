use chrono::Utc;
use serde::{Deserialize, Serialize};
use shared_types::{AgentEvent, AnimationState, SessionInfo, UiTreeSnapshot};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InspectionReport {
    pub schema_version: String,
    pub generated_at: String,
    pub session: SessionInfo,
    pub snapshot: UiTreeSnapshot,
    pub animations: Option<AnimationState>,
    pub events: Vec<AgentEvent>,
}

impl InspectionReport {
    pub fn build(
        session: SessionInfo,
        snapshot: UiTreeSnapshot,
        animations: Option<AnimationState>,
        events: Vec<AgentEvent>,
    ) -> Self {
        Self {
            schema_version: "1.0.0".into(),
            generated_at: Utc::now().to_rfc3339(),
            session,
            snapshot,
            animations,
            events,
        }
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}
