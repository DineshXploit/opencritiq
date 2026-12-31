use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use shared_types::{ConsoleLogEntry, NetworkFailureEntry, OcResult, OpenCritiqError};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot, Mutex};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const MAX_BUFFER: usize = 300;
const MAX_PENDING_REQS: usize = 512;

#[derive(Clone)]
pub struct CdpClient {
    tx: mpsc::Sender<String>,
    pending: Arc<Mutex<HashMap<u64, oneshot::Sender<OcResult<Value>>>>>,
    next_id: Arc<AtomicU64>,
    console_logs: Arc<Mutex<VecDeque<ConsoleLogEntry>>>,
    network_failures: Arc<Mutex<VecDeque<NetworkFailureEntry>>>,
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
        let console_logs: Arc<Mutex<VecDeque<ConsoleLogEntry>>> =
            Arc::new(Mutex::new(VecDeque::with_capacity(MAX_BUFFER)));
        let network_failures: Arc<Mutex<VecDeque<NetworkFailureEntry>>> =
            Arc::new(Mutex::new(VecDeque::with_capacity(MAX_BUFFER)));

        tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if write.send(Message::Text(msg)).await.is_err() {
                    break;
                }
            }
        });

        let pending_reader = pending.clone();
        let logs_reader = console_logs.clone();
        let net_reader = network_failures.clone();
        tokio::spawn(async move {
            let mut request_meta: HashMap<String, (String, String)> = HashMap::new();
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
                    continue;
                }

                match val.get("method").and_then(|m| m.as_str()) {
                    Some("Runtime.consoleAPICalled") => {
                        if let Some(params) = val.get("params") {
                            let level = params
                                .get("type")
                                .and_then(|v| v.as_str())
                                .unwrap_or("log")
                                .to_string();
                            let msg = params
                                .get("args")
                                .and_then(|a| a.as_array())
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(|x| {
                                            x.get("value").or_else(|| x.get("description"))
                                        })
                                        .map(|v| v.to_string())
                                        .collect::<Vec<_>>()
                                        .join(" ")
                                })
                                .unwrap_or_default();
                            let mut q = logs_reader.lock().await;
                            if q.len() >= MAX_BUFFER {
                                q.pop_front();
                            }
                            q.push_back(ConsoleLogEntry {
                                level,
                                message: msg,
                                source: Some("console".into()),
                                timestamp: Utc::now().to_rfc3339(),
                            });
                        }
                    }
                    Some("Network.requestWillBeSent") => {
                        if let (Some(rid), Some(url)) = (
                            val.pointer("/params/requestId").and_then(|v| v.as_str()),
                            val.pointer("/params/request/url").and_then(|v| v.as_str()),
                        ) {
                            let method = val
                                .pointer("/params/request/method")
                                .and_then(|v| v.as_str())
                                .unwrap_or("GET")
                                .to_string();
                            if request_meta.len() >= MAX_PENDING_REQS {
                                request_meta.clear();
                            }
                            request_meta.insert(rid.to_string(), (url.to_string(), method));
                        }
                    }
                    Some("Network.loadingFailed") => {
                        if let Some(params) = val.get("params") {
                            let rid = params
                                .get("requestId")
                                .and_then(|v| v.as_str())
                                .unwrap_or("");
                            let (url, method) = request_meta
                                .remove(rid)
                                .unwrap_or_else(|| (rid.to_string(), "GET".to_string()));
                            let mut q = net_reader.lock().await;
                            if q.len() >= MAX_BUFFER {
                                q.pop_front();
                            }
                            q.push_back(NetworkFailureEntry {
                                url,
                                status: None,
                                method: Some(method),
                                error_text: params
                                    .get("errorText")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or("Loading failed")
                                    .into(),
                                duration_ms: None,
                                timestamp: Utc::now().to_rfc3339(),
                            });
                        }
                    }
                    Some("Network.loadingFinished") => {
                        if let Some(rid) = val.pointer("/params/requestId").and_then(|v| v.as_str())
                        {
                            request_meta.remove(rid);
                        }
                    }
                    Some("Network.responseReceived") => {
                        let rid = val
                            .pointer("/params/requestId")
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        let method = request_meta.get(rid).map(|(_, m)| m.clone());
                        if let Some(resp) = val.pointer("/params/response") {
                            let status =
                                resp.get("status").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
                            if status >= 400 {
                                let mut q = net_reader.lock().await;
                                if q.len() >= MAX_BUFFER {
                                    q.pop_front();
                                }
                                q.push_back(NetworkFailureEntry {
                                    url: resp
                                        .get("url")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("")
                                        .into(),
                                    status: Some(status),
                                    method,
                                    error_text: resp
                                        .get("statusText")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("HTTP error")
                                        .into(),
                                    duration_ms: None,
                                    timestamp: Utc::now().to_rfc3339(),
                                });
                            }
                        }
                    }
                    _ => {}
                }
            }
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
            console_logs,
            network_failures,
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
        for domain in [
            "Runtime",
            "DOM",
            "Page",
            "Accessibility",
            "CSS",
            "Target",
            "Network",
        ] {
            let _ = self.send(&format!("{}.enable", domain), json!({})).await;
        }
        Ok(())
    }

    pub async fn console_logs(&self) -> Vec<ConsoleLogEntry> {
        self.console_logs.lock().await.iter().cloned().collect()
    }

    pub async fn network_failures(&self) -> Vec<NetworkFailureEntry> {
        self.network_failures.lock().await.iter().cloned().collect()
    }
}
