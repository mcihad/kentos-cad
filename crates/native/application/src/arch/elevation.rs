//! The Zs and the measures of what `cad.entities.edit` writes. The core's operations give the Zs of the vertices they
//! keep and make, and the geometry carries them: written as they are (docs/adr/9407 §3). A geometry without them is in
//! plan; when the edit moved an object's own vertices, each keeps its Z ([`keep`], docs/adr/9407 decision 11). A
//! route's measures (M) are carried from the objects the edit names by the core's rules for them
//! (`kentos_geometry_core::ops::elevation`, docs/adr/0224 §2). It passes the shared cases.

use kentos_commands::{AreaPart, Entity, EntityGeometry, RingGeometry, Vec2 as Point};
use kentos_geometry_core::Vec2;
use kentos_geometry_core::ops::elevation::{Carry, Elevated, ON};
use kentos_geometry_core::ops::elevation_fill::{fill_along, fill_along_spline};

use crate::geometry::{edit_geometry, shape};

fn v(p: &Point) -> Vec2 {
    Vec2::new(p.x, p.y)
}

fn path(
    pts: &[Point],
    bulges: &Option<Vec<f64>>,
    closed: bool,
    zs: &Option<Vec<Option<f64>>>,
) -> Elevated {
    Elevated {
        pts: pts.iter().map(v).collect(),
        bulges: bulges.clone(),
        closed,
        zs: zs.clone().unwrap_or_else(|| vec![None; pts.len()]),
    }
}

/// An object's paths with their elevations, `None` for a vertex without
/// one: a line's two ends, a polyline then each other part (docs/adr/0174),
/// a polygon's outer ring then its holes, then each other part's ring and
/// holes (docs/adr/0143); nothing for the other kinds.
pub fn paths(e: &Entity) -> Vec<Elevated> {
    match e {
        Entity::Line(l) => vec![Elevated {
            pts: vec![v(&l.a), v(&l.b)],
            bulges: None,
            closed: false,
            zs: vec![l.za, l.zb],
        }],
        // A closed polyline's closing edge carries too (docs/adr/0258 §1).
        Entity::Polyline(p) => std::iter::once(path(&p.pts, &p.bulges, p.closed, &p.zs))
            .chain(
                p.parts
                    .iter()
                    .flatten()
                    .map(|q| path(&q.pts, &q.bulges, false, &q.zs)),
            )
            .collect(),
        Entity::Polygon(p) => {
            let mut out: Vec<Elevated> = std::iter::once(path(&p.pts, &p.bulges, true, &p.zs))
                .chain(
                    p.holes
                        .iter()
                        .flatten()
                        .map(|h| path(&h.pts, &h.bulges, true, &h.zs)),
                )
                .collect();
            for part in p.parts.iter().flatten() {
                out.push(path(&part.pts, &part.bulges, true, &part.zs));
                out.extend(
                    part.holes
                        .iter()
                        .flatten()
                        .map(|h| path(&h.pts, &h.bulges, true, &h.zs)),
                );
            }
            out
        }
        _ => Vec::new(),
    }
}

/// A route's paths with their measures (M) in the elevations' place
/// (docs/adr/0224 §2): a line's two ends, a polyline then each other part;
/// nothing for the other kinds (an area has none). The core's elevation
/// rules carry measures as they carry elevations.
pub fn measure_paths(e: &Entity) -> Vec<Elevated> {
    match e {
        Entity::Line(l) => vec![Elevated {
            pts: vec![v(&l.a), v(&l.b)],
            bulges: None,
            closed: false,
            zs: vec![l.ma, l.mb],
        }],
        Entity::Polyline(p) => std::iter::once(path(&p.pts, &p.bulges, p.closed, &p.ms))
            .chain(
                p.parts
                    .iter()
                    .flatten()
                    .map(|q| path(&q.pts, &q.bulges, false, &q.ms)),
            )
            .collect(),
        _ => Vec::new(),
    }
}

