//! Geometri işlemleri (docs/adr/0201): the processing tools' buffers,
//! clipping, overlays, dissolving, validity and repair, simplifying and
//! reprojecting of whole layers, over the core's overlay (areas exact with
//! their arcs, `geom::overlay`). An object is taken as areas, paths or points
//! (`class_of`); what the tools get back are shapes for their output layer.
//! The tools work in plan and keep the Zs (docs/adr/9407 §3): a vertex they
//! keep has its own, a place they put on an edge the edge's there; a path's
//! Zs go beside its edges (`Run`), a point set's in its column (`Coords`).
//! The desktop's tools call the functions; the shared cases call the
//! operations (`OPS`) with whole objects. The independent reference is
//! scripts/fixtures/geoprocess_cases.py.

pub mod buffer;
pub mod calls;
pub mod clip;
pub mod reproject;
pub mod validity;

use crate::coords::Coords;
use crate::entity::{Shape, area_parts, join_parts};
use crate::geom::arrangement::{Area, Rule, TOL, WindingIndex, edge_len};
use crate::geom::bulge::bulge_of_sweep;
use crate::geom::intersect::{Edge, closest_on_edge, point_at};
use crate::geom::overlay::{overlay, overlay_buffers};
use crate::geom::region::{area_source, net_area, ring_edges};
use crate::ops::areas::areas_of_entity;
use crate::ops::parts::one_area;
use crate::ops::path::{Rise, edges_and_rise};
use crate::vec2::Vec2;
use kentos_num::hypot;

/// An object as the geometry tools take it (docs/adr/0201 §1), its Zs with it (docs/adr/9407 §3).
#[derive(Clone, Debug, PartialEq)]
pub enum Class {
    /// Its areas with their holes: a multi-part area's parts, a circle, a whole ellipse, a closed curve.
    Areas(Vec<Area>),
    /// Its paths: a line, a polyline's parts, an arc, an ellipse's arc, an open curve.
    Paths(Vec<Run>),
    /// Its points (a multi-point object's every point) with their Zs.
    Points(Coords),
    /// Not taken: a text, a dimension, a block, a hatch, a construction line …
    None,
}

impl Class {
    pub fn is_none(&self) -> bool {
        matches!(self, Class::None)
    }
}

/// A path as the geometry tools take it: a run of edges end to start and the Zs along them, as its object has them
/// (docs/adr/9407 §3; [`Rise::Ends`] one pair per edge). A place the tools put on an edge takes the edge's Z there
/// ([`Rise::z_on`]): by length on a straight edge, by angle on an arc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Run {
    pub edges: Vec<Edge>,
    pub rise: Rise,
}

impl Run {
    /// A path in plan.
    pub fn plane(edges: Vec<Edge>) -> Run {
        Run {
            edges,
            rise: Rise::None,
        }
    }

    /// Edge `i`'s Zs at its fractions `t0` and `t1`: a piece of it.
    pub fn zs_of(&self, i: usize, t0: f64, t1: f64) -> [Option<f64>; 2] {
        [self.rise.z_on(i, t0), self.rise.z_on(i, t1)]
    }
}

/// The edges alone, as the plane's algorithms read them.
impl std::ops::Deref for Run {
    type Target = [Edge];

    fn deref(&self) -> &[Edge] {
        &self.edges
    }
}

impl<'a> IntoIterator for &'a Run {
    type Item = &'a Edge;
    type IntoIter = std::slice::Iter<'a, Edge>;

    fn into_iter(self) -> Self::IntoIter {
        self.edges.iter()
    }
}

/// A path as the tools take it: a straight edge whose ends are one point in plan (a repeated vertex) is no edge, and
/// its Zs go with it; the place keeps the Z of the vertex before (`path_shape`).
fn run_of(path: (Vec<Edge>, Rise)) -> Run {
    run_keeping(path, false)
}

