//! What a zoning plan is worked out from (docs/adr/9255 §2): the drawing's objects by their part in the plan
//! (`look.planPart`), read as the geometry core's roads, areas and dividing lines, and the plan's rule for its corners.
//! The layer an object lies on counts for nothing; its part does.
//!
//! A road's values are its attributes by the profile's names (`Genislik`, `Tur`, `DonusYaricapi`); a road without a
//! width it can be drawn with is no road of the plan, and the zoning check says so.

use kentos_contracts::{
    Entity, PLAN_FOOT_KINDS, PLAN_ROAD_KIND, PLAN_ROAD_TURN, PLAN_ROAD_WIDTH, PathEntity,
    PlanCornerShape, PlanCorners, PlanPart, RingGeometry,
};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::geom::arrangement::{Area, Ring};
use kentos_geometry_core::geom::bulge::bulge_of_sweep;
use kentos_geometry_core::ops::plan_blocks::{
    CornerRule, CornerStep, PlanCut, PlanFaces, plan_blocks,
};
use kentos_geometry_core::ops::plan_roads::PlanRoad;
use kentos_geometry_core::vec2::Vec2 as CoreVec2;
use kentos_num::{TAU, cos, hypot, maximum, minimum, sin};

/// The widest road a plan has, m.
const MAX_WIDTH: f64 = kentos_contracts::MAX_PLAN_ROAD_WIDTH;

/// The plan's sources, as the geometry core reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlanSources {
    pub roads: Vec<PlanRoad>,
    pub boundary: Vec<Area>,
    pub fixed: Vec<Area>,
    pub cuts: Vec<PlanCut>,
    pub rule: Option<CornerRule>,
}

impl PlanSources {
    /// Whether the plan has anything to work out blocks from: a road, or an area drawn by hand inside a boundary.
    pub fn is_empty(&self) -> bool {
        self.roads.is_empty() && (self.boundary.is_empty() || self.fixed.is_empty())
    }

    /// Takes in an object by its part; one of no part, or of a part the program works out, is left out.
    pub fn take(&mut self, e: &Entity) {
        match e.base().look.plan_part {
            Some(PlanPart::Road) => self.roads.extend(road_of(e)),
            Some(PlanPart::Boundary) => self.boundary.extend(areas_of(e)),
            Some(PlanPart::Area) => self.fixed.extend(areas_of(e)),
            Some(PlanPart::Divider) => self.cuts.extend(cut_of(e)),
            Some(PlanPart::Block | PlanPart::Edge) | None => {}
        }
    }

    /// The blocks and edges the sources give; none when there is nothing to work out.
    pub fn faces(&self) -> Option<PlanFaces> {
        if self.is_empty() {
            return None;
        }
        let rule = self
            .rule
            .clone()
            .unwrap_or_else(|| rule_of(&PlanCorners::default()));
        Some(plan_blocks(
            &self.roads,
            &self.boundary,
            &self.fixed,
            &self.cuts,
            &rule,
        ))
    }
}

/// The plan's corner rule as the geometry core takes it.
pub fn rule_of(c: &PlanCorners) -> CornerRule {
    CornerRule {
        round: c.shape == PlanCornerShape::Round,
        steps: c
            .steps
            .iter()
            .map(|s| CornerStep {
                below: s.below,
                size: s.size,
            })
            .collect(),
        beyond: c.beyond,
    }
}

