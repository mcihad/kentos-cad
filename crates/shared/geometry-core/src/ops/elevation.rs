//! A route's measures (M) carried to an edit's new vertices (docs/adr/0224 §2), and a path's length in space. The
//! measures are not Zs: the operations give the Zs of the vertices they keep and make themselves (docs/adr/9407 §3),
//! and nothing carries a Z by place. An edit's geometry comes without measures; each vertex of the result takes one
//! from the objects the edit started from, by the first of these rules that reaches it (docs/adr/0142 §4, kept for
//! the measures, docs/adr/9407 decision 2):
//!
//! 1. on a source vertex (within [`ON`]): that vertex's measure;
//! 2. `same`, given for an edit that moves an object's own vertices (a grip,
//!    Esnet, a typed coordinate) and for Ötele's copy, with as many vertices:
//!    the measure of the vertex in the same place of its order;
//! 3. on a source edge: the edge's, linearly along it (a cut, a new corner,
//!    a fillet's or a chamfer's end), by length on a straight edge and by
//!    angle on an arc;
//! 4. an open result's end on the straight extension of a source's end edge:
//!    that edge's grade carried on (Uzat, Uzat-kısalt);
//! 5. for Ötele, the measure at the closest point of the sources.
//!
//! A vertex no rule reaches has none (`None`, not 0), and so has one whose
//! edge has an end without a measure.

use crate::api::Op;
use crate::geom::bulge::bulge_arc;
use crate::geom::intersect::{Edge, closest_on_edge, param_on};
use crate::op;
use crate::vec2::Vec2;
use kentos_num::{hypot, hypot3};

/// How near a vertex must be to lie on a source vertex or edge (m).
pub const ON: f64 = kentos_num::tol::TOUCH.metres();

/// A path of an object before the edit, with a value for each vertex (its measure, or its Z where a path's Zs are
/// read): a line (two vertices), a polyline, a polygon's outer ring or one of its holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Elevated {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
    pub closed: bool,
    pub zs: Vec<Option<f64>>,
}

crate::json_struct!(Elevated {
    pts,
    bulges,
    closed,
    zs
});

/// Whether rule 5 (Ötele's closest point) applies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    Along,
    Offset,
}

/// An edge of a source with its ends' measures.
type Rise = (Edge, Option<f64>, Option<f64>);

/// A source's edges, each with its ends' measures.
fn edges(s: &Elevated) -> Vec<Rise> {
    let n = s.pts.len();
    let count = if s.closed { n } else { n.saturating_sub(1) };
    (0..count)
        .map(|i| {
            let j = (i + 1) % n;
            let (a, b) = (s.pts[i], s.pts[j]);
            let bulge = s.bulges.as_ref().and_then(|v| v.get(i)).copied();
            let edge = match bulge.and_then(|v| bulge_arc(a, b, v)) {
                Some(arc) => Edge::Arc {
                    c: arc.c,
                    r: arc.r,
                    a0: arc.a0,
                    sweep: arc.sweep,
                },
                None => Edge::Seg { a, b },
            };
            let z = |k: usize| s.zs.get(k).copied().flatten();
            (edge, z(i), z(j))
        })
        .collect()
}

fn between(za: Option<f64>, zb: Option<f64>, t: f64) -> Option<f64> {
    Some(za? + (zb? - za?) * t)
}

/// Rule 4: `p` beyond a straight end edge of an open source, on its line.
fn extended(p: Vec2, s: &Elevated) -> Option<f64> {
    let n = s.pts.len();
    if s.closed || n < 2 {
        return None;
    }
    let straight = |i: usize| {
        s.bulges
            .as_ref()
            .and_then(|v| v.get(i))
            .is_none_or(|&b| b == 0.0)
    };
    let z = |k: usize| s.zs.get(k).copied().flatten();
    // The last edge carried on past its end, the first before its start.
    let ends = [(n - 2, n - 1, true), (0, 1, false)];
    for (i, j, forward) in ends {
        if !straight(i) {
            continue;
        }
        let (a, b) = (s.pts[i], s.pts[j]);
        let edge = Edge::Seg { a, b };
        let t = param_on(&edge, p);
        let beyond = if forward { t > 1.0 } else { t < 0.0 };
        let on_line = Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
        if beyond
            && hypot(p.x - on_line.x, p.y - on_line.y) <= ON
            && let Some(v) = between(z(i), z(j), t)
        {
            return Some(v);
        }
    }
    None
}

