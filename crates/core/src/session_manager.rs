use crate::adapter::PlatformAdapter;
use crate::mock_adapter::MockPlatformAdapter;
use crate::report::InspectionReport;
use chrono::Utc;
use event_stream::EventBus;
use inspector::{diff_snapshots, filter_nodes, sanitize_node};
use interaction::validate_action_request;
use shared_types::{
    ActionRequest, ActionResult, AnimationState, ConnectSessionRequest, DeviceInfo, EventCategory,
    EventSeverity, LiveFrame, NodeQuery, OcResult, OpenCritiqError, SessionInfo,
    SessionPermissions, SessionStatus, UiNode, UiTreeSnapshot,
};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;
use uuid::Uuid;
use visual_engine::observe_snapshot_transitions;

struct SessionEntry {
    info: SessionInfo,
    adapter: Arc<dyn PlatformAdapter>,
    last_snapshot: Option<UiTreeSnapshot>,
}

#[derive(Clone)]
pub struct SessionManager {
    sessions: Arc<RwLock<HashMap<String, SessionEntry>>>,
    events: EventBus,
}

impl SessionManager {
    pub fn new(events: EventBus) -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            events,
        }
    }

    pub fn events(&self) -> &EventBus {
        &self.events
    }

    pub fn new_session_id() -> String {
        format!("sess_{}", Uuid::new_v4().simple())
    }

    pub async fn register_session_with_id(
        &self,
        id: String,
        req: &ConnectSessionRequest,
        adapter: Arc<dyn PlatformAdapter>,
        is_mock: bool,
    ) -> SessionInfo {
        let now = Utc::now().to_rfc3339();
        let label = req.label.clone().unwrap_or_else(|| {
            format!("{:?}{}", req.platform, if is_mock { " (Mock)" } else { "" })
        });
        let info = SessionInfo {
            id: id.clone(),
            label,
            platform: req.platform,
            status: SessionStatus::Connected,
            target: req.target.clone(),
            title: None,
            created_at: now.clone(),
            updated_at: now,
            permissions: req.permissions.clone().unwrap_or_default(),
            is_mock,
            metadata: BTreeMap::new(),
        };

        self.sessions.write().await.insert(
            id.clone(),
            SessionEntry {
                info: info.clone(),
                adapter,
                last_snapshot: None,
            },
        );

        self.events.emit(
            Some(id),
            EventCategory::Session,
            EventSeverity::Info,
            "session_connected",
            format!(
                "Connected {} session{}",
                format!("{:?}", info.platform),
                if is_mock { " [MOCK]" } else { "" }
            ),
            None,
        );
        info
    }

    pub async fn register_session(
        &self,
        req: &ConnectSessionRequest,
        adapter: Arc<dyn PlatformAdapter>,
        is_mock: bool,
    ) -> SessionInfo {
        let id = Self::new_session_id();
        self.register_session_with_id(id, req, adapter, is_mock)
            .await
    }

    pub async fn connect_mock(&self, req: &ConnectSessionRequest) -> SessionInfo {
        let id = Self::new_session_id();
        let adapter = Arc::new(MockPlatformAdapter::new(
            id.clone(),
            req.platform,
            req.target.clone(),
        ));
        self.register_session_with_id(id, req, adapter, true).await
    }

    pub async fn list_sessions(&self) -> Vec<SessionInfo> {
        self.sessions
            .read()
            .await
            .values()
            .map(|e| e.info.clone())
            .collect()
    }

    pub async fn get_session(&self, session_id: &str) -> OcResult<SessionInfo> {
        self.sessions
            .read()
            .await
            .get(session_id)
            .map(|e| e.info.clone())
            .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))
    }

    pub async fn close_session(&self, session_id: &str) -> OcResult<()> {
        let entry = self
            .sessions
            .write()
            .await
            .remove(session_id)
            .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?;
        let _ = entry.adapter.close().await;
        self.events.emit(
            Some(session_id.into()),
            EventCategory::Session,
            EventSeverity::Info,
            "session_closed",
            "Session closed and cleaned up",
            None,
        );
        Ok(())
    }

    pub async fn navigate(&self, session_id: &str, url: &str) -> OcResult<()> {
        let (adapter, perms) = {
            let guard = self.sessions.read().await;
            let entry = guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?;
            (entry.adapter.clone(), entry.info.permissions.clone())
        };
        if !perms.allow_navigation {
            return Err(OpenCritiqError::PermissionDenied(
                "Navigation disabled".into(),
            ));
        }
        adapter.navigate(url).await?;
        if let Some(entry) = self.sessions.write().await.get_mut(session_id) {
            entry.info.target = Some(url.to_string());
            entry.last_snapshot = None;
            entry.info.updated_at = Utc::now().to_rfc3339();
        }
        self.events.emit(
            Some(session_id.into()),
            EventCategory::Navigation,
            EventSeverity::Info,
            "navigated",
            format!("Navigated to {}", url),
            None,
        );
        Ok(())
    }

    pub async fn get_ui_tree(&self, session_id: &str) -> OcResult<UiTreeSnapshot> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };

        let mut snapshot = adapter.get_ui_tree().await?;
        snapshot.session_id = session_id.to_string();
        for node in &mut snapshot.nodes {
            sanitize_node(node);
        }

        let mut diff_summary = None;
        if let Some(entry) = self.sessions.write().await.get_mut(session_id) {
            if let Some(ref prev) = entry.last_snapshot {
                let d = diff_snapshots(prev, &snapshot);
                if !d.added_ids.is_empty()
                    || !d.removed_ids.is_empty()
                    || !d.modified_ids.is_empty()
                {
                    diff_summary = Some(d.summary);
                }
            }
            entry.last_snapshot = Some(snapshot.clone());
            entry.info.updated_at = Utc::now().to_rfc3339();
        }

        if let Some(summary) = diff_summary {
            self.events.emit(
                Some(session_id.into()),
                EventCategory::Inspection,
                EventSeverity::Info,
                "ui_tree_changed",
                summary,
                None,
            );
        }

        Ok(snapshot)
    }

    pub async fn inspect_element(&self, session_id: &str, element_id: &str) -> OcResult<UiNode> {
        let snapshot = self.get_ui_tree(session_id).await?;
        snapshot
            .find_by_id(element_id)
            .cloned()
            .ok_or_else(|| OpenCritiqError::ElementNotFound(element_id.into()))
    }

    pub async fn find_elements(
        &self,
        session_id: &str,
        query: &NodeQuery,
    ) -> OcResult<Vec<UiNode>> {
        let cached = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .last_snapshot
                .clone()
        };
        let snapshot = match cached {
            Some(s) => s,
            None => self.get_ui_tree(session_id).await?,
        };
        Ok(filter_nodes(&snapshot, query))
    }

    pub async fn get_live_frame(&self, session_id: &str) -> OcResult<LiveFrame> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.get_live_frame().await
    }

    pub async fn highlight_element(&self, session_id: &str, element_id: &str) -> OcResult<()> {
        let (adapter, bounds) = {
            let snapshot = self.get_ui_tree(session_id).await?;
            let node = snapshot
                .find_by_id(element_id)
                .ok_or_else(|| OpenCritiqError::ElementNotFound(element_id.into()))?;
            let guard = self.sessions.read().await;
            let entry = guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?;
            (entry.adapter.clone(), node.bounds)
        };
        adapter.highlight_element(element_id, bounds).await?;
        self.events.emit(
            Some(session_id.into()),
            EventCategory::Inspection,
            EventSeverity::Debug,
            "element_highlighted",
            format!("Highlighted {}", element_id),
            None,
        );
        Ok(())
    }

    pub async fn perform_action(&self, req: &ActionRequest) -> OcResult<ActionResult> {
        let started = Instant::now();
        let (adapter, perms, before_snapshot) = {
            let guard = self.sessions.read().await;
            let entry = guard
                .get(&req.session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(req.session_id.clone()))?;
            (
                entry.adapter.clone(),
                entry.info.permissions.clone(),
                entry.last_snapshot.clone(),
            )
        };

        let target_node = match (&req.element_id, &before_snapshot) {
            (Some(eid), Some(snap)) => snap.find_by_id(eid).cloned(),
            (Some(eid), None) => self
                .get_ui_tree(&req.session_id)
                .await?
                .find_by_id(eid)
                .cloned(),
            _ => None,
        };

        validate_action_request(req, &perms, target_node.as_ref())?;

        let bounds = target_node.as_ref().map(|n| n.bounds);
        let mut result = adapter.execute_action(req, bounds).await?;

        // Verify state change via fresh snapshot diff when possible.
        if let (Some(before), Ok(after)) =
            (before_snapshot, self.get_ui_tree(&req.session_id).await)
        {
            let diff = diff_snapshots(&before, &after);
            let mut changed = diff.added_ids;
            changed.extend(diff.modified_ids);
            changed.extend(diff.removed_ids);
            if !changed.is_empty() {
                result.state_changed = true;
                result.changed_node_ids = changed;
            }
        }
        result.elapsed_ms = started.elapsed().as_millis() as u64;

        self.events.emit(
            Some(req.session_id.clone()),
            EventCategory::Interaction,
            if result.success {
                EventSeverity::Info
            } else {
                EventSeverity::Warn
            },
            "action_executed",
            format!("{}: {}", result.action, result.message),
            Some(serde_json::to_value(&result).unwrap_or_default()),
        );
        Ok(result)
    }

    pub async fn get_animation_state(&self, session_id: &str) -> OcResult<AnimationState> {
        let (adapter, prev) = {
            let guard = self.sessions.read().await;
            let entry = guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?;
            (entry.adapter.clone(), entry.last_snapshot.clone())
        };
        let mut state = adapter.get_animation_state().await?;
        if state.animations.is_empty() {
            if let Some(before) = prev {
                if let Ok(after) = self.get_ui_tree(session_id).await {
                    state = observe_snapshot_transitions(&before, &after);
                }
            }
        }
        Ok(state)
    }

    pub async fn get_device_info(&self, session_id: &str) -> OcResult<Option<DeviceInfo>> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.get_device_info().await
    }

    pub async fn launch_android_app(&self, session_id: &str, package: &str) -> OcResult<()> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.launch_app(package).await?;
        self.events.emit(
            Some(session_id.into()),
            EventCategory::Device,
            EventSeverity::Info,
            "app_launched",
            format!("Launched Android package {}", package),
            None,
        );
        Ok(())
    }

    pub async fn export_report(&self, session_id: &str) -> OcResult<InspectionReport> {
        let info = self.get_session(session_id).await?;
        let snapshot = self.get_ui_tree(session_id).await?;
        let animations = self.get_animation_state(session_id).await.ok();
        let events = self.events.recent(Some(session_id), 200);
        Ok(InspectionReport::build(info, snapshot, animations, events))
    }

    pub async fn evaluate_js(
        &self,
        session_id: &str,
        expression: &str,
    ) -> OcResult<serde_json::Value> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.evaluate_js(expression).await
    }

    pub async fn get_console_logs(
        &self,
        session_id: &str,
    ) -> OcResult<Vec<shared_types::ConsoleLogEntry>> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.get_console_logs().await
    }

    pub async fn get_network_failures(
        &self,
        session_id: &str,
    ) -> OcResult<Vec<shared_types::NetworkFailureEntry>> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.get_network_failures().await
    }

    pub async fn get_perf_metrics(&self, session_id: &str) -> OcResult<shared_types::PerfMetrics> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.get_perf_metrics().await
    }

    pub async fn start_screencast(&self, session_id: &str) -> OcResult<()> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.start_screencast().await
    }

    pub async fn stop_screencast(&self, session_id: &str) -> OcResult<()> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.stop_screencast().await
    }

    pub async fn run_a11y_audit(&self, session_id: &str) -> OcResult<shared_types::A11yReport> {
        let adapter = {
            let guard = self.sessions.read().await;
            guard
                .get(session_id)
                .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?
                .adapter
                .clone()
        };
        adapter.run_a11y_audit().await
    }

    pub async fn update_permissions(
        &self,
        session_id: &str,
        permissions: SessionPermissions,
    ) -> OcResult<SessionInfo> {
        let mut guard = self.sessions.write().await;
        let entry = guard
            .get_mut(session_id)
            .ok_or_else(|| OpenCritiqError::SessionNotFound(session_id.into()))?;
        entry.info.permissions = permissions;
        entry.info.updated_at = Utc::now().to_rfc3339();
        Ok(entry.info.clone())
    }
}
