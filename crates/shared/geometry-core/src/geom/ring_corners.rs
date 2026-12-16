//! A ring's corners rounded or cut, each by its own measure, on straight and arc edges alike (a zoning plan's block
//! corners, docs/adr/9255 §4).
//!
//! A corner takes as much of its measure as its edges leave room for: two corners that together need more than the
//! edge between them shrink by one factor, so the result does not depend on where the ring starts. The other corner
//! tools (`ops/reshape.rs`) have one measure for all and leave such corners, as a person who typed a radius expects; a
//! plan's corners come from a rule, and a short frontage with a smaller corner is what is drawn there.

use crate::geom::arrangement::{Ring, edge_len};
use crate::geom::bulge::{bulge_of_sweep, bulge_path_edges};
use crate::geom::intersect::{
    Edge, circle_circle, line_circle_params, line_line, param_on, point_at,
};
use crate::vec2::{Vec2, cross, dot};
use kentos_num::{atan2, cos, hypot, minimum, sin};

/// What a corner becomes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Corner {
    /// An arc of this radius, tangent to both edges.
    Round(f64),
    /// A straight cut between the points this far from the corner along the edge before it and the one after it.
    Cut(f64, f64),
}

impl Corner {
    /// The smaller of its measures.
    fn least(self) -> f64 {
        match self {
            Corner::Round(r) => r,
            Corner::Cut(a, b) => minimum(a, b),
        }
    }
}

/// The ring with its corners made, and how many were made whole, made smaller and left.
#[derive(Clone, Debug, PartialEq)]
pub struct Shaped {
    pub ring: Ring,
    /// Corners made with their whole measure.
    pub whole: usize,
    /// Corners made smaller, for want of room.
    pub smaller: usize,
    /// Corners asked for and left: no room at all, or no arc touches both edges.
    pub left: usize,
}

/// A corner smaller than this is left as it is, m.
const SMALLEST: f64 = 0.01;
/// How many times the corners are made smaller before one that still has no room is left.
const ROUNDS: usize = 24;
/// Edge lengths are compared with this relative slack: the sum of two corners made to fill an edge.
const SLACK: f64 = 1e-9;

/// A corner as made: the points it starts and ends at, how much of the edge before and after it takes, its bulge.
#[derive(Clone, Copy)]
struct Made {
    from: Vec2,
    to: Vec2,
    before: f64,
    after: f64,
    bulge: f64,
}

/// The unit direction of travel at an edge's end or start.
fn tangent(e: &Edge, at_end: bool) -> Vec2 {
    match *e {
        Edge::Seg { a, b } => {
            let l = hypot(b.x - a.x, b.y - a.y);
            Vec2::new((b.x - a.x) / l, (b.y - a.y) / l)
        }
        Edge::Arc { a0, sweep, .. } => {
            let at = if at_end { a0 + sweep } else { a0 };
            let s = if sweep < 0.0 { -1.0 } else { 1.0 };
            Vec2::new(-sin(at) * s, cos(at) * s)
        }
    }
}

/// Where the centre of an arc of radius `r` touching the edge on its `side` (+1 left, −1 right) lies: a line beside a
/// straight edge, a circle about an arc's centre; none when the radius leaves no circle inside the arc.
enum Locus {
    Line { a: Vec2, b: Vec2 },
    Circle { c: Vec2, r: f64 },
}

fn locus(e: &Edge, side: f64, r: f64) -> Option<Locus> {
    match *e {
        Edge::Seg { a, b } => {
            let l = hypot(b.x - a.x, b.y - a.y);
            let (nx, ny) = (-(b.y - a.y) / l * side * r, (b.x - a.x) / l * side * r);
            Some(Locus::Line {
                a: Vec2::new(a.x + nx, a.y + ny),
                b: Vec2::new(b.x + nx, b.y + ny),
            })
        }
        Edge::Arc {
            c, r: own, sweep, ..
        } => {
            // Left of a counter-clockwise arc is its centre's side.
            let inward = if sweep < 0.0 { -side } else { side };
            let at = own - inward * r;
            (at > 1e-9).then_some(Locus::Circle { c, r: at })
        }
    }
}

