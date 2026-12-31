use crate::cdp::CdpClient;
use serde_json::{json, Value};
use shared_types::{A11yReport, A11yViolation, OcResult, PerfMetrics, ScreenshotDiffResult};

const PERF_SCRIPT: &str = r#"(() => {
  const domNodeCount = document.querySelectorAll('*').length;
  const nav = performance.getEntriesByType('navigation')[0];
  const lcpEntries = performance.getEntriesByType('largest-contentful-paint');
  const lcp = lcpEntries.length ? lcpEntries[lcpEntries.length - 1].startTime : null;
  const loadTimeMs = nav && nav.loadEventEnd > 0 ? Math.round(nav.loadEventEnd - nav.startTime) : null;
  const transferSizeBytes = nav ? (nav.transferSize || 0) : null;
  const flags = [];
  if (domNodeCount > 1500) flags.push(`High DOM node count: ${domNodeCount} (budget: 1500)`);
  if (lcp !== null && lcp > 2500) flags.push(`Slow LCP: ${Math.round(lcp)}ms (budget: 2500ms)`);
  if (loadTimeMs !== null && loadTimeMs > 4000) flags.push(`Slow load time: ${loadTimeMs}ms (budget: 4000ms)`);
  return { domNodeCount, transferSizeBytes, lcpMs: lcp, loadTimeMs, flags };
})()"#;

const A11Y_AUDIT_SCRIPT: &str = r#"(() => {
  const violations = [];
  document.querySelectorAll('img').forEach(img => {
    if (!img.hasAttribute('alt')) {
      violations.push({
        ruleId: 'img-alt',
        severity: 'serious',
        message: 'Image element missing alt attribute',
        elementSelector: img.id ? '#' + img.id : 'img',
        componentHint: img.closest('[data-component]')?.getAttribute('data-component') || null
      });
    }
  });
  document.querySelectorAll('button').forEach(btn => {
    const label = (btn.innerText || btn.getAttribute('aria-label') || '').trim();
    if (!label) {
      violations.push({
        ruleId: 'button-name',
        severity: 'critical',
        message: 'Button has no accessible name or visible text',
        elementSelector: btn.id ? '#' + btn.id : 'button',
        componentHint: btn.closest('[data-component]')?.getAttribute('data-component') || null
      });
    }
  });
  document.querySelectorAll('input,textarea,select').forEach(el => {
    const type = (el.getAttribute('type') || '').toLowerCase();
    if (type === 'hidden') return;
    const hasLabel = el.getAttribute('aria-label') || el.getAttribute('aria-labelledby') || (el.id && document.querySelector(`label[for="${el.id}"]`));
    if (!hasLabel) {
      violations.push({
        ruleId: 'form-label',
        severity: 'serious',
        message: `Form control <${el.tagName.toLowerCase()}> missing label`,
        elementSelector: el.id ? '#' + el.id : el.tagName.toLowerCase(),
        componentHint: el.closest('[data-component]')?.getAttribute('data-component') || null
      });
    }
  });
  return { violationCount: violations.length, violations, engine: 'opencritiq-builtin-dom-a11y' };
})()"#;

/// Encodes text as a safe JavaScript string literal for Runtime.evaluate expressions.
pub fn js_string_literal(text: &str) -> String {
    serde_json::to_string(text).unwrap_or_else(|_| "\"\"".to_string())
}

pub async fn evaluate_js(cdp: &CdpClient, expression: &str) -> OcResult<Value> {
    let res = cdp
        .send(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        )
        .await?;
    if let Some(ex) = res.get("exceptionDetails") {
        let msg = ex
            .pointer("/exception/description")
            .or_else(|| ex.get("text"))
            .and_then(|v| v.as_str())
            .unwrap_or("JavaScript evaluation exception");
        return Err(shared_types::OpenCritiqError::Adapter(msg.to_string()));
    }
    Ok(res.pointer("/result/value").cloned().unwrap_or(Value::Null))
}

pub async fn get_perf_metrics(cdp: &CdpClient) -> OcResult<PerfMetrics> {
    let val = evaluate_js(cdp, PERF_SCRIPT).await?;
    serde_json::from_value(val).map_err(|e| shared_types::OpenCritiqError::Adapter(e.to_string()))
}

pub async fn run_a11y_audit(cdp: &CdpClient) -> OcResult<A11yReport> {
    let val = evaluate_js(cdp, A11Y_AUDIT_SCRIPT).await?;
    let violations: Vec<A11yViolation> = val
        .get("violations")
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .unwrap_or_default();
    Ok(A11yReport {
        violation_count: violations.len(),
        violations,
        engine: "opencritiq-builtin-dom-a11y".into(),
    })
}

pub fn compare_screenshots_base64(baseline_b64: &str, current_b64: &str) -> ScreenshotDiffResult {
    let identical = baseline_b64 == current_b64;
    let baseline_len = baseline_b64.len();
    let current_len = current_b64.len();
    let max_len = baseline_len.max(current_len).max(1) as f64;
    let diff_bytes = if identical {
        0.0
    } else {
        baseline_b64
            .bytes()
            .zip(current_b64.bytes())
            .filter(|(a, b)| a != b)
            .count() as f64
            + (baseline_len as f64 - current_len as f64).abs()
    };
    ScreenshotDiffResult {
        identical,
        baseline_len,
        current_len,
        size_delta_bytes: current_len as i64 - baseline_len as i64,
        changed_ratio_estimate: (diff_bytes / max_len).min(1.0),
    }
}
