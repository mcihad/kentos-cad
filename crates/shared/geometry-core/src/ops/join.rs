//! Join: lines, arcs and open polylines whose ends
//! meet become polylines with arc segments; a chain that returns to its
//! start becomes a closed polygon. Entities that connect to nothing are
//! left out.
//!
//! Every vertex keeps its Z (docs/adr/9407 §3). Two ends that meet are one
//! vertex when their Zs are one (or one of them has none); when they differ,
//! both stay, the second at the first's place, an edge straight up between
//! them. A chain of lines is one line only when it is one straight line in
//! space.

use crate::api::Op;
use crate::api::json::{Json, ToJson, field};
use crate::coords::{Coords, between};
use crate::entity::{Entity, Shape};
use crate::geom::arc::{ArcGeom, arc_end, arc_start, bulge_from_arc, norm_angle};
use crate::geom::bulge::{bulge_at, clean_bulge_coords_apart, reverse_bulge_path};
use crate::op;
use crate::vec2::Vec2;
use kentos_num::tol::TOUCH;
use kentos_num::{atan2, hypot, maximum};

/// An open run of vertices, each with its Z, with segment bulges (bulges[i] for pts[i] → pts[i+1]).
#[derive(Clone)]
struct Chain {
    pts: Coords,
    bulges: Vec<f64>,
}

fn chain_of(e: &Shape) -> Option<Chain> {
    // A multi-part polyline is no one chain: which end goes on is not known (docs/adr/0174).
    if crate::entity::is_multi_part(e) {
        return None;
    }
    match e {
        Shape::Line { a, b, za, zb } => Some(Chain {
            pts: Coords::ends(*a, *b, *za, *zb),
            bulges: vec![0.0, 0.0],
        }),
        Shape::Arc { c, r, a0, a1, z } => {
            let g = ArcGeom {
                c: *c,
                r: *r,
                a0: *a0,
                a1: *a1,
            };
            // Its ends are in its plane (docs/adr/9407 decision 18).
            Some(Chain {
                pts: Coords::level_or_plane(vec![arc_start(&g), arc_end(&g)], *z),
                bulges: vec![bulge_from_arc(&g), 0.0],
            })
        }
        // A closed polyline has no end to go on from (docs/adr/0258 §1).
        Shape::Polyline { closed: true, .. } => None,
        Shape::Polyline { pts, bulges, .. } => Some(Chain {
            pts: pts.clone(),
            bulges: (0..pts.len())
                .map(|i| bulge_at(bulges.as_deref(), i))
                .collect(),
        }),
        _ => None,
    }
}

fn near(a: Vec2, b: Vec2, tol: f64) -> bool {
    hypot(a.x - b.x, a.y - b.y) <= tol
}

// An empty polyline has no ends; the TypeScript throws reading them.
const NO_ENDS: &str = "Uçları olmayan boş bir çoklu çizgi birleştirilemez.";

fn first(c: &Chain) -> Result<Vec2, String> {
    c.pts.first().copied().ok_or_else(|| NO_ENDS.to_string())
}

fn last(c: &Chain) -> Result<Vec2, String> {
    c.pts.last().copied().ok_or_else(|| NO_ENDS.to_string())
}

fn reversed(c: &Chain) -> Chain {
    let r = reverse_bulge_path(&c.pts, Some(&c.bulges), false);
    let mut pts = c.pts.clone();
    pts.reverse();
    Chain {
        pts,
        bulges: r.bulges.unwrap_or_default(),
    }
}

/// A chain's vertices with a column of Zs when it has none and `other` has: its vertices then miss theirs, and the
/// command settles the mix (plan/geometri.md GM-24).
fn widened(pts: &Coords, other: &Coords) -> Coords {
    if pts.has_z() || !other.has_z() {
        return pts.clone();
    }
    Coords::read(pts.to_vec(), Some(vec![None; pts.len()])).unwrap_or_else(|_| pts.clone())
}

/// Two ends' Zs, when both have one and they differ: the ends stay two vertices.
fn apart(za: Option<f64>, zb: Option<f64>) -> bool {
    matches!((za, zb), (Some(x), Some(y)) if x != y)
}

