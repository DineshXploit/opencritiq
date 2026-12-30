use crate::node::{Bounds, Platform};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimationRecord {
    pub id: String,
    pub platform: Platform,
    pub element_id: Option<String>,
    pub animation_type: String,
    pub property: String,
    pub duration_ms: Option<f64>,
    pub delay_ms: Option<f64>,
    pub easing: Option<String>,
    pub play_state: String,
    pub start_bounds: Option<Bounds>,
    pub end_bounds: Option<Bounds>,
    pub opacity_change: Option<(f64, f64)>,
    pub detected_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimationState {
    pub session_id: String,
    pub active_count: usize,
    pub animations: Vec<AnimationRecord>,
    pub captured_at: String,
}
