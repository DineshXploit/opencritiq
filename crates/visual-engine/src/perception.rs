use shared_types::{Bounds, UiNode};

#[derive(Debug, Clone)]
pub struct VisualRegion {
    pub label: String,
    pub bounds: Bounds,
    pub confidence: f32,
    pub matched_element_id: Option<String>,
}

/// Matches inferred visual regions against semantic UI nodes using spatial overlap (IoU).
pub fn match_regions_to_nodes(regions: &[VisualRegion], nodes: &[UiNode]) -> Vec<VisualRegion> {
    regions
        .iter()
        .map(|region| {
            let mut best_id = None;
            let mut best_iou = 0.25_f64;
            for node in nodes {
                if !node.state.visible || !node.bounds.is_valid() {
                    continue;
                }
                let iou = intersection_over_union(&region.bounds, &node.bounds);
                if iou > best_iou {
                    best_iou = iou;
                    best_id = Some(node.id.clone());
                }
            }
            let mut mapped = region.clone();
            mapped.matched_element_id = best_id;
            mapped
        })
        .collect()
}

pub fn intersection_over_union(a: &Bounds, b: &Bounds) -> f64 {
    let x1 = a.x.max(b.x);
    let y1 = a.y.max(b.y);
    let x2 = (a.x + a.width).min(b.x + b.width);
    let y2 = (a.y + a.height).min(b.y + b.height);
    if x2 <= x1 || y2 <= y1 {
        return 0.0;
    }
    let inter = (x2 - x1) * (y2 - y1);
    let union = a.area() + b.area() - inter;
    if union <= 0.0 {
        0.0
    } else {
        inter / union
    }
}