/// Measures for the vertices `pts` of an edit's result (`closed`: a ring),
/// carried from `sources` by the module's rules; `same` is the object itself
/// before the edit, when the result replaces it.
pub fn carry_measures(
    pts: &[Vec2],
    closed: bool,
    same: Option<&Elevated>,
    sources: &[Elevated],
    carry: Carry,
) -> Vec<Option<f64>> {
    let all: Vec<Vec<Rise>> = sources.iter().map(edges).collect();
    let last = pts.len().saturating_sub(1);
    pts.iter()
        .enumerate()
        .map(|(i, &p)| {
            // 1. On a source vertex.
            for s in sources {
                for (k, q) in s.pts.iter().enumerate() {
                    if hypot(p.x - q.x, p.y - q.y) <= ON
                        && let Some(z) = s.zs.get(k).copied().flatten()
                    {
                        return Some(z);
                    }
                }
            }
            // 2. The same object's vertex in the same place of its order.
            if let Some(s) = same.filter(|s| s.pts.len() == pts.len())
                && let Some(z) = s.zs.get(i).copied().flatten()
            {
                return Some(z);
            }
            // 3. On a source edge.
            for edges in &all {
                for (edge, za, zb) in edges {
                    let hit = closest_on_edge(edge, p);
                    if hit.d <= ON
                        && let Some(z) = between(*za, *zb, hit.t)
                    {
                        return Some(z);
                    }
                }
            }
            // 4. An open result's end on a source's extension.
            if !closed
                && (i == 0 || i == last)
                && let Some(z) = sources.iter().find_map(|s| extended(p, s))
            {
                return Some(z);
            }
            // 5. Ötele: the closest point of the sources.
            if carry == Carry::Offset {
                let mut best: Option<(f64, Option<f64>)> = None;
                for edges in &all {
                    for (edge, za, zb) in edges {
                        let hit = closest_on_edge(edge, p);
                        if best.is_none_or(|(d, _)| hit.d < d) {
                            best = Some((hit.d, between(*za, *zb, hit.t)));
                        }
                    }
                }
                return best.and_then(|(_, z)| z);
            }
            None
        })
        .collect()
}

/// A path's length in space (docs/adr/0142, 9407 §7 and decision 34), edge by edge: a straight edge's is its length
/// in space, `√(Δx² + Δy² + Δz²)` rounded once ([`hypot3`]); an arc's its length in plan along the curve with the
/// rise between its ends, `√(plan² + rise²)`. `None` unless every vertex has a Z. The plan length stays the measure of
/// record (areas, perimeters, dimensions); this one is shown beside it.
pub fn length_3d(
    pts: &[Vec2],
    bulges: Option<&[f64]>,
    closed: bool,
    zs: &[Option<f64>],
) -> Option<f64> {
    if pts.len() < 2 || zs.len() != pts.len() {
        return None;
    }
    let n = pts.len();
    let count = if closed { n } else { n - 1 };
    let mut sum = 0.0;
    for i in 0..count {
        let j = (i + 1) % n;
        let (a, b) = (pts[i], pts[j]);
        let rise = zs[j]? - zs[i]?;
        sum += match bulges
            .and_then(|v| v.get(i))
            .and_then(|&v| bulge_arc(a, b, v))
        {
            Some(arc) => hypot(arc.r * arc.sweep.abs(), rise),
            // Not the plane's length first and the rise after: that rounds twice.
            None => hypot3(b.x - a.x, b.y - a.y, rise),
        };
    }
    Some(sum)
}

