use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use shared_types::{ConsoleLogEntry, NetworkFailureEntry, OcResult, OpenCritiqError};
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, Mutex, RwLock};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const MAX_BUFFER: usize = 300;
const MAX_PENDING_REQS: usize = 512;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
const RECONNECT_ATTEMPTS: u32 = 2;
const RECONNECT_DELAY: Duration = Duration::from_millis(300);

const CORE_DOMAINS: [&str; 7] = [
    "Runtime",
    "DOM",
    "Page",
    "Accessibility",
    "CSS",
    "Target",
    "Network",
];

type PendingMap = Arc<Mutex<HashMap<u64, oneshot::Sender<OcResult<Value>>>>>;
type LogBuffer<T> = Arc<Mutex<VecDeque<T>>>;

struct Connection {
    tx: mpsc::Sender<String>,
    pending: PendingMap,
    alive: Arc<AtomicBool>,
}

#[derive(Clone)]
pub struct CdpClient {
    conn: Arc<RwLock<Arc<Connection>>>,
    ws_url: Arc<Mutex<String>>,
    debug_port: Option<u16>,
    reconnect_lock: Arc<Mutex<()>>,
    next_id: Arc<AtomicU64>,
    console_logs: LogBuffer<ConsoleLogEntry>,
    network_failures: LogBuffer<NetworkFailureEntry>,
}

impl CdpClient {
    pub async fn connect(ws_url: &str) -> OcResult<Self> {
        Self::connect_internal(ws_url, None).await
    }

    /// Connect to a page target of a browser launched with a local debug port.
    /// On a dropped connection the client asks the browser for the current page
    /// target again, so it can recover when the old target disappeared.
    pub async fn connect_with_port(ws_url: &str, debug_port: u16) -> OcResult<Self> {
        Self::connect_internal(ws_url, Some(debug_port)).await
    }

    async fn connect_internal(ws_url: &str, debug_port: Option<u16>) -> OcResult<Self> {
        let console_logs: LogBuffer<ConsoleLogEntry> =
            Arc::new(Mutex::new(VecDeque::with_capacity(MAX_BUFFER)));
        let network_failures: LogBuffer<NetworkFailureEntry> =
            Arc::new(Mutex::new(VecDeque::with_capacity(MAX_BUFFER)));
        let conn = build_connection(ws_url, console_logs.clone(), network_failures.clone()).await?;
        Ok(Self {
            conn: Arc::new(RwLock::new(Arc::new(conn))),
            ws_url: Arc::new(Mutex::new(ws_url.to_string())),
            debug_port,
            reconnect_lock: Arc::new(Mutex::new(())),
            next_id: Arc::new(AtomicU64::new(1)),
            console_logs,
            network_failures,
        })
    }

    pub async fn send(&self, method: &str, params: Value) -> OcResult<Value> {
        let mut reconnected = false;
        loop {
            match self.send_once(method, params.clone()).await {
                Ok(v) => return Ok(v),
                Err(OpenCritiqError::ConnectionLost(msg)) if !reconnected => {
                    reconnected = true;
                    if let Err(err) = self.reconnect().await {
                        return Err(OpenCritiqError::ConnectionLost(format!(
                            "{}; reconnect failed: {}",
                            msg, err
                        )));
                    }
                }
                Err(e) => return Err(e),
            }
        }
    }

    async fn send_once(&self, method: &str, params: Value) -> OcResult<Value> {
        let conn = self.conn.read().await.clone();
        if !conn.alive.load(Ordering::SeqCst) {
            return Err(OpenCritiqError::ConnectionLost(
                "CDP connection closed".into(),
            ));
        }
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (resp_tx, resp_rx) = oneshot::channel();
        conn.pending.lock().await.insert(id, resp_tx);

        let payload = json!({
            "id": id,
            "method": method,
            "params": params,
        });

        if conn.tx.send(payload.to_string()).await.is_err() {
            conn.pending.lock().await.remove(&id);
            conn.alive.store(false, Ordering::SeqCst);
            return Err(OpenCritiqError::ConnectionLost(
                "CDP writer task closed".into(),
            ));
        }

        match tokio::time::timeout(REQUEST_TIMEOUT, resp_rx).await {
            Ok(Ok(res)) => res,
            Ok(Err(_)) => Err(OpenCritiqError::ConnectionLost(
                "CDP response channel dropped".into(),
            )),
            Err(_) => {
                conn.pending.lock().await.remove(&id);
                Err(OpenCritiqError::Timeout(format!(
                    "CDP method '{}' timed out",
                    method
                )))
            }
        }
    }

