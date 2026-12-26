//! A site's ground as a surface (docs/adr/8174 §5): points with a height, triangulated as their Delaunay
//! triangulation, the height of a place read off its triangle and the ground's section along a line. Every decision is
//! an exact predicate; a height is never constructed but read off a triangle's plane. The independent reference is
//! `scripts/fixtures/site_ground_cases.py` (`fixtures/arch/v1/site-ground.json`).

use std::collections::{BTreeSet, HashMap};

use crate::geom::delaunay::{self, Delaunay, Located};
use crate::predicates::orient2d;
use crate::vec2::Vec2;
use kentos_num::{maximum, maximum_of, minimum, minimum_of};

/// The heights two points at one place may differ by and still be one point, in metres.
const SAME_HEIGHT: f64 = 0.001;
/// Two places closer along a line than this (m) are one.
const SAME: f64 = 1e-9;
/// A line and an edge whose directions' sine is below this are parallel: their crossing is rounding's.
const PARALLEL: f64 = 1e-12;

/// A ground: its corners (x, y, z) and its triangles, counter-clockwise.
#[derive(Clone, Debug)]
pub struct Surface {
    pub vertices: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// The corners' places as the walks read them, and the triangulation walked.
    xy: Vec<Vec2>,
    net: Delaunay,
}

/// A surface's figures: its kept triangles, its plan area (m²) and its lowest and highest heights.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figures {
    pub triangles: usize,
    pub area: f64,
    pub low: f64,
    pub high: f64,
}

/// A place of a section: its distance along the line from its start and its height (none off the surface). `gap`: the
/// line from the previous place to this one is off the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SectionPoint {
    pub station: f64,
    pub z: Option<f64>,
    pub gap: bool,
}

impl Surface {
    /// The surface of `points` (x, y, z in metres); none when they make none: a number that is not finite, fewer than
    /// three places or all on a line, or two heights at one place.
    pub fn of(points: &[[f64; 3]]) -> Option<Surface> {
        let mut vertices: Vec<[f64; 3]> = Vec::with_capacity(points.len());
        let mut at: HashMap<(u64, u64), usize> = HashMap::new();
        for p in points {
            if !p.iter().all(|v| v.is_finite()) {
                return None;
            }
            // -0.0 and 0.0 are one place.
            let place = ((p[0] + 0.0).to_bits(), (p[1] + 0.0).to_bits());
            match at.get(&place) {
                Some(&i) if (vertices[i][2] - p[2]).abs() > SAME_HEIGHT => return None,
                Some(_) => {}
                None => {
                    at.insert(place, vertices.len());
                    vertices.push(*p);
                }
            }
        }
        let xy: Vec<Vec2> = vertices.iter().map(|v| Vec2::new(v[0], v[1])).collect();
        let net = delaunay::triangulate(&xy).ok()?;
        // Every place is a corner: one left out would be a hole in the ground no one is told of.
        if !net.skipped.is_empty() {
            return None;
        }
        Some(Surface {
            triangles: (0..net.len() as u32).map(|t| net.corners(t)).collect(),
            vertices,
            xy,
            net,
        })
    }

