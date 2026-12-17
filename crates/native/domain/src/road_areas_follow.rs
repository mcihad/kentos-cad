//! The road areas follow the plan (docs/adr/9255 §50): when a step changes a part of the zoning plan and the drawing has
//! road areas (objects carrying “Yol alanı”, drawn by `cad.zoning.roads.areas`), they are worked out again from the
//! blocks just followed and the roads' cross-section (the core's `ops::plan_road_areas`, the command's own) and
//! written in the same step: the n-th sidewalk object takes the n-th sidewalk, the n-th median the n-th median; one
//! more is added on the first area's layer, one fewer removed. Areas on a locked layer are left as they are.

use std::collections::BTreeMap;
use std::sync::Arc;

use kentos_contracts::{
    Entity, EntityBase, ObjectLook, PLAN_ROAD_MEDIAN, PLAN_ROAD_SIDEWALK, PathEntity, PlanPart,
    ROAD_AREA_MEDIAN, ROAD_AREA_SIDEWALK, ZONING_ROAD_AREA_ATTR,
};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::ops::plan_road_areas::{AreaRoad, road_areas};

use crate::document::Document;
use crate::history::Op;
use crate::identity::{Slot, new_uid};
use crate::plan_sources::{areas_of, attr_number, road_of};
use crate::store::Stored;

/// The plan's roads as their areas read them, in the plan's order.
pub fn area_roads(doc: &Document) -> Vec<AreaRoad> {
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .filter_map(|e| {
            let r = road_of(e)?;
            let positive = |k: &str| attr_number(e, k).filter(|v| *v > 0.0).unwrap_or(0.0);
            Some(AreaRoad {
                pts: r.pts,
                bulges: r.bulges.unwrap_or_default(),
                closed: r.closed,
                width: r.width,
                sidewalk: positive(PLAN_ROAD_SIDEWALK),
                median: positive(PLAN_ROAD_MEDIAN),
            })
        })
        .collect()
}

/// The plan's blocks' areas, in its order.
fn block_areas(doc: &Document) -> Vec<Area> {
    doc.plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
        .flat_map(areas_of)
        .collect()
}

fn touches_plan(ops: &[Op]) -> bool {
    let part = |s: &Stored| s.entity.base().look.plan_part.is_some();
    ops.iter().any(|op| match op {
        Op::Add(s) | Op::Remove(s) => part(s),
        Op::Update { before, after } => part(before) || part(after),
        _ => false,
    })
}

/// A new road area on `layer`.
fn new_area(a: &Area, layer: &str, what: &str) -> Entity {
    let mut attrs = BTreeMap::new();
    attrs.insert(ZONING_ROAD_AREA_ATTR.to_owned(), what.to_owned());
    let mut p = PathEntity {
        space_separator: None,
        base: EntityBase {
            id: 0,
            layer_id: layer.to_owned(),
            color: None,
            attrs,
            label: None,
            symbol: None,
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
            look: ObjectLook::default(),
        },
        pts: Vec::new(),
        bulges: None,
        holes: None,
        zs: None,
        ms: None,
        parts: None,
        closed: false,
        widths: None,
    };
    crate::plan_follow::set_geometry(&mut p, a);
    Entity::Polygon(p)
}

impl Document {
    pub(crate) fn follow_road_areas(&mut self, ops: &[Op]) -> Vec<Op> {
        if !touches_plan(ops) {
            return Vec::new();
        }
        let old: Vec<(Slot, String, String)> = self
            .store
            .iter()
            .filter_map(|s| {
                let what = s.entity.base().attrs.get(ZONING_ROAD_AREA_ATTR)?;
                Some((s.slot(), what.clone(), s.entity.base().layer_id.clone()))
            })
            .collect();
        let Some(layer) = old.first().map(|(_, _, l)| l.clone()) else {
            return Vec::new();
        };
        if old.iter().any(|(_, _, l)| self.layers().is_locked(l)) {
            return Vec::new();
        }
        let areas = road_areas(&block_areas(self), &area_roads(self));
        let mut out = Vec::new();
        for (what, new) in [
            (ROAD_AREA_SIDEWALK, &areas.sidewalks),
            (ROAD_AREA_MEDIAN, &areas.medians),
        ] {
            let mine: Vec<Slot> = old
                .iter()
                .filter(|(_, w, _)| w == what)
                .map(|(s, _, _)| *s)
                .collect();
            for (k, a) in new.iter().enumerate() {
                match mine.get(k).and_then(|s| self.store.get(*s)).cloned() {
                    Some(before) => {
                        let mut next = (*before.entity).clone();
                        let Entity::Polygon(p) = &mut next else {
                            continue;
                        };
                        crate::plan_follow::set_geometry(p, a);
                        if next == *before.entity {
                            continue;
                        }
                        let op = Op::Update {
                            after: Stored {
                                uid: before.uid,
                                entity: Arc::new(next),
                            },
                            before,
                        };
                        self.apply_op(&op);
                        out.push(op);
                    }
                    None => {
                        let Ok(slot) = u32::try_from(self.next_slot) else {
                            continue;
                        };
                        self.next_slot += 1;
                        let mut entity = new_area(a, &layer, what);
                        entity.base_mut().id = slot;
                        let op = Op::Add(Stored {
                            uid: new_uid(),
                            entity: Arc::new(entity),
                        });
                        self.apply_op(&op);
                        out.push(op);
                    }
                }
            }
            for s in mine.iter().skip(new.len()) {
                if let Some(before) = self.store.get(*s).cloned() {
                    let op = Op::Remove(before);
                    self.apply_op(&op);
                    out.push(op);
                }
            }
        }
        out
    }
}
