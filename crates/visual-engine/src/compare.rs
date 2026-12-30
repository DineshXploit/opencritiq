use shared_types::UiTreeSnapshot;

#[derive(Debug, Clone)]
pub struct VisualComparison {
    pub same_viewport: bool,
    pub same_node_count: bool,
    pub moved_nodes: usize,
    pub custom_rendered_nodes: usize,
}

pub fn compare_states(before: &UiTreeSnapshot, after: &UiTreeSnapshot) -> VisualComparison {
    let same_viewport = (before.viewport_width - after.viewport_width).abs() < 1.0
        && (before.viewport_height - after.viewport_height).abs() < 1.0;
    let same_node_count = before.nodes.len() == after.nodes.len();
    let mut moved_nodes = 0;
    let mut custom_rendered_nodes = 0;
    for node in &after.nodes {
        if node.custom_rendered {
            custom_rendered_nodes += 1;
        }
        if let Some(prev) = before.find_by_id(&node.id) {
            if (prev.bounds.x - node.bounds.x).abs() > 1.0
                || (prev.bounds.y - node.bounds.y).abs() > 1.0
            {
                moved_nodes += 1;
            }
        }
    }
    VisualComparison {
        same_viewport,
        same_node_count,
        moved_nodes,
        custom_rendered_nodes,
    }
}
