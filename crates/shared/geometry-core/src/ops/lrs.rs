//! A path's measures (docs/adr/0224): a route is parts walked in order, each a path of vertices, bulges (an arc edge)
//! and a measure (M) a vertex, none where it has none. On an edge with both ends measured M runs linearly along it: by
//! length on a straight edge, by angle on an arc. The measure direction is the route's: from its first measured vertex
//! to its last in walked order; when the last is smaller, against the drawing. Km yaz by measure asks it
//! (`ops::stationing`).
//!
//! An edge with no length in plan (a vertical edge, as Birleştir joins two Zs) runs the way of its part's next edge
//! with a length, or else its last one (plan/geometri.md GM-50).

use crate::coords::Coords;
use crate::geom::bulge::bulge_arc;
use crate::geom::intersect::{Edge, point_at as edge_point};
use crate::vec2::Vec2;
use kentos_num::{cos, hypot, maximum, minimum, sin};

/// Two places this near are one (m).
const ON: f64 = kentos_num::tol::TOUCH.metres();

/// A part of a route: its vertices with their Zs, its arcs' bulges and each
/// vertex's measure, none where it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct RoutePart {
    pub pts: Coords,
    pub bulges: Option<Vec<f64>>,
    pub ms: Vec<Option<f64>>,
}

crate::json_struct!(RoutePart { pts, bulges, ms });

/// A route: its parts in walked order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub parts: Vec<RoutePart>,
}

crate::json_struct!(Route { parts });

/// An edge of a route with its ends and their measures.
#[derive(Clone, Copy, Debug)]
struct Step {
    edge: Edge,
    a: Vec2,
    b: Vec2,
    ma: Option<f64>,
    mb: Option<f64>,
    len: f64,
}

impl Step {
    fn at(&self, t: f64) -> Vec2 {
        // The ends are the vertices themselves.
        if t == 0.0 {
            self.a
        } else if t == 1.0 {
            self.b
        } else {
            edge_point(&self.edge, t)
        }
    }

    /// Whether the edge has no length in plan: a straight edge whose ends are one place.
    fn flat(&self) -> bool {
        matches!(self.edge, Edge::Seg { .. }) && self.len <= ON
    }

    /// The unit direction of travel at `t`; none on an edge with no length in plan ([`Walk::tangent`] lends it one).
    fn tangent(&self, t: f64) -> Option<Vec2> {
        match self.edge {
            Edge::Seg { a, b } => {
                let l = hypot(b.x - a.x, b.y - a.y);
                (l > ON).then(|| Vec2::new((b.x - a.x) / l, (b.y - a.y) / l))
            }
            Edge::Arc { a0, sweep, .. } => {
                let ang = a0 + sweep * t;
                let s = if sweep > 0.0 { 1.0 } else { -1.0 };
                Some(Vec2::new(-sin(ang) * s, cos(ang) * s))
            }
        }
    }
}

/// A part's edges, in order.
fn steps(part: &RoutePart) -> Vec<Step> {
    let n = part.pts.len();
    (0..n.saturating_sub(1))
        .map(|i| {
            let (a, b) = (part.pts[i], part.pts[i + 1]);
            let bulge = part
                .bulges
                .as_ref()
                .and_then(|v| v.get(i))
                .copied()
                .unwrap_or(0.0);
            let (edge, len) = match bulge_arc(a, b, bulge) {
                Some(arc) => (
                    Edge::Arc {
                        c: arc.c,
                        r: arc.r,
                        a0: arc.a0,
                        sweep: arc.sweep,
                    },
                    arc.sweep.abs() * arc.r,
                ),
                None => (Edge::Seg { a, b }, hypot(b.x - a.x, b.y - a.y)),
            };
            let m = |k: usize| part.ms.get(k).copied().flatten();
            Step {
                edge,
                a,
                b,
                ma: m(i),
                mb: m(i + 1),
                len,
            }
        })
        .collect()
}

