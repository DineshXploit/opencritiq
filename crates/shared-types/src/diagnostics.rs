use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConsoleLogEntry {
    pub level: String,
    pub message: String,
    pub source: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkFailureEntry {
    pub url: String,
    pub status: Option<u16>,
    pub method: Option<String>,
    pub error_text: String,
    pub duration_ms: Option<f64>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PerfMetrics {
    pub dom_node_count: u64,
    pub transfer_size_bytes: Option<u64>,
    pub lcp_ms: Option<f64>,
    pub load_time_ms: Option<f64>,
    pub flags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A11yViolation {
    pub rule_id: String,
    pub severity: String,
    pub message: String,
    pub element_selector: Option<String>,
    pub component_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct A11yReport {
    pub violation_count: usize,
    pub violations: Vec<A11yViolation>,
    pub engine: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenshotDiffResult {
    pub identical: bool,
    pub baseline_len: usize,
    pub current_len: usize,
    pub size_delta_bytes: i64,
    pub changed_ratio_estimate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactUiNode {
    pub id: String,
    pub role: String,
    pub name: String,
    pub locator: Option<String>,
    pub clickable: bool,
    pub visible: bool,
    pub component: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompactUiTree {
    pub session_id: String,
    pub url_or_activity: Option<String>,
    pub total_nodes: usize,
    pub included_nodes: usize,
    pub nodes: Vec<CompactUiNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementFingerprint {
    pub role: String,
    pub name: String,
    pub locator: Option<String>,
    pub parent_role: Option<String>,
    pub text_snippet: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FindingSeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditFinding {
    pub id: String,
    pub severity: FindingSeverity,
    pub route: String,
    pub category: String,
    pub evidence: String,
    pub suspected_file: Option<String>,
    pub fix_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditReport {
    pub target_url: String,
    pub routes_checked: Vec<String>,
    pub findings: Vec<AuditFinding>,
    pub generated_at: String,
}