/// [`run_of`], with `vertical` a straight edge whose ends are one point in plan at two Zs (a vertical edge, as
/// Birleştir joins two ends; docs/adr/9407 §3) kept: Onar does not drop one of its Zs (plan/geometri.md GM-46).
fn run_keeping((edges, rise): (Vec<Edge>, Rise), vertical: bool) -> Run {
    // The Zs are the edges' when they are as many, as every path kind gives them (`edges_and_rise`).
    let ends = match &rise {
        Rise::Ends(ends) if ends.len() == edges.len() => Some(ends.as_slice()),
        _ => None,
    };
    let keep: Vec<bool> = edges
        .iter()
        .enumerate()
        .map(|(i, e)| match *e {
            Edge::Seg { a, b } => {
                hypot(b.x - a.x, b.y - a.y) > TOL
                    || (vertical && ends.is_some_and(|z| two_zs(z[i][0], z[i][1])))
            }
            Edge::Arc { .. } => true,
        })
        .collect();
    let rise = match rise {
        Rise::Ends(ends) if ends.len() == edges.len() => Rise::Ends(
            ends.into_iter()
                .zip(&keep)
                .filter_map(|(z, k)| k.then_some(z))
                .collect(),
        ),
        Rise::Ends(_) => Rise::None,
        other => other,
    };
    Run {
        edges: edges
            .into_iter()
            .zip(&keep)
            .filter_map(|(e, k)| k.then_some(e))
            .collect(),
        rise,
    }
}

/// Whether two Zs at one place are two heights (a vertical edge's), not one: both known and apart by more than the
/// tolerance. A missing one is not told apart (plan/geometri.md GM-46).
pub(crate) fn two_zs(a: Option<f64>, b: Option<f64>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if (a - b).abs() > TOL)
}

/// The paths of a path object as Onar takes them: [`class_of`]'s, their vertical edges kept (plan/geometri.md GM-46).
fn paths_keeping_vertical(s: &Shape) -> Vec<Run> {
    let list: Vec<(Vec<Edge>, Rise)> = match s {
        Shape::Polyline { .. } => area_parts(s).iter().map(edges_and_rise).collect(),
        _ => vec![edges_and_rise(s)],
    };
    list.into_iter()
        .map(|p| run_keeping(p, true))
        .filter(|r| !r.edges.is_empty())
        .collect()
}

/// Paths without the empty ones.
fn paths(list: impl IntoIterator<Item = (Vec<Edge>, Rise)>) -> Class {
    Class::Paths(
        list.into_iter()
            .map(run_of)
            .filter(|r| !r.edges.is_empty())
            .collect(),
    )
}

/// A (multi-)point object's points with their Zs: one without a Z among points with Zs misses it (docs/adr/9407 §6).
fn points_of(s: &Shape) -> Coords {
    gathered(area_parts(s).iter().filter_map(|part| match part {
        Shape::Point { p, z, .. } => Some((*p, *z)),
        _ => None,
    }))
}

/// Points with their Zs as one set: XY when none has a Z, else a Z each, a missing one marked.
pub(crate) fn gathered(points: impl Iterator<Item = (Vec2, Option<f64>)>) -> Coords {
    let (xy, zs): (Vec<Vec2>, Vec<Option<f64>>) = points.unzip();
    let any = zs.iter().any(Option::is_some);
    Coords::read_or_plane(xy, any.then_some(zs.as_slice()))
}

/// How the geometry tools take an object.
pub fn class_of(s: &Shape) -> Class {
    match s {
        Shape::Polygon { .. } | Shape::Circle { .. } => Class::Areas(areas_of_entity(s)),
        Shape::Ellipse { .. } | Shape::Spline { .. } | Shape::Nurbs { .. } => {
            let areas = areas_of_entity(s);
            if areas.is_empty() {
                paths([edges_and_rise(s)])
            } else {
                Class::Areas(areas)
            }
        }
        Shape::Line { .. } | Shape::Arc { .. } => paths([edges_and_rise(s)]),
        Shape::Polyline { .. } => paths(area_parts(s).iter().map(edges_and_rise)),
        Shape::Point { .. } => Class::Points(points_of(s)),
        _ => Class::None,
    }
}

