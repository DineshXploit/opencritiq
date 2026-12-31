use crate::tools::{call_tool, list_tool_definitions};
use opencritiq_core::{AppConfig, SessionManager};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

/// Checks if the OpenCritiq desktop app's localhost HTTP server is active.
/// If so, proxies tool calls to it so stdio agents share the live desktop viewport & sessions.
async fn detect_live_proxy(port: u16) -> Option<String> {
    let url = format!("http://127.0.0.1:{}/health", port);
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_millis(300))
        .build()
        .ok()?;
    let resp = client.get(&url).send().await.ok()?;
    if resp.status().is_success() {
        Some(format!("http://127.0.0.1:{}/api/tools", port))
    } else {
        None
    }
}

/// Runs a JSON-RPC 2.0 MCP server over stdin/stdout.
pub async fn run_stdio_server(manager: SessionManager, config: AppConfig) -> std::io::Result<()> {
    let stdin = BufReader::new(tokio::io::stdin());
    let mut lines = stdin.lines();
    let mut stdout = tokio::io::stdout();
    let proxy_base = if config.mcp_http_enabled {
        detect_live_proxy(config.mcp_http_port).await
    } else {
        None
    };
    let http = reqwest::Client::new();

    while let Some(line) = lines.next_line().await? {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(json!({}));

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "serverInfo": { "name": "opencritiq-mcp", "version": env!("CARGO_PKG_VERSION") },
                    "capabilities": { "tools": {}, "resources": {} }
                }
            }),
            "resources/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "resources": [
                        { "uri": "oc://sessions", "name": "Active OpenCritiq Sessions", "mimeType": "application/json" },
                        { "uri": "oc://events", "name": "Recent OpenCritiq Events", "mimeType": "application/json" }
                    ]
                }
            }),
            "resources/read" => {
                let uri = params.get("uri").and_then(|v| v.as_str()).unwrap_or("");
                let payload = match uri {
                    "oc://sessions" => serde_json::to_string_pretty(&manager.list_sessions().await)
                        .unwrap_or_default(),
                    "oc://events" => {
                        serde_json::to_string_pretty(&manager.events().recent(None, 100))
                            .unwrap_or_default()
                    }
                    _ => "{}".to_string(),
                };
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "contents": [{ "uri": uri, "mimeType": "application/json", "text": payload }]
                    }
                })
            }
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": list_tool_definitions() }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let call_res: Result<Value, String> = if let Some(ref base) = proxy_base {
                    match http
                        .post(format!("{}/{}", base, name))
                        .json(&args)
                        .send()
                        .await
                    {
                        Ok(r) if r.status().is_success() => {
                            r.json::<Value>().await.map_err(|e| e.to_string())
                        }
                        Ok(r) => Err(r.text().await.unwrap_or_else(|_| "Proxy tool error".into())),
                        Err(e) => Err(e.to_string()),
                    }
                } else {
                    call_tool(&manager, &config, name, args)
                        .await
                        .map_err(|e| e.to_string())
                };
                match call_res {
                    Ok(val) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": serde_json::to_string_pretty(&val).unwrap_or_default() }],
                            "isError": false
                        }
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{ "type": "text", "text": e }],
                            "isError": true
                        }
                    }),
                }
            }
            "notifications/initialized" => continue,
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {}", method) }
            }),
        };

        stdout.write_all(response.to_string().as_bytes()).await?;
        stdout.write_all(b"\n").await?;
        stdout.flush().await?;
    }
    Ok(())
}
