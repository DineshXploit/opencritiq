use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Web,
    Android,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeSource {
    DomAccessibility,
    AndroidAccessibility,
    VisualFallback,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Bounds {
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn is_valid(&self) -> bool {
        self.width > 0.0 && self.height > 0.0
    }

    pub fn intersects(&self, other: &Bounds) -> bool {
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }

    pub fn area(&self) -> f64 {
        (self.width.max(0.0)) * (self.height.max(0.0))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementState {
    pub visible: bool,
    pub enabled: bool,
    pub clickable: bool,
    pub focusable: bool,
    pub focused: bool,
    pub scrollable: bool,
    pub selected: bool,
    pub checked: bool,
    pub obscured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiNode {
    /// Stable cross-platform identifier within the active session.
    pub id: String,
    pub platform: Platform,
    #[serde(rename = "type")]
    pub node_type: String,
    pub role: String,
    pub name: String,
    pub text: String,
    pub parent_id: Option<String>,
    pub children: Vec<String>,
    pub bounds: Bounds,
    pub state: ElementState,
    /// Stable locator: CSS selector on Web, resource-id / xpath on Android.
    pub locator: Option<String>,
    /// Native tag name (Web) or class name (Android).
    pub native_class: Option<String>,
    /// Android contentDescription or Web aria-description.
    pub description: Option<String>,
    /// Input type if applicable (e.g., text, email, password, search).
    pub input_type: Option<String>,
    /// Non-sensitive current value. Sensitive values are always redacted.
    pub value: Option<String>,
    pub redacted: bool,
    /// Source of truth for this node (semantic vs visual fallback).
    pub source: NodeSource,
    /// Confidence score in [0.0, 1.0]. Semantic nodes are typically 1.0.
    pub confidence: f32,
    /// Computed CSS styles (Web) or layout/style traits (Android).
    pub styles: BTreeMap<String, String>,
    /// Extra platform-specific non-sensitive attributes.
    pub attributes: BTreeMap<String, String>,
    /// Version stamp incremented when node changes.
    pub version: u64,
    /// True if the node appears to host custom-rendered content (Canvas/OpenGL/WebView).
    pub custom_rendered: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiTreeSnapshot {
    pub session_id: String,
    pub platform: Platform,
    pub root_id: Option<String>,
    pub nodes: Vec<UiNode>,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub url_or_activity: Option<String>,
    pub loading: bool,
    pub accessibility_warning: Option<String>,
    pub captured_at: String,
    pub snapshot_id: u64,
}

impl UiTreeSnapshot {
    pub fn find_by_id(&self, id: &str) -> Option<&UiNode> {
        self.nodes.iter().find(|n| n.id == id)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeQuery {
    pub text_contains: Option<String>,
    pub role: Option<String>,
    pub name_contains: Option<String>,
    pub locator_contains: Option<String>,
    pub clickable_only: Option<bool>,
    pub visible_only: Option<bool>,
    pub max_results: Option<usize>,
}