    pub fn figures(&self) -> Figures {
        let area = self
            .triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| self.vertices[i as usize]);
                ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])) / 2.0
            })
            .sum();
        let heights = || self.vertices.iter().map(|v| v[2]);
        Figures {
            triangles: self.triangles.len(),
            area,
            low: minimum_of(heights()),
            high: maximum_of(heights()),
        }
    }

    /// The height at (x, y): its triangle's plane there; none outside the points' hull.
    pub fn height(&self, x: f64, y: f64) -> Option<f64> {
        if !(x.is_finite() && y.is_finite()) {
            return None;
        }
        let q = Vec2::new(x, y);
        let Located::Inside(t) = self.net.locate(&self.xy, q, 0) else {
            return None;
        };
        let t = self.triangles[t as usize];
        let [a, b, c] = t.map(|i| self.xy[i as usize]);
        let [za, zb, zc] = t.map(|i| self.vertices[i as usize][2]);
        let whole = orient2d(a, b, c);
        let wa = orient2d(b, c, q) / whole;
        let wb = orient2d(c, a, q) / whole;
        let wc = orient2d(a, b, q) / whole;
        Some(wa * za + wb * zb + wc * zc)
    }

    /// The section along the line `p`–`q`: its ends and every place it crosses a triangle's edge, in order; a crossing's
    /// height is the edge's own (linear along it), an end's its triangle's.
    pub fn section(&self, p: [f64; 2], q: [f64; 2]) -> Vec<SectionPoint> {
        let d = [q[0] - p[0], q[1] - p[1]];
        let length = kentos_num::hypot(d[0], d[1]);
        if length == 0.0 {
            return Vec::new();
        }
        let edges: BTreeSet<[u32; 2]> = self
            .triangles
            .iter()
            .flat_map(|t| [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]])
            .map(|[a, b]| if a < b { [a, b] } else { [b, a] })
            .collect();
        let (lo, hi) = (
            [minimum(p[0], q[0]), minimum(p[1], q[1])],
            [maximum(p[0], q[0]), maximum(p[1], q[1])],
        );
        // (t along the line, a height from an edge if it is a crossing)
        let mut at: Vec<(f64, Option<f64>)> = vec![(0.0, None), (1.0, None)];
        for e in &edges {
            let (a, b) = (self.vertices[e[0] as usize], self.vertices[e[1] as usize]);
            if maximum(a[0], b[0]) < lo[0]
                || minimum(a[0], b[0]) > hi[0]
                || maximum(a[1], b[1]) < lo[1]
                || minimum(a[1], b[1]) > hi[1]
            {
                continue;
            }
            let r = [b[0] - a[0], b[1] - a[1]];
            let denom = d[0] * r[1] - d[1] * r[0];
            let ap = [a[0] - p[0], a[1] - p[1]];
            if denom.abs() <= PARALLEL * length * kentos_num::hypot(r[0], r[1]) {
                // Parallel, or so nearly that the crossing is lost in rounding (a line along an edge whose direction is
                // rounded): on the same line, the edge's ends within the line are places.
                if (ap[0] * d[1] - ap[1] * d[0]).abs() > SAME * maximum(length, 1.0) {
                    continue;
                }
                for c in [a, b] {
                    let t = ((c[0] - p[0]) * d[0] + (c[1] - p[1]) * d[1]) / (length * length);
                    if (0.0..=1.0).contains(&t) {
                        at.push((t, Some(c[2])));
                    }
                }
                continue;
            }
            let t = (ap[0] * r[1] - ap[1] * r[0]) / denom;
            let u = (ap[0] * d[1] - ap[1] * d[0]) / denom;
            if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
                at.push((t, Some(a[2] + u * (b[2] - a[2]))));
            }
        }
        at.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut kept: Vec<(f64, Option<f64>)> = Vec::new();
        for (t, z) in at {
            match kept.last_mut() {
                Some(last) if (t - last.0) * length < SAME => {
                    if last.1.is_none() {
                        last.1 = z;
                    }
                }
                _ => kept.push((t, z)),
            }
        }
        let height = |t: f64| self.height(p[0] + t * d[0], p[1] + t * d[1]);
        kept.iter()
            .enumerate()
            .map(|(i, &(t, z))| SectionPoint {
                station: t * length,
                z: z.or_else(|| height(t)),
                // Off the surface where the middle of the stretch before it is.
                gap: i > 0 && height((t + kept[i - 1].0) / 2.0).is_none(),
            })
            .collect()
    }

    /// Its triangles by their corners' places and heights.
    pub fn solid_triangles(&self) -> Vec<[[f64; 3]; 3]> {
        self.triangles
            .iter()
            .map(|t| t.map(|i| self.vertices[i as usize]))
            .collect()
    }
}
