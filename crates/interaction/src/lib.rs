use regex::Regex;
use shared_types::{
    ActionKind, ActionRequest, OcResult, OpenCritiqError, SessionPermissions, UiNode,
};
use std::sync::OnceLock;

fn destructive_label_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(delete|remove|erase|format|factory reset|wire transfer|pay now|place order|confirm purchase|unsubscribe|deactivate|destroy)\b")
            .expect("valid regex")
    })
}

pub fn validate_action_request(
    req: &ActionRequest,
    permissions: &SessionPermissions,
    target_node: Option<&UiNode>,
) -> OcResult<()> {
    match req.action {
        ActionKind::Navigate => {
            if !permissions.allow_navigation {
                return Err(OpenCritiqError::PermissionDenied(
                    "Navigation is disabled for this session".into(),
                ));
            }
            let url = req.url_or_package.as_deref().unwrap_or("");
            if url.trim().is_empty() {
                return Err(OpenCritiqError::Validation(
                    "URL is required for navigate action".into(),
                ));
            }
            let lower = url.trim().to_lowercase();
            if lower.starts_with("javascript:") || lower.starts_with("file://") {
                return Err(OpenCritiqError::PermissionDenied(format!(
                    "Blocked URL scheme in {}",
                    url
                )));
            }
        }
        ActionKind::TypeText => {
            if !permissions.allow_text_input {
                return Err(OpenCritiqError::PermissionDenied(
                    "Text input is disabled for this session".into(),
                ));
            }
            let text = req.text.as_deref().unwrap_or("");
            if text.len() > 10_000 {
                return Err(OpenCritiqError::Validation(
                    "Text input exceeds maximum allowed length (10000)".into(),
                ));
            }
        }
        _ => {
            if !permissions.allow_interaction {
                return Err(OpenCritiqError::PermissionDenied(
                    "Interaction is disabled for this session".into(),
                ));
            }
        }
    }

    if let Some(node) = target_node {
        if !node.state.visible {
            return Err(OpenCritiqError::ElementNotInteractable(format!(
                "Element '{}' is not visible",
                node.id
            )));
        }
        if !node.state.enabled {
            return Err(OpenCritiqError::ElementNotInteractable(format!(
                "Element '{}' is disabled",
                node.id
            )));
        }
        if permissions.require_confirmation_for_sensitive && !req.confirmed.unwrap_or(false) {
            let label = format!("{} {}", node.name, node.text);
            if destructive_label_re().is_match(&label) {
                return Err(OpenCritiqError::ConfirmationRequired(format!(
                    "Action {:?} on '{}' requires explicit confirmation",
                    req.action,
                    label.trim()
                )));
            }
        }
    }

    Ok(())
}

pub fn is_retryable(err: &OpenCritiqError) -> bool {
    matches!(err, OpenCritiqError::Timeout(_))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::{Bounds, ElementState, NodeSource, Platform};
    use std::collections::BTreeMap;

    #[test]
    fn requires_confirmation_for_destructive_button() {
        let req = ActionRequest {
            session_id: "s1".into(),
            action: ActionKind::Click,
            element_id: Some("el1".into()),
            x: None,
            y: None,
            end_x: None,
            end_y: None,
            delta_x: None,
            delta_y: None,
            text: None,
            key: None,
            url_or_package: None,
            duration_ms: None,
            timeout_ms: None,
            confirmed: Some(false),
        };
        let node = UiNode {
            id: "el1".into(),
            platform: Platform::Web,
            node_type: "button".into(),
            role: "button".into(),
            name: "Delete Account".into(),
            text: "Delete Account".into(),
            parent_id: None,
            children: vec![],
            bounds: Bounds {
                x: 0.0,
                y: 0.0,
                width: 100.0,
                height: 40.0,
            },
            state: ElementState {
                visible: true,
                enabled: true,
                clickable: true,
                ..Default::default()
            },
            locator: None,
            native_class: None,
            description: None,
            input_type: None,
            value: None,
            redacted: false,
            source: NodeSource::DomAccessibility,
            confidence: 1.0,
            styles: BTreeMap::new(),
            attributes: BTreeMap::new(),
            version: 1,
            custom_rendered: false,
        };
        let res = validate_action_request(&req, &SessionPermissions::default(), Some(&node));
        assert!(matches!(res, Err(OpenCritiqError::ConfirmationRequired(_))));
    }
}
