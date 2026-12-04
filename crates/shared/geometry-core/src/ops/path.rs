//! An entity as a path parameterised by arc length s ∈ [0, L].
//! Trim, break, divide and measure all work on
//! s values, so every kind that has edges behaves the same.

use crate::api::Op;
use crate::api::json::{FromJson, Json, read_field};
use crate::coords::{Coords, Z, between};
use crate::entity::{Entity, Shape, ellipse_geom, is_multi_part};
use crate::geom::arc::norm_angle;
use crate::geom::bulge::{bulge_of_sweep, clean_bulge_coords};
use crate::geom::ellipse::{
    EllipseGeom, closest_param, ellipse_derivative, ellipse_length, ellipse_point, ellipse_sweep,
    is_full_ellipse,
};
use crate::geom::intersect::{Edge, closest_on_edge, intersect_edges, point_at};
use crate::op;
use crate::ops::edges::{curve_chords, edge_length, entity_edges, path_edges};
use crate::vec2::Vec2;
use kentos_num::{atan2, given_or, hypot, maximum, minimum, sign};

#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub edges: Vec<Edge>,
    /// Arc length at the start of each edge.
    pub cum: Vec<f64>,
    pub length: f64,
    pub closed: bool,
    /// The Zs along it, as its object has them (docs/adr/9407 §3). Not in the path's JSON: its edges are the plane's.
    pub rise: Rise,
}

crate::json_struct!(Path {
    edges,
    cum,
    length,
    closed;
    rise
});

/// The Zs along a path: none (an XY object), one level, or each edge's two ends' (a missing one none).
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Rise {
    #[default]
    None,
    Level(f64),
    Ends(Vec<[Option<f64>; 2]>),
}

impl Rise {
    /// The Z at fraction `t` of edge `i` (docs/adr/9407 §3): linear along it, an end's own at its end.
    pub fn z_on(&self, i: usize, t: f64) -> Option<f64> {
        match self {
            Rise::None => None,
            Rise::Level(z) => Some(*z),
            Rise::Ends(ends) => {
                let [a, b] = *ends.get(i)?;
                between(a, b, t)
            }
        }
    }

    /// The Zs of the path run the other way: its edges in the other order, each one's ends swapped.
    pub fn reversed(&self) -> Rise {
        match self {
            Rise::Ends(ends) => Rise::Ends(ends.iter().rev().map(|[a, b]| [*b, *a]).collect()),
            other => other.clone(),
        }
    }

    /// The Z column a piece of the path is built in.
    pub(crate) fn column(&self) -> Z {
        match self {
            Rise::None => Z::None,
            Rise::Level(z) => Z::Level(*z),
            Rise::Ends(_) => Z::Each(Vec::new()),
        }
    }
}

/// The Zs along an object's edges, in [`entity_edges`]' order: a line's two ends; a polyline's vertices; an area's
/// ring, then each hole's; an arc, a circle and an ellipse lie in their plane, one level (docs/adr/9407 decision 19).
/// A spline's and a NURBS curve's are their chords' ([`edges_and_rise`]).
fn rise_of(e: &Shape) -> Rise {
    match e {
        Shape::Line { za, zb, .. } if za.is_some() || zb.is_some() => Rise::Ends(vec![[*za, *zb]]),
        Shape::Arc { z: Some(z), .. }
        | Shape::Circle { z: Some(z), .. }
        | Shape::Ellipse { z: Some(z), .. } => Rise::Level(*z),
        Shape::Polyline { pts, closed, .. } => rings_rise(&[(pts, *closed)]),
        Shape::Polygon { pts, holes, .. } => {
            let mut rings = vec![(pts, true)];
            rings.extend(holes.iter().flatten().map(|h| (&h.pts, true)));
            rings_rise(&rings)
        }
        _ => Rise::None,
    }
}

/// An object's edges ([`entity_edges`]) and the Zs along them: a spline's and a NURBS curve's both from its one set of
/// chords, each vertex at the curve's Z there (docs/adr/9407 decision 21); any other kind's by [`rise_of`].
pub(crate) fn edges_and_rise(e: &Shape) -> (Vec<Edge>, Rise) {
    match curve_chords(e) {
        Some((chords, ring)) => (path_edges(&chords, ring), rings_rise(&[(&chords, ring)])),
        None => (entity_edges(e), rise_of(e)),
    }
}

