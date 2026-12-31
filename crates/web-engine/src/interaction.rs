use crate::cdp::CdpClient;
use crate::diagnostics::{evaluate_js, js_string_literal};
use serde_json::{json, Value};
use shared_types::{ActionKind, ActionRequest, ActionResult, Bounds, OcResult, OpenCritiqError};

/// Runs in the page. Sets the value of the focused input/textarea through the
/// native prototype setter and fires `input` + `change`, so React/Vue controlled
/// inputs pick up the new value. Falls back to `execCommand` for contenteditable.
const SET_FOCUSED_VALUE_SCRIPT: &str = r#"(() => {
  const text = __TEXT__;
  const el = document.activeElement;
  if (!el) return { handled: false, reason: 'no active element' };
  const tag = el.tagName;
  if (tag === 'INPUT' || tag === 'TEXTAREA') {
    const proto = tag === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
    const desc = Object.getOwnPropertyDescriptor(proto, 'value');
    if (!desc || !desc.set || !desc.get) return { handled: false, reason: 'no native value setter' };
    let current = '';
    try { current = desc.get.call(el) || ''; } catch (e) { return { handled: false, reason: 'value read failed' }; }
    let start = null, end = null;
    try { start = el.selectionStart; end = el.selectionEnd; } catch (e) {}
    if (typeof start !== 'number' || typeof end !== 'number') {
      start = current.length; end = current.length;
    }
    const next = current.slice(0, start) + text + current.slice(end);
    try {
      el.focus();
      desc.set.call(el, next);
    } catch (e) {
      return { handled: false, reason: 'value write failed' };
    }
    const caret = start + text.length;
    try { el.setSelectionRange(caret, caret); } catch (e) {}
    el.dispatchEvent(new Event('input', { bubbles: true }));
    el.dispatchEvent(new Event('change', { bubbles: true }));
    return { handled: true, mode: 'native-setter', value: next };
  }
  if (el.isContentEditable) {
    el.focus();
    let ok = false;
    try { ok = document.execCommand('insertText', false, text); } catch (e) {}
    if (!ok) {
      el.textContent = (el.textContent || '') + text;
      el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertText', data: text }));
    }
    return { handled: true, mode: 'contenteditable' };
  }
  return { handled: false, reason: 'active element is not editable' };
})()"#;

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
            dispatch_mouse_click(cdp, x, y, 1).await?;
            Ok(ok_result(req, format!("Clicked at ({:.1}, {:.1})", x, y)))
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
            if target_bounds.is_some() {
                dispatch_mouse_click(cdp, x, y, 1).await?;
                // Give focus/React handlers a moment to settle before writing the value.
                tokio::time::sleep(std::time::Duration::from_millis(60)).await;
            }
            let handled = try_set_focused_value(cdp, text).await?;
            if handled {
                Ok(ok_result(
                    req,
                    format!("Typed {} characters", text.chars().count()),
                ))
            } else {
                cdp.send("Input.insertText", json!({ "text": text }))
                    .await?;
                Ok(ok_result(
                    req,
                    format!("Inserted {} characters", text.len()),
                ))
            }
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
            match cdp
                .send(
                    "Input.dispatchMouseEvent",
                    json!({
                        "type": "mouseWheel",
                        "x": x,
                        "y": y,
                        "deltaX": dx,
                        "deltaY": dy
                    }),
                )
                .await
            {
                Ok(_) => Ok(ok_result(
                    req,
                    format!("Scrolled by ({:.1}, {:.1})", dx, dy),
                )),
                // Input.dispatchMouseEvent can time out in headed mode; scroll via JS instead.
                Err(OpenCritiqError::Timeout(_)) => {
                    let expr = format!(
                        "(() => {{ window.scrollBy({}, {}); return {{ x: window.scrollX, y: window.scrollY }}; }})()",
                        js_number(dx),
                        js_number(dy)
                    );
                    evaluate_js(cdp, &expr).await?;
                    Ok(ok_result(
                        req,
                        format!("Scrolled by ({:.1}, {:.1})", dx, dy),
                    ))
                }
                Err(e) => Err(e),
            }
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
            match cdp.send("Page.navigate", json!({ "url": url })).await {
                Ok(_) => Ok(ok_result(req, format!("Navigated to {}", url))),
                Err(OpenCritiqError::Timeout(_)) => {
                    let expr = format!(
                        "(() => {{ window.location.href = {}; return window.location.href; }})()",
                        js_string_literal(url)
                    );
                    evaluate_js(cdp, &expr).await?;
                    Ok(ok_result(req, format!("Navigated to {}", url)))
                }
                Err(e) => Err(e),
            }
        }
        other => Err(OpenCritiqError::Validation(format!(
            "Action {:?} is not supported on Web platform",
            other
        ))),
    }
}

async fn try_set_focused_value(cdp: &CdpClient, text: &str) -> OcResult<bool> {
    let script = SET_FOCUSED_VALUE_SCRIPT.replace("__TEXT__", &js_string_literal(text));
    let res: Value = evaluate_js(cdp, &script).await?;
    Ok(res
        .get("handled")
        .and_then(|v| v.as_bool())
        .unwrap_or(false))
}

fn js_number(v: f64) -> String {
    if v.is_finite() {
        v.to_string()
    } else {
        "0".into()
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