/// `entity` with the measures its vertices take from `sources` and from
/// `same`, the paths of the object it replaces, by the core's rules
/// (docs/adr/0224 §2). Whether any vertex got one: an area or another kind
/// gets none.
pub fn carry_measures(
    entity: &mut Entity,
    sources: &[Elevated],
    same: &[Elevated],
    how: Carry,
) -> bool {
    let run = |pts: &[Point], k: usize| -> Option<Vec<Option<f64>>> {
        let pts: Vec<Vec2> = pts.iter().map(v).collect();
        let ms = kentos_geometry_core::ops::elevation::carry_measures(
            &pts,
            false,
            same.get(k),
            sources,
            how,
        );
        ms.iter().any(Option::is_some).then_some(ms)
    };
    match entity {
        Entity::Line(l) => {
            let ms = run(&[l.a, l.b], 0);
            (l.ma, l.mb) = ms.map_or((None, None), |m| (m[0], m[1]));
            l.ma.is_some() || l.mb.is_some()
        }
        Entity::Polyline(p) => {
            p.ms = run(&p.pts, 0);
            let mut any = p.ms.is_some();
            for (k, part) in p.parts.iter_mut().flatten().enumerate() {
                part.ms = run(&part.pts, k + 1);
                any |= part.ms.is_some();
            }
            any
        }
        _ => false,
    }
}

/// `entity`'s routes given the measures `ms`, in [`measure_paths`]' order,
/// as [`assign`] gives elevations (docs/adr/0224 §2).
pub fn assign_measures(entity: &mut Entity, ms: &[Vec<Option<f64>>]) {
    let take = |k: usize| ms.get(k).filter(|m| m.iter().any(Option::is_some)).cloned();
    match entity {
        Entity::Line(l) => {
            let ends = ms.first();
            l.ma = ends.and_then(|m| m.first().copied().flatten());
            l.mb = ends.and_then(|m| m.get(1).copied().flatten());
        }
        Entity::Polyline(p) => {
            p.ms = take(0);
            for (k, part) in p.parts.iter_mut().flatten().enumerate() {
                part.ms = take(k + 1);
            }
        }
        _ => {}
    }
}

/// `entity`'s paths given the elevations `zs`, in [`paths`]' order (a
/// line's two ends); a path where no vertex has one keeps none
/// (docs/adr/0142). What Oturt writes: the core warps the paths with their
/// elevations (docs/adr/0156 §4).
pub fn assign(entity: &mut Entity, zs: &[Vec<Option<f64>>]) {
    let take = |k: usize| zs.get(k).filter(|z| z.iter().any(Option::is_some)).cloned();
    match entity {
        Entity::Line(l) => {
            let ends = zs.first();
            l.za = ends.and_then(|z| z.first().copied().flatten());
            l.zb = ends.and_then(|z| z.get(1).copied().flatten());
        }
        Entity::Polyline(p) => {
            p.zs = take(0);
            for (k, part) in p.parts.iter_mut().flatten().enumerate() {
                part.zs = take(k + 1);
            }
        }
        Entity::Polygon(p) => {
            p.zs = take(0);
            let mut k = 1;
            for h in p.holes.iter_mut().flatten() {
                h.zs = take(k);
                k += 1;
            }
            for part in p.parts.iter_mut().flatten() {
                part.zs = take(k);
                k += 1;
                for h in part.holes.iter_mut().flatten() {
                    h.zs = take(k);
                    k += 1;
                }
            }
        }
        _ => {}
    }
}

/// Whether a vertex of the paths has an elevation.
pub fn elevated(paths: &[Elevated]) -> bool {
    paths.iter().any(|p| p.zs.iter().any(Option::is_some))
}

/// Where each of [`paths`]' paths sits in its object, in their order: its part (0: the object's own path or ring) and,
/// for a hole, which of the part's holes (docs/adr/0143, 0174).
fn places(e: &Entity) -> Vec<(usize, Option<usize>)> {
    let holes = |h: &Option<Vec<RingGeometry>>| h.as_ref().map_or(0, Vec::len);
    match e {
        Entity::Line(_) => vec![(0, None)],
        Entity::Polyline(p) => (0..=p.parts.as_ref().map_or(0, Vec::len))
            .map(|k| (k, None))
            .collect(),
        Entity::Polygon(p) => {
            let mut out = vec![(0, None)];
            out.extend((0..holes(&p.holes)).map(|h| (0, Some(h))));
            for (k, part) in p.parts.iter().flatten().enumerate() {
                out.push((k + 1, None));
                out.extend((0..holes(&part.holes)).map(|h| (k + 1, Some(h))));
            }
            out
        }
        _ => Vec::new(),
    }
}

