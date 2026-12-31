use shared_types::{CompactUiNode, CompactUiTree, ElementFingerprint, UiNode, UiTreeSnapshot};

/// Shrinks a full UiTreeSnapshot down to visible, interactive, or semantic nodes
/// so autonomous LLM agents cut token cost and latency drastically.
pub fn compact_for_agent(snapshot: &UiTreeSnapshot, max_nodes: usize) -> CompactUiTree {
    let limit = max_nodes.clamp(10, 300);
    let nodes: Vec<CompactUiNode> = snapshot
        .nodes
        .iter()
        .filter(|n| {
            n.state.visible
                && (n.state.clickable
                    || n.state.focusable
                    || !n.name.is_empty()
                    || matches!(
                        n.role.as_str(),
                        "button"
                            | "link"
                            | "textbox"
                            | "heading"
                            | "checkbox"
                            | "radio"
                            | "combobox"
                            | "form"
                    ))
        })
        .take(limit)
        .map(|n| CompactUiNode {
            id: n.id.clone(),
            role: n.role.clone(),
            name: if n.redacted {
                "[REDACTED]".into()
            } else {
                n.name.chars().take(80).collect()
            },
            locator: n.locator.clone(),
            clickable: n.state.clickable,
            visible: n.state.visible,
            component: n.attributes.get("data-component").cloned(),
        })
        .collect();

    let included_nodes = nodes.len();
    CompactUiTree {
        session_id: snapshot.session_id.clone(),
        url_or_activity: snapshot.url_or_activity.clone(),
        total_nodes: snapshot.nodes.len(),
        included_nodes,
        nodes,
    }
}

pub fn fingerprint_node(snapshot: &UiTreeSnapshot, node: &UiNode) -> ElementFingerprint {
    let parent_role = node
        .parent_id
        .as_deref()
        .and_then(|pid| snapshot.find_by_id(pid))
        .map(|p| p.role.clone());
    ElementFingerprint {
        role: node.role.clone(),
        name: node.name.clone(),
        locator: node.locator.clone(),
        parent_role,
        text_snippet: node.text.chars().take(60).collect(),
    }
}

/// Self-healing lookup: finds the highest-scoring matching element even when IDs or CSS classes change.
pub fn find_self_healed<'a>(
    snapshot: &'a UiTreeSnapshot,
    fp: &ElementFingerprint,
) -> Option<&'a UiNode> {
    let mut best: Option<(&UiNode, u32)> = None;
    for node in &snapshot.nodes {
        let mut score = 0u32;
        if node.role.eq_ignore_ascii_case(&fp.role) {
            score += 3;
        }
        if let (Some(ref a), Some(ref b)) = (&node.locator, &fp.locator) {
            if a == b {
                score += 5;
            }
        }
        if !fp.name.is_empty() && node.name.eq_ignore_ascii_case(&fp.name) {
            score += 4;
        } else if !fp.text_snippet.is_empty()
            && node
                .text
                .to_lowercase()
                .contains(&fp.text_snippet.to_lowercase())
        {
            score += 2;
        }
        if let Some(ref want_pr) = fp.parent_role {
            let pr = node
                .parent_id
                .as_deref()
                .and_then(|pid| snapshot.find_by_id(pid))
                .map(|p| &p.role);
            if pr.map(|r| r.eq_ignore_ascii_case(want_pr)).unwrap_or(false) {
                score += 1;
            }
        }
        if score >= 5 && best.map(|(_, bs)| score > bs).unwrap_or(true) {
            best = Some((node, score));
        }
    }
    best.map(|(n, _)| n)
}