pub(crate) static OPS: &[Op] = &[op!(
    "length3d",
    |pts: Vec<Vec2>, bulges: Option<Vec<f64>>, closed: bool, zs: Vec<Option<f64>>| {
        length_3d(&pts, bulges.as_deref(), closed, &zs)
    }
)];

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    fn line(a: Vec2, b: Vec2, za: Option<f64>, zb: Option<f64>) -> Elevated {
        Elevated {
            pts: vec![a, b],
            bulges: None,
            closed: false,
            zs: vec![za, zb],
        }
    }

    #[test]
    fn a_cut_on_an_edge_takes_its_measure_linearly() {
        // (0,0,10)–(10,0,20): the middle is 15, a quarter 12.5, the ends their own.
        let s = [line(v(0.0, 0.0), v(10.0, 0.0), Some(10.0), Some(20.0))];
        let got = carry_measures(
            &[v(0.0, 0.0), v(5.0, 0.0), v(2.5, 0.0), v(10.0, 0.0)],
            false,
            None,
            &s,
            Carry::Along,
        );
        assert_eq!(got, [Some(10.0), Some(15.0), Some(12.5), Some(20.0)]);
        // Off the line: none, unless it is Ötele's copy.
        assert_eq!(
            carry_measures(&[v(5.0, 1.0)], false, None, &s, Carry::Along),
            [None]
        );
        assert_eq!(
            carry_measures(&[v(5.0, 1.0)], false, None, &s, Carry::Offset),
            [Some(15.0)]
        );
    }

    #[test]
    fn an_edge_with_an_end_without_a_measure_gives_none() {
        let s = [line(v(0.0, 0.0), v(10.0, 0.0), Some(10.0), None)];
        let got = carry_measures(&[v(0.0, 0.0), v(5.0, 0.0)], false, None, &s, Carry::Along);
        assert_eq!(got, [Some(10.0), None]);
    }

    #[test]
    fn an_arc_edge_shares_its_measure_by_angle() {
        // A half circle from (0,0) to (10,0) (bulge 1): its middle is at a
        // quarter of a turn, half of its sweep.
        let s = [Elevated {
            pts: vec![v(0.0, 0.0), v(10.0, 0.0)],
            bulges: Some(vec![1.0, 0.0]),
            closed: false,
            zs: vec![Some(0.0), Some(10.0)],
        }];
        let arc = bulge_arc(v(0.0, 0.0), v(10.0, 0.0), 1.0).unwrap();
        let mid = arc.a0 + arc.sweep / 2.0;
        let m = v(
            arc.c.x + kentos_num::cos(mid) * arc.r,
            arc.c.y + kentos_num::sin(mid) * arc.r,
        );
        let got = carry_measures(&[m], false, None, &s, Carry::Along);
        let z = got[0].unwrap();
        assert!((z - 5.0).abs() < 1e-9, "{z}");
    }

    #[test]
    fn an_extended_end_carries_the_grade_on() {
        // Grade 1 in 10 from (0,0,0) to (10,0,1): extended to x = 15 it is 1.5,
        // and before its start, at x = −5, −0.5.
        let s = [line(v(0.0, 0.0), v(10.0, 0.0), Some(0.0), Some(1.0))];
        let got = carry_measures(&[v(0.0, 0.0), v(15.0, 0.0)], false, None, &s, Carry::Along);
        assert_eq!(got, [Some(0.0), Some(1.5)]);
        let got = carry_measures(&[v(-5.0, 0.0), v(10.0, 0.0)], false, None, &s, Carry::Along);
        assert_eq!(got, [Some(-0.5), Some(1.0)]);
        // Only an end: a middle vertex out on the extension is not reached.
        let got = carry_measures(
            &[v(0.0, 0.0), v(15.0, 0.0), v(15.0, 5.0)],
            false,
            None,
            &s,
            Carry::Along,
        );
        assert_eq!(got, [Some(0.0), None, None]);
    }

    #[test]
    fn a_moved_vertex_keeps_its_own_by_its_place() {
        // A grip moves the second vertex off everything: the same object's order answers.
        let before = Elevated {
            pts: vec![v(0.0, 0.0), v(5.0, 0.0), v(10.0, 0.0)],
            bulges: None,
            closed: false,
            zs: vec![Some(1.0), Some(2.0), Some(3.0)],
        };
        let after = [v(0.0, 0.0), v(5.0, 7.0), v(10.0, 0.0)];
        let got = carry_measures(
            &after,
            false,
            Some(&before),
            std::slice::from_ref(&before),
            Carry::Along,
        );
        assert_eq!(got, [Some(1.0), Some(2.0), Some(3.0)]);
        // Reversed, the vertices find their own by place in the plane, not by order.
        let reversed = [v(10.0, 0.0), v(5.0, 0.0), v(0.0, 0.0)];
        let got = carry_measures(
            &reversed,
            false,
            Some(&before),
            std::slice::from_ref(&before),
            Carry::Along,
        );
        assert_eq!(got, [Some(3.0), Some(2.0), Some(1.0)]);
    }

    #[test]
    fn the_length_in_space_adds_the_rise_to_each_edge() {
        // 30 m in plan rising 40 m is 50 m; then 10 m level: 60 m in all.
        let pts = [v(0.0, 0.0), v(30.0, 0.0), v(40.0, 0.0)];
        let zs = [Some(0.0), Some(40.0), Some(40.0)];
        assert_eq!(length_3d(&pts, None, false, &zs), Some(60.0));
        // Closed: the closing edge counts, 40 m level back.
        assert_eq!(
            length_3d(&pts, None, true, &zs),
            Some(60.0 + hypot(40.0, 40.0))
        );
        // A vertex without a Z: no length in space.
        assert_eq!(
            length_3d(&pts, None, false, &[Some(0.0), None, Some(1.0)]),
            None
        );
        // A half circle of 10 m chord is 5π long in plan; rising 5π it is 5π√2.
        let arc = length_3d(
            &[v(0.0, 0.0), v(10.0, 0.0)],
            Some(&[1.0, 0.0]),
            false,
            &[Some(0.0), Some(5.0 * kentos_num::PI)],
        )
        .unwrap();
        assert!(
            (arc - 5.0 * kentos_num::PI * std::f64::consts::SQRT_2).abs() < 1e-9,
            "{arc}"
        );
    }

    /// A straight edge's length in space is rounded once, by hand (docs/adr/9407 decision 34): the double nearest to
    /// the exact root.
    #[test]
    fn a_straight_edge_in_space_is_rounded_once() {
        let edge = |a: Vec2, b: Vec2, za: f64, zb: f64| {
            length_3d(&[a, b], None, false, &[Some(za), Some(zb)]).unwrap()
        };
        // (0,0,10)–(10,0,20): √200.
        assert_eq!(
            edge(v(0.0, 0.0), v(10.0, 0.0), 10.0, 20.0),
            14.142_135_623_730_951
        );
        // (0,0,0)–(1,1,1): √3 is 1.7320508075688772; √2 first and the rise after give 1.7320508075688774.
        assert_eq!(
            edge(v(0.0, 0.0), v(1.0, 1.0), 0.0, 1.0),
            1.732_050_807_568_877_2
        );
        // (0,0,0)–(3,4,12): 13, a whole box.
        assert_eq!(edge(v(0.0, 0.0), v(3.0, 4.0), 0.0, 12.0), 13.0);
        // At map size the differences are taken first, as the user's coordinates give them.
        assert_eq!(
            edge(
                v(487_000.0, 4_420_000.0),
                v(487_001.0, 4_420_001.0),
                1043.25,
                1044.25
            ),
            1.732_050_807_568_877_2
        );
    }

    #[test]
    fn a_ring_s_closing_edge_counts() {
        // A 10 m square at 0, 10, 20, 30 m: the closing edge's middle is 15.
        let s = [Elevated {
            pts: vec![v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)],
            bulges: None,
            closed: true,
            zs: vec![Some(0.0), Some(10.0), Some(20.0), Some(30.0)],
        }];
        let got = carry_measures(&[v(0.0, 5.0)], true, None, &s, Carry::Along);
        assert_eq!(got, [Some(15.0)]);
    }
}