/// +1 when the route's measures grow along the drawing, -1 when they fall.
fn direction(route: &Route) -> f64 {
    let mut measured = route.parts.iter().flat_map(|p| p.ms.iter().flatten());
    let Some(&first) = measured.next() else {
        return 1.0;
    };
    match measured.last() {
        Some(&last) if last < first => -1.0,
        _ => 1.0,
    }
}

/// The least and most measure of the route.
pub fn measure_range(route: &Route) -> Option<(f64, f64)> {
    route
        .parts
        .iter()
        .flat_map(|p| p.ms.iter().flatten().copied())
        .fold(None, |r, m| match r {
            None => Some((m, m)),
            Some((lo, hi)) => Some((minimum(lo, m), maximum(hi, m))),
        })
}

/// A route made ready to walk: its edges in walked order with their part,
/// index in the part and the length walked before them, its measure
/// direction and range. Made once, asked many times.
pub struct Walk {
    steps: Vec<Step>,
    /// Each step's part and index in it, and the length walked before it.
    at: Vec<(usize, usize, f64)>,
    dir: f64,
    range: Option<(f64, f64)>,
}

impl Walk {
    pub fn new(route: &Route) -> Walk {
        let mut steps = Vec::new();
        let mut at = Vec::new();
        let mut along = 0.0;
        for (k, part) in route.parts.iter().enumerate() {
            for (i, s) in self::steps(part).into_iter().enumerate() {
                at.push((k, i, along));
                along += s.len;
                steps.push(s);
            }
        }
        Walk {
            steps,
            at,
            dir: direction(route),
            range: measure_range(route),
        }
    }

    /// The unit direction of travel on step `k` at `t`. A step with no length in plan has the direction of the next
    /// step of its part with a length at its start, or else of the one before at its end; a part with no length has none (plan/geometri.md GM-50).
    fn tangent(&self, k: usize, t: f64) -> Vec2 {
        if let Some(d) = self.steps[k].tangent(t) {
            return d;
        }
        let part = self.at[k].0;
        let same = |j: &usize| self.at[*j].0 == part && !self.steps[*j].flat();
        (k + 1..self.steps.len())
            .take_while(|j| self.at[*j].0 == part)
            .find(same)
            .and_then(|j| self.steps[j].tangent(0.0))
            .or_else(|| {
                (0..k)
                    .rev()
                    .take_while(|j| self.at[*j].0 == part)
                    .find(same)
                    .and_then(|j| self.steps[j].tangent(1.0))
            })
            .unwrap_or(Vec2::new(0.0, 0.0))
    }

    /// The first place in walked order whose measure is `m` (on an edge of
    /// equal ends, its start), the unit direction the measures run there
    /// (the route's measure direction) and the length walked to it; none
    /// outside the route's measures (Km yaz by measure, docs/adr/0224 §6).
    pub fn frame_at(&self, m: f64) -> Option<(Vec2, Vec2, f64)> {
        for (k, s) in self.steps.iter().enumerate() {
            let (Some(ma), Some(mb)) = (s.ma, s.mb) else {
                continue;
            };
            if minimum(ma, mb) <= m && m <= maximum(ma, mb) {
                let t = if ma == mb { 0.0 } else { (m - ma) / (mb - ma) };
                let tan = self.tangent(k, t);
                let along = self.at[k].2 + s.len * t;
                return Some((
                    s.at(t),
                    Vec2::new(tan.x * self.dir, tan.y * self.dir),
                    along,
                ));
            }
        }
        None
    }

    /// The route's least and most measure.
    pub fn range(&self) -> Option<(f64, f64)> {
        self.range
    }

    /// The route's measures, first and last in walked order.
    pub fn ends(&self) -> Option<(f64, f64)> {
        let mut ms = self.steps.iter().flat_map(|s| [s.ma, s.mb]).flatten();
        let first = ms.next()?;
        Some((first, ms.last().unwrap_or(first)))
    }
}