/// Each edge's two ends' Zs, in the edges' order; none for an object without them ([`edges_with_ends`]).
pub(crate) type EdgeEndZs = Option<Vec<[Option<f64>; 2]>>;

/// An object's edges and each one's two ends' Zs, in [`entity_edges`]' order (docs/adr/9407 §3): none for an XY
/// object, or one whose Zs are not its edges' (a multi-part area's).
pub(crate) fn edges_with_ends(e: &Shape) -> (Vec<Edge>, EdgeEndZs) {
    let (edges, rise) = edges_and_rise(e);
    let ends = match rise {
        Rise::None => None,
        Rise::Level(z) => Some(vec![[Some(z), Some(z)]; edges.len()]),
        Rise::Ends(ends) => (ends.len() == edges.len()).then_some(ends),
    };
    (edges, ends)
}

fn rings_rise(rings: &[(&Coords, bool)]) -> Rise {
    if rings.iter().all(|(c, _)| !c.has_z()) {
        return Rise::None;
    }
    if let Some((first, _)) = rings.first()
        && let Z::Level(level) = first.z()
        && rings.iter().all(|(c, _)| c.z() == &Z::Level(*level))
    {
        return Rise::Level(*level);
    }
    let mut ends = Vec::new();
    for (c, closed) in rings {
        let n = c.len();
        let count = if *closed { n } else { n.saturating_sub(1) };
        ends.extend((0..count).map(|i| [c.z_at(i), c.z_at((i + 1) % n)]));
    }
    Rise::Ends(ends)
}

pub fn path_of(e: &Shape) -> Option<Path> {
    // A multi-part area is no one path: its rings do not run on into each other (docs/adr/0143).
    if is_multi_part(e) {
        return None;
    }
    let (edges, rise) = edges_and_rise(e);
    if edges.is_empty() {
        return None;
    }
    let mut cum = Vec::with_capacity(edges.len());
    let mut s = 0.0;
    for ed in &edges {
        cum.push(s);
        s += edge_length(ed);
    }
    // A full ellipse runs round like a circle: Böl puts n points on it, not n − 1.
    let closed = match *e {
        // A closed polyline runs round as an area's ring (docs/adr/0258 §1).
        Shape::Polygon { .. } | Shape::Circle { .. } | Shape::Polyline { closed: true, .. } => true,
        Shape::Spline { closed, .. } => closed,
        Shape::Nurbs { closed, .. } => closed,
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => is_full_ellipse(&ellipse_geom(c, major, ratio, t0, t1)),
        _ => false,
    };
    // The Zs are the edges' when they are as many (an area's rings, a polyline's vertices); else none.
    let rise = match &rise {
        Rise::Ends(ends) if ends.len() != edges.len() => Rise::None,
        _ => rise,
    };
    Some(Path {
        edges,
        cum,
        length: s,
        closed,
        rise,
    })
}

/// Wraps s into [0, L) on closed paths, clamps it on open ones.
pub fn norm_s(path: &Path, s: f64) -> f64 {
    let l = path.length;
    if path.closed {
        ((s % l) + l) % l
    } else {
        maximum(0.0, minimum(l, s))
    }
}

fn edge_index_at(path: &Path, q: f64) -> usize {
    for i in (0..path.edges.len()).rev() {
        if q >= path.cum[i] - 1e-12 {
            return i;
        }
    }
    0
}

pub fn point_at_s(path: &Path, s: f64) -> Vec2 {
    let q = norm_s(path, s);
    let i = edge_index_at(path, q);
    let len = given_or(edge_length(&path.edges[i]), 1.0);
    point_at(&path.edges[i], minimum(1.0, (q - path.cum[i]) / len))
}

/// The Z at arc length s (docs/adr/9407 §3): along its edge, from the edge's ends; none on an XY path.
pub fn z_at_s(path: &Path, s: f64) -> Option<f64> {
    if path.rise == Rise::None {
        return None;
    }
    let q = norm_s(path, s);
    let i = edge_index_at(path, q);
    let len = given_or(edge_length(&path.edges[i]), 1.0);
    path.rise.z_on(i, ((q - path.cum[i]) / len).clamp(0.0, 1.0))
}

