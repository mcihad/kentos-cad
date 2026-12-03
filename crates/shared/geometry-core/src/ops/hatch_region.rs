//! A hatch's region (docs/adr/0186 §5): the closed object's area around the
//! point clicked inside it (the seed), less its islands' areas and the boxes
//! of the texts and inserts left open; the part that holds the seed, else
//! the largest. Tarama, Çoklu tara and an associative hatch following its
//! objects (§6, both documents) cut it here.

use crate::api::Op;
use crate::api::json::Json;
use crate::block::Blocks;
use crate::coords::Coords;
use crate::entity::{Entity, Shape, TextPlace, polygon_ring};
use crate::geom::arrangement::{Area, Ring};
use crate::geom::region::{inside_area, intersect_areas, net_area, subtract_areas};
use crate::op;
use crate::ops::areas::areas_of_entity;
use crate::text::Font;
use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};

/// A text's box left open is this share of its height wider all round.
pub const TEXT_MARGIN: f64 = 0.25;

/// What a text or an insert leaves open in a hatch (§4): a text's box a
/// quarter of its height wider all round, an insert's box; none for any
/// other object.
pub fn cutout(shape: &Shape, blocks: &Blocks, font: Font) -> Option<Vec<Vec2>> {
    match shape {
        Shape::Text { height, .. } => {
            TextPlace::of(shape).map(|t| t.outline_grown(font, height * TEXT_MARGIN))
        }
        Shape::Insert { .. } => blocks.outline(shape, font),
        _ => None,
    }
}

/// A region as a hatch holds it: its ring and holes, arcs as chords; which
/// of the islands and the cutouts given reach into it, by their place.
#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub ring: Vec<Vec2>,
    pub holes: Vec<Vec<Vec2>>,
    pub islands: Vec<usize>,
    pub cutouts: Vec<usize>,
}

crate::json_struct!(out Region { ring, holes, islands, cutouts });

/// The place of the largest area (the first of equals).
fn largest(areas: &[Area]) -> usize {
    let mut best = 0;
    let mut size = f64::NEG_INFINITY;
    for (i, a) in areas.iter().enumerate() {
        let s = net_area(a);
        if s > size {
            size = s;
            best = i;
        }
    }
    best
}

/// Whether two areas share some of their insides.
fn overlap(a: &Area, b: &Area) -> bool {
    intersect_areas(&[a.clone(), b.clone()])
        .iter()
        .any(|x| net_area(x) > 0.0)
}

/// A base area cut by what reaches into it: the parts left, and which of
/// the islands (each an object's areas) and cutouts (boxes) reached in.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    pub parts: Vec<Area>,
    pub islands: Vec<usize>,
    pub cutouts: Vec<usize>,
}

crate::json_struct!(out Cut { parts, islands, cutouts });

/// `base` less the islands' areas and the cutouts' boxes that reach into it.
pub fn cut_base(base: &Area, islands: &[Vec<Area>], cutouts: &[Vec<Vec2>]) -> Cut {
    let mut cutters = Vec::new();
    let mut used_islands = Vec::new();
    for (i, areas) in islands.iter().enumerate() {
        let reach: Vec<&Area> = areas.iter().filter(|a| overlap(base, a)).collect();
        if !reach.is_empty() {
            used_islands.push(i);
            cutters.extend(reach.into_iter().cloned());
        }
    }
    let mut used_cutouts = Vec::new();
    for (i, c) in cutouts.iter().enumerate() {
        if c.len() < 3 {
            continue;
        }
        let a = Area {
            outer: Ring {
                pts: Coords::plane(c.clone()),
                bulges: None,
            },
            holes: Vec::new(),
        };
        if overlap(base, &a) {
            used_cutouts.push(i);
            cutters.push(a);
        }
    }
    Cut {
        parts: subtract_areas(std::slice::from_ref(base), &cutters),
        islands: used_islands,
        cutouts: used_cutouts,
    }
}

