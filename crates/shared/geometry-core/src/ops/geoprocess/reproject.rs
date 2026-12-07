//! Koordinat sistemine dönüştür (docs/adr/0201 §8): an object's vertices
//! from the system its coordinates are in to the project's, the project's
//! datum choices taken (`crs::transform_in`); arcs and circles first become
//! chords within 1 mm of the curve (a projection does not keep a circle a
//! circle), ellipses and curves enter as their 0.1 mm chords. A chord's end
//! takes the arc's Z there, by its angle (docs/adr/9407 §3). Each vertex's Z
//! goes as the mover says (`reproject_with`, docs/adr/9407 decision 32: kept
//! where the vertical datum stays, else turned or left behind); `reproject`
//! keeps it.

use super::{Class, Run, shape_of};
use crate::coords::{Coords, Z};
use crate::crs::{Choice, System, Unreached, transform_in};
use crate::entity::Shape;
use crate::geom::arrangement::{Area, Ring};
use crate::geom::intersect::{Edge, point_at};
use crate::ops::path::Rise;
use crate::vec2::Vec2;
use kentos_num::{acos, maximum};

/// How far a chord may stand off its arc (m).
pub const SAGITTA: f64 = 0.001;

/// What converting an object gave: its shape, or why it could not be
/// (the first vertex that could not be), and how many arcs became chords.
#[derive(Clone, Debug, PartialEq)]
pub struct Projected {
    pub shape: Option<Shape>,
    pub error: Option<Unreached>,
    pub chorded: usize,
}

/// An edge's points after its start, each with the edge's Z there (`z_on` at its fraction): a segment's end, an arc's
/// chords' ends within `SAGITTA`.
fn edge_points(e: &Edge, z_on: impl Fn(f64) -> Option<f64>, chorded: &mut usize, out: &mut Coords) {
    match *e {
        Edge::Seg { b, .. } => out.push(b, z_on(1.0)),
        Edge::Arc { r, sweep, .. } => {
            *chorded += 1;
            let step = if r > SAGITTA {
                2.0 * acos(1.0 - SAGITTA / r)
            } else {
                sweep.abs()
            };
            let n = maximum((sweep.abs() / step).ceil(), 1.0) as usize;
            for k in 1..=n {
                let t = k as f64 / n as f64;
                out.push(point_at(e, t), z_on(t));
            }
        }
    }
}

/// A ring's vertices and chords' ends with their Zs, its first not repeated.
fn ring_points(r: &Ring, chorded: &mut usize) -> Coords {
    let edges = crate::geom::region::ring_edges(r);
    let n = r.pts.len();
    let mut pts = Coords::begin(r.pts.z(), edges.len() + 1);
    if let Some(first) = edges.first() {
        pts.push(point_at(first, 0.0), r.pts.z_at(0));
    }
    for (i, e) in edges.iter().enumerate() {
        let (za, zb) = (r.pts.z_at(i), r.pts.z_at((i + 1) % n));
        edge_points(e, |t| crate::coords::between(za, zb, t), chorded, &mut pts);
    }
    // A closed ring does not repeat its first point.
    if !pts.is_empty() {
        pts.truncate(pts.len() - 1);
    }
    pts
}

/// A path's vertices and chords' ends with their Zs.
fn run_points(run: &Run, chorded: &mut usize) -> Coords {
    let mut pts = Coords::begin(&run.rise.column(), run.edges.len() + 1);
    if let Some(first) = run.edges.first() {
        pts.push(point_at(first, 0.0), run.rise.z_on(0, 0.0));
    }
    for (i, e) in run.edges.iter().enumerate() {
        edge_points(e, |t| run.rise.z_on(i, t), chorded, &mut pts);
    }
    pts
}

/// What moves a vertex from one system into another: its place and its Z (none when it has none).
pub type Mover<'a> = dyn FnMut(Vec2, Option<f64>) -> Result<(Vec2, Option<f64>), Unreached> + 'a;

/// Every place moved by `moved` with its Z, or without the Zs when `drop`. A level path stays level while its Zs go
/// one way (kept, or into another unit).
fn moved_coords(pts: &Coords, moved: &mut Mover<'_>, drop: bool) -> Result<Coords, Unreached> {
    let like = if drop { &Z::None } else { pts.z() };
    let mut out = Coords::begin(like, pts.len());
    for (p, z) in pts.with_z() {
        let (q, z) = moved(p, z.filter(|_| !drop))?;
        out.push(q, z);
    }
    if let (Z::Level(_), Some(z)) = (like, out.level_z()) {
        let (xy, _) = out.into_parts();
        return Ok(Coords::level_or_plane(xy, Some(z)));
    }
    Ok(out)
}

/// A path of straight edges through `pts`, the Zs beside them.
fn straight_run(pts: &Coords) -> Run {
    let edges = pts
        .windows(2)
        .map(|w| Edge::Seg { a: w[0], b: w[1] })
        .collect();
    let rise = match pts.z() {
        crate::coords::Z::None => Rise::None,
        crate::coords::Z::Level(z) => Rise::Level(*z),
        _ => Rise::Ends(
            (1..pts.len())
                .map(|i| [pts.z_at(i - 1), pts.z_at(i)])
                .collect(),
        ),
    };
    Run { edges, rise }
}

/// The object in the system `to`, its coordinates read in `from`; each vertex keeps its Z.
pub fn reproject(s: &Shape, from: &System, to: &System, choices: &[Choice]) -> Projected {
    let mut plane =
        |p: Vec2, z: Option<f64>| transform_in(from, to, p, choices).map(|t| (t.point, z));
    reproject_with(s, &mut plane, false)
}

/// The object with each vertex moved by `moved`, its Z as `moved` gives it; written without Zs when `drop` (the Zs
/// left behind, docs/adr/9407 decision 32).
pub fn reproject_with(s: &Shape, moved: &mut Mover<'_>, drop: bool) -> Projected {
    let mut chorded = 0;
    let class = super::class_of(s);
    let result: Result<Class, Unreached> = (|| {
        Ok(match &class {
            Class::Areas(areas) => {
                let mut out = Vec::with_capacity(areas.len());
                for a in areas {
                    let mut ring = |r: &Ring| -> Result<Ring, Unreached> {
                        Ok(Ring {
                            pts: moved_coords(&ring_points(r, &mut chorded), moved, drop)?,
                            bulges: None,
                        })
                    };
                    let outer = ring(&a.outer)?;
                    let mut holes = Vec::with_capacity(a.holes.len());
                    for h in &a.holes {
                        holes.push(ring(h)?);
                    }
                    out.push(Area { outer, holes });
                }
                Class::Areas(out)
            }
            Class::Paths(paths) => {
                let mut out = Vec::with_capacity(paths.len());
                for run in paths {
                    let pts = moved_coords(&run_points(run, &mut chorded), moved, drop)?;
                    out.push(straight_run(&pts));
                }
                Class::Paths(out)
            }
            Class::Points(points) => Class::Points(moved_coords(points, moved, drop)?),
            Class::None => Class::None,
        })
    })();
    match result {
        Ok(c) => Projected {
            shape: shape_of(&c),
            error: None,
            chorded,
        },
        Err(why) => Projected {
            shape: None,
            error: Some(why),
            chorded,
        },
    }
}