/// Whether the object holds a Z an edit could lose: a vertex's of its paths ([`paths`]), a spline's or a NURBS curve's
/// point's, or a kind's in a plane its plane's (docs/adr/9407 decision 18).
pub fn holds_z(e: &Entity) -> bool {
    e.plane_z().is_some() || curve_zs(e) || elevated(&paths(e))
}

/// Whether a spline's or a NURBS curve's point has a Z.
fn curve_zs(e: &Entity) -> bool {
    match e {
        Entity::Spline(s) => any(&s.zs),
        Entity::Nurbs(n) => any(&n.zs) || any(&n.fit_zs),
        _ => false,
    }
}

/// `entity`, written in plan by an edit that moved its own vertices (a grip, Esnet, Öznitelikler's coordinates, Ötele's
/// copy, Kenarı kaydır), given back the Zs `from` had before the edit: path by path where each sits in the object (its
/// own path or ring, a hole, a part, a part's hole) and vertex by vertex in their order (docs/adr/9407 decision 11). A
/// vertex keeps its Z, the move is in plan; no Z is sought by place. A path whose vertices are not as many as they were
/// takes none; a path the edit took away (a part, a hole) takes its Zs with it. A spline's points and a NURBS curve's
/// control and fit points keep theirs alike, each list whole; a kind in a plane keeps its plane's (decision 18).
/// Whether every Z `from` held was kept.
pub fn keep(entity: &mut Entity, from: &Entity) -> bool {
    if let Some(own) = entity.plane_z_mut() {
        *own = from.plane_z();
        return own.is_some() || !holds_z(from);
    }
    match (&mut *entity, from) {
        (Entity::Spline(s), Entity::Spline(f)) if s.pts.len() == f.pts.len() => {
            s.zs = f.zs.clone();
            return true;
        }
        (Entity::Nurbs(n), Entity::Nurbs(f)) => {
            let ctrl = n.ctrl.len() == f.ctrl.len();
            let fit = n.fit.as_ref().map(Vec::len) == f.fit.as_ref().map(Vec::len);
            if ctrl {
                n.zs = f.zs.clone();
            }
            if fit {
                n.fit_zs = f.fit_zs.clone();
            }
            return (ctrl || !any(&f.zs)) && (fit || !any(&f.fit_zs));
        }
        (Entity::Spline(_) | Entity::Nurbs(_), _) => return !holds_z(from),
        _ => {}
    }
    let at = places(entity);
    if at.is_empty() {
        return !holds_z(from);
    }
    let before: std::collections::BTreeMap<(usize, Option<usize>), Elevated> =
        places(from).into_iter().zip(paths(from)).collect();
    // A path keeps no plane's Z and no curve's.
    let mut all = from.plane_z().is_none() && !curve_zs(from);
    let zs: Vec<Vec<Option<f64>>> = at
        .iter()
        .zip(paths(entity))
        .map(|(place, now)| match before.get(place) {
            Some(b) if b.zs.len() == now.pts.len() => b.zs.clone(),
            Some(b) => {
                all &= !b.zs.iter().any(Option::is_some);
                Vec::new()
            }
            None => Vec::new(),
        })
        .collect();
    assign(entity, &zs);
    all
}

// ── Kot ver (docs/adr/0142, 0622 §9): what a write does to the vertices' elevations ──

/// The kinds that take no elevation ([`takes`]), as a count's note names them.
pub const TAKE_NONE: &str =
    "ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi ya da kayıt";

/// What is said when nothing selected takes an elevation ([`takes`]): the command's refusal and the tool's word.
pub const NONE_TAKES: &str = "Seçimde kot alan nesne yok: ölçü, yardımcı çizgi, ışın, raster, nokta bulutu, yapı öğesi ve kayıt kot almaz. Çizgi, alan, nokta, eğri, daire, yazı ya da blok seçin.";

/// What is said when Artır finds no Z to raise, at a vertex or a plane: the command's refusal and the tool's word.
pub const NOTHING_TO_RAISE: &str = "Seçili nesnelerin hiçbirinde kot yok; fark eklenecek bir şey bulunamadı. Önce Sabit ile kot verin.";