/// a followed by b. b's first point meets a's last: one vertex at a's last place with their Z (whichever has one), or,
/// when their Zs differ, both, b's first at a's last place with its own Z.
fn append(a: &Chain, b: &Chain) -> Chain {
    let mut pts = widened(&a.pts, &b.pts);
    let n = pts.len();
    let mut bulges: Vec<f64> = a.bulges[..a.bulges.len().saturating_sub(1)].to_vec();
    if let (Some(&at), Some(_)) = (pts.last(), b.pts.first()) {
        let (za, zb) = (pts.z_at(n - 1), b.pts.z_at(0));
        if apart(za, zb) {
            pts.push(at, zb);
            bulges.push(0.0);
        } else {
            pts.put(n - 1, at, za.or(zb));
        }
    }
    for (p, z) in b.pts.with_z().skip(1) {
        pts.push(p, z);
    }
    bulges.extend_from_slice(&b.bulges);
    Chain { pts, bulges }
}

fn to_geometry(c: &Chain, tol: f64) -> Result<Entity, String> {
    let n = c.pts.len();
    let closed = n > 2 && near(first(c)?, last(c)?, tol);
    let mut pts = c.pts.clone();
    let mut bulges = c.bulges.clone();
    if closed {
        let (z0, zl) = (pts.z_at(0), pts.z_at(n - 1));
        if apart(z0, zl) {
            // The last stays at the first's place with its own Z: the ring closes by an edge straight up.
            let at = pts[0];
            pts.put(n - 1, at, zl);
            bulges.resize(n, 0.0);
            bulges[n - 1] = 0.0;
        } else {
            // The last is the first: it goes, and the last segment (into it) becomes the closing one.
            let at = pts[0];
            pts.put(0, at, z0.or(zl));
            pts.truncate(n - 1);
            bulges.truncate(bulges.len().saturating_sub(1));
        }
    }
    let (pts, bulges) = clean_bulge_coords_apart(&pts, Some(&bulges), closed, 1e-9);
    Ok(Entity::new(if closed {
        Shape::Polygon {
            pts,
            bulges,
            holes: None,
            parts: None,
        }
    } else {
        Shape::Polyline {
            pts,
            bulges,
            holes: None,
            parts: None,
            closed: false,
            widths: None,
        }
    }))
}

pub struct JoinGroup {
    pub geometry: Entity,
    /// Source ids in chain order; the first decides layer and attributes.
    pub sources: Vec<Json>,
}

pub struct Joined {
    pub groups: Vec<JoinGroup>,
    pub skipped: Vec<Json>,
}

impl ToJson for JoinGroup {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "geometry", &self.geometry);
        field(out, &mut first, "sources", &self.sources);
        out.push('}');
    }
}

impl ToJson for Joined {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "groups", &self.groups);
        field(out, &mut first, "skipped", &self.skipped);
        out.push('}');
    }
}

fn id_of(e: &Entity) -> Json {
    e.rest
        .iter()
        .find(|(k, _)| k == "id")
        .map(|(_, v)| v.clone())
        .unwrap_or(Json::Null)
}

/// Joins the entities whose ends meet within `tol`, in the order given.
pub fn join_entities(list: &[Entity], tol: f64) -> Result<Joined, String> {
    let items: Vec<(Json, Option<Chain>)> = list
        .iter()
        .map(|e| (id_of(e), chain_of(&e.shape)))
        .collect();
    let mut skipped: Vec<Json> = items
        .iter()
        .filter(|(_, c)| c.is_none())
        .map(|(id, _)| id.clone())
        .collect();
    let pool: Vec<(&Json, &Chain)> = items
        .iter()
        .filter_map(|(id, c)| c.as_ref().map(|c| (id, c)))
        .collect();
    let mut used: Vec<&Json> = Vec::new();
    let mut groups: Vec<JoinGroup> = Vec::new();

    for &(seed_id, seed) in &pool {
        if used.contains(&seed_id) {
            continue;
        }
        used.push(seed_id);
        let mut chain = seed.clone();
        let mut sources: Vec<Json> = vec![seed_id.clone()];
        let mut grew = true;
        while grew {
            grew = false;
            for &(id, c) in &pool {
                if used.contains(&id) {
                    continue;
                }
                let head = first(&chain)?;
                let tail = last(&chain)?;
                if near(head, tail, tol) && chain.pts.len() > 2 {
                    break; // already closed
                }
                let s = first(c)?;
                let f = last(c)?;
                let (next, at_tail) = if near(tail, s, tol) {
                    (c.clone(), true)
                } else if near(tail, f, tol) {
                    (reversed(c), true)
                } else if near(head, f, tol) {
                    (c.clone(), false)
                } else if near(head, s, tol) {
                    (reversed(c), false)
                } else {
                    continue;
                };
                if at_tail {
                    chain = append(&chain, &next);
                    sources.push(id.clone());
                } else {
                    chain = append(&next, &chain);
                    sources.insert(0, id.clone());
                }
                used.push(id);
                grew = true;
            }
        }
        if sources.len() < 2 {
            continue;
        }
        groups.push(JoinGroup {
            geometry: to_geometry(&chain, tol)?,
            sources,
        });
    }
    let joined: Vec<&Json> = groups.iter().flat_map(|g| g.sources.iter()).collect();
    for &(id, _) in &pool {
        if !joined.contains(&id) {
            skipped.push(id.clone());
        }
    }
    Ok(Joined { groups, skipped })
}