fn centres(one: &Locus, two: &Locus) -> Vec<Vec2> {
    let on_circle = |a: Vec2, b: Vec2, c: Vec2, r: f64| -> Vec<Vec2> {
        let line = Edge::Seg { a, b };
        line_circle_params(a, b, c, r)
            .into_iter()
            .map(|t| point_at(&line, t))
            .collect()
    };
    match (one, two) {
        (Locus::Line { a, b }, Locus::Line { a: c, b: d }) => {
            line_line(*a, *b, *c, *d).map(|h| h.p).into_iter().collect()
        }
        (Locus::Line { a, b }, Locus::Circle { c, r })
        | (Locus::Circle { c, r }, Locus::Line { a, b }) => on_circle(*a, *b, *c, *r),
        (Locus::Circle { c, r }, Locus::Circle { c: d, r: s }) => circle_circle(*c, *r, *d, *s),
    }
}

/// The place where the arc about `centre` touches the edge, and its fraction along it; none off the edge.
fn touch(e: &Edge, centre: Vec2) -> Option<(Vec2, f64)> {
    let p = match *e {
        Edge::Seg { a, b } => {
            let t = param_on(e, centre);
            Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
        }
        Edge::Arc { c, r, .. } => {
            let l = hypot(centre.x - c.x, centre.y - c.y);
            if l <= 1e-12 {
                return None;
            }
            Vec2::new(
                c.x + (centre.x - c.x) / l * r,
                c.y + (centre.y - c.y) / l * r,
            )
        }
    };
    let t = param_on(e, p);
    (t >= -SLACK && t <= 1.0 + SLACK).then_some((p, t))
}

/// The corner at `v`, between the edge that reaches it and the one that leaves it, made `scale` times its measure.
fn make(e1: &Edge, e2: &Edge, v: Vec2, want: Corner, scale: f64) -> Option<Made> {
    let (u1, u2) = (tangent(e1, true), tangent(e2, false));
    let turn = cross(u1, u2);
    let ahead = dot(u1, u2);
    let side = if turn < 0.0 { -1.0 } else { 1.0 };
    let (l1, l2) = (edge_len(e1), edge_len(e2));
    match want {
        Corner::Cut(before, after) => {
            let (before, after) = (before * scale, after * scale);
            let (t1, t2) = (1.0 - before / l1, after / l2);
            (t1 >= -SLACK && t2 <= 1.0 + SLACK).then(|| Made {
                from: point_at(e1, t1),
                to: point_at(e2, t2),
                before,
                after,
                bulge: 0.0,
            })
        }
        Corner::Round(r) => {
            let r = r * scale;
            if let (Edge::Seg { .. }, Edge::Seg { .. }) = (e1, e2) {
                // tan(φ/2) of the turn φ, from its sine and cosine.
                let d = r * turn.abs() / (1.0 + ahead);
                return Some(Made {
                    from: Vec2::new(v.x - u1.x * d, v.y - u1.y * d),
                    to: Vec2::new(v.x + u2.x * d, v.y + u2.y * d),
                    before: d,
                    after: d,
                    bulge: side * bulge_of_sweep(atan2(turn.abs(), ahead)),
                });
            }
            let (one, two) = (locus(e1, side, r)?, locus(e2, side, r)?);
            let mut best: Option<(f64, Made)> = None;
            for c in centres(&one, &two) {
                let (Some((from, t1)), Some((to, t2))) = (touch(e1, c), touch(e2, c)) else {
                    continue;
                };
                let (before, after) = ((1.0 - t1) * l1, t2 * l2);
                if best.as_ref().is_some_and(|(d, _)| before + after >= *d) {
                    continue;
                }
                let (a, b) = (
                    Vec2::new(from.x - c.x, from.y - c.y),
                    Vec2::new(to.x - c.x, to.y - c.y),
                );
                best = Some((
                    before + after,
                    Made {
                        from,
                        to,
                        before,
                        after,
                        bulge: side * bulge_of_sweep(atan2(side * cross(a, b), dot(a, b))),
                    },
                ));
            }
            best.map(|(_, made)| made)
        }
    }
}

/// Whether the ring turns at all where the two edges meet: a smooth join and a spike that turns back are no corners.
fn turns(e1: &Edge, e2: &Edge) -> bool {
    let (u1, u2) = (tangent(e1, true), tangent(e2, false));
    cross(u1, u2).abs() > 1e-9 && dot(u1, u2) > -1.0 + 1e-9
}