/// Whether an object's kind takes elevations (Kot ver, Öznitelikler's Kot): a point (its `z`), a line, a polyline and
/// an area at their vertices; a spline at its points and a NURBS curve at its control and fit points; a kind in a
/// plane at its plane (docs/adr/9407 decision 20). A dimension (its Zs are its own values), a construction line, a
/// ray, a raster, a point cloud, a building element (its Zs come from its storey) and a record take none.
pub fn takes(e: &Entity) -> bool {
    matches!(
        e,
        Entity::Point(_)
            | Entity::Line(_)
            | Entity::Polyline(_)
            | Entity::Polygon(_)
            | Entity::Spline(_)
            | Entity::Nurbs(_)
    ) || e.in_a_plane()
}

fn any(zs: &Option<Vec<Option<f64>>>) -> bool {
    zs.iter().flatten().any(Option::is_some)
}

/// Whether any vertex has an elevation, a curve's point or a kind in a plane its plane (nothing is allocated).
pub fn has_any(e: &Entity) -> bool {
    match e {
        // Every point and every part too (docs/adr/0174).
        Entity::Point(p) => p.z.is_some() || p.parts.iter().flatten().any(|q| q.z.is_some()),
        Entity::Line(l) => l.za.is_some() || l.zb.is_some(),
        Entity::Polyline(p) => any(&p.zs) || p.parts.iter().flatten().any(|q| any(&q.zs)),
        Entity::Polygon(p) => {
            let holes = |hs: &Option<Vec<kentos_commands::RingGeometry>>| {
                hs.iter().flatten().any(|h| any(&h.zs))
            };
            // Every part's too (docs/adr/0143).
            any(&p.zs)
                || holes(&p.holes)
                || p.parts
                    .iter()
                    .flatten()
                    .any(|q| any(&q.zs) || holes(&q.holes))
        }
        Entity::Spline(_) | Entity::Nurbs(_) => curve_zs(e),
        _ => e.plane_z().is_some(),
    }
}

/// What a write does to each vertex's elevation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// Every vertex gets this elevation, or none: Sabit and Sıfırla, and an
    /// Öznitelikler cell that takes them all.
    Set(Option<f64>),
    /// Every vertex that has an elevation gets it plus the difference; one
    /// without stays without (Artır).
    Raise(f64),
    /// One end of a line, by its place (0 the start, 1 the end): its
    /// elevation, or none; the other end stays as it is.
    End(usize, Option<f64>),
}

impl Change {
    /// The vertex at `index` of the object's order, with `z` now, after the change.
    pub fn apply(self, z: Option<f64>, index: usize) -> Option<f64> {
        match self {
            Change::Set(z) => z,
            Change::Raise(by) => z.map(|z| z + by),
            Change::End(end, to) if end == index => to,
            Change::End(..) => z,
        }
    }
}

/// The object's own geometry with each vertex's elevation as `change` says,
/// as `cad.entities.edit` takes it in the operation `elevation`: `zs` for a
/// line (its two ends), a polyline and an area (each hole's in its own `zs`),
/// a spline's points and a NURBS curve's control points (its fit points' in
/// `fitZs`), `z` for a point and a kind in a plane. Every elevation is
/// explicit, so the command writes them as they are. `None` for a kind
/// without elevations.
pub fn geometry_with(e: &Entity, change: Change) -> Option<EntityGeometry> {
    let mut next = 0;
    rewritten(
        e,
        |path| {
            path.zs
                .into_iter()
                .map(|z| {
                    let out = change.apply(z, next);
                    next += 1;
                    out
                })
                .collect()
        },
        |z, k| change.apply(z, k),
    )
}

