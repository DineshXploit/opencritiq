use crate::tools::{call_tool, list_tool_definitions};
use axum::http::HeaderValue;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, State,
    },
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use opencritiq_core::{AppConfig, SessionManager};
use serde_json::{json, Value};
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Clone)]
struct ServerState {
    manager: SessionManager,
    config: AppConfig,
}

/// Starts localhost-only REST, MCP-over-HTTP, and WebSocket event stream server.
pub async fn run_http_server(
    manager: SessionManager,
    config: AppConfig,
    port: u16,
) -> std::io::Result<()> {
    let state = ServerState { manager, config };
    let app = Router::new()
        .route(
            "/health",
            get(|| async { Json(json!({ "status": "ok", "service": "opencritiq" })) }),
        )
        .route("/api/sessions", get(list_sessions))
        .route("/api/sessions/:id/tree", get(get_tree))
        .route(
            "/api/tools",
            get(|| async { Json(list_tool_definitions()) }),
        )
        .route("/api/tools/:name", post(invoke_tool))
        .route("/mcp", post(mcp_jsonrpc))
        .route("/ws/events", get(ws_events))
        .layer(
            CorsLayer::new().allow_origin(AllowOrigin::predicate(|origin: &HeaderValue, _| {
                let s = origin.to_str().unwrap_or("");
                s.starts_with("http://localhost:")
                    || s.starts_with("http://127.0.0.1:")
                    || s == "tauri://localhost"
                    || s == "https://tauri.localhost"
            })),
        )
        .with_state(state);

    // Strictly bind to localhost only (127.0.0.1).
    let addr = format!("127.0.0.1:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("OpenCritiq HTTP/MCP/WS server listening on http://{}", addr);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn list_sessions(State(state): State<ServerState>) -> impl IntoResponse {
    Json(state.manager.list_sessions().await)
}

async fn get_tree(State(state): State<ServerState>, Path(id): Path<String>) -> impl IntoResponse {
    match state.manager.get_ui_tree(&id).await {
        Ok(tree) => (StatusCode::OK, Json(serde_json::to_value(tree).unwrap())),
        Err(e) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "error": e.to_string() })),
        ),
    }
}

async fn invoke_tool(
    State(state): State<ServerState>,
    Path(name): Path<String>,
    Json(args): Json<Value>,
) -> impl IntoResponse {
    match call_tool(&state.manager, &state.config, &name, args).await {
        Ok(val) => (StatusCode::OK, Json(val)),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": e.to_string() })),
        ),
    }
}

async fn mcp_jsonrpc(
    State(state): State<ServerState>,
    Json(req): Json<Value>,
) -> impl IntoResponse {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or(json!({}));
    match method {
        "tools/list" => Json(
            json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": list_tool_definitions() } }),
        ),
        "tools/call" => {
            let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match call_tool(&state.manager, &state.config, name, args).await {
                Ok(v) => Json(json!({ "jsonrpc": "2.0", "id": id, "result": v })),
                Err(e) => Json(
                    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32000, "message": e.to_string() } }),
                ),
            }
        }
        _ => Json(
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": "Method not found" } }),
        ),
    }
}

async fn ws_events(ws: WebSocketUpgrade, State(state): State<ServerState>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(mut socket: WebSocket, state: ServerState) {
    let mut rx = state.manager.events().subscribe();
    while let Ok(event) = rx.recv().await {
        if let Ok(text) = serde_json::to_string(&event) {
            if socket.send(Message::Text(text)).await.is_err() {
                break;
            }
        }
    }
}
