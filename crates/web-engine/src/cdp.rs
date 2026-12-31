use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use shared_types::{OcResult, OpenCritiqError};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio_tungstenite::{connect_async, tungstenite::Message};

#[derive(Clone)]
pub struct CdpClient {
    tx: mpsc::Sender<String>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<OcResult<Value>>>>>,
    next_id: Arc<AtomicU64>,
}

impl CdpClient {
    pub async fn connect(ws_url: &str) -> OcResult<Self> {
        let (ws_stream, _) = connect_async(ws_url)
            .await
            .map_err(|e| OpenCritiqError::ConnectionLost(format!("CDP WebSocket failed: {}", e)))?;
        let (mut write, mut read) = ws_stream.split();
        let (tx, mut rx) = mpsc::channel::<String>(128);
        let pending: Arc<Mutex<HashMap<u64, oneshot::Sender<OcResult<Value>>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if write.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
        });

        let pending_reader = pending.clone();
        tokio::spawn(async move {
            while let Some(Ok(Message::Text(text))) = read.next().await {
                let Ok(val) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                if let Some(id) = val.get("id").and_then(|v| v.as_u64()) {
                    if let Some(sender) = pending_reader.lock().await.remove(&id) {
                        if let Some(err) = val.get("error") {
                            let msg = err
                                .get("message")
                                .and_then(|m| m.as_str())
                                .unwrap_or("Unknown CDP error")
                                .to_string();
                            let _ = sender.send(Err(OpenCritiqError::Adapter(msg)));
                        } else {
                            let result = val.get("result").cloned().unwrap_or(Value::Null);
                            let _ = sender.send(Ok(result));
                        }
                    }
                }
            }
            // Drain pending requests on disconnect.
            let mut guard = pending_reader.lock().await;
            for (_, sender) in guard.drain() {
                let _ = sender.send(Err(OpenCritiqError::ConnectionLost(
                    "CDP connection closed".into(),
                )));
            }
        });

        Ok(Self {
            tx,
            pending,
            next_id: Arc::new(AtomicU64::new(1)),
        })
    }

    pub async fn send(&self, method: &str, params: Value) -> OcResult<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (resp_tx, resp_rx) = oneshot::channel();
        self.pending.lock().await.insert(id, resp_tx);

        let payload = json!({
            "id": id,
            "method": method,
            "params": params,
        });

        self.tx
            .send(payload.to_string())
            .await
            .map_err(|_| OpenCritiqError::ConnectionLost("CDP writer task closed".into()))?;

        match tokio::time::timeout(std::time::Duration::from_secs(15), resp_rx).await {
            Ok(Ok(res)) => res,
            Ok(Err(_)) => Err(OpenCritiqError::ConnectionLost(
                "CDP response channel dropped".into(),
            )),
            Err(_) => {
                self.pending.lock().await.remove(&id);
                Err(OpenCritiqError::Timeout(format!(
                    "CDP method '{}' timed out",
                    method
                )))
            }
        }
    }

    pub async fn enable_core_domains(&self) -> OcResult<()> {
        for domain in ["Runtime", "DOM", "Page", "Accessibility", "CSS", "Target"] {
            let _ = self.send(&format!("{}.enable", domain), json!({})).await;
        }
        Ok(())
    }
}
