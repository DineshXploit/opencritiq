use async_trait::async_trait;
use chrono::Utc;
use inspector::compact_for_agent;
use opencritiq_core::SessionManager;
use serde::{Deserialize, Serialize};
use shared_types::{ActionKind, ActionRequest, CompactUiTree, OcResult, OpenCritiqError};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoopConfig {
    pub max_steps: usize,
    pub stuck_threshold: usize,
    pub dry_run: bool,
}

impl Default for LoopConfig {
    fn default() -> Self {
        Self {
            max_steps: 12,
            stuck_threshold: 3,
            dry_run: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "decision", rename_all = "snake_case")]
pub enum AgentDecision {
    Act {
        action: ActionKind,
        element_id: Option<String>,
        text: Option<String>,
        key: Option<String>,
        reasoning: String,
    },
    Done {
        summary: String,
    },
    NeedConfirmation {
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedStep {
    pub step: usize,
    pub decision: AgentDecision,
    pub state_changed: Option<bool>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LoopRunReport {
    pub goal: String,
    pub session_id: String,
    pub finished: bool,
    pub stop_reason: String,
    pub steps: Vec<RecordedStep>,
}

#[async_trait]
pub trait AgentPlanner: Send + Sync {
    async fn decide(
        &self,
        goal: &str,
        tree: &CompactUiTree,
        history: &[RecordedStep],
    ) -> OcResult<AgentDecision>;
}

/// OpenAI-compatible / Ollama local LLM planner (e.g. http://127.0.0.1:11434/v1/chat/completions).
pub struct OpenAiCompatiblePlanner {
    endpoint: String,
    model: String,
    api_key: Option<String>,
    http: reqwest::Client,
}

impl OpenAiCompatiblePlanner {
    pub fn new(
        endpoint: impl Into<String>,
        model: impl Into<String>,
        api_key: Option<String>,
    ) -> Self {
        Self {
            endpoint: endpoint.into(),
            model: model.into(),
            api_key,
            http: reqwest::Client::new(),
        }
    }
}

#[async_trait]
impl AgentPlanner for OpenAiCompatiblePlanner {
    async fn decide(
        &self,
        goal: &str,
        tree: &CompactUiTree,
        history: &[RecordedStep],
    ) -> OcResult<AgentDecision> {
        let system = r#"You are OpenCritiq's autonomous UI agent. Return ONLY valid JSON matching one of:
- {"decision":"act","action":"click|tap|type_text|scroll|swipe|hover|press_key|back","element_id":"<id from tree>","text":null,"key":null,"reasoning":"short reason"}
- {"decision":"done","summary":"what was achieved"}
- {"decision":"need_confirmation","reason":"why human approval is required"}
Never invent element_id values not present in the provided tree."#;
        let user = serde_json::json!({
            "goal": goal,
            "tree": tree,
            "historyCount": history.len(),
            "lastSteps": history.iter().rev().take(4).collect::<Vec<_>>()
        })
        .to_string();

        let mut req = self.http.post(&self.endpoint).json(&serde_json::json!({
            "model": self.model,
            "response_format": { "type": "json_object" },
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        }));
        if let Some(ref key) = self.api_key {
            req = req.bearer_auth(key);
        }

        let resp = req.send().await.map_err(|e| {
            OpenCritiqError::ConnectionLost(format!("Planner LLM unreachable: {}", e))
        })?;
        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(OpenCritiqError::Adapter(format!(
                "Planner HTTP {}: {}",
                status, text
            )));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| OpenCritiqError::Adapter(format!("Invalid LLM JSON: {}", e)))?;
        let raw_content = body
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| OpenCritiqError::Adapter("LLM returned no message content".into()))?;
        let cleaned = raw_content
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```")
            .trim();
        serde_json::from_str(cleaned)
            .map_err(|e| OpenCritiqError::Adapter(format!("Failed to parse AgentDecision: {}", e)))
    }
}

pub async fn run_autonomous_loop(
    manager: &SessionManager,
    session_id: &str,
    goal: &str,
    planner: &dyn AgentPlanner,
    cfg: LoopConfig,
) -> OcResult<LoopRunReport> {
    let mut steps = Vec::new();
    let mut unchanged_streak = 0usize;

    for idx in 1..=cfg.max_steps {
        let snapshot = manager.get_ui_tree(session_id).await?;
        let compact = compact_for_agent(&snapshot, 120);
        let decision = planner.decide(goal, &compact, &steps).await?;

        match decision.clone() {
            AgentDecision::Done { summary } => {
                steps.push(RecordedStep {
                    step: idx,
                    decision,
                    state_changed: None,
                    timestamp: Utc::now().to_rfc3339(),
                });
                return Ok(LoopRunReport {
                    goal: goal.into(),
                    session_id: session_id.into(),
                    finished: true,
                    stop_reason: summary,
                    steps,
                });
            }
            AgentDecision::NeedConfirmation { reason } => {
                steps.push(RecordedStep {
                    step: idx,
                    decision,
                    state_changed: None,
                    timestamp: Utc::now().to_rfc3339(),
                });
                return Ok(LoopRunReport {
                    goal: goal.into(),
                    session_id: session_id.into(),
                    finished: false,
                    stop_reason: format!("Paused for confirmation: {}", reason),
                    steps,
                });
            }
            AgentDecision::Act {
                action,
                element_id,
                text,
                key,
                reasoning: _,
            } => {
                if cfg.dry_run {
                    steps.push(RecordedStep {
                        step: idx,
                        decision,
                        state_changed: None,
                        timestamp: Utc::now().to_rfc3339(),
                    });
                    continue;
                }
                let res = manager
                    .perform_action(&ActionRequest {
                        session_id: session_id.into(),
                        action,
                        element_id,
                        x: None,
                        y: None,
                        end_x: None,
                        end_y: None,
                        delta_x: None,
                        delta_y: None,
                        text,
                        key,
                        url_or_package: None,
                        duration_ms: None,
                        timeout_ms: None,
                        confirmed: Some(false),
                    })
                    .await?;
                if res.state_changed {
                    unchanged_streak = 0;
                } else {
                    unchanged_streak += 1;
                }
                steps.push(RecordedStep {
                    step: idx,
                    decision,
                    state_changed: Some(res.state_changed),
                    timestamp: Utc::now().to_rfc3339(),
                });
                if unchanged_streak >= cfg.stuck_threshold {
                    return Ok(LoopRunReport {
                        goal: goal.into(),
                        session_id: session_id.into(),
                        finished: false,
                        stop_reason: format!(
                            "Stopped: no UI change for {} consecutive steps",
                            unchanged_streak
                        ),
                        steps,
                    });
                }
            }
        }
    }

    Ok(LoopRunReport {
        goal: goal.into(),
        session_id: session_id.into(),
        finished: false,
        stop_reason: format!("Reached max_steps ({})", cfg.max_steps),
        steps,
    })
}

/// Built-in zero-LLM rule-based planner fallback (works without API key or Ollama).
pub struct HeuristicPlanner;

#[async_trait]
impl AgentPlanner for HeuristicPlanner {
    async fn decide(
        &self,
        goal: &str,
        tree: &CompactUiTree,
        history: &[RecordedStep],
    ) -> OcResult<AgentDecision> {
        let goal_l = goal.to_lowercase();
        if history.len() >= 3 {
            return Ok(AgentDecision::Done {
                summary: format!(
                    "Heuristic exploration completed ({} steps, {} visible nodes).",
                    history.len(),
                    tree.included_nodes
                ),
            });
        }
        if let Some(target) = tree
            .nodes
            .iter()
            .find(|n| n.clickable && !n.name.is_empty() && goal_l.contains(&n.name.to_lowercase()))
        {
            return Ok(AgentDecision::Act {
                action: ActionKind::Click,
                element_id: Some(target.id.clone()),
                text: None,
                key: None,
                reasoning: format!("Matched clickable element '{}' from goal", target.name),
            });
        }
        Ok(AgentDecision::Done {
            summary: format!("Inspected {} visible/interactive elements (no exact clickable match found for heuristic click).", tree.included_nodes),
        })
    }
}