/// The ring's corners made as `want` says, one entry per vertex (none: the corner stays). Vertices of the ring that no
/// corner takes stay as they are, bit for bit.
pub fn shape_corners(ring: &Ring, want: &[Option<Corner>]) -> Shaped {
    let n = ring.pts.len();
    let unchanged = |left| Shaped {
        ring: ring.clone(),
        whole: 0,
        smaller: 0,
        left,
    };
    if n < 2 || want.len() != n || want.iter().all(Option::is_none) {
        return unchanged(0);
    }
    // Near the origin: the corners are metres, the coordinates millions of them.
    let o = ring.pts[0];
    let local: Vec<Vec2> = ring
        .pts
        .iter()
        .map(|p| Vec2::new(p.x - o.x, p.y - o.y))
        .collect();
    let edges = bulge_path_edges(&local, ring.bulges.as_deref(), true);
    let length: Vec<f64> = edges.iter().map(edge_len).collect();
    let mut asked: Vec<Option<(Corner, f64)>> = (0..n)
        .map(|i| {
            let before = (i + n - 1) % n;
            let measure = want[i]?.least();
            (measure > 0.0
                && length[before] > 0.0
                && length[i] > 0.0
                && turns(&edges[before], &edges[i]))
            .then_some((want[i]?, measure))
        })
        .collect();
    let corners = asked.iter().filter(|a| a.is_some()).count();
    let mut scale = vec![1.0; n];
    let mut made: Vec<Option<Made>> = vec![None; n];
    for round in 0..=ROUNDS {
        for i in 0..n {
            made[i] = asked[i].and_then(|(corner, measure)| {
                if measure * scale[i] < SMALLEST {
                    return None;
                }
                make(
                    &edges[(i + n - 1) % n],
                    &edges[i],
                    local[i],
                    corner,
                    scale[i],
                )
            });
        }
        // How much of itself each edge can give its two corners.
        let share: Vec<f64> = (0..n)
            .map(|k| {
                let next = (k + 1) % n;
                let need = made[k].map_or(0.0, |m| m.after) + made[next].map_or(0.0, |m| m.before);
                if need > length[k] * (1.0 + SLACK) {
                    length[k] / need
                } else {
                    1.0
                }
            })
            .collect();
        let mut again = false;
        for i in 0..n {
            let Some((_, measure)) = asked[i] else {
                continue;
            };
            let short = minimum(share[(i + n - 1) % n], share[i]);
            if made[i].is_none() && measure * scale[i] >= SMALLEST {
                // No arc of this radius touches both edges where they are: a smaller one may.
                scale[i] *= 0.5;
                again = true;
            } else if short < 1.0 {
                scale[i] *= short;
                again = true;
            }
        }
        if !again {
            break;
        }
        if round == ROUNDS {
            // Still no room: the corners on such an edge are left.
            for k in 0..n {
                if share[k] < 1.0 {
                    for i in [k, (k + 1) % n] {
                        asked[i] = None;
                        made[i] = None;
                    }
                }
            }
        }
    }
    let mut pts = Vec::with_capacity(2 * n);
    let mut bulges = Vec::with_capacity(2 * n);
    let out = |p: Vec2| Vec2::new(p.x + o.x, p.y + o.y);
    let (mut whole, mut smaller) = (0, 0);
    for i in 0..n {
        let next = (i + 1) % n;
        let taken = made[i].map_or(0.0, |m| m.after) + made[next].map_or(0.0, |m| m.before);
        let rest = 1.0 - taken / length[i];
        // What the corners leave of the edge after the vertex.
        let bulge = match edges[i] {
            Edge::Seg { .. } => 0.0,
            Edge::Arc { sweep, .. } => {
                if taken == 0.0 {
                    ring.bulges
                        .as_ref()
                        .and_then(|b| b.get(i).copied())
                        .unwrap_or(0.0)
                } else {
                    bulge_of_sweep(sweep * rest)
                }
            }
        };
        match made[i] {
            None => {
                pts.push(ring.pts[i]);
                bulges.push(bulge);
            }
            Some(m) => {
                if scale[i] == 1.0 {
                    whole += 1;
                } else {
                    smaller += 1;
                }
                pts.push(out(m.from));
                bulges.push(m.bulge);
                // Two corners that share the whole edge meet at one point.
                if rest * length[i] > 1e-6 || made[next].is_none() {
                    pts.push(out(m.to));
                    bulges.push(bulge);
                }
            }
        }
    }
    let arcs = bulges.iter().any(|b| *b != 0.0);
    Shaped {
        ring: Ring {
            pts: crate::coords::Coords::plane(pts),
            bulges: arcs.then_some(bulges),
        },
        whole,
        smaller,
        left: corners - whole - smaller,
    }
}
