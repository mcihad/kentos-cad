//! A zoning plan's roads as the ground they take (docs/adr/9255 §3): each stretch of a centre line as a strip of its
//! road's width, the strips of the roads that meet at a point cut to one another there, so that together they cover
//! the junction and nothing beside it.
//!
//! A strip ends flat across its road. Where several strips meet, each pair of neighbours (by direction round the
//! point) shares one corner: the crossing of the sides they turn to each other. A bend's outer side, a wide road that
//! ends on a narrow one at a slant and a junction of three widths all come out of that one rule; flat ends alone leave
//! notches outside a bend and stick out beyond a narrower road.

use crate::coords::Coords;
use crate::geom::arc::norm_angle;
use crate::geom::arrangement::{Area, PieceGrid, Ring, edge_box, edge_len, tight_box};
use crate::geom::bulge::{bulge_arc, bulge_of_sweep, bulge_path_edges, bulge_ring_area};
use crate::geom::intersect::{
    Edge, circle_circle, closest_on_edge, intersect_edges, line_circle_params, line_line, point_at,
    ray_edge,
};
use crate::geom::region::inside_area;
use crate::geometry::Bounds;
use crate::store::grid::CellGrid;
use crate::vec2::{Vec2, cross, dot};
use kentos_num::{PI, TAU, atan2, cos, hypot, maximum, minimum, sin};

/// A road of the plan: its centre line, its width and the turning circles at its free ends.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanRoad {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
    pub closed: bool,
    /// Its whole width between the blocks' edges, m.
    pub width: f64,
    /// The radius of the turning circle at its first and at its last point, m; 0: the road ends flat. Taken only
    /// where the end meets no road and no boundary.
    pub turns: [f64; 2],
    /// Whether vehicles turn from it into the roads it meets: a corner between two such roads is made by the plan's
    /// rule, one at a footpath stays as the sides meet.
    pub corners: bool,
}

crate::json_struct!(PlanRoad {
    pts,
    bulges,
    closed,
    width,
    turns,
    corners
});

/// Ends and vertices this close are one point of the network, m: what is drawn with a snap is exactly there, what
/// comes from a file may be a millimetre off.
pub const JOIN: f64 = 1e-3;
/// How far a shared corner may lie from its junction, in the wider road's half widths; beyond it the strips end flat
/// and a sharp bend's outer side is cut straight.
const REACH: f64 = 6.0;
/// A strip gives at most this part of a side to the junction at either end.
const GIVE: f64 = 0.49;

/// A stretch of a road between two vertices of its centre line, near the origin.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leg {
    pub road: usize,
    pub a: Vec2,
    pub b: Vec2,
    pub bulge: f64,
    /// Half the road's width.
    pub h: f64,
    /// The corners the strip shares with its neighbours at its start and its end, on its right and its left as
    /// travelled; none: the strip ends flat there.
    caps: [[Option<Vec2>; 2]; 2],
}

impl Leg {
    pub fn edge(&self) -> Edge {
        match bulge_arc(self.a, self.b, self.bulge) {
            Some(arc) => Edge::Arc {
                c: arc.c,
                r: arc.r,
                a0: arc.a0,
                sweep: arc.sweep,
            },
            None => Edge::Seg {
                a: self.a,
                b: self.b,
            },
        }
    }

    /// The place `side` (+1 left, −1 right, as travelled) of the centre line's start or end, half a width away.
    fn flat(&self, at_end: bool, side: f64) -> Vec2 {
        let e = self.edge();
        // Past an arc's centre there is no side: the strip's inner side is the centre itself.
        if let Edge::Arc { c, r, sweep, .. } = e
            && side_radius(r, sweep, side, self.h).is_none()
        {
            return c;
        }
        let p = if at_end { self.b } else { self.a };
        let u = travel(&e, at_end);
        Vec2::new(p.x - u.y * side * self.h, p.y + u.x * side * self.h)
    }
}