/// Unit travel direction at s.
pub fn tangent_at_s(path: &Path, s: f64) -> Vec2 {
    let q = norm_s(path, s);
    match path.edges[edge_index_at(path, q)] {
        Edge::Seg { a, b } => {
            let l = given_or(hypot(b.x - a.x, b.y - a.y), 1.0);
            Vec2::new((b.x - a.x) / l, (b.y - a.y) / l)
        }
        Edge::Arc { c, r, sweep, .. } => {
            let p = point_at_s(path, s);
            let dir = given_or(sign(sweep), 1.0);
            Vec2::new((-(p.y - c.y) / r) * dir, ((p.x - c.x) / r) * dir)
        }
    }
}

/// Arc length of the point on the path nearest to p.
pub fn nearest_s(path: &Path, p: Vec2) -> f64 {
    let (mut best_d, mut best_s) = (f64::INFINITY, 0.0);
    for (i, ed) in path.edges.iter().enumerate() {
        let c = closest_on_edge(ed, p);
        if c.d < best_d {
            best_d = c.d;
            best_s = path.cum[i] + c.t * edge_length(ed);
        }
    }
    best_s
}

/// Sorted, de-duplicated s values where `boundaries` cross the path (ends excluded when open).
pub fn cuts_on(path: &Path, boundaries: &[Edge]) -> Vec<f64> {
    let mut out = Vec::new();
    for (i, ed) in path.edges.iter().enumerate() {
        let len = edge_length(ed);
        for b in boundaries {
            for h in intersect_edges(ed, b) {
                out.push(path.cum[i] + h.t * len);
            }
        }
    }
    let eps = 1e-7 * maximum(1.0, path.length);
    let mut sorted: Vec<f64> = out
        .into_iter()
        .map(|s| if path.closed { norm_s(path, s) } else { s })
        .filter(|&s| path.closed || (s > eps && s < path.length - eps))
        .collect();
    sorted.sort_by(f64::total_cmp);
    let mut kept = Vec::with_capacity(sorted.len());
    for (i, &s) in sorted.iter().enumerate() {
        if i == 0 || s - sorted[i - 1] > eps {
            kept.push(s);
        }
    }
    kept
}

/// Geometry of the sub-path from s0 to s1 (s1 may exceed L on closed paths):
/// pieces of lines stay lines, of arcs and circles arcs, of polylines
/// polylines with their arc segments cut exactly. Each vertex has its Z
/// (docs/adr/9407 §3): a vertex of the source its own, a cut its edge's
/// along it; an arc's piece is in its plane (decision 18).
pub fn sub_path(path: &Path, s0: f64, s1: f64, source: &Shape) -> Entity {
    if let (Shape::Arc { .. } | Shape::Circle { .. }, Some(Edge::Arc { c, r, a0, .. })) =
        (source, path.edges.first())
    {
        // The edge is counter-clockwise; s is arc length along it.
        return Entity::new(Shape::Arc {
            c: *c,
            r: *r,
            a0: norm_angle(a0 + s0 / r),
            a1: norm_angle(a0 + s1 / r),
            z: source.plane_z(),
        });
    }
    let l = path.length;
    let mut pts = Coords::begin(&path.rise.column(), path.edges.len() + 2);
    pts.push(point_at_s(path, s0), z_at_s(path, s0));
    let mut bulges = Vec::new();
    let rounds = if path.closed { 2 } else { 1 };
    for round in 0..rounds {
        for (i, ed) in path.edges.iter().enumerate() {
            let len = edge_length(ed);
            let g0 = path.cum[i] + round as f64 * l;
            let lo = maximum(s0, g0);
            let hi = minimum(s1, g0 + len);
            if hi - lo <= 1e-9 * maximum(1.0, l) {
                continue;
            }
            let t1 = (hi - g0) / given_or(len, 1.0);
            let t0 = (lo - g0) / given_or(len, 1.0);
            bulges.push(match *ed {
                Edge::Arc { sweep, .. } => bulge_of_sweep(sweep * (t1 - t0)),
                Edge::Seg { .. } => 0.0,
            });
            // A piece running through the edge's end keeps that vertex's own Z.
            let through = s1 >= g0 + len;
            let z = path
                .rise
                .z_on(i, if through { 1.0 } else { minimum(1.0, t1) });
            pts.push(point_at(ed, minimum(1.0, t1)), z);
        }
    }
    bulges.push(0.0);
    // A straight two-vertex piece still needs a polyline when its source has
    // edge widths: converting it to LINE would discard the tapered stroke.
    let wide =
        matches!(source,Shape::Polyline {widths:Some(w),..} if w.iter().flatten().any(|v|*v!=0.));
    if matches!(source, Shape::Line { .. }) || (pts.len() == 2 && bulges[0] == 0.0 && !wide) {
        let last = pts.len() - 1;
        return Entity::new(Shape::Line {
            a: pts[0],
            b: pts[last],
            za: pts.z_at(0),
            zb: pts.z_at(last),
        });
    }
    let (pts, bulges) = clean_bulge_coords(&pts, Some(&bulges), false, 1e-9);
    Entity::new(Shape::Polyline {
        pts,
        bulges,
        holes: None,
        parts: None,
        closed: false,
        widths: None,
    })
}

