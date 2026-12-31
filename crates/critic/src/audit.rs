use crate::code_tools::resolve_component_file;
use chrono::Utc;
use opencritiq_core::SessionManager;
use shared_types::{
    AuditFinding, AuditReport, EventCategory, EventSeverity, FindingSeverity, OcResult,
};
use std::path::Path;
use uuid::Uuid;

/// Runs a structured Critic audit on the active session (and optional list of routes),
/// collecting a11y violations, console errors, network failures, and performance budget flags.
/// Streams every finding onto the EventBus in real time.
pub async fn audit_site(
    manager: &SessionManager,
    session_id: &str,
    target_url: &str,
    extra_routes: Vec<String>,
    repo_root: Option<&Path>,
) -> OcResult<AuditReport> {
    let mut routes = vec![target_url.to_string()];
    for r in extra_routes {
        if !routes.contains(&r) {
            routes.push(r);
        }
    }

    let mut findings = Vec::new();
    for route in &routes {
        let _ = manager.navigate(session_id, route).await;

        if let Ok(perf) = manager.get_perf_metrics(session_id).await {
            for flag in perf.flags {
                let f = AuditFinding {
                    id: format!("f_{}", &Uuid::new_v4().simple().to_string()[..8]),
                    severity: FindingSeverity::High,
                    route: route.clone(),
                    category: "performance".into(),
                    evidence: flag,
                    suspected_file: None,
                    fix_hint: Some(
                        "Reduce DOM complexity, lazy-load offscreen lists, or optimize LCP asset."
                            .into(),
                    ),
                };
                emit_finding(manager, session_id, &f);
                findings.push(f);
            }
        }

        if let Ok(a11y) = manager.run_a11y_audit(session_id).await {
            for v in a11y.violations {
                let suspected_file = repo_root
                    .zip(v.component_hint.as_deref())
                    .and_then(|(root, comp)| resolve_component_file(root, comp));
                let sev = match v.severity.to_lowercase().as_str() {
                    "critical" => FindingSeverity::Critical,
                    "high" | "serious" => FindingSeverity::High,
                    "medium" | "moderate" => FindingSeverity::Medium,
                    _ => FindingSeverity::Low,
                };
                let f = AuditFinding {
                    id: format!("f_{}", &Uuid::new_v4().simple().to_string()[..8]),
                    severity: sev,
                    route: route.clone(),
                    category: "accessibility".into(),
                    evidence: format!("[{}] {}", v.rule_id, v.message),
                    suspected_file,
                    fix_hint: Some(
                        "Add accessible label, alt text, or fix contrast/focus order.".into(),
                    ),
                };
                emit_finding(manager, session_id, &f);
                findings.push(f);
            }
        }

        if let Ok(logs) = manager.get_console_logs(session_id).await {
            for log in logs.into_iter().filter(|l| l.level == "error") {
                let f = AuditFinding {
                    id: format!("f_{}", &Uuid::new_v4().simple().to_string()[..8]),
                    severity: FindingSeverity::High,
                    route: route.clone(),
                    category: "console_error".into(),
                    evidence: log.message,
                    suspected_file: None,
                    fix_hint: Some(
                        "Inspect runtime exception stack trace and guard null/async paths.".into(),
                    ),
                };
                emit_finding(manager, session_id, &f);
                findings.push(f);
            }
        }

        if let Ok(nets) = manager.get_network_failures(session_id).await {
            for n in nets {
                let f = AuditFinding {
                    id: format!("f_{}", &Uuid::new_v4().simple().to_string()[..8]),
                    severity: if n.status == Some(404) {
                        FindingSeverity::Medium
                    } else {
                        FindingSeverity::High
                    },
                    route: route.clone(),
                    category: "network_failure".into(),
                    evidence: format!("{} ({:?}): {}", n.url, n.status, n.error_text),
                    suspected_file: None,
                    fix_hint: Some(
                        "Check API endpoint URL, CORS headers, or missing static asset.".into(),
                    ),
                };
                emit_finding(manager, session_id, &f);
                findings.push(f);
            }
        }
    }

    Ok(AuditReport {
        target_url: target_url.into(),
        routes_checked: routes,
        findings,
        generated_at: Utc::now().to_rfc3339(),
    })
}

fn emit_finding(manager: &SessionManager, session_id: &str, f: &AuditFinding) {
    manager.events().emit(
        Some(session_id.into()),
        EventCategory::Inspection,
        EventSeverity::Warn,
        "audit_finding",
        format!("[{:?}] {}: {}", f.severity, f.category, f.evidence),
        Some(serde_json::to_value(f).unwrap_or_default()),
    );
}