/// The place of the part that holds `seed`, else of the largest; none of
/// no parts or an empty one.
pub fn pick_index(parts: &[Area], seed: Vec2) -> Option<usize> {
    if parts.is_empty() {
        return None;
    }
    let k = parts
        .iter()
        .position(|a| inside_area(a, seed))
        .unwrap_or_else(|| largest(parts));
    parts.get(k).filter(|a| net_area(a) > 0.0).map(|_| k)
}

/// The part that holds `seed`, else the largest (`pick_index`).
pub fn pick(parts: &[Area], seed: Vec2) -> Option<&Area> {
    pick_index(parts, seed).and_then(|k| parts.get(k))
}

/// A part as a hatch holds it, arcs as chords, with the islands and cutouts that reached in.
pub fn region_of(a: &Area, cut: &Cut) -> Region {
    Region {
        ring: polygon_ring(&a.outer.pts, a.outer.bulges.as_deref()),
        holes: a
            .holes
            .iter()
            .map(|h| polygon_ring(&h.pts, h.bulges.as_deref()))
            .collect(),
        islands: cut.islands.clone(),
        cutouts: cut.cutouts.clone(),
    }
}

/// A point inside an area (Çoklu tara's seed, §4): on the line across the
/// middle of its outer ring's height, the middle of the widest stretch
/// inside (even–odd with its holes); none for an empty area.
pub fn seed_of(a: &Area) -> Option<Vec2> {
    let outer = polygon_ring(&a.outer.pts, a.outer.bulges.as_deref());
    let rings: Vec<Vec<Vec2>> = std::iter::once(outer)
        .chain(
            a.holes
                .iter()
                .map(|h| polygon_ring(&h.pts, h.bulges.as_deref())),
        )
        .collect();
    let (lo, hi) = rings[0]
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
            (minimum(lo, p.y), maximum(hi, p.y))
        });
    if !(hi > lo) {
        return None;
    }
    // Off every vertex's height: a ring's vertex on the line would count twice or not at all.
    let mut y = (lo + hi) / 2.0;
    for k in 0..16 {
        if !rings.iter().flatten().any(|p| p.y == y) {
            break;
        }
        y = lo + (hi - lo) * (0.5 + f64::from(k + 1) * 0.0137);
    }
    let mut xs: Vec<f64> = Vec::new();
    for ring in &rings {
        for i in 0..ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            if (p.y <= y) != (q.y <= y) {
                xs.push(p.x + (y - p.y) / (q.y - p.y) * (q.x - p.x));
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs.as_chunks::<2>()
        .0
        .iter()
        .max_by(|a, b| (a[1] - a[0]).total_cmp(&(b[1] - b[0])))
        .filter(|w| w[1] > w[0])
        .map(|w| Vec2::new((w[0] + w[1]) / 2.0, y))
}

/// The region of a hatch (§5): `outer`'s area that holds `seed` (else its
/// largest), less the `islands`' areas and the `cutouts`' boxes that reach
/// into it; the part that holds the seed, else the largest. None when
/// `outer` encloses nothing or nothing is left.
pub fn region(
    outer: &Shape,
    islands: &[Shape],
    cutouts: &[Vec<Vec2>],
    seed: Vec2,
) -> Option<Region> {
    region_cut(outer, islands, cutouts, seed).map(|(a, cut)| region_of(&a, &cut))
}

/// `region`'s part as an area, arcs exact, and the cut that left it.
pub fn region_cut(
    outer: &Shape,
    islands: &[Shape],
    cutouts: &[Vec<Vec2>],
    seed: Vec2,
) -> Option<(Area, Cut)> {
    // A space bounds a hatch by its own rings (docs/adr/0345 §4).
    let parts = match outer {
        Shape::Space { parts, .. } => parts.clone(),
        _ => areas_of_entity(outer),
    };
    let base = pick(&parts, seed)?;
    let islands: Vec<Vec<Area>> = islands.iter().map(areas_of_entity).collect();
    let cut = cut_base(base, &islands, cutouts);
    let k = pick_index(&cut.parts, seed)?;
    Some((cut.parts[k].clone(), cut))
}

/// How near a face's edge must run along an object's for the object to bound it (m).
const BOUND_TOL: f64 = kentos_num::tol::TOUCH.metres();

/// The middles of an area's edges (an arc's on the arc).
fn edge_middles(a: &Area) -> Vec<Vec2> {
    std::iter::once(&a.outer)
        .chain(&a.holes)
        .flat_map(|r| {
            let n = r.pts.len();
            (0..n).map(move |i| {
                let b = r.bulges.as_ref().map_or(0.0, |b| b[i]);
                crate::geom::bulge::segment_mid(r.pts[i], r.pts[(i + 1) % n], b)
            })
        })
        .collect()
}

/// Which of `shapes` bound `rings` (docs/adr/0328 §3): those along whose
/// edges one of the rings' edges runs (its middle on one of theirs).
pub fn bounding(rings: &Area, shapes: &[Shape]) -> Vec<usize> {
    let middles = edge_middles(rings);
    shapes
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            let edges = crate::ops::edges::entity_edges(s);
            middles.iter().any(|m| {
                edges
                    .iter()
                    .any(|e| crate::geom::intersect::closest_on_edge(e, *m).d <= BOUND_TOL)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// A gap closed to find a region (docs/adr/0329 §3): from a dangling end to
/// the nearest point of the other line work, and its length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bridge {
    pub a: Vec2,
    pub b: Vec2,
    pub length: f64,
}

/// An open object's free ends: a line's, an arc's, an open polyline's
/// (each part's), an open fit-point curve's; none for anything closed.
fn free_ends(s: &Shape) -> Vec<Vec2> {
    match s {
        Shape::Line { a, b, .. } => vec![*a, *b],
        Shape::Arc { c, r, a0, a1, .. } => {
            let g = crate::geom::arc::ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            vec![
                crate::geom::arc::arc_start(&g),
                crate::geom::arc::arc_end(&g),
            ]
        }
        Shape::Polyline { closed: false, .. } => crate::entity::area_parts(s)
            .iter()
            .filter_map(|p| match p {
                Shape::Polyline { pts, .. } if pts.len() >= 2 => Some([pts[0], pts[pts.len() - 1]]),
                _ => None,
            })
            .flatten()
            .collect(),
        Shape::Spline { pts, closed: false } if pts.len() >= 2 => vec![pts[0], pts[pts.len() - 1]],
        _ => Vec::new(),
    }
}

/// The bridges that close the line work's gaps up to `gap` metres
/// (docs/adr/0329 §3): each free end that no other object's line work
/// touches (within 1 µm) goes to the nearest point of the other objects'
/// line work within `gap`; two ends bridged to each other are one bridge.
/// In the objects' order, each object's ends in theirs.
pub fn bridges(lines: &[Shape], gap: f64) -> Vec<Bridge> {
    if !(gap > 0.0) {
        return Vec::new();
    }
    let edges: Vec<Vec<crate::geom::intersect::Edge>> =
        lines.iter().map(crate::ops::edges::entity_edges).collect();
    let mut out: Vec<Bridge> = Vec::new();
    for (i, s) in lines.iter().enumerate() {
        for p in free_ends(s) {
            let mut best: Option<(f64, Vec2)> = None;
            for (j, es) in edges.iter().enumerate() {
                if j == i {
                    continue;
                }
                for e in es {
                    let c = crate::geom::intersect::closest_on_edge(e, p);
                    if best.is_none_or(|(d, _)| c.d < d) {
                        best = Some((c.d, c.p));
                    }
                }
            }
            let Some((d, q)) = best else { continue };
            // Touching already, or too far.
            if d <= BOUND_TOL || d > gap {
                continue;
            }
            let same = |b: &Bridge| {
                let near = |u: Vec2, v: Vec2| crate::geometry::dist(u, v) <= BOUND_TOL;
                (near(b.a, q) && near(b.b, p)) || (near(b.a, p) && near(b.b, q))
            };
            if !out.iter().any(same) {
                out.push(Bridge {
                    a: p,
                    b: q,
                    length: d,
                });
            }
        }
    }
    out
}

/// A face's region (docs/adr/0328 §3): the face the line work of `bounds`
/// and `islands` closes around `seed`, its gaps up to `gap` bridged (the
/// islands' closed groups its holes), less the `cutouts`' boxes; the part
/// that holds the seed. None when the line work closes nothing around it.
pub fn face_region(
    bounds: &[Shape],
    islands: &[Shape],
    cutouts: &[Vec<Vec2>],
    seed: Vec2,
    gap: f64,
) -> Option<Area> {
    let shapes: Vec<Shape> = bounds.iter().chain(islands).cloned().collect();
    // The gaps the hatch was found across closed again (docs/adr/0329 §3).
    let bridged = bridges(&shapes, gap).into_iter().map(|b| Shape::Line {
        a: b.a,
        b: b.b,
        za: None,
        zb: None,
    });
    let lines: Vec<Entity> = shapes.into_iter().chain(bridged).map(Entity::new).collect();
    let index = crate::geom::region::FaceIndex::new(&[crate::ops::areas::line_source(&lines)]);
    let face = index.at(seed, !islands.is_empty())?;
    if cutouts.is_empty() {
        return Some(face);
    }
    let cut = cut_base(&face, &[], cutouts);
    pick(&cut.parts, seed).cloned()
}

/// `region` of objects as the documents hold them: the cutouts' boxes from
/// the texts and inserts (their blocks' definitions given), in the
/// drawing's typeface.
pub fn region_of_entities(
    outer: &Entity,
    islands: &[Entity],
    cutouts: &[Entity],
    blocks: &Blocks,
    seed: Vec2,
    font: Font,
) -> Option<Region> {
    let islands: Vec<Shape> = islands.iter().map(|e| e.shape.clone()).collect();
    let boxes: Vec<Vec<Vec2>> = cutouts
        .iter()
        .map(|e| cutout(&e.shape, blocks, font).unwrap_or_default())
        .collect();
    region(&outer.shape, &islands, &boxes, seed)
}

/// The blocks' definitions given to an operation (the contract's list), or none.
pub(crate) fn blocks_of(v: &Json) -> Result<Blocks, String> {
    match v {
        Json::Arr(_) => Blocks::from_json(v),
        _ => Ok(Blocks::default()),
    }
}

pub(crate) static OPS: &[Op] = &[
    // The cutouts' boxes come from `hatchCutout` (a text's or an insert's).
    op!("hatchRegion", |outer: Entity,
                        islands: Vec<Entity>,
                        boxes: Vec<Vec<Vec2>>,
                        seed: Vec2| {
        let islands: Vec<Shape> = islands.into_iter().map(|e| e.shape).collect();
        region(&outer.shape, &islands, &boxes, seed)
    }),
    // The tools' two halves of `hatchRegion`: the cut once, the part under the cursor each move.
    op!("hatchCut", |base: Area,
                     islands: Vec<Vec<Area>>,
                     cutouts: Vec<Vec<Vec2>>| {
        cut_base(&base, &islands, &cutouts)
    }),
    op!("hatchPick", |parts: Vec<Area>, seed: Vec2| pick_index(
        &parts, seed
    )),
    op!("hatchSeed", |area: Area| seed_of(&area)),
    op!(
        "hatchCutout",
        |e: Entity, blocks: Json, font: Option<String>| {
            blocks_of(&blocks).map(|b| {
                let font = font.as_deref().map_or(Font::DEFAULT, Font::from_id);
                cutout(&e.shape, &b, font)
            })
        }
    ),
];