/// Evenly spaced s values: n parts (points between them) or every `step` from the start.
pub enum Division {
    Parts(f64),
    Step(f64),
}

impl FromJson for Division {
    fn from_json(v: &Json) -> Result<Division, String> {
        let Json::Obj(fields) = v else {
            return Err("{ parts } ya da { step } bekleniyordu".into());
        };
        // A `parts` field, whatever its value, asks for parts.
        if fields.iter().any(|(k, _)| k == "parts") {
            Ok(Division::Parts(read_field(v, "parts")?))
        } else {
            Ok(Division::Step(read_field(v, "step")?))
        }
    }
}

pub fn division_params(path: &Path, opts: &Division) -> Vec<f64> {
    let l = path.length;
    let mut out = Vec::new();
    match *opts {
        Division::Parts(parts) => {
            let n = f64::floor(parts);
            if n < 2.0 {
                return out;
            }
            // A closed path gets n points (its start included); an open one n − 1.
            let mut k = if path.closed { 0.0 } else { 1.0 };
            while k < n {
                out.push((l * k) / n);
                k += 1.0;
            }
        }
        Division::Step(step) => {
            if !(step > 0.0) {
                return out;
            }
            let eps = 1e-9 * maximum(1.0, l);
            let mut s = step;
            while s < l - eps {
                out.push(s);
                s += step;
            }
        }
    }
    out
}

/// The Böl tool's points in one call (S3): `division_params` along the
/// path, counted from the end when `from_end`; an ellipse is measured along
/// fine chords, so its points are then placed on the true curve.
pub fn division_points(e: &Shape, opts: &Division, from_end: bool) -> Vec<Vec2> {
    let Some(path) = path_of(e) else {
        return Vec::new();
    };
    let at = |s: f64| point_at_s(&path, if from_end { path.length - s } else { s });
    let params = division_params(&path, opts);
    match *e {
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => {
            let g = ellipse_geom(c, major, ratio, t0, t1);
            params
                .into_iter()
                .map(|s| ellipse_point(&g, closest_param(&g, at(s))))
                .collect()
        }
        _ => params.into_iter().map(at).collect(),
    }
}

/// Which of an open path's own ends Böl and Ölç also mark (docs/adr/0299 §2): its start, its end or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DivisionEnds {
    #[default]
    None,
    Start,
    End,
    Both,
}

/// One place of a division: the point, the object's direction there (radians counter-clockwise from east, the way
/// the path runs from its start to its end) and its Z there (docs/adr/9407 decision 19): along its edge on a line or a
/// path ([`z_at_s`]), its plane's on an arc, a circle and an ellipse, the curve's on a spline and a NURBS curve (along
/// its chords, decision 21); none on an XY object and on an edge one of whose ends has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DivisionPlace {
    pub at: Vec2,
    pub direction: f64,
    pub z: Option<f64>,
}

/// Böl's and Ölç's places (docs/adr/0299 §1, §2): [`division_params`] with the step's first place at `start`
/// (none: at the step), measured from the end when `from_end`, and an open path's own ends when `ends` asks and
/// no place is already there (within 1e-9 · max(1, L)). In order: the measuring start's end, the division's
/// places, the measuring finish's end. A closed path's ends are its start, already among the parts' places.
pub fn division_places(
    e: &Shape,
    opts: &Division,
    from_end: bool,
    start: Option<f64>,
    ends: DivisionEnds,
) -> Vec<DivisionPlace> {
    match path_of(e) {
        Some(path) => division_places_on(e, &path, opts, from_end, start, ends),
        None => Vec::new(),
    }
}