/// Yol boyunca doldur on one object (docs/adr/9407 §6, decisions 13 and 22): its own geometry with each path's
/// missing Zs filled ([`fill_along`]), how many vertices took one and how many are still without. A spline's points
/// are filled along the curve itself ([`fill_along_spline`]), a NURBS curve's control points and fit points along
/// the path through them; its fit points without any Z are not missing, as the drawing check counts them
/// (`without_z`), and are left as they are. A multi-point's points make no path: the ones without are left. `None`
/// for a kind without elevations.
pub fn filled(e: &Entity) -> Option<(EntityGeometry, usize, usize)> {
    let (took, left) = (std::cell::Cell::new(0), std::cell::Cell::new(0));
    let spline = matches!(e, Entity::Spline(_));
    let nurbs = matches!(e, Entity::Nurbs(_));
    let mut at = 0;
    let geometry = rewritten(
        e,
        |path| {
            // A NURBS curve's second path is its fit points.
            let fit = nurbs && at == 1;
            at += 1;
            if fit && path.zs.iter().all(Option::is_none) {
                return path.zs;
            }
            let f = if spline {
                fill_along_spline(&path)
            } else {
                fill_along(&path)
            };
            took.set(took.get() + f.filled);
            left.set(left.get() + f.left);
            f.zs
        },
        |z, _| {
            left.set(left.get() + usize::from(z.is_none()));
            z
        },
    )?;
    Some((geometry, took.get(), left.get()))
}

/// The object's own geometry with each path's Zs as `each` gives them, in [`paths`]' order (a line; a polyline, then
/// each other part; an area's ring, its holes, then each other part's ring and holes; a spline's points; a NURBS
/// curve's control points, then its fit points), and each point's as `point` gives it (its Z, its place in the
/// object: the point, then each other point, docs/adr/0174; a kind in a plane's one Z). Every elevation is explicit.
/// `None` for a kind without elevations.
fn rewritten(
    e: &Entity,
    mut each: impl FnMut(Elevated) -> Vec<Option<f64>>,
    mut point: impl FnMut(Option<f64>, usize) -> Option<f64>,
) -> Option<EntityGeometry> {
    let mut geometry = edit_geometry(shape(e))?;
    let mut lines = paths(e).into_iter();
    let mut next = || lines.next().map(&mut each);
    match (&mut geometry, e) {
        (EntityGeometry::Point { z, parts, .. }, Entity::Point(p)) => {
            *z = point(p.z, 0);
            for (k, (part, was)) in parts
                .iter_mut()
                .flatten()
                .zip(p.parts.iter().flatten())
                .enumerate()
            {
                part.z = point(was.z, k + 1);
            }
        }
        (EntityGeometry::Line { zs, .. }, Entity::Line(_)) => *zs = next(),
        (EntityGeometry::Polyline { zs, parts, .. }, Entity::Polyline(_)) => {
            *zs = next();
            for part in parts.iter_mut().flatten() {
                part.zs = next();
            }
        }
        (
            EntityGeometry::Polygon {
                zs, holes, parts, ..
            },
            Entity::Polygon(_),
        ) => {
            *zs = next();
            for hole in holes.iter_mut().flatten() {
                hole.zs = next();
            }
            for part in parts.iter_mut().flatten() {
                part.zs = next();
                for hole in part.holes.iter_mut().flatten() {
                    hole.zs = next();
                }
            }
        }
        // A curve's points as a path through them (docs/adr/9407 decision 20); a NURBS curve's fit points after its
        // control points, when it has them.
        (EntityGeometry::Spline { zs, .. }, Entity::Spline(s)) => {
            *zs = Some(each(path(&s.pts, &None, s.closed, &s.zs)));
        }
        (EntityGeometry::Nurbs { zs, fit_zs, .. }, Entity::Nurbs(n)) => {
            *zs = Some(each(path(&n.ctrl, &None, n.closed, &n.zs)));
            if let Some(fit) = &n.fit {
                *fit_zs = Some(each(path(fit, &None, n.closed, &n.fit_zs)));
            }
        }
        (g, _) if e.in_a_plane() => *g.plane_z_mut()? = point(e.plane_z(), 0),
        _ => return None,
    }
    Some(geometry)
}

