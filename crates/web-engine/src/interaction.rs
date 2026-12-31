use crate::cdp::CdpClient;
use serde_json::json;
use shared_types::{ActionKind, ActionRequest, ActionResult, Bounds, OcResult, OpenCritiqError};

pub async fn execute_web_action(
    cdp: &CdpClient,
    req: &ActionRequest,
    target_bounds: Option<Bounds>,
) -> OcResult<ActionResult> {
    let (x, y) = match (req.x, req.y, target_bounds) {
        (Some(rx), Some(ry), _) => (rx, ry),
        (_, _, Some(b)) => b.center(),
        _ => (0.0, 0.0),
    };

    match req.action {
        ActionKind::Click | ActionKind::Tap => {
            let (cx, cy) = if y < 0.0 || x < 0.0 {
                // Element appears off-screen; scroll smoothly into view before clicking.
                let scroll_js = format!(
                    "window.scrollBy({{ left: {}, top: {}, behavior: 'instant' }}); true",
                    x.min(0.0),
                    y.min(0.0) - 80.0
                );
                let _ = cdp
                    .send_with_timeout(
                        "Runtime.evaluate",
                        json!({ "expression": scroll_js, "returnByValue": true }),
                        5,
                    )
                    .await;
                (x.max(1.0), 80.0)
            } else {
                (x, y)
            };
            dispatch_mouse_click(cdp, cx, cy, 1).await?;
            Ok(ok_result(req, format!("Clicked at ({:.1}, {:.1})", cx, cy)))
        }
        ActionKind::DoubleClick | ActionKind::DoubleTap => {
            dispatch_mouse_click(cdp, x, y, 2).await?;
            Ok(ok_result(
                req,
                format!("Double-clicked at ({:.1}, {:.1})", x, y),
            ))
        }
        ActionKind::Hover | ActionKind::MouseMove => {
            cdp.send(
                "Input.dispatchMouseEvent",
                json!({ "type": "mouseMoved", "x": x, "y": y }),
            )
            .await?;
            Ok(ok_result(req, format!("Hovered at ({:.1}, {:.1})", x, y)))
        }
        ActionKind::TypeText => {
            let text = req.text.as_deref().unwrap_or("");
            let encoded_text = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string());
            if target_bounds.is_some() {
                let _ = dispatch_mouse_click(cdp, x, y, 1).await;
            }
            // React/Vue controlled-input safe setter: uses native prototype setter + bubbling input/change events.
            let script = format!(
                r#"(() => {{
                    const el = document.activeElement;
                    if (el && (el.tagName === 'INPUT' || el.tagName === 'TEXTAREA')) {{
                        const proto = el.tagName === 'TEXTAREA'
                            ? window.HTMLTextAreaElement.prototype
                            : window.HTMLInputElement.prototype;
                        const setter = Object.getOwnPropertyDescriptor(proto, 'value')?.set;
                        if (setter) {{
                            setter.call(el, {text});
                        }} else {{
                            el.value = {text};
                        }}
                        el.dispatchEvent(new Event('input', {{ bubbles: true }}));
                        el.dispatchEvent(new Event('change', {{ bubbles: true }}));
                        return el.value === {text};
                    }}
                    return false;
                }})()"#,
                text = encoded_text
            );
            let used_native = cdp
                .send_with_timeout(
                    "Runtime.evaluate",
                    json!({ "expression": script, "returnByValue": true }),
                    10,
                )
                .await
                .ok()
                .and_then(|r| r.pointer("/result/value").and_then(|v| v.as_bool()))
                .unwrap_or(false);
            if !used_native {
                cdp.send("Input.insertText", json!({ "text": text }))
                    .await?;
            }
            Ok(ok_result(
                req,
                format!(
                    "Inserted {} characters ({})",
                    text.len(),
                    if used_native {
                        "native setter + events"
                    } else {
                        "CDP insertText"
                    }
                ),
            ))
        }
        ActionKind::PressKey => {
            let key = req.key.as_deref().ok_or_else(|| {
                OpenCritiqError::Validation("key is required for press_key".into())
            })?;
            cdp.send(
                "Input.dispatchKeyEvent",
                json!({ "type": "keyDown", "key": key }),
            )
            .await?;
            cdp.send(
                "Input.dispatchKeyEvent",
                json!({ "type": "keyUp", "key": key }),
            )
            .await?;
            Ok(ok_result(req, format!("Pressed key '{}'", key)))
        }
        ActionKind::Scroll | ActionKind::Swipe => {
            let dx = req.delta_x.unwrap_or(0.0);
            let dy = req.delta_y.unwrap_or(300.0);
            let wheel_res = cdp
                .send_with_timeout(
                    "Input.dispatchMouseEvent",
                    json!({ "type": "mouseWheel", "x": x, "y": y, "deltaX": dx, "deltaY": dy }),
                    5,
                )
                .await;
            if wheel_res.is_err() {
                // Headed Chromium fallback when mouseWheel stalls.
                let js = format!(
                    "window.scrollBy({{ left: {}, top: {}, behavior: 'instant' }}); true",
                    dx, dy
                );
                cdp.send(
                    "Runtime.evaluate",
                    json!({ "expression": js, "returnByValue": true }),
                )
                .await?;
                return Ok(ok_result(
                    req,
                    format!("Scrolled by ({:.1}, {:.1}) via JS fallback", dx, dy),
                ));
            }
            Ok(ok_result(
                req,
                format!("Scrolled by ({:.1}, {:.1})", dx, dy),
            ))
        }
        ActionKind::DragAndDrop => {
            let ex = req.end_x.unwrap_or(x);
            let ey = req.end_y.unwrap_or(y);
            cdp.send(
                "Input.dispatchMouseEvent",
                json!({ "type": "mouseMoved", "x": x, "y": y }),
            )
            .await?;
            cdp.send("Input.dispatchMouseEvent", json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "clickCount": 1 })).await?;
            cdp.send(
                "Input.dispatchMouseEvent",
                json!({ "type": "mouseMoved", "x": ex, "y": ey, "button": "left" }),
            )
            .await?;
            cdp.send("Input.dispatchMouseEvent", json!({ "type": "mouseReleased", "x": ex, "y": ey, "button": "left", "clickCount": 1 })).await?;
            Ok(ok_result(
                req,
                format!("Dragged from ({:.1},{:.1}) to ({:.1},{:.1})", x, y, ex, ey),
            ))
        }
        ActionKind::Focus => {
            dispatch_mouse_click(cdp, x, y, 1).await?;
            Ok(ok_result(req, "Focused element"))
        }
        ActionKind::Back => {
            cdp.send(
                "Runtime.evaluate",
                json!({ "expression": "history.back()" }),
            )
            .await?;
            Ok(ok_result(req, "Navigated back"))
        }
        ActionKind::Navigate => {
            let url = req.url_or_package.as_deref().unwrap_or("");
            if cdp
                .send_with_timeout("Page.navigate", json!({ "url": url }), 10)
                .await
                .is_err()
            {
                let encoded_url = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string());
                let js = format!("location.href = {}; true", encoded_url);
                cdp.send(
                    "Runtime.evaluate",
                    json!({ "expression": js, "returnByValue": true }),
                )
                .await?;
                return Ok(ok_result(
                    req,
                    format!("Navigated to {} via location.href fallback", url),
                ));
            }
            Ok(ok_result(req, format!("Navigated to {}", url)))
        }
        other => Err(OpenCritiqError::Validation(format!(
            "Action {:?} is not supported on Web platform",
            other
        ))),
    }
}

async fn dispatch_mouse_click(cdp: &CdpClient, x: f64, y: f64, click_count: u32) -> OcResult<()> {
    cdp.send(
        "Input.dispatchMouseEvent",
        json!({ "type": "mouseMoved", "x": x, "y": y }),
    )
    .await?;
    cdp.send(
        "Input.dispatchMouseEvent",
        json!({ "type": "mousePressed", "x": x, "y": y, "button": "left", "clickCount": click_count }),
    )
    .await?;
    cdp.send(
        "Input.dispatchMouseEvent",
        json!({ "type": "mouseReleased", "x": x, "y": y, "button": "left", "clickCount": click_count }),
    )
    .await?;
    Ok(())
}

fn ok_result(req: &ActionRequest, message: impl Into<String>) -> ActionResult {
    ActionResult {
        success: true,
        action: format!("{:?}", req.action).to_lowercase(),
        element_id: req.element_id.clone(),
        message: message.into(),
        state_changed: false,
        elapsed_ms: 0,
        changed_node_ids: vec![],
        verification_note: Some("Dispatched via Chrome DevTools Protocol".into()),
    }
}