/// [`division_places`] on `e`'s path, already taken ([`path_of`]).
pub(crate) fn division_places_on(
    e: &Shape,
    path: &Path,
    opts: &Division,
    from_end: bool,
    start: Option<f64>,
    ends: DivisionEnds,
) -> Vec<DivisionPlace> {
    let ellipse = match *e {
        Shape::Ellipse {
            c,
            major,
            ratio,
            t0,
            t1,
            ..
        } => Some(ellipse_geom(c, major, ratio, t0, t1)),
        _ => None,
    };
    // An elliptical arc's places are measured along the true curve, not the path's fine chords.
    let l = ellipse.as_ref().map_or(path.length, ellipse_length);
    let eps = 1e-9 * maximum(1.0, l);
    let mut ss = match (opts, start) {
        (Division::Step(step), Some(first)) => {
            let mut out = Vec::new();
            if *step > 0.0 {
                let mut s = first;
                while s < l - eps {
                    out.push(s);
                    s += step;
                }
            }
            out
        }
        _ => division_params(
            &Path {
                length: l,
                ..path.clone()
            },
            opts,
        ),
    };
    if !path.closed {
        // The measuring start's end is the object's end when measuring from the end.
        let (head, tail) = match (ends, from_end) {
            (DivisionEnds::None, _) => (false, false),
            (DivisionEnds::Both, _) => (true, true),
            (DivisionEnds::Start, false) | (DivisionEnds::End, true) => (true, false),
            (DivisionEnds::End, false) | (DivisionEnds::Start, true) => (false, true),
        };
        if head && ss.first().is_none_or(|s| *s > eps) {
            ss.insert(0, 0.0);
        }
        if tail && ss.last().is_none_or(|s| *s < l - eps) {
            ss.push(l);
        }
    }
    ss.into_iter()
        .map(|s| {
            let s = if from_end { l - s } else { s };
            match &ellipse {
                Some(g) => {
                    let t = ellipse_param_at(g, path, l, s);
                    let d = ellipse_derivative(g, t);
                    DivisionPlace {
                        at: ellipse_point(g, t),
                        direction: direction_of(d),
                        z: e.plane_z(),
                    }
                }
                None => {
                    let d = tangent_at_s(path, s);
                    DivisionPlace {
                        at: point_at_s(path, s),
                        direction: direction_of(d),
                        z: z_at_s(path, s),
                    }
                }
            }
        })
        .collect()
}

/// The parameter of the elliptical arc `g` (`l` long) whose length along it from its start is `s`: the fine
/// chords' estimate, then Newton's steps on the true length (f′ is the speed |C′(t)|).
fn ellipse_param_at(g: &EllipseGeom, path: &Path, l: f64, s: f64) -> f64 {
    let end = g.t0 + ellipse_sweep(g);
    if s <= 0.0 {
        return g.t0;
    }
    if s >= l {
        return end;
    }
    let mut t = closest_param(g, point_at_s(path, s * path.length / l));
    for _ in 0..8 {
        let run = if t <= g.t0 {
            0.0
        } else {
            ellipse_length(&EllipseGeom { t1: t, ..*g })
        };
        let d = ellipse_derivative(g, t);
        let speed = hypot(d.x, d.y);
        if !(speed > 0.0) {
            break;
        }
        let step = (run - s) / speed;
        t = (t - step).clamp(g.t0, end);
        if step.abs() <= 1e-15 * maximum(1.0, t.abs()) {
            break;
        }
    }
    t
}

/// A tangent's direction in atan2's (−π, π]: a zero component's sign does not turn west into −π.
fn direction_of(d: Vec2) -> f64 {
    atan2(d.y + 0.0, d.x + 0.0)
}

pub(crate) static OPS: &[Op] = &[
    op!("pathOf", |e: Entity| path_of(&e.shape)),
    op!("normS", |path: Path, s: f64| norm_s(&path, s)),
    op!("pointAtS", |path: Path, s: f64| point_at_s(&path, s)),
    op!("tangentAtS", |path: Path, s: f64| tangent_at_s(&path, s)),
    op!("nearestS", |path: Path, p: Vec2| nearest_s(&path, p)),
    op!("cutsOn", |path: Path, boundaries: Vec<Edge>| cuts_on(
        &path,
        &boundaries
    )),
    op!("subPath", |path: Path, s0: f64, s1: f64, source: Entity| {
        sub_path(&path, s0, s1, &source.shape)
    }),
    op!("divisionParams", |path: Path, opts: Division| {
        division_params(&path, &opts)
    }),
    op!(
        "divisionPoints",
        |e: Entity, opts: Division, from_end: bool| { division_points(&e.shape, &opts, from_end) }
    ),
];