/// The unit direction of travel at an edge's start or end.
pub(crate) fn travel(e: &Edge, at_end: bool) -> Vec2 {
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

/// The radius of the side (+1 left, −1 right) of an arc `h` away from it; none past its centre.
fn side_radius(r: f64, sweep: f64, side: f64, h: f64) -> Option<f64> {
    let at = if sweep < 0.0 {
        r + side * h
    } else {
        r - side * h
    };
    (at > 1e-6).then_some(at)
}

/// One way out of a junction: the strip it is (none: a road that passes there), its direction and its centre line's
/// edge.
struct Spoke {
    leg: Option<(usize, bool)>,
    dir: Vec2,
    h: f64,
    edge: Edge,
    /// Whether the way out runs along the edge as travelled.
    along: bool,
    /// Its whole length from here, m.
    len: f64,
}

/// The line or circle a strip's side lies on.
enum Side {
    Line(Vec2, Vec2),
    Circle(Vec2, f64),
}

impl Spoke {
    /// Its side (+1 left, −1 right, as seen going out of `at`).
    fn side(&self, at: Vec2, side: f64) -> Option<Side> {
        match self.edge {
            Edge::Seg { .. } => {
                let p = Vec2::new(
                    at.x - self.dir.y * side * self.h,
                    at.y + self.dir.x * side * self.h,
                );
                Some(Side::Line(p, Vec2::new(p.x + self.dir.x, p.y + self.dir.y)))
            }
            Edge::Arc { c, r, sweep, .. } => {
                let out = if self.along { sweep } else { -sweep };
                side_radius(r, out, side, self.h).map(|r| Side::Circle(c, r))
            }
        }
    }

    /// How far along its side `to` lies from `from`, going out; negative: behind the junction.
    fn ahead(&self, from: Vec2, to: Vec2) -> f64 {
        match self.edge {
            Edge::Seg { .. } => (to.x - from.x) * self.dir.x + (to.y - from.y) * self.dir.y,
            Edge::Arc { c, sweep, .. } => {
                let out = if self.along { sweep } else { -sweep };
                let (u, v) = (
                    Vec2::new(from.x - c.x, from.y - c.y),
                    Vec2::new(to.x - c.x, to.y - c.y),
                );
                let turn = atan2(cross(u, v), dot(u, v));
                (if out < 0.0 { -turn } else { turn }) * hypot(u.x, u.y)
            }
        }
    }
}

fn meetings(one: &Side, two: &Side) -> Vec<Vec2> {
    match (one, two) {
        (Side::Line(a, b), Side::Line(c, d)) => {
            line_line(*a, *b, *c, *d).map(|h| h.p).into_iter().collect()
        }
        (Side::Line(a, b), Side::Circle(c, r)) | (Side::Circle(c, r), Side::Line(a, b)) => {
            let line = Edge::Seg { a: *a, b: *b };
            line_circle_params(*a, *b, *c, *r)
                .into_iter()
                .map(|t| point_at(&line, t))
                .collect()
        }
        (Side::Circle(c, r), Side::Circle(d, s)) => circle_circle(*c, *r, *d, *s),
    }
}

/// The plan's roads as legs near the origin, with a grid to find the ones near a point.
pub(crate) struct Network {
    pub legs: Vec<Leg>,
    edges: Vec<Edge>,
    boxes: Vec<Bounds>,
    grid: PieceGrid,
    /// Bent or slanted corners the strips leave open, and the turning circles: rings to add to the strips.
    extra: Vec<Vec<(Vec2, f64)>>,
    /// The turning circles: centre, radius, road.
    pub turns: Vec<(Vec2, f64, usize)>,
    widest: f64,
}

impl Network {
    /// The legs whose strips come within `r` of `p`, and some more.
    fn near(&self, p: Vec2, r: f64, f: &mut dyn FnMut(usize)) {
        // A strip's own side is exactly the half width away: the last digit must not leave it out.
        let reach = r + self.widest + JOIN;
        self.grid.near(p, reach, &mut |k| {
            let b = &self.boxes[k];
            if p.x >= b.min_x - reach
                && p.x <= b.max_x + reach
                && p.y >= b.min_y - reach
                && p.y <= b.max_y + reach
            {
                f(k);
            }
        });
    }

    /// The road whose edge passes `p` (within a hundredth of a millimetre of its half width from its centre line, or
    /// on its turning circle): the widest of them.
    pub fn road_beside(&self, p: Vec2) -> Option<usize> {
        let mut best: Option<(f64, usize)> = None;
        let mut take = |h: f64, road: usize| {
            if best.is_none_or(|(w, _)| h > w) {
                best = Some((h, road));
            }
        };
        self.near(p, 0.0, &mut |k| {
            let leg = &self.legs[k];
            if (closest_on_edge(&self.edges[k], p).d - leg.h).abs() <= 1e-5 {
                take(leg.h, leg.road);
            }
        });
        for &(c, r, road) in &self.turns {
            if (hypot(p.x - c.x, p.y - c.y) - r).abs() <= 1e-5 {
                take(r, road);
            }
        }
        best.map(|(_, road)| road)
    }

    /// The ground the roads take: every strip, the corners between them and the turning circles, each a ring of points
    /// with the bulge of the edge after it, counter-clockwise.
    pub fn rings(&self) -> Vec<Vec<(Vec2, f64)>> {
        let mut out: Vec<Vec<(Vec2, f64)>> = self.legs.iter().filter_map(strip).collect();
        out.extend(self.extra.iter().cloned());
        out
    }
}

/// The ring of a strip: its right side as travelled, its end, its left side back, its start.
fn strip(leg: &Leg) -> Option<Vec<(Vec2, f64)>> {
    let e = leg.edge();
    let corner = |at_end: bool, left: usize, side: f64| {
        leg.caps[usize::from(at_end)][left].unwrap_or_else(|| leg.flat(at_end, side))
    };
    let (ra, la) = (corner(false, 0, -1.0), corner(false, 1, 1.0));
    let (rb, lb) = (corner(true, 0, -1.0), corner(true, 1, 1.0));
    let side_bulge = |from: Vec2, to: Vec2, side: f64| match e {
        Edge::Seg { .. } => 0.0,
        Edge::Arc { c, r, sweep, .. } => {
            if side_radius(r, sweep, side, leg.h).is_none() {
                return 0.0;
            }
            let (s, t) = (
                atan2(from.y - c.y, from.x - c.x),
                atan2(to.y - c.y, to.x - c.x),
            );
            let turn = if sweep < 0.0 {
                -norm_angle(s - t)
            } else {
                norm_angle(t - s)
            };
            // Cut to nothing: the two ends meet, and the way round is the whole circle.
            if turn.abs() > sweep.abs() + PI {
                0.0
            } else {
                bulge_of_sweep(turn)
            }
        }
    };
    let mut ring = vec![
        (ra, side_bulge(ra, rb, -1.0)),
        (rb, 0.0),
        (lb, -side_bulge(la, lb, 1.0)),
        (la, 0.0),
    ];
    // The junction's own point between the two corners, where they are not flat across the road.
    if leg.caps[0].iter().any(Option::is_some) {
        ring.push((leg.a, 0.0));
    }
    if leg.caps[1].iter().any(Option::is_some) {
        ring.insert(2, (leg.b, 0.0));
    }
    oriented(ring)
}

/// The ring without its points that fall on one another, running counter-clockwise; none without an area.
fn oriented(ring: Vec<(Vec2, f64)>) -> Option<Vec<(Vec2, f64)>> {
    let mut out: Vec<(Vec2, f64)> = Vec::with_capacity(ring.len());
    for (p, b) in ring {
        match out.last_mut() {
            Some(last) if hypot(p.x - last.0.x, p.y - last.0.y) <= 1e-9 => last.1 = b,
            _ => out.push((p, b)),
        }
    }
    while out.len() > 1 {
        let (first, last) = (out[0].0, out[out.len() - 1].0);
        if hypot(first.x - last.x, first.y - last.y) > 1e-9 {
            break;
        }
        out.pop();
    }
    let area = |ring: &[(Vec2, f64)]| {
        let (pts, bulges): (Vec<Vec2>, Vec<f64>) = ring.iter().copied().unzip();
        bulge_ring_area(&pts, Some(&bulges))
    };
    if out.len() < 2 {
        return None;
    }
    let a = area(&out);
    if a == 0.0 || !a.is_finite() {
        return None;
    }
    if a < 0.0 {
        let n = out.len();
        // Edge k of the ring run backwards is edge n − 2 − k, bent the other way.
        out = (0..n)
            .map(|k| (out[n - 1 - k].0, -out[(2 * n - 2 - k) % n].1 + 0.0))
            .collect();
    }
    Some(out)
}

/// A road's legs near the origin: no stretch shorter than a hundredth of a millimetre, the width's half.
fn legs_of(roads: &[PlanRoad], o: Vec2) -> (Vec<Leg>, Vec<(usize, usize)>) {
    let mut legs = Vec::new();
    // Each road's first and last leg; a road without one has an empty range.
    let mut range = Vec::with_capacity(roads.len());
    for (road, r) in roads.iter().enumerate() {
        let from = legs.len();
        let n = r.pts.len();
        let fine = r.width > 0.0 && r.width.is_finite();
        let count = if !fine || n < 2 {
            0
        } else if r.closed {
            n
        } else {
            n - 1
        };
        let mut last: Option<Vec2> = None;
        for i in 0..count {
            let at = |k: usize| Vec2::new(r.pts[k].x - o.x, r.pts[k].y - o.y);
            let (a, b) = (last.unwrap_or(at(i)), at((i + 1) % n));
            if !(hypot(b.x - a.x, b.y - a.y) > 1e-5) {
                // Too short to have a direction: its start stays the next one's.
                last = Some(a);
                continue;
            }
            last = None;
            legs.push(Leg {
                road,
                a,
                b,
                bulge: r
                    .bulges
                    .as_ref()
                    .and_then(|v| v.get(i).copied())
                    .filter(|v| v.is_finite())
                    .unwrap_or(0.0),
                h: r.width / 2.0,
                caps: [[None; 2]; 2],
            });
        }
        range.push((from, legs.len()));
    }
    (legs, range)
}

/// A road's end: the leg it is on, and whether it is that leg's end.
#[derive(Clone, Copy)]
struct End {
    leg: usize,
    at_end: bool,
    road: usize,
}

impl End {
    fn place(&self, legs: &[Leg]) -> Vec2 {
        if self.at_end {
            legs[self.leg].b
        } else {
            legs[self.leg].a
        }
    }

    /// The direction the road would go on in.
    fn outward(&self, legs: &[Leg]) -> Vec2 {
        let u = travel(&legs[self.leg].edge(), self.at_end);
        if self.at_end {
            u
        } else {
            Vec2::new(-u.x, -u.y)
        }
    }
}

/// Goes on from a road's end to `to`: a straight stretch grows, an arc gets a straight one after it.
fn carry_on(legs: &mut Vec<Leg>, end: End, to: Vec2) {
    let leg = legs[end.leg];
    if leg.bulge == 0.0 {
        if end.at_end {
            legs[end.leg].b = to;
        } else {
            legs[end.leg].a = to;
        }
        return;
    }
    let from = end.place(legs);
    let (a, b) = if end.at_end { (from, to) } else { (to, from) };
    legs.push(Leg {
        a,
        b,
        bulge: 0.0,
        ..leg
    });
}

/// The plan's roads joined into a network near the origin `o`: the ends settled ([`settle_ends`]), the strips cut to
/// one another at every junction, a turning circle at a free end that asks for one. `boundary` is in the plan's own coordinates.
pub(crate) fn network(roads: &[PlanRoad], boundary: &[Area], o: Vec2) -> Network {
    let (mut legs, range) = legs_of(roads, o);
    let widest = legs.iter().fold(0.0, |w, l| maximum(w, l.h));
    let mut ends: Vec<End> = Vec::new();
    for (road, &(from, to)) in range.iter().enumerate() {
        if from == to || roads[road].closed {
            continue;
        }
        ends.push(End {
            leg: from,
            at_end: false,
            road,
        });
        ends.push(End {
            leg: to - 1,
            at_end: true,
            road,
        });
    }
    let turns = |end: &End| roads[end.road].turns[usize::from(end.at_end)];
    let stays = |end: &End| turns(end) > roads[end.road].width / 2.0;
    let free = settle_ends(&mut legs, &ends, &stays, boundary, o, widest);
    let edges: Vec<Edge> = legs.iter().map(Leg::edge).collect();
    let boxes: Vec<Bounds> = edges.iter().map(tight_box).collect();
    let mut net = Network {
        grid: PieceGrid::new(&boxes),
        legs,
        edges,
        boxes,
        extra: Vec::new(),
        turns: Vec::new(),
        widest,
    };
    cut_to_one_another(&mut net);
    for end in free {
        let r = turns(&end);
        let leg = &net.legs[end.leg];
        if !(r > leg.h) || !r.is_finite() {
            continue;
        }
        let c = end.place(&net.legs);
        let u = end.outward(&net.legs);
        net.turns.push((c, r, end.road));
        // Two halves meeting on the road's own line: what is left of the circle is the same on both its sides.
        net.extra.push(vec![
            (Vec2::new(c.x - u.x * r, c.y - u.y * r), 1.0),
            (Vec2::new(c.x + u.x * r, c.y + u.y * r), 1.0),
        ]);
    }
    net
}

/// The boundary's edges near the origin.
fn rim_of(boundary: &[Area], o: Vec2) -> Vec<Edge> {
    boundary
        .iter()
        .flat_map(|a| std::iter::once(&a.outer).chain(&a.holes))
        .flat_map(|r| {
            let pts: Vec<Vec2> = r
                .pts
                .iter()
                .map(|p| Vec2::new(p.x - o.x, p.y - o.y))
                .collect();
            bulge_path_edges(&pts, r.bulges.as_deref(), true)
        })
        .collect()
}

/// What each road end comes to; the free ends are returned.
///
/// A road is drawn by hand and its end is where the hand stopped: one that stops short of another road or of the
/// boundary by less than half its own width, or passes the other road by less, was meant to meet it. It goes on to
/// the other road's centre line, back to it, or over the boundary. An end that asks for a turning circle is meant to
/// stop where it is.
fn settle_ends(
    legs: &mut Vec<Leg>,
    ends: &[End],
    stays: &dyn Fn(&End) -> bool,
    boundary: &[Area],
    o: Vec2,
    widest: f64,
) -> Vec<End> {
    let edges: Vec<Edge> = legs.iter().map(Leg::edge).collect();
    let boxes: Vec<Bounds> = edges.iter().map(tight_box).collect();
    let grid = PieceGrid::new(&boxes);
    let rim = rim_of(boundary, o);
    let first = legs.clone();
    let mut free = Vec::new();
    for &end in ends {
        let p = end.place(&first);
        let u = end.outward(&first);
        let h = first[end.leg].h;
        let slack = if stays(&end) { 0.0 } else { h };
        let own = edges[end.leg];
        let own_len = edge_len(&own);
        let mut joined = false;
        let mut on: Option<f64> = None;
        let mut back: Option<f64> = None;
        grid.near(p, widest + h + JOIN, &mut |k| {
            if k == end.leg || joined {
                return;
            }
            let d = closest_on_edge(&edges[k], p).d;
            if d <= JOIN {
                joined = true;
                return;
            }
            let reach = first[k].h + slack;
            if d > reach + JOIN {
                return;
            }
            for t in ray_edge(p, u, &edges[k], 0.0) {
                if t <= 4.0 * reach && on.is_none_or(|r| t < r) {
                    on = Some(t);
                }
            }
            for hit in intersect_edges(&own, &edges[k]) {
                let t = if end.at_end { 1.0 - hit.t } else { hit.t } * own_len;
                // Not the vertex the stretch starts at: that is the road's own bend.
                if t < own_len - JOIN && back.is_none_or(|b| t < b) {
                    back = Some(t);
                }
            }
        });
        if joined {
            continue;
        }
        if let Some(t) = on {
            carry_on(legs, end, Vec2::new(p.x + u.x * t, p.y + u.y * t));
            continue;
        }
        if let Some(t) = back.filter(|_| slack > 0.0) {
            cut_back(legs, end, t / own_len);
            continue;
        }
        if let Some(go) = over_boundary(&rim, boundary, p, u, h, slack, o) {
            carry_on(legs, end, Vec2::new(p.x + u.x * go, p.y + u.y * go));
            continue;
        }
        free.push(end);
    }
    free
}

/// How far an end at `p`, going on in `u`, has to go to lie whole beyond the boundary: none when it is inside by more
/// than `slack`.
fn over_boundary(
    rim: &[Edge],
    boundary: &[Area],
    p: Vec2,
    u: Vec2,
    h: f64,
    slack: f64,
    o: Vec2,
) -> Option<f64> {
    let (mut near, mut k) = (f64::INFINITY, None);
    for (i, e) in rim.iter().enumerate() {
        let d = closest_on_edge(e, p).d;
        if d < near {
            (near, k) = (d, Some(i));
        }
    }
    let k = k?;
    let there = Vec2::new(p.x + o.x, p.y + o.y);
    let inside = near > JOIN && boundary.iter().any(|a| inside_area(a, there));
    let (mut to, mut e) = (0.0, rim[k]);
    if inside {
        if near > slack {
            return None;
        }
        let mut first: Option<(f64, Edge)> = None;
        for e in rim {
            for t in ray_edge(p, u, e, 0.0) {
                if first.is_none_or(|(f, _)| t < f) {
                    first = Some((t, *e));
                }
            }
        }
        (to, e) = first.filter(|(t, _)| *t <= 4.0 * h)?;
    }
    // What the flat end's corners need at this slant, and a metre more.
    let at = closest_on_edge(&e, Vec2::new(p.x + u.x * to, p.y + u.y * to)).t;
    let (a, b) = (
        point_at(&e, maximum(0.0, at - 1e-6)),
        point_at(&e, minimum(1.0, at + 1e-6)),
    );
    let way = Vec2::new(b.x - a.x, b.y - a.y);
    let across = cross(u, way).abs();
    let slant = if across > 0.0 {
        minimum(h * dot(u, way).abs() / across, 4.0 * h)
    } else {
        4.0 * h
    };
    Some(to + slant + 1.0)
}

/// Takes `part` (a fraction) of a road's last stretch off its end.
fn cut_back(legs: &mut [Leg], end: End, part: f64) {
    let leg = &mut legs[end.leg];
    let e = leg.edge();
    let at = point_at(&e, if end.at_end { 1.0 - part } else { part });
    if let Edge::Arc { sweep, .. } = e {
        leg.bulge = bulge_of_sweep(sweep * (1.0 - part));
    }
    if end.at_end {
        leg.b = at;
    } else {
        leg.a = at;
    }
}

/// At every junction, the corners neighbouring strips share; a triangle where a sharp bend's corner would lie too far.
fn cut_to_one_another(net: &mut Network) {
    let mut places: Vec<Vec2> = Vec::new();
    let mut at: Vec<Vec<(usize, bool)>> = Vec::new();
    let mut grid: CellGrid<usize> = CellGrid::new(2.0 * JOIN);
    for (k, leg) in net.legs.iter().enumerate() {
        for (p, at_end) in [(leg.a, false), (leg.b, true)] {
            let cell = grid.cell(p);
            let found = grid
                .around(cell)
                .copied()
                .find(|&j| hypot(places[j].x - p.x, places[j].y - p.y) <= JOIN);
            match found {
                Some(j) => at[j].push((k, at_end)),
                None => {
                    grid.put_in(cell, places.len());
                    places.push(p);
                    at.push(vec![(k, at_end)]);
                }
            }
        }
    }
    let mut caps: Vec<(usize, bool, usize, Vec2)> = Vec::new();
    for (j, &v) in places.iter().enumerate() {
        let mut spokes: Vec<Spoke> = at[j]
            .iter()
            .map(|&(k, at_end)| {
                let u = travel(&net.edges[k], at_end);
                Spoke {
                    leg: Some((k, at_end)),
                    dir: if at_end { Vec2::new(-u.x, -u.y) } else { u },
                    h: net.legs[k].h,
                    edge: net.edges[k],
                    along: !at_end,
                    len: edge_len(&net.edges[k]),
                }
            })
            .collect();
        // The roads that pass here without a vertex: two more ways out each.
        let mut passing: Vec<usize> = Vec::new();
        net.grid.near(v, JOIN, &mut |k| {
            if passing.contains(&k) || at[j].iter().any(|&(l, _)| l == k) {
                return;
            }
            let on = closest_on_edge(&net.edges[k], v);
            if on.d <= JOIN && on.t > 0.0 && on.t < 1.0 {
                passing.push(k);
            }
        });
        passing.sort_unstable();
        for k in passing {
            let e = net.edges[k];
            let t = closest_on_edge(&e, v).t;
            let u = match e {
                Edge::Seg { .. } => travel(&e, false),
                Edge::Arc { c, r, sweep, .. } => {
                    let s = if sweep < 0.0 { -1.0 } else { 1.0 };
                    Vec2::new(-(v.y - c.y) / r * s, (v.x - c.x) / r * s)
                }
            };
            let len = edge_len(&e);
            for along in [true, false] {
                spokes.push(Spoke {
                    leg: None,
                    dir: if along { u } else { Vec2::new(-u.x, -u.y) },
                    h: net.legs[k].h,
                    edge: e,
                    along,
                    len: if along { len * (1.0 - t) } else { len * t },
                });
            }
        }
        if spokes.len() < 2 {
            continue;
        }
        let turn = |s: &Spoke| norm_angle(atan2(s.dir.y, s.dir.x));
        spokes.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
        for i in 0..spokes.len() {
            let (one, two) = (&spokes[i], &spokes[(i + 1) % spokes.len()]);
            if one.leg.is_none() && two.leg.is_none() {
                continue;
            }
            let p = Vec2::new(v.x - one.dir.y * one.h, v.y + one.dir.x * one.h);
            let q = Vec2::new(v.x + two.dir.y * two.h, v.y - two.dir.x * two.h);
            let most = REACH * maximum(one.h, two.h);
            let corner = one
                .side(v, 1.0)
                .zip(two.side(v, -1.0))
                .and_then(|(s, t)| {
                    meetings(&s, &t)
                        .into_iter()
                        .map(|x| (hypot(x.x - v.x, x.y - v.y), x))
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                })
                .filter(|&(d, _)| d <= most)
                .map(|(_, x)| x)
                .filter(|&x| {
                    // Neither strip is cut past its middle: the other junction has its half.
                    one.ahead(p, x) <= GIVE * one.len && two.ahead(q, x) <= GIVE * two.len
                });
            match corner {
                Some(x) => {
                    for (spoke, left) in [(one, true), (two, false)] {
                        if let Some((k, at_end)) = spoke.leg {
                            // The left going out of a strip's end is the right as travelled.
                            caps.push((k, at_end, usize::from(left != at_end), x));
                        }
                    }
                }
                None => {
                    let gap = norm_angle(turn(two) - turn(one));
                    let wide = if spokes.len() == 2 && gap == 0.0 {
                        TAU
                    } else {
                        gap
                    };
                    if wide > PI + 1e-9
                        && let Some(ring) = oriented(vec![(v, 0.0), (p, 0.0), (q, 0.0)])
                    {
                        net.extra.push(ring);
                    }
                }
            }
        }
    }
    for (k, at_end, left, x) in caps {
        net.legs[k].caps[usize::from(at_end)][left] = Some(x);
    }
}

/// A ring of points and bulges moved by `o`, as an area's.
pub(crate) fn ring_at(ring: &[(Vec2, f64)], o: Vec2) -> Ring {
    let bulges: Vec<f64> = ring.iter().map(|(_, b)| *b).collect();
    Ring {
        pts: Coords::plane(
            ring.iter()
                .map(|(p, _)| Vec2::new(p.x + o.x, p.y + o.y))
                .collect(),
        ),
        bulges: bulges.iter().any(|b| *b != 0.0).then_some(bulges),
    }
}

/// The box round everything the network covers, near the origin; none without a road.
pub(crate) fn network_box(net: &Network) -> Option<Bounds> {
    let mut out: Option<Bounds> = None;
    let mut grow = |b: Bounds, pad: f64| {
        let b = Bounds {
            min_x: b.min_x - pad,
            min_y: b.min_y - pad,
            max_x: b.max_x + pad,
            max_y: b.max_y + pad,
        };
        out = Some(match out {
            None => b,
            Some(o) => Bounds {
                min_x: minimum(o.min_x, b.min_x),
                min_y: minimum(o.min_y, b.min_y),
                max_x: maximum(o.max_x, b.max_x),
                max_y: maximum(o.max_y, b.max_y),
            },
        });
    };
    for (leg, e) in net.legs.iter().zip(&net.edges) {
        grow(edge_box(e), REACH * leg.h);
    }
    for &(c, r, _) in &net.turns {
        grow(
            Bounds {
                min_x: c.x,
                min_y: c.y,
                max_x: c.x,
                max_y: c.y,
            },
            r,
        );
    }
    out
}