/// A number as an attribute holds it: a decimal point or a decimal comma.
pub fn attr_number(e: &Entity, key: &str) -> Option<f64> {
    let text = e.base().attrs.get(key)?.trim().replace(',', ".");
    text.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// A road's width, when it has one a road can be drawn with.
pub fn road_width(e: &Entity) -> Option<f64> {
    attr_number(e, PLAN_ROAD_WIDTH).filter(|w| *w > 0.0 && *w <= MAX_WIDTH)
}

fn v(p: &kentos_contracts::Vec2) -> CoreVec2 {
    CoreVec2::new(p.x, p.y)
}

/// A centre line drawn as an arc: its two ends and the bulge between them (counter-clockwise from `a0` to `a1`).
fn arc_line(c: CoreVec2, r: f64, a0: f64, a1: f64) -> (Vec<CoreVec2>, f64) {
    let mut sweep = a1 - a0;
    while sweep <= 0.0 {
        sweep += TAU;
    }
    while sweep > TAU {
        sweep -= TAU;
    }
    let at = |a: f64| CoreVec2::new(c.x + r * cos(a), c.y + r * sin(a));
    (vec![at(a0), at(a0 + sweep)], bulge_of_sweep(sweep))
}

/// A circle as a closed line of two half circles.
fn circle_line(c: CoreVec2, r: f64) -> (Vec<CoreVec2>, Vec<f64>) {
    (
        vec![CoreVec2::new(c.x + r, c.y), CoreVec2::new(c.x - r, c.y)],
        vec![1.0, 1.0],
    )
}

/// A road of the plan: its centre line and its values; none without a width.
pub fn road_of(e: &Entity) -> Option<PlanRoad> {
    let width = road_width(e)?;
    let kind = e.base().attrs.get(PLAN_ROAD_KIND).map(String::as_str);
    let turn = attr_number(e, PLAN_ROAD_TURN).filter(|t| *t > 0.0 && *t <= MAX_WIDTH);
    let (pts, bulges, closed) = match e {
        Entity::Line(l) => (vec![v(&l.a), v(&l.b)], None, false),
        Entity::Polyline(p) => (p.pts.iter().map(v).collect(), p.bulges.clone(), p.closed),
        Entity::Arc(a) => {
            let (pts, b) = arc_line(v(&a.c), a.r, a.a0, a.a1);
            (pts, Some(vec![b, 0.0]), false)
        }
        Entity::Circle(c) => {
            let (pts, b) = circle_line(v(&c.c), c.r);
            (pts, Some(b), true)
        }
        _ => return None,
    };
    (pts.len() >= 2).then(|| PlanRoad {
        pts,
        bulges,
        closed,
        width,
        turns: [turn.unwrap_or(0.0); 2],
        corners: !kind.is_some_and(|k| PLAN_FOOT_KINDS.contains(&k)),
    })
}

/// A dividing line of the plan.
pub fn cut_of(e: &Entity) -> Option<PlanCut> {
    let (pts, bulges) = match e {
        Entity::Line(l) => (vec![v(&l.a), v(&l.b)], None),
        Entity::Polyline(p) if !p.closed => (p.pts.iter().map(v).collect(), p.bulges.clone()),
        Entity::Arc(a) => {
            let (pts, b) = arc_line(v(&a.c), a.r, a.a0, a.a1);
            (pts, Some(vec![b, 0.0]))
        }
        _ => return None,
    };
    (pts.len() >= 2).then_some(PlanCut { pts, bulges })
}

fn ring(pts: &[kentos_contracts::Vec2], bulges: &Option<Vec<f64>>) -> Ring {
    Ring {
        pts: Coords::plane(pts.iter().map(v).collect()),
        bulges: bulges.clone(),
    }
}

fn holes(list: &Option<Vec<RingGeometry>>) -> Vec<Ring> {
    list.iter()
        .flatten()
        .filter(|h| h.pts.len() >= 3 || h.bulges.is_some())
        .map(|h| ring(&h.pts, &h.bulges))
        .collect()
}

/// A polygon's areas: its ring with its holes, and its further parts.
pub fn polygon_areas(p: &PathEntity) -> Vec<Area> {
    let mut out = Vec::new();
    if p.pts.len() >= 2 {
        out.push(Area {
            outer: ring(&p.pts, &p.bulges),
            holes: holes(&p.holes),
        });
    }
    for part in p.parts.iter().flatten() {
        if part.pts.len() >= 2 {
            out.push(Area {
                outer: ring(&part.pts, &part.bulges),
                holes: holes(&part.holes),
            });
        }
    }
    out
}

/// The areas an object of the plan encloses: a polygon's, a closed line's, a circle's.
pub fn areas_of(e: &Entity) -> Vec<Area> {
    match e {
        Entity::Polygon(p) => polygon_areas(p),
        Entity::Polyline(p) if p.closed && p.pts.len() >= 2 => vec![Area {
            outer: ring(&p.pts, &p.bulges),
            holes: Vec::new(),
        }],
        Entity::Circle(c) if c.r > 0.0 => {
            let (pts, bulges) = circle_line(v(&c.c), c.r);
            vec![Area {
                outer: Ring {
                    pts: Coords::plane(pts),
                    bulges: Some(bulges),
                },
                holes: Vec::new(),
            }]
        }
        _ => Vec::new(),
    }
}

/// A contract point of a core ring's vertex.
fn point(p: &CoreVec2) -> kentos_contracts::Vec2 {
    kentos_contracts::Vec2 { x: p.x, y: p.y }
}

/// An area of the plan as a polygon's geometry: its ring, its bulges, its holes.
pub fn area_geometry(
    a: &Area,
) -> (
    Vec<kentos_contracts::Vec2>,
    Option<Vec<f64>>,
    Option<Vec<RingGeometry>>,
) {
    let holes: Vec<RingGeometry> = a
        .holes
        .iter()
        .map(|h| RingGeometry {
            pts: h.pts.xy().iter().map(point).collect(),
            bulges: h.bulges.clone(),
            zs: None,
        })
        .collect();
    (
        a.outer.pts.xy().iter().map(point).collect(),
        a.outer.bulges.clone(),
        (!holes.is_empty()).then_some(holes),
    )
}

/// Whether two rings are the same within `tol` metres: the same vertices in the same order and the same bulges.
fn same_ring(a: &Ring, b: &Ring, tol: f64) -> bool {
    let (p, q) = (a.pts.xy(), b.pts.xy());
    let bulge = |r: &Ring, i: usize| {
        r.bulges
            .as_ref()
            .and_then(|b| b.get(i).copied())
            .unwrap_or(0.0)
    };
    p.len() == q.len()
        && p.iter()
            .zip(q)
            .all(|(x, y)| (x.x - y.x).abs() <= tol && (x.y - y.y).abs() <= tol)
        && (0..p.len()).all(|i| (bulge(a, i) - bulge(b, i)).abs() <= 1e-9)
}

/// Whether two areas are the same within `tol` metres, ring by ring.
pub fn same_area(a: &Area, b: &Area, tol: f64) -> bool {
    same_ring(&a.outer, &b.outer, tol)
        && a.holes.len() == b.holes.len()
        && a.holes
            .iter()
            .zip(&b.holes)
            .all(|(x, y)| same_ring(x, y, tol))
}

/// An area's box, its arcs' bulging taken in: (min x, min y, max x, max y). Only a first look for what may meet: an
/// arc of up to a half circle lies within its sagitta (half its bulge times its chord) of its chord, a larger one within
/// its circle's diameter.
pub fn area_box(a: &Area) -> [f64; 4] {
    let pts = a.outer.pts.xy();
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for p in pts {
        b = [
            minimum(b[0], p.x),
            minimum(b[1], p.y),
            maximum(b[2], p.x),
            maximum(b[3], p.y),
        ];
    }
    let mut pad: f64 = 0.0;
    for (i, bulge) in a.outer.bulges.iter().flatten().enumerate() {
        let k = bulge.abs();
        if k == 0.0 || pts.is_empty() {
            continue;
        }
        let (p, q) = (pts[i % pts.len()], pts[(i + 1) % pts.len()]);
        let chord = hypot(q.x - p.x, q.y - p.y);
        let reach = if k <= 1.0 {
            k * chord / 2.0
        } else {
            chord * (1.0 + k * k) / (2.0 * k)
        };
        pad = maximum(pad, reach);
    }
    [b[0] - pad, b[1] - pad, b[2] + pad, b[3] + pad]
}

/// Whether two boxes meet.
pub fn boxes_meet(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}
