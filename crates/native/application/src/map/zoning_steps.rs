//! Plan analizi's step list (plan/imar.md §3.3, docs/adr/9255 §26): where a zoning plan stands, read from the drawing
//! and written nowhere: its boundary's area, its roads, its decision areas and how many of them have a use and a
//! building condition, its parcels. The panel shows each as a step with the tool that does it; it counts nothing
//! itself.

use kentos_commands::{Entity, PARCEL_LAYER, ZONING_USE_FIELD};
use kentos_domain::Document;
use kentos_geometry_core::geom::region::net_area;

use crate::{zoning_analysis, zoning_road_edit, zoning_uses};

/// Where the plan stands.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlanSteps {
    /// The boundary's area, m²; none without a boundary.
    pub boundary: Option<f64>,
    /// The plan's roads.
    pub roads: usize,
    /// The decision areas (blocks, areas drawn by hand, the decision layer's polygons).
    pub areas: usize,
    /// Of those, the ones without a use.
    pub unassigned: usize,
    /// Of those, the ones with a building condition (KAKS, TAKS or storeys).
    pub conditioned: usize,
    /// The parcels on the parcel layer.
    pub parcels: usize,
}

fn has(e: &Entity, field: &str) -> bool {
    e.base()
        .attrs
        .get(field)
        .is_some_and(|v| !v.trim().is_empty())
}

/// The plan's steps as the drawing is now.
pub fn read(doc: &Document) -> PlanSteps {
    let bounds = zoning_analysis::boundary(doc);
    let boundary = (!bounds.is_empty()).then(|| bounds.iter().map(net_area).sum());
    let roads = doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| zoning_road_edit::is_road(e))
        .count();
    let decisions: Vec<&Entity> = zoning_uses::decision_slots(doc)
        .into_iter()
        .filter_map(|s| doc.get(s))
        .collect();
    let unassigned = decisions
        .iter()
        .filter(|e| !has(e, ZONING_USE_FIELD))
        .count();
    let conditioned = decisions
        .iter()
        .filter(|e| {
            [
                zoning_uses::KAKS_FIELD,
                zoning_uses::TAKS_FIELD,
                zoning_uses::FLOORS_FIELD,
            ]
            .iter()
            .any(|f| has(e, f))
        })
        .count();
    let parcels = doc
        .layer_slots(PARCEL_LAYER)
        .filter_map(|(_, s)| doc.get(s))
        .filter(|e| matches!(e, Entity::Polygon(_)))
        .count();
    PlanSteps {
        boundary,
        roads,
        areas: decisions.len(),
        unassigned,
        conditioned,
        parcels,
    }
}
