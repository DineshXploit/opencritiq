use shared_types::{NodeQuery, UiNode, UiTreeSnapshot};

pub fn filter_nodes(snapshot: &UiTreeSnapshot, query: &NodeQuery) -> Vec<UiNode> {
    let limit = query.max_results.unwrap_or(100).min(500);
    snapshot
        .nodes
        .iter()
        .filter(|n| {
            if query.visible_only.unwrap_or(false) && !n.state.visible {
                return false;
            }
            if query.clickable_only.unwrap_or(false) && !n.state.clickable {
                return false;
            }
            if let Some(ref role) = query.role {
                if !n.role.eq_ignore_ascii_case(role) && !n.node_type.eq_ignore_ascii_case(role) {
                    return false;
                }
            }
            if let Some(ref needle) = query.text_contains {
                let needle_l = needle.to_lowercase();
                if !n.text.to_lowercase().contains(&needle_l)
                    && !n.name.to_lowercase().contains(&needle_l)
                {
                    return false;
                }
            }
            if let Some(ref needle) = query.name_contains {
                let needle_l = needle.to_lowercase();
                if !n.name.to_lowercase().contains(&needle_l)
                    && !n
                        .description
                        .as_deref()
                        .unwrap_or("")
                        .to_lowercase()
                        .contains(&needle_l)
                {
                    return false;
                }
            }
            if let Some(ref loc) = query.locator_contains {
                let loc_l = loc.to_lowercase();
                if !n
                    .locator
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&loc_l)
                {
                    return false;
                }
            }
            true
        })
        .take(limit)
        .cloned()
        .collect()
}

pub fn node_ancestors<'a>(snapshot: &'a UiTreeSnapshot, node_id: &str) -> Vec<&'a UiNode> {
    let mut ancestors = Vec::new();
    let mut current = snapshot
        .find_by_id(node_id)
        .and_then(|n| n.parent_id.as_deref());
    let mut guard = 0;
    while let Some(pid) = current {
        if guard > 128 {
            break;
        }
        guard += 1;
        if let Some(parent) = snapshot.find_by_id(pid) {
            ancestors.push(parent);
            current = parent.parent_id.as_deref();
        } else {
            break;
        }
    }
    ancestors
}

pub fn is_stale(
    snapshot: &UiTreeSnapshot,
    element_id: &str,
    expected_version: Option<u64>,
) -> bool {
    match snapshot.find_by_id(element_id) {
        None => true,
        Some(node) => {
            if let Some(v) = expected_version {
                node.version != v
            } else {
                false
            }
        }
    }
}
