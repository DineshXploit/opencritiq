use android_engine::AndroidAdapter;
use opencritiq_core::{AppConfig, SessionManager};
use serde_json::{json, Value};
use shared_types::{
    ActionKind, ActionRequest, ConnectSessionRequest, NodeQuery, OcResult, OpenCritiqError,
    Platform,
};
use std::sync::Arc;
use web_engine::{allocate_ephemeral_port, WebAdapter};

pub fn list_tool_definitions() -> Value {
    json!([
        tool(
            "connect_session",
            "Connect to a Web (Chromium CDP) or Android (ADB) session.",
            json!({
                "type": "object",
                "required": ["platform"],
                "properties": {
                    "platform": { "type": "string", "enum": ["web", "android"] },
                    "target": { "type": "string", "description": "URL for web or package name for Android" },
                    "endpoint": { "type": "string", "description": "Existing CDP WebSocket URL or Android device serial" },
                    "label": { "type": "string" },
                    "headless": { "type": "boolean" },
                    "useMock": { "type": "boolean", "description": "Explicit CI/demo mock mode" }
                }
            })
        ),
        tool(
            "disconnect_session",
            "Disconnect and remove a session.",
            session_id_schema()
        ),
        tool(
            "list_sessions",
            "List all active OpenCritiq sessions.",
            json!({ "type": "object", "properties": {} })
        ),
        tool(
            "navigate_to_url",
            "Navigate an active web session to a URL.",
            json!({
                "type": "object",
                "required": ["sessionId", "url"],
                "properties": { "sessionId": { "type": "string" }, "url": { "type": "string" } }
            })
        ),
        tool(
            "get_live_view",
            "Capture the live viewport frame (base64 PNG).",
            session_id_schema()
        ),
        tool(
            "get_ui_tree",
            "Return the unified cross-platform UI hierarchy snapshot.",
            session_id_schema()
        ),
        tool(
            "inspect_element",
            "Inspect a single UI element by ID.",
            session_element_schema()
        ),
        tool(
            "find_elements",
            "Search UI elements by text, role, name, locator, or state.",
            json!({
                "type": "object",
                "required": ["sessionId"],
                "properties": {
                    "sessionId": { "type": "string" },
                    "textContains": { "type": "string" },
                    "role": { "type": "string" },
                    "nameContains": { "type": "string" },
                    "locatorContains": { "type": "string" },
                    "clickableOnly": { "type": "boolean" },
                    "visibleOnly": { "type": "boolean" },
                    "maxResults": { "type": "integer" }
                }
            })
        ),
        tool(
            "click_element",
            "Click a web element or coordinates.",
            action_element_schema()
        ),
        tool(
            "tap_element",
            "Tap an Android element or coordinates.",
            action_element_schema()
        ),
        tool(
            "type_text",
            "Type text into a focused or specified element.",
            json!({
                "type": "object",
                "required": ["sessionId", "text"],
                "properties": {
                    "sessionId": { "type": "string" },
                    "elementId": { "type": "string" },
                    "text": { "type": "string" }
                }
            })
        ),
        tool(
            "scroll_screen",
            "Scroll the viewport by deltaX/deltaY.",
            json!({
                "type": "object",
                "required": ["sessionId"],
                "properties": {
                    "sessionId": { "type": "string" },
                    "deltaX": { "type": "number" },
                    "deltaY": { "type": "number" }
                }
            })
        ),
        tool(
            "swipe_screen",
            "Swipe between two coordinates on Android.",
            json!({
                "type": "object",
                "required": ["sessionId", "x", "y", "endX", "endY"],
                "properties": {
                    "sessionId": { "type": "string" },
                    "x": { "type": "number" },
                    "y": { "type": "number" },
                    "endX": { "type": "number" },
                    "endY": { "type": "number" },
                    "durationMs": { "type": "integer" }
                }
            })
        ),
        tool(
            "hover_element",
            "Hover pointer over a web element.",
            session_element_schema()
        ),
        tool(
            "press_key",
            "Send a keyboard key or Android keycode.",
            json!({
                "type": "object",
                "required": ["sessionId", "key"],
                "properties": { "sessionId": { "type": "string" }, "key": { "type": "string" } }
            })
        ),
        tool(
            "get_page_state",
            "Get current URL/activity, loading flag, and node count.",
            session_id_schema()
        ),
        tool(
            "get_recent_events",
            "Retrieve recent real-time events.",
            json!({
                "type": "object",
                "properties": {
                    "sessionId": { "type": "string" },
                    "limit": { "type": "integer" }
                }
            })
        ),
        tool(
            "get_animation_state",
            "Inspect active CSS/Web animations or Android layout transitions.",
            session_id_schema()
        ),
        tool(
            "get_element_bounds",
            "Get bounding rectangle for an element.",
            session_element_schema()
        ),
        tool(
            "highlight_element",
            "Visually highlight an element in the live viewport.",
            session_element_schema()
        ),
        tool(
            "get_device_info",
            "Get Android device metadata for a session.",
            session_id_schema()
        ),
        tool(
            "launch_android_app",
            "Launch an Android app by package name.",
            json!({
                "type": "object",
                "required": ["sessionId", "package"],
                "properties": { "sessionId": { "type": "string" }, "package": { "type": "string" } }
            })
        ),
        tool(
            "close_session",
            "Close a session and release browser/device resources.",
            session_id_schema()
        ),
    ])
}