/// Birleştir (docs/adr/0296): what [`join_entities`] made of `members`
/// (`joined`) in its simplest kind. A chain of lines on one straight line,
/// running one way, is that line; a chain of arcs of one circle turning one
/// way is one arc, or the circle when it closes. Any other chain stays as it
/// is (a polyline, or a closed area).
pub fn simplest(joined: &Shape, members: &[Shape], tol: f64) -> Shape {
    if members.len() < 2 {
        return joined.clone();
    }
    if members.iter().all(|m| matches!(m, Shape::Line { .. }))
        && let Shape::Polyline {
            pts, closed: false, ..
        } = joined
        && let (Some(&a), Some(&b)) = (pts.first(), pts.last())
        && straight_in_space(pts)
    {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = hypot(dx, dy);
        if len > tol {
            let (ux, uy) = (dx / len, dy / len);
            let mut along = 0.0_f64;
            let straight = pts.iter().all(|p| {
                let (px, py) = (p.x - a.x, p.y - a.y);
                let s = px * ux + py * uy;
                let off = (px * uy - py * ux).abs();
                // On the line and never turning back.
                let ok = off <= tol && s >= along - tol;
                along = maximum(along, s);
                ok
            });
            if straight {
                return Shape::Line {
                    a,
                    b,
                    za: pts.z_at(0),
                    zb: pts.z_at(pts.len() - 1),
                };
            }
        }
    }
    // Arcs of one circle in one plane (docs/adr/9407 decision 18): arcs at other Zs stay a path, its edges up kept.
    let arcs: Vec<(Vec2, f64, Option<f64>)> = members
        .iter()
        .filter_map(|m| match m {
            Shape::Arc { c, r, z, .. } => Some((*c, *r, *z)),
            _ => None,
        })
        .collect();
    if arcs.len() == members.len()
        && let Some(&(c, r, z)) = arcs.first()
        && arcs.iter().all(|(c2, r2, z2)| {
            hypot(c2.x - c.x, c2.y - c.y) <= tol && (r2 - r).abs() <= tol && *z2 == z
        })
    {
        match joined {
            Shape::Polygon { bulges, .. } => {
                let bs: Vec<f64> = bulges.clone().unwrap_or_default();
                if bs.iter().all(|b| *b > 0.0) || bs.iter().all(|b| *b < 0.0) {
                    return Shape::Circle { c, r, z };
                }
            }
            Shape::Polyline {
                pts,
                bulges,
                closed: false,
                ..
            } => {
                let n = pts.len().saturating_sub(1);
                let bs: Vec<f64> = (0..n).map(|i| bulge_at(bulges.as_deref(), i)).collect();
                let ccw = bs.iter().all(|b| *b > 0.0);
                let cw = bs.iter().all(|b| *b < 0.0);
                if let (true, Some(&s), Some(&e)) = (ccw || cw, pts.first(), pts.last()) {
                    let angle = |p: Vec2| norm_angle(atan2(p.y - c.y, p.x - c.x));
                    let (a0, a1) = if ccw {
                        (angle(s), angle(e))
                    } else {
                        (angle(e), angle(s))
                    };
                    return Shape::Arc { c, r, a0, a1, z };
                }
            }
            _ => {}
        }
    }
    joined.clone()
}

