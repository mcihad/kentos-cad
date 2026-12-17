//! The zoning plan follows its roads (docs/adr/9255 §8). Before a step is recorded, when it touched a part of the plan
//! (an object with `look.planPart` added, removed or changed, or the plan's settings), the plan's blocks and edges are
//! worked out again from its sources (plan_sources.rs) and written as the step's own changes:
//!
//! - a block the roads leave as it was stays as it was: nothing is written;
//! - of the blocks worked out, each old block goes to the one it overlaps most and keeps its object there: its
//!   attributes (the plan's decision there), the signs bound to it and its id stay, only its shape changes;
//! - a new block takes the attributes of the old block it overlaps most (a block divided in two: the half that is not
//!   the old object has its decision too, without the decision's own id), or none where there was no block; a block
//!   number (`Ada`) it would take is the plan's next instead (one more than the largest), so no two blocks share one
//!   (TKGM 2025/4 m.13/1: the divided block's others follow the last number; docs/adr/9255 §37);
//! - an old block no new block takes goes, with the signs bound to it;
//! - a block whose shape the step changed by hand becomes an area drawn by hand (`area`), unless it is still what the
//!   roads leave (the whole plan moved): the blocks go round it and no change of a road overwrites it.
//!
//! The edges of a plan without a boundary follow the same way. The changes join the step: one undo takes back a road
//! and the blocks it made.

use std::collections::BTreeMap;
use std::sync::Arc;

use kentos_contracts::{Entity, EntityBase, ObjectLook, PathEntity, PlanPart, ZoningPlanData};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::region::{intersect_areas, net_area};
use kentos_geometry_core::ops::plan_blocks::PlanFaces;

use crate::document::Document;
use crate::history::{MapOp, Op};
use crate::identity::{Slot, new_uid};
use crate::plan_sources::{
    PlanSources, area_box, area_geometry, boxes_meet, polygon_areas, rule_of, same_area,
};
use crate::store::Stored;

/// Places within this are the same, m: a block worked out again from the same roads is the block it was.
const SAME: f64 = 1e-6;
/// The least overlap that carries a decision, µm² (0,01 m²).
const CARRIES: f64 = 0.01e6;
/// The decision's own id (the profile's `KararKimlik`): a block divided in two keeps it in one half only.
const DECISION_ID: &str = "KararKimlik";
/// A block's number: a block divided off takes the plan's next one.
const BLOCK_NUMBER: &str = "Ada";

/// A parcel's number: a polygon outside the plan carrying it is a parcel, its block's by its `Ada`.
const PARCEL_NUMBER: &str = "Parsel";

fn part(s: &Stored) -> Option<PlanPart> {
    s.entity.base().look.plan_part
}

/// Whether two objects have the same shape: a polygon's rings, bulges and parts.
fn same_shape(a: &Entity, b: &Entity) -> bool {
    match (a, b) {
        (Entity::Polygon(p), Entity::Polygon(q)) => {
            p.pts == q.pts && p.bulges == q.bulges && p.holes == q.holes && p.parts == q.parts
        }
        _ => false,
    }
}

/// The part's area worked out: its ring as a polygon's geometry.
pub(crate) fn set_geometry(p: &mut PathEntity, a: &Area) {
    let (pts, bulges, holes) = area_geometry(a);
    p.pts = pts;
    p.bulges = bulges;
    p.holes = holes;
    p.zs = None;
    p.ms = None;
    p.parts = None;
    p.widths = None;
}

/// A new polygon of the part on `layer`.
fn new_polygon(a: &Area, layer: &str, part: PlanPart, attrs: BTreeMap<String, String>) -> Entity {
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
            look: ObjectLook {
                plan_part: Some(part),
                ..ObjectLook::default()
            },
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
    set_geometry(&mut p, a);
    Entity::Polygon(p)
}

/// How much two areas have in common, in square micrometres: two halves of one block overlap it alike, and the last
/// digits of a computed area must not choose between them; the blocks' order does.
fn overlap(a: &Area, b: &Area) -> f64 {
    let m2: f64 = intersect_areas(&[a.clone(), b.clone()])
        .iter()
        .map(net_area)
        .sum();
    kentos_num::round_half_up(m2 * 1e6)
}

/// A parcel as the follower counts it (TKGM 2025/4 m.13/1, docs/adr/9255 §40): its slot, a point inside it (its outer
/// ring's centroid) and its block number.
struct Parcel {
    slot: Slot,
    at: [f64; 2],
    block: String,
}

