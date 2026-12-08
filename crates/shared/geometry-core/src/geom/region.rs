//! Area algebra on the overlay engine: union,
//! intersection, difference, splitting by lines, and the faces that line
//! work encloses. Areas are exact (arcs stay arcs) and may have holes.

use crate::api::Op;
use crate::geom::arrangement::{Area, Ring, Rule, Source, winding};
use crate::geom::bulge::{bulge_path_edges, bulge_ring_area, has_bulges, reverse_bulge_path};
use crate::geom::intersect::{Edge, closest_on_edge};
use crate::geom::overlay::{FaceRing, face_rings, overlay};
use crate::op;
use crate::vec2::Vec2;

pub fn ring_area(r: &Ring) -> f64 {
    bulge_ring_area(&r.pts, r.bulges.as_deref())
}

pub fn ring_edges(r: &Ring) -> Vec<Edge> {
    bulge_path_edges(&r.pts, r.bulges.as_deref(), true)
}

/// The ring running counter-clockwise (`ccw`) or clockwise, each vertex with its Z.
pub fn orient_ring(r: &Ring, ccw: bool) -> Ring {
    if (ring_area(r) > 0.0) == ccw {
        return r.clone();
    }
    let rev = reverse_bulge_path(&r.pts, r.bulges.as_deref(), true);
    let mut pts = r.pts.clone();
    pts.reverse();
    Ring {
        pts,
        bulges: rev.bulges.filter(|b| has_bulges(Some(b.as_slice()))),
    }
}

/// A ring's edges' two ends' Zs (docs/adr/9407 §3), one pair per edge as [`ring_edges`] gives them.
pub(crate) fn ring_rise(r: &Ring) -> impl Iterator<Item = [Option<f64>; 2]> + '_ {
    let n = r.pts.len();
    (0..n).map(move |i| [r.pts.z_at(i), r.pts.z_at((i + 1) % n)])
}

/// Net area: outer ring minus holes (m²).
pub fn net_area(a: &Area) -> f64 {
    ring_area(&a.outer).abs() - a.holes.iter().fold(0.0, |s, h| s + ring_area(h).abs())
}

/// Whether p lies inside the area (inside the outer ring, outside every hole).
pub fn inside_area(a: &Area, p: Vec2) -> bool {
    if winding(&ring_edges(&a.outer), p) == 0.0 {
        return false;
    }
    !a.holes.iter().any(|h| winding(&ring_edges(h), p) != 0.0)
}

/// Overlay source of areas: outer rings counter-clockwise, holes clockwise; their vertices' Zs when a ring has
/// them.
pub fn area_source(list: &[Area]) -> Source {
    let mut edges = Vec::new();
    let mut points = Vec::new();
    let mut rise = Vec::new();
    let mut has_z = false;
    for a in list {
        let mut rs = vec![orient_ring(&a.outer, true)];
        rs.extend(a.holes.iter().map(|h| orient_ring(h, false)));
        for r in rs {
            edges.extend(ring_edges(&r));
            points.extend_from_slice(&r.pts);
            has_z |= r.pts.has_z();
            rise.extend(ring_rise(&r));
        }
    }
    Source {
        edges,
        points: Some(points),
        cut: None,
        rise: has_z.then_some(rise),
    }
}

/// Everything covered by any of the areas.
pub fn union_areas(list: &[Area]) -> Vec<Area> {
    if list.is_empty() {
        return Vec::new();
    }
    let sources: Vec<Source> = list
        .iter()
        .map(|a| area_source(std::slice::from_ref(a)))
        .collect();
    overlay(&sources, Rule::Any)
}

/// What all the areas have in common.
pub fn intersect_areas(list: &[Area]) -> Vec<Area> {
    if list.len() < 2 {
        return list.to_vec();
    }
    let sources: Vec<Source> = list
        .iter()
        .map(|a| area_source(std::slice::from_ref(a)))
        .collect();
    overlay(&sources, Rule::All)
}