/// The object's Z at `at` (a snap's place on it): a vertex's there (a line's end, a point, a path's vertex, a spline's
/// point, a NURBS curve's control or fit point), or a kind in a plane's anywhere on it, a block's insert only at its
/// base point (its pieces' own Zs are raised by it, docs/adr/9407 decisions 19 and 20). None: no vertex there, or it
/// has none.
pub fn elevation_at(e: &Entity, at: Vec2) -> Option<f64> {
    let near = |q: &kentos_commands::Vec2| (q.x - at.x).abs() <= ON && (q.y - at.y).abs() <= ON;
    let listed = |pts: &[Point], zs: &Option<Vec<Option<f64>>>| {
        pts.iter()
            .zip(zs.iter().flatten())
            .find(|(q, z)| z.is_some() && near(q))
            .and_then(|(_, z)| *z)
    };
    match e {
        // Any point of a multi-point object (docs/adr/0174).
        Entity::Point(p) => p.z.filter(|_| near(&p.p)).or_else(|| {
            p.parts
                .iter()
                .flatten()
                .find(|q| near(&q.p))
                .and_then(|q| q.z)
        }),
        Entity::Line(l) => {
            if near(&l.a) {
                l.za
            } else if near(&l.b) {
                l.zb
            } else {
                None
            }
        }
        Entity::Polyline(_) | Entity::Polygon(_) => paths(e).into_iter().find_map(|path| {
            path.pts
                .iter()
                .zip(&path.zs)
                .find(|(q, z)| z.is_some() && (q.x - at.x).abs() <= ON && (q.y - at.y).abs() <= ON)
                .and_then(|(_, z)| *z)
        }),
        Entity::Spline(s) => listed(&s.pts, &s.zs),
        Entity::Nurbs(n) => listed(&n.ctrl, &n.zs)
            .or_else(|| listed(n.fit.as_deref().unwrap_or_default(), &n.fit_zs)),
        Entity::Insert(i) => i.z.filter(|_| near(&i.p)),
        _ => e.plane_z(),
    }
}

fn wire(p: Vec2) -> Point {
    Point { x: p.x, y: p.y }
}

fn wires(pts: &[Vec2]) -> Vec<Point> {
    pts.iter().map(|p| wire(*p)).collect()
}

/// Line work's geometry with its paths (in [`paths`]' order: the outer ring, its holes, then each part's ring and
/// holes) put back: a point moved and the vertices on it with it (the point editor's rule, docs/adr/0153 §3).
pub fn with_paths(e: &Entity, ps: &[Elevated]) -> Option<EntityGeometry> {
    match e {
        Entity::Line(_) => Some(EntityGeometry::Line {
            ms: None,
            a: wire(ps[0].pts[0]),
            b: wire(ps[0].pts[1]),
            zs: Some(ps[0].zs.clone()),
        }),
        Entity::Polyline(l) => {
            // A multi-part polyline's other parts, in `elevation::paths`' order (docs/adr/0174).
            let parts: Vec<AreaPart> = l
                .parts
                .iter()
                .flatten()
                .zip(ps.iter().skip(1))
                .map(|(part, p)| AreaPart {
                    ms: None,
                    pts: wires(&p.pts),
                    bulges: part.bulges.clone(),
                    zs: Some(p.zs.clone()),
                    holes: None,
                })
                .collect();
            Some(EntityGeometry::Polyline {
                ms: None,
                pts: wires(&ps[0].pts),
                bulges: l.bulges.clone(),
                zs: Some(ps[0].zs.clone()),
                parts: (!parts.is_empty()).then_some(parts),
                // A closed line stays closed, its widths with its vertices (docs/adr/0258).
                closed: l.closed,
                widths: l.widths.clone(),
            })
        }
        Entity::Polygon(a) => {
            let mut k = 1;
            let mut ring = |bulges: &Option<Vec<f64>>| {
                let p = &ps[k];
                k += 1;
                RingGeometry {
                    pts: wires(&p.pts),
                    bulges: bulges.clone(),
                    zs: Some(p.zs.clone()),
                }
            };
            let holes: Vec<RingGeometry> =
                a.holes.iter().flatten().map(|h| ring(&h.bulges)).collect();
            let parts: Vec<AreaPart> = a
                .parts
                .iter()
                .flatten()
                .map(|part| {
                    let own = ring(&part.bulges);
                    AreaPart {
                        ms: None,
                        pts: own.pts,
                        bulges: own.bulges,
                        zs: own.zs,
                        holes: part
                            .holes
                            .as_ref()
                            .map(|hs| hs.iter().map(|h| ring(&h.bulges)).collect()),
                    }
                })
                .collect();
            Some(EntityGeometry::Polygon {
                pts: wires(&ps[0].pts),
                bulges: a.bulges.clone(),
                holes: (!holes.is_empty()).then_some(holes),
                zs: Some(ps[0].zs.clone()),
                parts: (!parts.is_empty()).then_some(parts),
            })
        }
        _ => None,
    }
}
