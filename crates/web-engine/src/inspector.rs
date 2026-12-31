use crate::cdp::CdpClient;
use chrono::Utc;
use inspector::sanitize_node;
use serde_json::json;
use shared_types::{
    AnimationRecord, AnimationState, Bounds, OcResult, OpenCritiqError, Platform, UiNode,
    UiTreeSnapshot,
};

/// Extracts a unified UI tree from the active page via CDP Runtime.evaluate
/// combining DOM geometry, semantic roles, Shadow DOM traversal, computed styles,
/// and custom-rendered (<canvas>/WebGL/iframe) detection.
const EXTRACT_UI_SCRIPT: &str = r#"(() => {
  const MAX_NODES = 1500;
  const nodes = [];
  const idMap = new WeakMap();
  let seq = 1;

  function getId(el) {
    if (!idMap.has(el)) {
      idMap.set(el, 'web_' + (seq++));
    }
    return idMap.get(el);
  }

  function inferRole(el) {
    const explicit = el.getAttribute && el.getAttribute('role');
    if (explicit) return explicit;
    const tag = el.tagName.toLowerCase();
    if (tag === 'button') return 'button';
    if (tag === 'a' && el.hasAttribute('href')) return 'link';
    if (tag === 'input') {
      const t = (el.getAttribute('type') || 'text').toLowerCase();
      if (t === 'button' || t === 'submit' || t === 'reset') return 'button';
      if (t === 'checkbox') return 'checkbox';
      if (t === 'radio') return 'radio';
      return 'textbox';
    }
    if (tag === 'textarea') return 'textbox';
    if (tag === 'select') return 'combobox';
    if (tag === 'form') return 'form';
    if (tag === 'nav') return 'navigation';
    if (tag === 'main') return 'main';
    if (tag === 'header') return 'banner';
    if (tag === 'footer') return 'contentinfo';
    if (tag === 'img') return 'img';
    if (/^h[1-6]$/.test(tag)) return 'heading';
    return tag;
  }

  function buildLocator(el) {
    if (el.id) return '#' + CSS.escape(el.id);
    const tid = el.getAttribute && el.getAttribute('data-testid');
    if (tid) return `[data-testid="${tid}"]`;
    const tag = el.tagName.toLowerCase();
    const name = el.getAttribute && el.getAttribute('name');
    if (name) return `${tag}[name="${name}"]`;
    const aria = el.getAttribute && el.getAttribute('aria-label');
    if (aria) return `${tag}[aria-label="${aria}"]`;
    return tag;
  }

  function walk(el, parentId) {
    if (!el || el.nodeType !== 1 || nodes.length >= MAX_NODES) return;
    const tag = el.tagName.toLowerCase();
    if (tag === 'script' || tag === 'style' || tag === 'meta' || tag === 'link') return;

    const style = window.getComputedStyle(el);
    const rect = el.getBoundingClientRect();
    const visible = style.display !== 'none' && style.visibility !== 'hidden' && parseFloat(style.opacity || '1') > 0 && rect.width > 0 && rect.height > 0;
    const id = getId(el);
    const role = inferRole(el);
    const inputType = tag === 'input' ? (el.getAttribute('type') || 'text').toLowerCase() : null;
    const isPassword = inputType === 'password';
    const text = (el.childNodes.length <= 3 ? (el.textContent || '') : '').trim().slice(0, 140);
    const ariaLabel = el.getAttribute('aria-label') || '';
    const name = ariaLabel || el.getAttribute('title') || el.getAttribute('placeholder') || el.getAttribute('alt') || text || tag;
    const clickable = ['button', 'link', 'checkbox', 'radio', 'tab', 'menuitem'].includes(role) || typeof el.onclick === 'function' || style.cursor === 'pointer';
    const scrollable = (el.scrollHeight > el.clientHeight + 2 || el.scrollWidth > el.clientWidth + 2) && /(auto|scroll)/.test(style.overflow + style.overflowY + style.overflowX);

    const childrenIds = [];
    const childElements = el.shadowRoot ? [...el.shadowRoot.children, ...el.children] : [...el.children];

    nodes.push({
      id,
      platform: 'web',
      type: role,
      role,
      name: name.slice(0, 120),
      text,
      parentId,
      children: childrenIds,
      bounds: { x: Math.round(rect.x * 10) / 10, y: Math.round(rect.y * 10) / 10, width: Math.round(rect.width * 10) / 10, height: Math.round(rect.height * 10) / 10 },
      state: {
        visible,
        enabled: !el.disabled,
        clickable,
        focusable: el.tabIndex >= 0 || ['input', 'button', 'select', 'textarea', 'a'].includes(tag),
        focused: document.activeElement === el,
        scrollable,
        selected: el.getAttribute('aria-selected') === 'true',
        checked: Boolean(el.checked) || el.getAttribute('aria-checked') === 'true',
        obscured: false
      },
      locator: buildLocator(el),
      nativeClass: tag,
      description: el.getAttribute('aria-description') || null,
      inputType,
      value: (tag === 'input' || tag === 'textarea' || tag === 'select') ? (isPassword ? '[REDACTED]' : String(el.value || '').slice(0, 200)) : null,
      redacted: isPassword,
      source: 'dom_accessibility',
      confidence: 1.0,
      styles: {
        display: style.display,
        color: style.color,
        backgroundColor: style.backgroundColor,
        fontSize: style.fontSize,
        fontWeight: style.fontWeight,
        opacity: style.opacity,
        position: style.position
      },
      attributes: {},
      version: 1,
      customRendered: tag === 'canvas' || tag === 'webgl'
    });

    for (const child of childElements) {
      if (nodes.length >= MAX_NODES) break;
      const cid = getId(child);
      childrenIds.push(cid);
      walk(child, id);
    }
  }

  walk(document.body || document.documentElement, null);
  const hasCanvas = nodes.some(n => n.customRendered);
  return {
    rootId: nodes.length ? nodes[0].id : null,
    nodes,
    viewportWidth: window.innerWidth,
    viewportHeight: window.innerHeight,
    url: location.href,
    loading: document.readyState !== 'complete',
    accessibilityWarning: hasCanvas ? 'Page contains <canvas> custom-rendered elements; semantic inspection may be partial.' : null
  };
})()"#;