/// The vertices an object is written with: an area's rings' (holes too), a
/// polyline's, a line's two, a point's; every part's.
pub fn written_vertices(s: &Shape) -> usize {
    area_parts(s)
        .iter()
        .map(|p| match p {
            Shape::Polygon { pts, holes, .. } => {
                pts.len() + holes.iter().flatten().map(|h| h.pts.len()).sum::<usize>()
            }
            Shape::Polyline { pts, .. } => pts.len(),
            Shape::Line { .. } => 2,
            Shape::Point { .. } => 1,
            _ => 0,
        })
        .sum()
}

/// Whether the object enters as chords within 0.1 mm of its curve (an ellipse, a curve; docs/adr/0149 §5.3).
pub fn is_chorded(s: &Shape) -> bool {
    matches!(
        s,
        Shape::Ellipse { .. } | Shape::Spline { .. } | Shape::Nurbs { .. }
    )
}

/// Everything any of the areas covers: one source, so the overlay's nonzero
/// winding counts the areas over a point (an area's holes take its own
/// count away there).
pub fn union_all(areas: &[Area]) -> Vec<Area> {
    if areas.is_empty() {
        return Vec::new();
    }
    overlay(&[area_source(areas)], Rule::Any)
}

/// The union of buffers, each area the points within `r` of one of `cores` (as `buffer::edge_pieces` makes them):
/// `union_all`'s areas, found asking the cores near each point instead of counting windings across the whole layout
/// (`overlay_buffers`): a service area of a whole city's streets in a fraction of the time.
pub fn union_buffers(areas: &[Area], cores: &[Edge], r: f64) -> Vec<Area> {
    overlay_buffers(areas, cores, r)
}

/// `from` less everything `cut` covers.
pub fn subtract_all(from: &[Area], cut: &[Area]) -> Vec<Area> {
    if from.is_empty() || cut.is_empty() {
        return union_all(from);
    }
    overlay(&[area_source(from), area_source(cut)], Rule::FirstNotOthers)
}

/// What `a` and `b` both cover (each a set of areas).
pub fn intersect_all(a: &[Area], b: &[Area]) -> Vec<Area> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    overlay(&[area_source(a), area_source(b)], Rule::All)
}

/// The areas' net area (m²).
pub fn areas_measure(areas: &[Area]) -> f64 {
    areas.iter().map(net_area).sum()
}

/// The paths' length in plan (m).
pub fn paths_measure(paths: &[Run]) -> f64 {
    paths.iter().flatten().map(edge_len).sum()
}

/// A class's size: an area's net area, a path's length, a point set's count.
pub fn measure(c: &Class) -> f64 {
    match c {
        Class::Areas(a) => areas_measure(a),
        Class::Paths(p) => paths_measure(p),
        Class::Points(p) => p.len() as f64,
        Class::None => 0.0,
    }
}

/// The boundary edges of areas: outer rings and holes.
pub fn boundary_edges(areas: &[Area]) -> Vec<Edge> {
    let mut out = Vec::new();
    for a in areas {
        out.extend(ring_edges(&a.outer));
        for h in &a.holes {
            out.extend(ring_edges(h));
        }
    }
    out
}

/// A class as the shape the tools write: areas as one (multi-part) area,
/// paths as one (multi-part) polyline, points as one (multi-)point, each
/// with its Zs; none when it is empty.
pub fn shape_of(c: &Class) -> Option<Shape> {
    match c {
        Class::Areas(areas) => one_area(areas).map(|e| e.shape),
        Class::Paths(paths) => {
            let shapes: Vec<Shape> = paths.iter().filter_map(path_shape).collect();
            join_parts(&shapes)
        }
        Class::Points(points) => {
            let shapes: Vec<Shape> = points
                .with_z()
                .map(|(p, z)| Shape::Point { p, z, parts: None })
                .collect();
            join_parts(&shapes)
        }
        Class::None => None,
    }
}