impl Parcel {
    fn of(stored: &Stored) -> Option<Parcel> {
        let Entity::Polygon(p) = &*stored.entity else {
            return None;
        };
        let base = stored.entity.base();
        if base.look.plan_part.is_some()
            || base
                .attrs
                .get(PARCEL_NUMBER)
                .is_none_or(|n| n.trim().is_empty())
        {
            return None;
        }
        let area = polygon_areas(p).into_iter().next()?;
        let ring: Vec<[f64; 2]> = area
            .outer
            .pts
            .as_slice()
            .iter()
            .map(|q| [q.x, q.y])
            .collect();
        Some(Parcel {
            slot: stored.slot(),
            at: kentos_geometry_core::geometry::ring_centroid(&ring)?,
            block: base
                .attrs
                .get(BLOCK_NUMBER)
                .map(|n| n.trim().to_owned())
                .unwrap_or_default(),
        })
    }
}

/// Whether `p` lies inside `a`: in its outer ring and in none of its holes.
fn inside(p: [f64; 2], a: &Area) -> bool {
    let ring = |r: &kentos_geometry_core::geom::arrangement::Ring| -> Vec<[f64; 2]> {
        r.pts.as_slice().iter().map(|q| [q.x, q.y]).collect()
    };
    let in_ring = |r| kentos_geometry_core::geometry::point_in_ring(p, &ring(r));
    in_ring(&a.outer) && !a.holes.iter().any(in_ring)
}

/// An object of the plan worked out before: its slot, its area and its attributes.
struct Was {
    slot: Option<Slot>,
    area: Area,
    attrs: BTreeMap<String, String>,
}

impl Was {
    fn of(stored: &Stored) -> Option<Was> {
        let Entity::Polygon(p) = &*stored.entity else {
            return None;
        };
        Some(Was {
            slot: Some(stored.slot()),
            area: polygon_areas(p).into_iter().next()?,
            attrs: stored.entity.base().attrs.clone(),
        })
    }
}

impl Document {
    /// The plan's sources as the drawing has them now: its objects by their parts and the plan's corner rule.
    pub fn plan_sources(&self) -> PlanSources {
        let mut sources = PlanSources::default();
        for slot in self.store.plan_slots() {
            if let Some(stored) = self.store.get(slot) {
                sources.take(&stored.entity);
            }
        }
        sources.rule = self
            .zoning_plan()
            .and_then(|z| z.design.as_ref())
            .map(|d| rule_of(&d.corners));
        sources
    }

    /// The blocks and edges the plan would have with `adds` drawn and the objects at `without` gone (a tool's
    /// preview: the road being drawn); none when it has nothing to work them out from. Nothing is written.
    pub fn plan_faces_with(&self, adds: &[Entity], without: &[Slot]) -> Option<PlanFaces> {
        let mut sources = PlanSources::default();
        for slot in self.store.plan_slots() {
            if without.contains(&slot) {
                continue;
            }
            if let Some(stored) = self.store.get(slot) {
                sources.take(&stored.entity);
            }
        }
        for e in adds {
            sources.take(e);
        }
        sources.rule = self.plan_sources().rule;
        sources.faces()
    }

    /// The blocks and edges the plan would have with the corner rule `corners` (Planın ayarları' preview); none when it
    /// has nothing to work them out from. Nothing is written.
    pub fn plan_faces_by(&self, corners: &kentos_contracts::PlanCorners) -> Option<PlanFaces> {
        let mut sources = self.plan_sources();
        sources.rule = Some(rule_of(corners));
        sources.faces()
    }

    /// The layer a new object of the worked out `part` goes on: the plan's own (its settings), else the boundary's, else
    /// a road's, else the active layer.
    fn plan_layer(&self, part: PlanPart) -> String {
        let design = self.zoning_plan().and_then(|z| z.design.as_ref());
        let named = design.map(|d| match part {
            PlanPart::Edge => d.edge_layer.as_str(),
            _ => d.block_layer.as_str(),
        });
        if let Some(id) = named.filter(|id| self.layers().get(id).is_some()) {
            return id.to_owned();
        }
        let of = |want: PlanPart| {
            self.store.plan_slots().find_map(|slot| {
                let s = self.store.get(slot)?;
                (part_of(s) == Some(want)).then(|| s.entity.base().layer_id.clone())
            })
        };
        of(PlanPart::Boundary)
            .or_else(|| of(PlanPart::Road))
            .unwrap_or_else(|| self.layers().active().to_owned())
    }

