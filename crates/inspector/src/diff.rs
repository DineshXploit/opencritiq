use shared_types::{StateDiff, UiNode, UiTreeSnapshot};
use std::collections::HashMap;

fn node_signature_changed(a: &UiNode, b: &UiNode) -> bool {
    a.name != b.name
        || a.text != b.text
        || a.value != b.value
        || a.role != b.role
        || a.state != b.state
        || (a.bounds.x - b.bounds.x).abs() > 0.5
        || (a.bounds.y - b.bounds.y).abs() > 0.5
        || (a.bounds.width - b.bounds.width).abs() > 0.5
        || (a.bounds.height - b.bounds.height).abs() > 0.5
}

pub fn diff_snapshots(before: &UiTreeSnapshot, after: &UiTreeSnapshot) -> StateDiff {
    let before_map: HashMap<&str, &UiNode> =
        before.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let after_map: HashMap<&str, &UiNode> =
        after.nodes.iter().map(|n| (n.id.as_str(), n)).collect();

    let mut added_ids = Vec::new();
    let mut removed_ids = Vec::new();
    let mut modified_ids = Vec::new();

    for (id, node) in &after_map {
        match before_map.get(id) {
            None => added_ids.push((*id).to_string()),
            Some(prev) => {
                if node_signature_changed(prev, node) {
                    modified_ids.push((*id).to_string());
                }
            }
        }
    }
    for id in before_map.keys() {
        if !after_map.contains_key(id) {
            removed_ids.push((*id).to_string());
        }
    }

    added_ids.sort();
    removed_ids.sort();
    modified_ids.sort();

    let summary = format!(
        "+{} added, -{} removed, ~{} modified",
        added_ids.len(),
        removed_ids.len(),
        modified_ids.len()
    );

    StateDiff {
        from_snapshot_id: before.snapshot_id,
        to_snapshot_id: after.snapshot_id,
        added_ids,
        removed_ids,
        modified_ids,
        summary,
    }
}
