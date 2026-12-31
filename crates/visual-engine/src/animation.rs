use chrono::Utc;
use shared_types::{AnimationRecord, AnimationState, UiTreeSnapshot};

/// Infers observable layout/bounds/visibility transitions between two snapshots
/// (used for Android and as a cross-platform supplement to Web Animations API).
pub fn observe_snapshot_transitions(
    before: &UiTreeSnapshot,
    after: &UiTreeSnapshot,
) -> AnimationState {
    let mut records = Vec::new();
    for node in &after.nodes {
        if let Some(prev) = before.find_by_id(&node.id) {
            let moved = (prev.bounds.x - node.bounds.x).abs() > 1.0
                || (prev.bounds.y - node.bounds.y).abs() > 1.0
                || (prev.bounds.width - node.bounds.width).abs() > 1.0
                || (prev.bounds.height - node.bounds.height).abs() > 1.0;
            if moved {
                records.push(AnimationRecord {
                    id: format!("layout-{}-{}", after.snapshot_id, node.id),
                    platform: after.platform,
                    element_id: Some(node.id.clone()),
                    animation_type: "layout_transition".into(),
                    property: "bounds".into(),
                    duration_ms: None,
                    delay_ms: None,
                    easing: None,
                    play_state: "changed".into(),
                    start_bounds: Some(prev.bounds),
                    end_bounds: Some(node.bounds),
                    opacity_change: None,
                    detected_at: Utc::now().to_rfc3339(),
                });
            }
            if prev.state.visible != node.state.visible {
                records.push(AnimationRecord {
                    id: format!("vis-{}-{}", after.snapshot_id, node.id),
                    platform: after.platform,
                    element_id: Some(node.id.clone()),
                    animation_type: "visibility_transition".into(),
                    property: "visibility".into(),
                    duration_ms: None,
                    delay_ms: None,
                    easing: None,
                    play_state: "changed".into(),
                    start_bounds: Some(prev.bounds),
                    end_bounds: Some(node.bounds),
                    opacity_change: if node.state.visible {
                        Some((0.0, 1.0))
                    } else {
                        Some((1.0, 0.0))
                    },
                    detected_at: Utc::now().to_rfc3339(),
                });
            }
        }
    }
    AnimationState {
        session_id: after.session_id.clone(),
        active_count: records.len(),
        animations: records,
        captured_at: Utc::now().to_rfc3339(),
    }
}
