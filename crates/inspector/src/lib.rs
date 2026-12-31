pub mod compact;
pub mod diff;
pub mod redaction;
pub mod tree;

pub use compact::{compact_for_agent, find_self_healed, fingerprint_node};
pub use diff::diff_snapshots;
pub use redaction::{is_sensitive_field, redact_text, sanitize_node};
pub use tree::{filter_nodes, is_stale, node_ancestors};

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::{
        Bounds, ElementState, NodeQuery, NodeSource, Platform, UiNode, UiTreeSnapshot,
    };
    use std::collections::BTreeMap;

    fn sample_node(
        id: &str,
        role: &str,
        text: &str,
        input_type: Option<&str>,
        value: Option<&str>,
    ) -> UiNode {
        UiNode {
            id: id.into(),
            platform: Platform::Web,
            node_type: role.into(),
            role: role.into(),
            name: text.into(),
            text: text.into(),
            parent_id: None,
            children: vec![],
            bounds: Bounds {
                x: 10.0,
                y: 20.0,
                width: 100.0,
                height: 40.0,
            },
            state: ElementState {
                visible: true,
                enabled: true,
                clickable: true,
                ..Default::default()
            },
            locator: Some(format!("#{}", id)),
            native_class: Some("input".into()),
            description: None,
            input_type: input_type.map(Into::into),
            value: value.map(Into::into),
            redacted: false,
            source: NodeSource::DomAccessibility,
            confidence: 1.0,
            styles: BTreeMap::new(),
            attributes: BTreeMap::new(),
            version: 1,
            custom_rendered: false,
        }
    }

    #[test]
    fn redacts_password_values() {
        let mut n = sample_node(
            "pwd",
            "textbox",
            "Password",
            Some("password"),
            Some("supersecret"),
        );
        sanitize_node(&mut n);
        assert_eq!(n.value.as_deref(), Some("[REDACTED]"));
        assert!(n.redacted);
    }

    #[test]
    fn filters_by_role_and_text() {
        let snap = UiTreeSnapshot {
            session_id: "s1".into(),
            platform: Platform::Web,
            root_id: Some("btn".into()),
            nodes: vec![
                sample_node("btn", "button", "Sign In", None, None),
                sample_node("inp", "textbox", "Email", Some("email"), Some("a@b.com")),
            ],
            viewport_width: 1280.0,
            viewport_height: 720.0,
            url_or_activity: Some("https://example.com".into()),
            loading: false,
            accessibility_warning: None,
            captured_at: "2026-01-01T00:00:00Z".into(),
            snapshot_id: 1,
        };
        let found = filter_nodes(
            &snap,
            &NodeQuery {
                role: Some("button".into()),
                ..Default::default()
            },
        );
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "btn");
    }

    #[test]
    fn detects_snapshot_diff() {
        let before = UiTreeSnapshot {
            session_id: "s1".into(),
            platform: Platform::Web,
            root_id: Some("btn".into()),
            nodes: vec![sample_node("btn", "button", "Sign In", None, None)],
            viewport_width: 1280.0,
            viewport_height: 720.0,
            url_or_activity: None,
            loading: false,
            accessibility_warning: None,
            captured_at: "2026-01-01T00:00:00Z".into(),
            snapshot_id: 1,
        };
        let mut after = before.clone();
        after.snapshot_id = 2;
        after.nodes[0].text = "Signed In".into();
        after
            .nodes
            .push(sample_node("toast", "status", "Welcome", None, None));

        let diff = diff_snapshots(&before, &after);
        assert_eq!(diff.added_ids, vec!["toast"]);
        assert_eq!(diff.modified_ids, vec!["btn"]);
        assert!(diff.removed_ids.is_empty());
    }
}
