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
            "Return buffered screencast frame if active, else capture PNG.",
            session_id_schema()
        ),
        tool(
            "start_screencast",
            "Start Chrome Page.startScreencast live frame buffering.",
            session_id_schema()
        ),
        tool(
            "stop_screencast",
            "Stop active screencast and clear buffer.",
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
        tool(
            "evaluate_js",
            "Execute JS expression inside the active web session.",
            json!({
                "type": "object", "required": ["sessionId", "expression"],
                "properties": { "sessionId": { "type": "string" }, "expression": { "type": "string" } }
            })
        ),
        tool(
            "get_console_logs",
            "Return captured browser console logs.",
            session_id_schema()
        ),
        tool(
            "get_network_failures",
            "Return captured HTTP >=400 and loading failures.",
            session_id_schema()
        ),
        tool(
            "run_a11y_audit",
            "Run built-in DOM accessibility audit with component hints.",
            session_id_schema()
        ),
        tool(
            "get_perf_metrics",
            "Measure DOM node count, load time, LCP, and budget flags.",
            session_id_schema()
        ),
        tool(
            "screenshot_diff",
            "Compare baseline and current base64 screenshots.",
            json!({
                "type": "object", "required": ["baselineBase64", "currentBase64"],
                "properties": { "baselineBase64": { "type": "string" }, "currentBase64": { "type": "string" } }
            })
        ),
        tool(
            "read_file",
            "Read a file strictly inside repoPath.",
            json!({
                "type": "object", "required": ["repoPath", "path"],
                "properties": { "repoPath": { "type": "string" }, "path": { "type": "string" } }
            })
        ),
        tool(
            "search_code",
            "Regex search across files inside repoPath.",
            json!({
                "type": "object", "required": ["repoPath", "pattern"],
                "properties": { "repoPath": { "type": "string" }, "pattern": { "type": "string" }, "maxResults": { "type": "integer" } }
            })
        ),
        tool(
            "edit_file",
            "Replace text in a file with diff preview (dryRun defaults to true).",
            json!({
                "type": "object", "required": ["repoPath", "path", "oldText", "newText"],
                "properties": { "repoPath": { "type": "string" }, "path": { "type": "string" }, "oldText": { "type": "string" }, "newText": { "type": "string" }, "dryRun": { "type": "boolean" } }
            })
        ),
        tool(
            "write_file",
            "Create/overwrite a file inside repoPath (dryRun defaults to true).",
            json!({
                "type": "object", "required": ["repoPath", "path", "content"],
                "properties": { "repoPath": { "type": "string" }, "path": { "type": "string" }, "content": { "type": "string" }, "dryRun": { "type": "boolean" } }
            })
        ),
        tool(
            "run_command",
            "Run allowlisted commands (cargo, npm, npx, tsc, git, curl, vercel).",
            json!({
                "type": "object", "required": ["repoPath", "program"],
                "properties": { "repoPath": { "type": "string" }, "program": { "type": "string" }, "args": { "type": "array", "items": { "type": "string" } } }
            })
        ),
        tool(
            "git_status",
            "Run git status inside repoPath.",
            json!({ "type": "object", "required": ["repoPath"], "properties": { "repoPath": { "type": "string" } } })
        ),
        tool(
            "git_diff",
            "Run git diff inside repoPath.",
            json!({ "type": "object", "required": ["repoPath"], "properties": { "repoPath": { "type": "string" } } })
        ),
        tool(
            "git_commit",
            "Stage all and commit with message inside repoPath.",
            json!({ "type": "object", "required": ["repoPath", "message"], "properties": { "repoPath": { "type": "string" }, "message": { "type": "string" } } })
        ),
        tool(
            "audit_site",
            "Run composite Critic audit (perf, a11y, console, network) across routes.",
            json!({
                "type": "object", "required": ["sessionId", "url"],
                "properties": { "sessionId": { "type": "string" }, "url": { "type": "string" }, "routes": { "type": "array", "items": { "type": "string" } }, "repoPath": { "type": "string" } }
            })
        ),
        tool(
            "verify_fix",
            "Re-run audit_site on a single URL to verify a fix.",
            json!({
                "type": "object", "required": ["sessionId", "url"],
                "properties": { "sessionId": { "type": "string" }, "url": { "type": "string" }, "repoPath": { "type": "string" } }
            })
        ),
        tool(
            "run_autonomous_goal",
            "Run bounded autonomous agent loop using an OpenAI-compatible/Ollama LLM endpoint.",
            json!({
                "type": "object", "required": ["sessionId", "goal"],
                "properties": { "sessionId": { "type": "string" }, "goal": { "type": "string" }, "llmEndpoint": { "type": "string" }, "model": { "type": "string" }, "maxSteps": { "type": "integer" }, "dryRun": { "type": "boolean" } }
            })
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
        "start_screencast" => {
            let sid = str_arg("sessionId")?;
            manager.start_screencast(&sid).await?;
            Ok(json!({ "success": true, "streaming": true }))
        }
        "stop_screencast" => {
            let sid = str_arg("sessionId")?;
            manager.stop_screencast(&sid).await?;
            Ok(json!({ "success": true, "streaming": false }))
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
        "evaluate_js" => {
            let sid = str_arg("sessionId")?;
            let expr = str_arg("expression")?;
            Ok(manager.evaluate_js(&sid, &expr).await?)
        }
        "get_console_logs" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_console_logs(&sid).await?).unwrap())
        }
        "get_network_failures" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_network_failures(&sid).await?).unwrap())
        }
        "run_a11y_audit" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.run_a11y_audit(&sid).await?).unwrap())
        }
        "get_perf_metrics" => {
            let sid = str_arg("sessionId")?;
            Ok(serde_json::to_value(manager.get_perf_metrics(&sid).await?).unwrap())
        }
        "screenshot_diff" => {
            let b = str_arg("baselineBase64")?;
            let c = str_arg("currentBase64")?;
            Ok(serde_json::to_value(web_engine::compare_screenshots_base64(&b, &c)).unwrap())
        }
        "read_file" => {
            let repo = str_arg("repoPath")?;
            let path = str_arg("path")?;
            let content = critic::read_file(std::path::Path::new(&repo), &path, 100_000)?;
            Ok(json!({ "path": path, "content": content }))
        }
        "search_code" => {
            let repo = str_arg("repoPath")?;
            let pattern = str_arg("pattern")?;
            let limit = args
                .get("maxResults")
                .and_then(|v| v.as_u64())
                .unwrap_or(50) as usize;
            let matches = critic::search_code(std::path::Path::new(&repo), &pattern, limit)?;
            Ok(serde_json::to_value(matches).unwrap())
        }
        "edit_file" => {
            let repo = str_arg("repoPath")?;
            let path = str_arg("path")?;
            let old_text = str_arg("oldText")?;
            let new_text = str_arg("newText")?;
            let dry_run = args.get("dryRun").and_then(|v| v.as_bool()).unwrap_or(true);
            let res = critic::edit_file(
                std::path::Path::new(&repo),
                &path,
                &old_text,
                &new_text,
                dry_run,
            )?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "write_file" => {
            let repo = str_arg("repoPath")?;
            let path = str_arg("path")?;
            let content = str_arg("content")?;
            let dry_run = args.get("dryRun").and_then(|v| v.as_bool()).unwrap_or(true);
            let res = critic::write_file(std::path::Path::new(&repo), &path, &content, dry_run)?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "run_command" => {
            let repo = str_arg("repoPath")?;
            let program = str_arg("program")?;
            let cmd_args: Vec<String> = args
                .get("args")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(Into::into))
                        .collect()
                })
                .unwrap_or_default();
            let res =
                critic::run_allowlisted_command(std::path::Path::new(&repo), &program, &cmd_args)
                    .await?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "git_status" => {
            let repo = str_arg("repoPath")?;
            let res = critic::run_allowlisted_command(
                std::path::Path::new(&repo),
                "git",
                &["status".into()],
            )
            .await?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "git_diff" => {
            let repo = str_arg("repoPath")?;
            let res = critic::run_allowlisted_command(
                std::path::Path::new(&repo),
                "git",
                &["diff".into()],
            )
            .await?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "git_commit" => {
            let repo = str_arg("repoPath")?;
            let msg = str_arg("message")?;
            if msg.trim().is_empty() {
                return Err(OpenCritiqError::Validation(
                    "Commit message cannot be empty".into(),
                ));
            }
            let add_res = critic::run_allowlisted_command(
                std::path::Path::new(&repo),
                "git",
                &["add".into(), "-A".into()],
            )
            .await?;
            if add_res.exit_code != 0 {
                return Err(OpenCritiqError::Adapter(format!(
                    "git add failed: {}",
                    add_res.stderr
                )));
            }
            let res = critic::run_allowlisted_command(
                std::path::Path::new(&repo),
                "git",
                &["commit".into(), "-m".into(), msg],
            )
            .await?;
            Ok(serde_json::to_value(res).unwrap())
        }
        "audit_site" | "verify_fix" => {
            let sid = str_arg("sessionId")?;
            let url = str_arg("url")?;
            let routes: Vec<String> = args
                .get("routes")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(Into::into))
                        .collect()
                })
                .unwrap_or_default();
            let repo_path = args
                .get("repoPath")
                .and_then(|v| v.as_str())
                .map(std::path::Path::new);
            let report = critic::audit_site(manager, &sid, &url, routes, repo_path).await?;
            Ok(serde_json::to_value(report).unwrap())
        }
        "run_autonomous_goal" => {
            let sid = str_arg("sessionId")?;
            let goal = str_arg("goal")?;
            let cfg = agent_loop::LoopConfig {
                max_steps: args.get("maxSteps").and_then(|v| v.as_u64()).unwrap_or(12) as usize,
                stuck_threshold: 3,
                dry_run: args
                    .get("dryRun")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false),
            };
            let report = if let (Some(endpoint), Some(model)) = (
                args.get("llmEndpoint").and_then(|v| v.as_str()),
                args.get("model").and_then(|v| v.as_str()),
            ) {
                let planner = agent_loop::OpenAiCompatiblePlanner::new(endpoint, model, None);
                agent_loop::run_autonomous_loop(manager, &sid, &goal, &planner, cfg).await?
            } else {
                let planner = agent_loop::HeuristicPlanner;
                agent_loop::run_autonomous_loop(manager, &sid, &goal, &planner, cfg).await?
            };
            Ok(serde_json::to_value(report).unwrap())
        }
        other => Err(OpenCritiqError::Validation(format!(
            "Unknown MCP tool '{}'",
            other
        ))),
    }
}