fn tool(name: &str, description: &str, input_schema: Value) -> Value {
    json!({ "name": name, "description": description, "inputSchema": input_schema })
}

fn session_id_schema() -> Value {
    json!({
        "type": "object",
        "required": ["sessionId"],
        "properties": { "sessionId": { "type": "string" } }
    })
}

fn session_element_schema() -> Value {
    json!({
        "type": "object",
        "required": ["sessionId", "elementId"],
        "properties": { "sessionId": { "type": "string" }, "elementId": { "type": "string" } }
    })
}

fn action_element_schema() -> Value {
    json!({
        "type": "object",
        "required": ["sessionId"],
        "properties": {
            "sessionId": { "type": "string" },
            "elementId": { "type": "string" },
            "x": { "type": "number" },
            "y": { "type": "number" },
            "confirmed": { "type": "boolean" }
        }
    })
}

pub async fn call_tool(
    manager: &SessionManager,
    config: &AppConfig,
    name: &str,
    args: Value,
) -> OcResult<Value> {
    let str_arg = |k: &str| -> OcResult<String> {
        args.get(k)
            .and_then(|v| v.as_str())
            .map(Into::into)
            .ok_or_else(|| {
                OpenCritiqError::Validation(format!("Missing required argument '{}'", k))
            })
    };

    match name {
        "connect_session" => {
            let req: ConnectSessionRequest = serde_json::from_value(args)
                .map_err(|e| OpenCritiqError::Validation(e.to_string()))?;
            let info = if req.use_mock.unwrap_or(false) {
                manager.connect_mock(&req).await
            } else {
                match req.platform {
                    Platform::Web => {
                        let sid = SessionManager::new_session_id();
                        let adapter = if let Some(ref ws) = req.endpoint {
                            WebAdapter::attach_existing(sid.clone(), ws).await?
                        } else {
                            let port = allocate_ephemeral_port()?;
                            WebAdapter::launch_new(
                                sid.clone(),
                                config.chromium_path.as_deref(),
                                port,
                                req.headless.unwrap_or(false),
                                req.target.as_deref(),
                            )
                            .await?
                        };
                        manager
                            .register_session_with_id(sid, &req, Arc::new(adapter), false)
                            .await
                    }
                    Platform::Android => {
                        let serial = req.endpoint.clone().ok_or_else(|| {
                            OpenCritiqError::Validation(
                                "Android device serial ('endpoint') is required unless useMock=true".into(),
                            )
                        })?;
                        let sid = SessionManager::new_session_id();
                        let adapter =
                            AndroidAdapter::new(sid.clone(), serial, config.adb_path.clone());
                        manager
                            .register_session_with_id(sid, &req, Arc::new(adapter), false)
                            .await
                    }
                }
            };
            Ok(serde_json::to_value(info).unwrap())
        }
        "disconnect_session" | "close_session" => {
            let sid = str_arg("sessionId")?;
            manager.close_session(&sid).await?;
            Ok(json!({ "success": true, "sessionId": sid }))
        }
        "list_sessions" => Ok(serde_json::to_value(manager.list_sessions().await).unwrap()),
        "navigate_to_url" => {
            let sid = str_arg("sessionId")?;
            let url = str_arg("url")?;
            manager.navigate(&sid, &url).await?;
            Ok(json!({ "success": true, "url": url }))
        }
        "get_live_view" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_live_frame(&sid).await?).unwrap())
        }
        "get_ui_tree" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_ui_tree(&sid).await?).unwrap())
        }
        "inspect_element" => {
            let sid = str_arg("sessionId")?;
            let eid = str_arg("elementId")?;
            Ok(serde_json::to_value(manager.inspect_element(&sid, &eid).await?).unwrap())
        }
        "find_elements" => {
            let sid = str_arg("sessionId")?;
            let query: NodeQuery = serde_json::from_value(args).unwrap_or_default();
            Ok(serde_json::to_value(manager.find_elements(&sid, &query).await?).unwrap())
        }
        "click_element" | "tap_element" | "hover_element" => {
            let sid = str_arg("sessionId")?;
            let action = match name {
                "click_element" => ActionKind::Click,
                "tap_element" => ActionKind::Tap,
                _ => ActionKind::Hover,
            };
            let req = ActionRequest {
                session_id: sid,
                action,
                element_id: args
                    .get("elementId")
                    .and_then(|v| v.as_str())
                    .map(Into::into),
                x: args.get("x").and_then(|v| v.as_f64()),
                y: args.get("y").and_then(|v| v.as_f64()),
                end_x: None,
                end_y: None,
                delta_x: None,
                delta_y: None,
                text: None,
                key: None,
                url_or_package: None,
                duration_ms: None,
                timeout_ms: None,
                confirmed: args.get("confirmed").and_then(|v| v.as_bool()),
            };
            Ok(serde_json::to_value(manager.perform_action(&req).await?).unwrap())
        }
        "type_text" => {
            let req = ActionRequest {
                session_id: str_arg("sessionId")?,
                action: ActionKind::TypeText,
                element_id: args
                    .get("elementId")
                    .and_then(|v| v.as_str())
                    .map(Into::into),
                x: None,
                y: None,
                end_x: None,
                end_y: None,
                delta_x: None,
                delta_y: None,
                text: Some(str_arg("text")?),
                key: None,
                url_or_package: None,
                duration_ms: None,
                timeout_ms: None,
                confirmed: args.get("confirmed").and_then(|v| v.as_bool()),
            };
            Ok(serde_json::to_value(manager.perform_action(&req).await?).unwrap())
        }
        "scroll_screen" => {
            let req = ActionRequest {
                session_id: str_arg("sessionId")?,
                action: ActionKind::Scroll,
                element_id: None,
                x: args.get("x").and_then(|v| v.as_f64()),
                y: args.get("y").and_then(|v| v.as_f64()),
                end_x: None,
                end_y: None,
                delta_x: args.get("deltaX").and_then(|v| v.as_f64()),
                delta_y: args.get("deltaY").and_then(|v| v.as_f64()),
                text: None,
                key: None,
                url_or_package: None,
                duration_ms: None,
                timeout_ms: None,
                confirmed: Some(true),
            };
            Ok(serde_json::to_value(manager.perform_action(&req).await?).unwrap())
        }
        "swipe_screen" => {
            let req = ActionRequest {
                session_id: str_arg("sessionId")?,
                action: ActionKind::Swipe,
                element_id: None,
                x: args.get("x").and_then(|v| v.as_f64()),
                y: args.get("y").and_then(|v| v.as_f64()),
                end_x: args.get("endX").and_then(|v| v.as_f64()),
                end_y: args.get("endY").and_then(|v| v.as_f64()),
                delta_x: None,
                delta_y: None,
                text: None,
                key: None,
                url_or_package: None,
                duration_ms: args.get("durationMs").and_then(|v| v.as_u64()),
                timeout_ms: None,
                confirmed: Some(true),
            };
            Ok(serde_json::to_value(manager.perform_action(&req).await?).unwrap())
        }
        "press_key" => {
            let req = ActionRequest {
                session_id: str_arg("sessionId")?,
                action: ActionKind::PressKey,
                element_id: None,
                x: None,
                y: None,
                end_x: None,
                end_y: None,
                delta_x: None,
                delta_y: None,
                text: None,
                key: Some(str_arg("key")?),
                url_or_package: None,
                duration_ms: None,
                timeout_ms: None,
                confirmed: Some(true),
            };
            Ok(serde_json::to_value(manager.perform_action(&req).await?).unwrap())
        }
        "get_page_state" => {
            let sid = str_arg("sessionId")?;
            let snap = manager.get_ui_tree(&sid).await?;
            Ok(json!({
                "sessionId": sid,
                "urlOrActivity": snap.url_or_activity,
                "loading": snap.loading,
                "nodeCount": snap.nodes.len(),
                "viewportWidth": snap.viewport_width,
                "viewportHeight": snap.viewport_height,
                "accessibilityWarning": snap.accessibility_warning
            }))
        }
        "get_recent_events" => {
            let sid = args.get("sessionId").and_then(|v| v.as_str());
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;
            Ok(serde_json::to_value(manager.events().recent(sid, limit)).unwrap())
        }
        "get_animation_state" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_animation_state(&sid).await?).unwrap())
        }
        "get_element_bounds" => {
            let sid = str_arg("sessionId")?;
            let eid = str_arg("elementId")?;
            let el = manager.inspect_element(&sid, &eid).await?;
            Ok(serde_json::to_value(el.bounds).unwrap())
        }
        "highlight_element" => {
            let sid = str_arg("sessionId")?;
            let eid = str_arg("elementId")?;
            manager.highlight_element(&sid, &eid).await?;
            Ok(json!({ "success": true, "elementId": eid }))
        }
        "get_device_info" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_device_info(&sid).await?).unwrap())
        }
        "launch_android_app" => {
            let sid = str_arg("sessionId")?;
            let pkg = str_arg("package")?;
            manager.launch_android_app(&sid, &pkg).await?;
            Ok(json!({ "success": true, "package": pkg }))
        }
        other => Err(OpenCritiqError::Validation(format!(
            "Unknown MCP tool '{}'",
            other
        ))),
    }
}
