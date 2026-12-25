//! The corners of some objects as a table's places (docs/adr/0184 §3): a point object's points named by its label, the
//! vertices of lines, polylines and areas, one per 1 µm, the unnamed numbered past the names; each remembers the middle
//! of the box of the vertices of the object it first came from.

use std::collections::HashSet;

use crate::entity::Shape;
use crate::ops::table::Listed;
use crate::ops::vertex_points::Grid;
use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};

/// A place a label is written at: where it is, its elevation, its name and
/// the middle of the box of the vertices of the object it first came from
/// (none: a place given by itself, a clicked one).
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub p: Vec2,
    pub z: Option<f64>,
    pub name: Option<String>,
    pub centre: Option<Vec2>,
}

/// An object's places: where, the elevation and the name, in order: a
/// point object's points (its own, then its other parts', the k-th past the
/// first named “label (k+1)”), the vertices of its paths.
fn vertices(o: &Listed) -> Vec<(Vec2, Option<f64>, Option<String>)> {
    match &o.shape {
        Shape::Point { p, z, parts } => {
            let label = o.name();
            std::iter::once((*p, *z))
                .chain(parts.iter().flatten().map(|q| (q.p, q.z)))
                .enumerate()
                .map(|(k, (p, z))| {
                    let name = label.map(|l| {
                        if k == 0 {
                            l.to_owned()
                        } else {
                            format!("{l} ({})", k + 1)
                        }
                    });
                    (p, z, name)
                })
                .collect()
        }
        _ => o
            .paths
            .iter()
            .flat_map(|path| {
                path.pts
                    .iter()
                    .enumerate()
                    .map(|(k, &p)| (p, path.zs.get(k).copied().flatten(), None))
            })
            .collect(),
    }
}

/// The places of `objects`, in their order (§2): one per 1 µm, the first
/// keeping its place and box, taking a later one's elevation and name when
/// it has none; the unnamed named 1, 2, … past the names the places have.
pub fn places(objects: &[Listed]) -> Vec<Place> {
    let mut out: Vec<Place> = Vec::new();
    let mut grid = Grid::default();
    for o in objects {
        let found = vertices(o);
        let Some(first) = found.first().map(|v| v.0) else {
            continue;
        };
        let (lo, hi) = found.iter().fold((first, first), |(lo, hi), v| {
            (
                Vec2::new(minimum(lo.x, v.0.x), minimum(lo.y, v.0.y)),
                Vec2::new(maximum(hi.x, v.0.x), maximum(hi.y, v.0.y)),
            )
        });
        let centre = Vec2::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
        for (p, z, name) in found {
            if let Some(i) = grid.near(p, |i| out[i].p) {
                let place = &mut out[i];
                if place.z.is_none() {
                    place.z = z;
                }
                if place.name.is_none() {
                    place.name = name;
                }
                continue;
            }
            grid.put(p, out.len());
            out.push(Place {
                p,
                z,
                name,
                centre: Some(centre),
            });
        }
    }
    let taken: HashSet<String> = out.iter().filter_map(|p| p.name.clone()).collect();
    let mut next: u64 = 1;
    for place in &mut out {
        if place.name.is_some() {
            continue;
        }
        loop {
            let n = next.to_string();
            next += 1;
            if !taken.contains(&n) {
                place.name = Some(n);
                break;
            }
        }
    }
    out
}