/// What all the sets have in common, each set the areas of one object (a
/// multi-part area's parts, docs/adr/0143): a set covers what any of its
/// areas covers.
pub fn intersect_area_sets(sets: &[Vec<Area>]) -> Vec<Area> {
    match sets {
        [] => Vec::new(),
        [one] => union_areas(one),
        _ => {
            let sources: Vec<Source> = sets.iter().map(|set| area_source(set)).collect();
            overlay(&sources, Rule::All)
        }
    }
}

/// `from` with everything covered by `cutters` removed.
pub fn subtract_areas(from: &[Area], cutters: &[Area]) -> Vec<Area> {
    if cutters.is_empty() {
        return from.to_vec();
    }
    overlay(
        &[area_source(from), area_source(cutters)],
        Rule::FirstNotOthers,
    )
}

/// [`subtract_areas`] where the cutters give the Zs: a vertex on a cutter's edge (a crossing, a cutter's corner) takes
/// the cutter's Z there; where the cutters have none, `from`'s edge gives its own (docs/adr/9407 decision 50).
pub fn subtract_areas_on_cutters(from: &[Area], cutters: &[Area]) -> Vec<Area> {
    if cutters.is_empty() {
        return from.to_vec();
    }
    overlay(
        &[area_source(cutters), area_source(from)],
        Rule::LastNotOthers,
    )
}

/// The area cut along lines (a line has to cross the area, or meet another line, to cut).
pub fn split_area(a: &Area, cut: &Source) -> Vec<Area> {
    let cut = Source {
        edges: cut.edges.clone(),
        points: cut.points.clone(),
        cut: Some(true),
        rise: cut.rise.clone(),
    };
    overlay(&[area_source(std::slice::from_ref(a)), cut], Rule::First)
}

/// Faces of line work, computed once and queried many times (hover previews).
pub struct FaceIndex {
    rings: Vec<FaceRing>,
    /// Indices of the bounded faces, smallest first.
    outers: Vec<usize>,
    /// Indices of the group outlines (area < 0).
    groups: Vec<usize>,
    /// The face each group outline belongs to (the smallest around a point just outside it).
    hosts: Vec<Option<usize>>,
}

fn in_box(r: &FaceRing, p: Vec2) -> bool {
    p.x >= r.bx.min_x && p.x <= r.bx.max_x && p.y >= r.bx.min_y && p.y <= r.bx.max_y
}

impl FaceIndex {
    pub fn new(lines: &[Source]) -> FaceIndex {
        let rings = face_rings(lines);
        let mut outers: Vec<usize> = (0..rings.len()).filter(|&i| rings[i].area > 0.0).collect();
        outers.sort_by(|&a, &b| rings[a].area.total_cmp(&rings[b].area));
        let groups: Vec<usize> = (0..rings.len()).filter(|&i| rings[i].area < 0.0).collect();
        let hosts = groups
            .iter()
            .map(|&g| {
                let probe = rings[g].probe;
                outers
                    .iter()
                    .copied()
                    .find(|&o| in_box(&rings[o], probe) && rings[o].contains(probe))
            })
            .collect();
        FaceIndex {
            rings,
            outers,
            groups,
            hosts,
        }
    }

    fn holes_of(&self, outer: usize) -> Vec<Ring> {
        self.groups
            .iter()
            .zip(&self.hosts)
            .filter(|&(&g, &host)| {
                in_box(&self.rings[outer], self.rings[g].probe) && host == Some(outer)
            })
            .map(|(&g, _)| self.rings[g].ring.clone())
            .collect()
    }

    /// The face around `p`, or None outside every closed shape; with
    /// `islands`, closed groups inside the face become holes.
    pub fn at(&self, p: Vec2, islands: bool) -> Option<Area> {
        let outer = self
            .outers
            .iter()
            .copied()
            .find(|&o| in_box(&self.rings[o], p) && self.rings[o].contains(p))?;
        Some(Area {
            outer: self.rings[outer].ring.clone(),
            holes: if islands {
                self.holes_of(outer)
            } else {
                Vec::new()
            },
        })
    }

    /// Every bounded face, each with the groups inside it as holes.
    pub fn all(&self) -> Vec<Area> {
        self.faces(true)
    }