const EXTRACT_ANIMATIONS_SCRIPT: &str = r#"(() => {
  if (typeof document.getAnimations !== 'function') return [];
  return document.getAnimations().map((a, idx) => {
    const timing = a.effect && a.effect.getTiming ? a.effect.getTiming() : {};
    return {
      id: a.id || ('anim_' + idx),
      animationType: a.constructor ? a.constructor.name : 'Animation',
      property: a.transitionProperty || 'keyframes',
      durationMs: typeof timing.duration === 'number' ? timing.duration : null,
      delayMs: typeof timing.delay === 'number' ? timing.delay : null,
      easing: timing.easing || null,
      playState: a.playState || 'running'
    };
  });
})()"#;

pub async fn capture_ui_snapshot(
    cdp: &CdpClient,
    session_id: &str,
    snapshot_id: u64,
) -> OcResult<UiTreeSnapshot> {
    let result = cdp
        .send(
            "Runtime.evaluate",
            json!({
                "expression": EXTRACT_UI_SCRIPT,
                "returnByValue": true
            }),
        )
        .await?;

    let val = result
        .get("result")
        .and_then(|r| r.get("value"))
        .ok_or_else(|| OpenCritiqError::Adapter("CDP Runtime.evaluate returned no value".into()))?;

    let raw_nodes = val
        .get("nodes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let mut nodes: Vec<UiNode> = raw_nodes
        .into_iter()
        .filter_map(|nv| serde_json::from_value::<UiNode>(nv).ok())
        .collect();

    for node in &mut nodes {
        sanitize_node(node);
    }

    Ok(UiTreeSnapshot {
        session_id: session_id.to_string(),
        platform: Platform::Web,
        root_id: val.get("rootId").and_then(|v| v.as_str()).map(Into::into),
        nodes,
        viewport_width: val
            .get("viewportWidth")
            .and_then(|v| v.as_f64())
            .unwrap_or(1280.0),
        viewport_height: val
            .get("viewportHeight")
            .and_then(|v| v.as_f64())
            .unwrap_or(720.0),
        url_or_activity: val.get("url").and_then(|v| v.as_str()).map(Into::into),
        loading: val
            .get("loading")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        accessibility_warning: val
            .get("accessibilityWarning")
            .and_then(|v| v.as_str())
            .map(Into::into),
        captured_at: Utc::now().to_rfc3339(),
        snapshot_id,
    })
}

pub async fn capture_animations(cdp: &CdpClient, session_id: &str) -> OcResult<AnimationState> {
    let result = cdp
        .send(
            "Runtime.evaluate",
            json!({
                "expression": EXTRACT_ANIMATIONS_SCRIPT,
                "returnByValue": true
            }),
        )
        .await?;

    let items = result
        .get("result")
        .and_then(|r| r.get("value"))
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let now = Utc::now().to_rfc3339();
    let animations: Vec<AnimationRecord> = items
        .into_iter()
        .map(|item| AnimationRecord {
            id: item
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("anim")
                .into(),
            platform: Platform::Web,
            element_id: None,
            animation_type: item
                .get("animationType")
                .and_then(|v| v.as_str())
                .unwrap_or("css")
                .into(),
            property: item
                .get("property")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .into(),
            duration_ms: item.get("durationMs").and_then(|v| v.as_f64()),
            delay_ms: item.get("delayMs").and_then(|v| v.as_f64()),
            easing: item.get("easing").and_then(|v| v.as_str()).map(Into::into),
            play_state: item
                .get("playState")
                .and_then(|v| v.as_str())
                .unwrap_or("running")
                .into(),
            start_bounds: None,
            end_bounds: None,
            opacity_change: None,
            detected_at: now.clone(),
        })
        .collect();

    Ok(AnimationState {
        session_id: session_id.to_string(),
        active_count: animations.len(),
        animations,
        captured_at: now,
    })
}

pub async fn inject_highlight_overlay(
    cdp: &CdpClient,
    bounds: Bounds,
    label: &str,
) -> OcResult<()> {
    let safe_label = serde_json::to_string(label).unwrap_or_else(|_| "\"\"".to_string());
    let script = format!(
        r#"(() => {{
            let el = document.getElementById('__opencritiq_highlight');
            if (!el) {{
                el = document.createElement('div');
                el.id = '__opencritiq_highlight';
                el.style.position = 'fixed';
                el.style.pointerEvents = 'none';
                el.style.zIndex = '2147483647';
                el.style.border = '2px solid #3b82f6';
                el.style.background = 'rgba(59,130,246,0.16)';
                el.style.borderRadius = '4px';
                el.style.transition = 'all 120ms ease';
                document.body.appendChild(el);
            }}
            el.style.left = '{}px';
            el.style.top = '{}px';
            el.style.width = '{}px';
            el.style.height = '{}px';
            el.setAttribute('data-label', {});
        }})()"#,
        bounds.x, bounds.y, bounds.width, bounds.height, safe_label
    );
    let _ = cdp
        .send("Runtime.evaluate", json!({ "expression": script }))
        .await?;
    Ok(())
}