    async fn reconnect(&self) -> OcResult<()> {
        let _guard = self.reconnect_lock.lock().await;
        {
            let conn = self.conn.read().await.clone();
            if conn.alive.load(Ordering::SeqCst) {
                return Ok(());
            }
        }

        let mut last_err = None;
        for attempt in 0..RECONNECT_ATTEMPTS {
            let ws_url = if let Some(port) = self.debug_port {
                match crate::launcher::discover_page_ws_url(port).await {
                    Ok(url) => {
                        *self.ws_url.lock().await = url.clone();
                        url
                    }
                    Err(e) => {
                        last_err = Some(e);
                        if attempt + 1 < RECONNECT_ATTEMPTS {
                            tokio::time::sleep(RECONNECT_DELAY).await;
                        }
                        continue;
                    }
                }
            } else {
                self.ws_url.lock().await.clone()
            };

            match build_connection(
                &ws_url,
                self.console_logs.clone(),
                self.network_failures.clone(),
            )
            .await
            {
                Ok(conn) => {
                    *self.conn.write().await = Arc::new(conn);
                    // Re-enable domains on the fresh connection; ignore individual failures.
                    for domain in CORE_DOMAINS {
                        let _ = self
                            .send_once(&format!("{}.enable", domain), json!({}))
                            .await;
                    }
                    return Ok(());
                }
                Err(e) => {
                    last_err = Some(e);
                    if attempt + 1 < RECONNECT_ATTEMPTS {
                        tokio::time::sleep(RECONNECT_DELAY).await;
                    }
                }
            }
        }

        Err(last_err
            .unwrap_or_else(|| OpenCritiqError::ConnectionLost("CDP reconnect failed".into())))
    }

    pub async fn enable_core_domains(&self) -> OcResult<()> {
        for domain in CORE_DOMAINS {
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

async fn build_connection(
    ws_url: &str,
    console_logs: LogBuffer<ConsoleLogEntry>,
    network_failures: LogBuffer<NetworkFailureEntry>,
) -> OcResult<Connection> {
    let (ws_stream, _) = connect_async(ws_url)
        .await
        .map_err(|e| OpenCritiqError::ConnectionLost(format!("CDP WebSocket failed: {}", e)))?;
    let (mut write, mut read) = ws_stream.split();
    let (tx, mut rx) = mpsc::channel::<String>(128);
    let pending: PendingMap = Arc::new(Mutex::new(HashMap::new()));
    let alive = Arc::new(AtomicBool::new(true));

    let writer_alive = alive.clone();
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if write.send(Message::Text(msg)).await.is_err() {
                break;
            }
        }
        writer_alive.store(false, Ordering::SeqCst);
    });

    let pending_reader = pending.clone();
    let logs_reader = console_logs;
    let net_reader = network_failures;
    let reader_alive = alive.clone();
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
                                    .filter_map(|x| x.get("value").or_else(|| x.get("description")))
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
                    if let Some(rid) = val.pointer("/params/requestId").and_then(|v| v.as_str()) {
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
        reader_alive.store(false, Ordering::SeqCst);
        let mut guard = pending_reader.lock().await;
        for (_, sender) in guard.drain() {
            let _ = sender.send(Err(OpenCritiqError::ConnectionLost(
                "CDP connection closed".into(),
            )));
        }
    });

    Ok(Connection { tx, pending, alive })
}