    /// Every bounded face with a point just inside it. The probe is computed
    /// from analytic arrangement edges, not a tessellated label polygon.
    pub fn faces_with_probes(&self) -> Vec<(Area, Vec2)> {
        self.outers
            .iter()
            .map(|&o| {
                (
                    Area {
                        outer: self.rings[o].ring.clone(),
                        holes: self.holes_of(o),
                    },
                    self.rings[o].probe,
                )
            })
            .collect()
    }

    /// Every bounded face, smallest first; with `islands`, the closed groups
    /// inside each as its holes (Toplu alan, docs/adr/0151 §3).
    pub fn faces(&self, islands: bool) -> Vec<Area> {
        self.outers
            .iter()
            .map(|&o| Area {
                outer: self.rings[o].ring.clone(),
                holes: if islands {
                    self.holes_of(o)
                } else {
                    Vec::new()
                },
            })
            .collect()
    }

    /// The smallest bounded face whose outer ring holds `p`: its place in
    /// [`FaceIndex::faces`]' order.
    pub fn smallest_at(&self, p: Vec2) -> Option<usize> {
        self.outers
            .iter()
            .position(|&o| in_box(&self.rings[o], p) && self.rings[o].contains(p))
    }

    /// The outline of the line work round `p` (docs/adr/0722 §2): the outer boundary of the outermost closed group
    /// around it (a building's walls' outer faces round a room's own), as traced (clockwise); none outside every group.
    pub fn outline_at(&self, p: Vec2) -> Option<Ring> {
        self.groups
            .iter()
            .copied()
            .filter(|&g| in_box(&self.rings[g], p) && self.rings[g].contains(p))
            .max_by(|&a, &b| {
                self.rings[a]
                    .area
                    .abs()
                    .total_cmp(&self.rings[b].area.abs())
            })
            .map(|g| self.rings[g].ring.clone())
    }

    /// Whether `p` lies within `d` of a face's or a group's ring.
    pub fn near_ring(&self, p: Vec2, d: f64) -> bool {
        self.rings.iter().any(|r| {
            p.x >= r.bx.min_x - d
                && p.x <= r.bx.max_x + d
                && p.y >= r.bx.min_y - d
                && p.y <= r.bx.max_y + d
                && r.edges.iter().any(|e| {
                    closest_on_edge(e, Vec2::new(p.x - r.origin.x, p.y - r.origin.y)).d <= d
                })
        })
    }
}

pub(crate) static OPS: &[Op] = &[
    op!("ringArea", |r: Ring| ring_area(&r)),
    op!("ringEdges", |r: Ring| ring_edges(&r)),
    op!("orientRing", |r: Ring, ccw: bool| orient_ring(&r, ccw)),
    op!("netArea", |a: Area| net_area(&a)),
    op!("insideArea", |a: Area, p: Vec2| inside_area(&a, p)),
    op!("areaSource", |list: Vec<Area>| area_source(&list)),
    op!("unionAreas", |list: Vec<Area>| union_areas(&list)),
    op!("intersectAreas", |list: Vec<Area>| intersect_areas(&list)),
    op!("intersectAreaSets", |sets: Vec<Vec<Area>>| {
        intersect_area_sets(&sets)
    }),
    op!("subtractAreas", |from: Vec<Area>, cutters: Vec<Area>| {
        subtract_areas(&from, &cutters)
    }),
    op!("splitArea", |a: Area, cut: Source| split_area(&a, &cut)),
    op!("faceAt", |lines: Vec<Source>,
                   p: Vec2,
                   islands: Option<bool>| {
        FaceIndex::new(&lines).at(p, islands.unwrap_or(true))
    }),
    op!("allFaces", |lines: Vec<Source>| FaceIndex::new(&lines)
        .all()),
    op!("overlay", |sources: Vec<Source>, rule: String| Rule::named(
        &rule
    )
    .map(|r| overlay(&sources, r))),
    op!("faceRings", |sources: Vec<Source>| face_rings(&sources)),
    op!("winding", |edges: Vec<Edge>, p: Vec2| winding(&edges, p)),
];