/// Whether a path's Zs lie on one straight line in space with its places, within 1 µm (`TOUCH`): each vertex's Z the
/// ends' at its fraction of the way in plan. An XY path does; one with a missing Z does not (its Z is not made up), nor
/// one with an edge straight up.
fn straight_in_space(pts: &Coords) -> bool {
    if !pts.has_z() {
        return true;
    }
    let n = pts.len();
    if pts.missing() > 0 || n < 2 {
        return false;
    }
    let (a, b) = (pts[0], pts[n - 1]);
    let length = hypot(b.x - a.x, b.y - a.y);
    if !(length > 0.0) {
        return false;
    }
    (0..n).all(|k| {
        let p = pts[k];
        let t = hypot(p.x - a.x, p.y - a.y) / length;
        match (pts.z_at(k), between(pts.z_at(0), pts.z_at(n - 1), t)) {
            (Some(z), Some(on)) => (z - on).abs() <= TOUCH.metres(),
            _ => false,
        }
    })
}

/// An object Zincir may walk through: its shape and whether its layer is locked.
#[derive(Clone, Debug, PartialEq)]
pub struct ChainObject {
    pub shape: Shape,
    pub locked: bool,
}

impl crate::api::json::FromJson for ChainObject {
    fn from_json(v: &Json) -> Result<ChainObject, String> {
        Ok(ChainObject {
            shape: crate::api::json::read_field(v, "shape")?,
            locked: crate::api::json::read_field::<Option<bool>>(v, "locked")?.unwrap_or(false),
        })
    }
}

/// The chain found from an object: its members from one end to the other
/// (their places among the objects), whether a locked object stopped it,
/// and whether it came back round to its start.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChainFound {
    pub members: Vec<usize>,
    pub locked: bool,
    pub closed: bool,
}

crate::json_struct!(out ChainFound {
    members,
    locked,
    closed
});

/// Zincir (docs/adr/0161 §2): the objects joined end to end with the one at
/// `seed`, walking out from both its ends (its last end first) as long as
/// exactly one other end lies within `tol` of where the walk is: a free end
/// (none), a junction (two or more), a locked object or the start again
/// stops it. Only lines, arcs and polylines have ends; a locked seed is no
/// chain.
pub fn chain(objects: &[ChainObject], seed: usize, tol: f64) -> ChainFound {
    let ends: Vec<Option<[Vec2; 2]>> = objects
        .iter()
        .map(|o| {
            let c = chain_of(&o.shape)?;
            Some([*c.pts.first()?, *c.pts.last()?])
        })
        .collect();
    let mut found = ChainFound::default();
    let Some(Some(seed_ends)) = ends.get(seed) else {
        return found;
    };
    if objects[seed].locked {
        return found;
    }
    // From the last end, then (unless the walk came round) from the first.
    let mut sides: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    for (side, arrived) in [(1usize, 1usize), (0, 0)] {
        if found.closed {
            break;
        }
        let (mut current, mut end) = (seed, arrived);
        let mut at = seed_ends[side];
        loop {
            let others: Vec<(usize, usize)> = ends
                .iter()
                .enumerate()
                .filter_map(|(j, e)| e.map(|e| (j, e)))
                .flat_map(|(j, e)| [(j, 0usize, e[0]), (j, 1, e[1])])
                .filter(|&(j, k, p)| !(j == current && k == end) && near(p, at, tol))
                .map(|(j, k, _)| (j, k))
                .collect();
            let [(j, k)] = others[..] else {
                break;
            };
            if j == seed {
                found.closed = true;
                break;
            }
            if sides.iter().flatten().any(|&m| m == j) {
                break;
            }
            if objects[j].locked {
                found.locked = true;
                break;
            }
            sides[side].push(j);
            current = j;
            end = 1 - k;
            at = ends[j].map_or(at, |e| e[end]);
        }
    }
    let [before, after] = sides;
    found.members = before.into_iter().rev().collect();
    found.members.push(seed);
    found.members.extend(after);
    found
}

pub(crate) static OPS: &[Op] = &[
    op!("joinEntities", |list: Vec<Entity>, tol: f64| {
        join_entities(&list, tol)
    }),
    op!("joinChain", |objects: Vec<ChainObject>,
                      seed: usize,
                      tol: f64| {
        chain(&objects, seed, tol)
    }),
];
