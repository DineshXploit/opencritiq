use chrono::Utc;
use serde_json::Value;
use shared_types::{AgentEvent, EventCategory, EventSeverity};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use tokio::sync::broadcast;

const DEFAULT_CAPACITY: usize = 512;
const DEFAULT_HISTORY_LIMIT: usize = 1000;

#[derive(Clone)]
pub struct EventBus {
    tx: broadcast::Sender<AgentEvent>,
    history: Arc<RwLock<VecDeque<AgentEvent>>>,
    seq: Arc<AtomicU64>,
    history_limit: usize,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(DEFAULT_CAPACITY, DEFAULT_HISTORY_LIMIT)
    }
}

impl EventBus {
    pub fn new(channel_capacity: usize, history_limit: usize) -> Self {
        let (tx, _) = broadcast::channel(channel_capacity.max(16));
        Self {
            tx,
            history: Arc::new(RwLock::new(VecDeque::with_capacity(
                history_limit.min(1024),
            ))),
            seq: Arc::new(AtomicU64::new(1)),
            history_limit: history_limit.max(50),
        }
    }

    pub fn emit(
        &self,
        session_id: Option<String>,
        category: EventCategory,
        severity: EventSeverity,
        event_type: impl Into<String>,
        message: impl Into<String>,
        data: Option<Value>,
    ) -> AgentEvent {
        let event = AgentEvent {
            id: self.seq.fetch_add(1, Ordering::Relaxed),
            timestamp: Utc::now().to_rfc3339(),
            session_id,
            category,
            severity,
            event_type: event_type.into(),
            message: message.into(),
            data,
        };

        if let Ok(mut guard) = self.history.write() {
            if guard.len() >= self.history_limit {
                guard.pop_front();
            }
            guard.push_back(event.clone());
        }

        let _ = self.tx.send(event.clone());
        event
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AgentEvent> {
        self.tx.subscribe()
    }

    pub fn recent(&self, session_id: Option<&str>, limit: usize) -> Vec<AgentEvent> {
        let guard = match self.history.read() {
            Ok(g) => g,
            Err(_) => return Vec::new(),
        };
        guard
            .iter()
            .rev()
            .filter(|e| match session_id {
                Some(sid) => e.session_id.as_deref() == Some(sid),
                None => true,
            })
            .take(limit)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect()
    }

    pub fn clear(&self) {
        if let Ok(mut guard) = self.history.write() {
            guard.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn emits_and_filters_events() {
        let bus = EventBus::new(16, 10);
        let mut rx = bus.subscribe();
        bus.emit(
            Some("s1".into()),
            EventCategory::Session,
            EventSeverity::Info,
            "connected",
            "Session s1 connected",
            None,
        );
        bus.emit(
            Some("s2".into()),
            EventCategory::Navigation,
            EventSeverity::Info,
            "navigated",
            "Navigated",
            None,
        );
        let received = rx.recv().await.expect("should receive first event");
        assert_eq!(received.event_type, "connected");
        assert_eq!(bus.recent(Some("s1"), 10).len(), 1);
        assert_eq!(bus.recent(None, 10).len(), 2);
    }
}