/// One path as a polyline: its vertices with their Zs and, for arc edges, their bulges. A vertex where the edges
/// before and after it end and start at Zs that differ (a vertical edge between them was no edge in plan, `run_of`)
/// keeps the first.
pub fn path_shape(run: &Run) -> Option<Shape> {
    let first = run.edges.first()?;
    let mut pts = Coords::begin(&run.rise.column(), run.edges.len() + 1);
    pts.push(point_at(first, 0.0), run.rise.z_on(0, 0.0));
    let mut bulges = Vec::with_capacity(run.edges.len());
    for (i, e) in run.edges.iter().enumerate() {
        pts.push(point_at(e, 1.0), run.rise.z_on(i, 1.0));
        bulges.push(match *e {
            Edge::Seg { .. } => 0.0,
            Edge::Arc { sweep, .. } => bulge_of_sweep(sweep),
        });
    }
    let curved = bulges.iter().any(|b| *b != 0.0);
    Some(Shape::Polyline {
        pts,
        bulges: curved.then_some(bulges),
        holes: None,
        parts: None,
        closed: false,
        widths: None,
    })
}

/// Edges in their order cut into runs where one does not start at the end of the one before; in plan.
pub fn chain(edges: Vec<Edge>) -> Vec<Run> {
    chain_rising(edges.into_iter().map(|e| (e, [None, None])), &Rise::None)
}

/// Pieces of one path in their order, each with its two ends' Zs, cut into runs as [`chain`] cuts them. The runs' Zs
/// are of the kind of `rise`, the path's: a level path's pieces stay at its level, an XY path's in plan.
pub(crate) fn chain_rising(
    pieces: impl IntoIterator<Item = (Edge, [Option<f64>; 2])>,
    rise: &Rise,
) -> Vec<Run> {
    // A run's edges and their ends' Zs, as they are chained.
    type Chained = (Vec<Edge>, Vec<[Option<f64>; 2]>);
    let mut out: Vec<Chained> = Vec::new();
    for (e, zs) in pieces {
        let start = point_at(&e, 0.0);
        match out.last_mut() {
            Some((run, ends))
                if run.last().is_some_and(|l| {
                    let end = point_at(l, 1.0);
                    hypot(end.x - start.x, end.y - start.y) <= TOL
                }) =>
            {
                run.push(e);
                ends.push(zs);
            }
            _ => out.push((vec![e], vec![zs])),
        }
    }
    out.into_iter()
        .map(|(edges, ends)| Run {
            edges,
            rise: match rise {
                Rise::None => Rise::None,
                Rise::Level(z) => Rise::Level(*z),
                Rise::Ends(_) => Rise::Ends(ends),
            },
        })
        .collect()
}

/// Where a point stands to a set of areas: inside, on its boundary (within the overlay's tolerance) or outside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Inside,
    On,
    Outside,
}

/// The areas' boundary, indexed for where points stand.
pub struct Region {
    edges: Vec<Edge>,
}

impl Region {
    pub fn of(areas: &[Area]) -> Region {
        let src = area_source(areas);
        Region { edges: src.edges }
    }

    pub fn edges(&self) -> &[Edge] {
        &self.edges
    }

    /// Where `p` stands: on the boundary first, so a point there is the boundary's.
    pub fn place(&self, index: &WindingIndex<'_>, p: Vec2) -> Place {
        if self.edges.iter().any(|e| closest_on_edge(e, p).d <= TOL) {
            return Place::On;
        }
        if index.winding(p) != 0.0 {
            Place::Inside
        } else {
            Place::Outside
        }
    }
}
