use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionKind {
    Click,
    DoubleClick,
    Hover,
    MouseMove,
    Tap,
    DoubleTap,
    LongPress,
    TypeText,
    PressKey,
    Scroll,
    Swipe,
    DragAndDrop,
    Focus,
    Back,
    Navigate,
    LaunchApp,
    SwitchApp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionRequest {
    pub session_id: String,
    pub action: ActionKind,
    pub element_id: Option<String>,
    pub x: Option<f64>,
    pub y: Option<f64>,
    pub end_x: Option<f64>,
    pub end_y: Option<f64>,
    pub delta_x: Option<f64>,
    pub delta_y: Option<f64>,
    pub text: Option<String>,
    pub key: Option<String>,
    pub url_or_package: Option<String>,
    pub duration_ms: Option<u64>,
    pub timeout_ms: Option<u64>,
    pub confirmed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub success: bool,
    pub action: String,
    pub element_id: Option<String>,
    pub message: String,
    pub state_changed: bool,
    pub elapsed_ms: u64,
    pub changed_node_ids: Vec<String>,
    pub verification_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StateDiff {
    pub from_snapshot_id: u64,
    pub to_snapshot_id: u64,
    pub added_ids: Vec<String>,
    pub removed_ids: Vec<String>,
    pub modified_ids: Vec<String>,
    pub summary: String,
}