    /// What keeps the plan's blocks and edges with its roads after `ops` (a step about to be recorded), applied: the
    /// step takes them in.
    pub(crate) fn follow_plan(&mut self, ops: &[Op]) -> Vec<Op> {
        let mut touched = false;
        let mut edited: Vec<Slot> = Vec::new();
        let mut gone: Vec<Was> = Vec::new();
        for op in ops {
            match op {
                Op::Add(s) => touched |= part(s).is_some(),
                Op::Remove(s) => match part(s) {
                    Some(PlanPart::Block) => {
                        touched = true;
                        gone.extend(Was::of(s).map(|w| Was { slot: None, ..w }));
                    }
                    Some(_) => touched = true,
                    None => {}
                },
                Op::Update { before, after } => {
                    let (b, a) = (part(before), part(after));
                    if b.is_none() && a.is_none() {
                        continue;
                    }
                    let derived = matches!(b, Some(PlanPart::Block | PlanPart::Edge));
                    // A block given a use or moved to another layer changes nothing of the plan.
                    if derived && b == a && same_shape(&before.entity, &after.entity) {
                        continue;
                    }
                    touched = true;
                    if b == Some(PlanPart::Block) && a == Some(PlanPart::Block) {
                        edited.push(after.slot());
                    }
                }
                Op::Map(MapOp::ZoningPlan { before, after }) => {
                    let design =
                        |z: &Option<ZoningPlanData>| z.as_ref().and_then(|z| z.design.clone());
                    touched |= design(before) != design(after);
                }
                _ => {}
            }
        }
        if !touched {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut faces = self.plan_sources().faces();
        // Blocks changed by hand: still blocks when the roads leave them so, else the user's own areas.
        let by_hand: Vec<Slot> = edited
            .into_iter()
            .filter(|slot| {
                let Some(Entity::Polygon(p)) = self.store.get(*slot).map(|s| &*s.entity) else {
                    return false;
                };
                let mine = polygon_areas(p);
                !faces.as_ref().is_some_and(|f| {
                    mine.iter()
                        .all(|m| f.blocks.iter().any(|b| same_area(b, m, SAME)))
                })
            })
            .collect();
        if !by_hand.is_empty() {
            for slot in by_hand {
                let Some(before) = self.store.get(slot).cloned() else {
                    continue;
                };
                let mut next = (*before.entity).clone();
                next.base_mut().look.plan_part = Some(PlanPart::Area);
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
            faces = self.plan_sources().faces();
        }
        let (blocks, edges) = match faces {
            Some(f) => (
                f.blocks,
                f.outline
                    .into_iter()
                    .map(|outer| Area {
                        outer,
                        holes: Vec::new(),
                    })
                    .collect(),
            ),
            None => (Vec::new(), Vec::new()),
        };
        let block_layer = self.plan_layer(PlanPart::Block);
        let edge_layer = self.plan_layer(PlanPart::Edge);
        self.settle(PlanPart::Block, blocks, gone, &block_layer, &mut out);
        self.settle(PlanPart::Edge, edges, Vec::new(), &edge_layer, &mut out);
        out
    }

    /// The objects of the worked out `part` made the `faces`: kept, reshaped, added and removed (see the module).
    fn settle(
        &mut self,
        part: PlanPart,
        faces: Vec<Area>,
        mut gone: Vec<Was>,
        layer: &str,
        out: &mut Vec<Op>,
    ) {
        let old: Vec<Was> = self
            .store
            .plan_slots()
            .filter_map(|slot| self.store.get(slot))
            .filter(|s| part_of(s) == Some(part))
            .filter_map(Was::of)
            .collect();
        let mut owner: Vec<Option<usize>> = vec![None; faces.len()];
        let mut taken = vec![false; old.len()];
        // The same place: nothing to write.
        for (fi, f) in faces.iter().enumerate() {
            if let Some(oi) =
                (0..old.len()).find(|&oi| !taken[oi] && same_area(&old[oi].area, f, SAME))
            {
                taken[oi] = true;
                owner[fi] = Some(oi);
            }
        }
        // The rest by the parcels they share, the most first (TKGM 2025/4 m.13/1: a divided block's number stays with
        // the piece holding most of its parcels), then by how much they overlap.
        let face_boxes: Vec<[f64; 4]> = faces.iter().map(area_box).collect();
        let old_boxes: Vec<[f64; 4]> = old.iter().map(|w| area_box(&w.area)).collect();
        let mut pairs: Vec<(usize, f64, usize, usize)> = Vec::new();
        for fi in (0..faces.len()).filter(|&fi| owner[fi].is_none()) {
            for oi in (0..old.len()).filter(|&oi| !taken[oi]) {
                if boxes_meet(&face_boxes[fi], &old_boxes[oi]) {
                    let o = overlap(&faces[fi], &old[oi].area);
                    if o > CARRIES {
                        pairs.push((0, o, fi, oi));
                    }
                }
            }
        }
        let parcels: Vec<Parcel> = if part == PlanPart::Block && !pairs.is_empty() {
            self.store.iter().filter_map(Parcel::of).collect()
        } else {
            Vec::new()
        };
        if !parcels.is_empty() {
            for pair in &mut pairs {
                let (f, w) = (&faces[pair.2], &old[pair.3].area);
                pair.0 = parcels
                    .iter()
                    .filter(|q| inside(q.at, f) && inside(q.at, w))
                    .count();
            }
        }
        pairs.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then(b.1.total_cmp(&a.1))
                .then(a.2.cmp(&b.2))
                .then(a.3.cmp(&b.3))
        });
        for &(_, _, fi, oi) in &pairs {
            if owner[fi].is_none() && !taken[oi] {
                owner[fi] = Some(oi);
                taken[oi] = true;
            }
        }
        // A new block's decision: the old block it overlaps most, kept or gone.
        let mut was: Vec<Was> = old
            .iter()
            .map(|w| Was {
                slot: None,
                area: w.area.clone(),
                attrs: w.attrs.clone(),
            })
            .collect();
        was.append(&mut gone);
        let was_boxes: Vec<[f64; 4]> = was.iter().map(|w| area_box(&w.area)).collect();
        // The plan's next block number: one more than the largest whole number its blocks and areas have.
        let mut next_number = self
            .store
            .plan_slots()
            .filter_map(|slot| self.store.get(slot))
            .filter(|s| matches!(part_of(s), Some(PlanPart::Block | PlanPart::Area)))
            .filter_map(|s| {
                s.entity
                    .base()
                    .attrs
                    .get(BLOCK_NUMBER)?
                    .trim()
                    .parse::<u64>()
                    .ok()
            })
            .max()
            .map_or(1, |n| n.saturating_add(1));
        for (fi, f) in faces.iter().enumerate() {
            match owner[fi] {
                Some(oi) => {
                    if same_area(&old[oi].area, f, SAME) {
                        continue;
                    }
                    let Some(before) = old[oi].slot.and_then(|s| self.store.get(s)).cloned() else {
                        continue;
                    };
                    let mut next = (*before.entity).clone();
                    if let Entity::Polygon(p) = &mut next {
                        set_geometry(p, f);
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
                    let mut attrs = BTreeMap::new();
                    if part == PlanPart::Block {
                        let best = (0..was.len())
                            .filter(|&k| boxes_meet(&face_boxes[fi], &was_boxes[k]))
                            .map(|k| (overlap(f, &was[k].area), k))
                            .filter(|(o, _)| *o > CARRIES)
                            .max_by(|a, b| a.0.total_cmp(&b.0).then(b.1.cmp(&a.1)));
                        if let Some((_, k)) = best {
                            attrs = was[k].attrs.clone();
                            attrs.remove(DECISION_ID);
                            // Its own number: the plan's next, never the block's it was divided from; its parcels
                            // take it with it.
                            if let Some(n) = attrs.get(BLOCK_NUMBER).map(|n| n.trim().to_owned()) {
                                if n.parse::<u64>().is_ok() {
                                    let number = next_number.to_string();
                                    for q in
                                        parcels.iter().filter(|q| q.block == n && inside(q.at, f))
                                    {
                                        self.renumber(q.slot, &number, out);
                                    }
                                    attrs.insert(BLOCK_NUMBER.to_owned(), number);
                                    next_number = next_number.saturating_add(1);
                                } else {
                                    attrs.remove(BLOCK_NUMBER);
                                }
                            }
                        }
                    }
                    if let Some(op) = self.add_worked_out(new_polygon(f, layer, part, attrs)) {
                        out.push(op);
                    }
                }
            }
        }
        for (oi, w) in old.iter().enumerate() {
            if taken[oi] {
                continue;
            }
            if let Some(before) = w.slot.and_then(|s| self.store.get(s)).cloned() {
                let op = Op::Remove(before);
                self.apply_op(&op);
                out.push(op);
            }
        }
    }

    /// Gives the parcel at `slot` the block `number`.
    fn renumber(&mut self, slot: Slot, number: &str, out: &mut Vec<Op>) {
        let Some(before) = self.store.get(slot).cloned() else {
            return;
        };
        let mut next = (*before.entity).clone();
        next.base_mut()
            .attrs
            .insert(BLOCK_NUMBER.to_owned(), number.to_owned());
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

    /// Writes a worked out object in a new slot; none when the drawing has no slot left.
    fn add_worked_out(&mut self, mut entity: Entity) -> Option<Op> {
        let slot = u32::try_from(self.next_slot).ok()?;
        self.next_slot += 1;
        entity.base_mut().id = slot;
        let op = Op::Add(Stored {
            uid: new_uid(),
            entity: Arc::new(entity),
        });
        self.apply_op(&op);
        Some(op)
    }
}

fn part_of(s: &Stored) -> Option<PlanPart> {
    part(s)
}
