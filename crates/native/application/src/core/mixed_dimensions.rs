//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4). A command that joins them does not decide
//! silently: its input's `mixedDimensions` gives the ones without the project's working elevation (`work`) or writes
//! the object without Zs (`drop`, with `elevation_lost`); without a choice it refuses (`mixed_dimensions`, status
//! `needs_input`) and writes nothing. An object that already mixed before the edit (data written before the rule,
//! §6) is not asked about again; the drawing's check lists it.
//!
//! Only the kinds with Zs in the contract are counted: a point (and a multi-point's parts), a line's two ends, a
//! polyline's and an area's paths (their parts and holes too). The others have none yet (GM-27).

use kentos_commands::{
    AreaPart, CommandError, CommandWarning, Entity, EntityGeometry, MixedDimensions, PathEntity,
    PointPart, RingGeometry, Vec2,
};

use crate::checks::Stop;
use crate::codes;

/// What a run of vertices holds: whether one has a Z, whether one has none.
#[derive(Default)]
struct Tally {
    with: bool,
    without: bool,
}

impl Tally {
    fn one(&mut self, z: Option<f64>) {
        if z.is_some() {
            self.with = true;
        } else {
            self.without = true;
        }
    }

    /// A path's Zs: none written is a path without, one written for each vertex (the geometry's checks hold that).
    fn path(&mut self, zs: &Option<Vec<Option<f64>>>, n: usize) {
        match zs {
            None => self.without |= n > 0,
            Some(zs) => zs.iter().for_each(|z| self.one(*z)),
        }
    }

    fn rings(&mut self, holes: &Option<Vec<RingGeometry>>) {
        for h in holes.iter().flatten() {
            self.path(&h.zs, h.pts.len());
        }
    }

    fn parts(&mut self, parts: &Option<Vec<AreaPart>>) {
        for q in parts.iter().flatten() {
            self.path(&q.zs, q.pts.len());
            self.rings(&q.holes);
        }
    }

    fn points(&mut self, z: Option<f64>, parts: &Option<Vec<PointPart>>) {
        self.one(z);
        for q in parts.iter().flatten() {
            self.one(q.z);
        }
    }

    fn mixed(&self) -> bool {
        self.with && self.without
    }
}

/// Whether the object has vertices with Zs and vertices without (nothing is allocated).
pub fn mixes(e: &Entity) -> bool {
    let mut t = Tally::default();
    match e {
        Entity::Point(p) => t.points(p.z, &p.parts),
        Entity::Line(l) => {
            t.one(l.za);
            t.one(l.zb);
        }
        Entity::Polyline(p) | Entity::Polygon(p) => {
            t.path(&p.zs, p.pts.len());
            t.rings(&p.holes);
            t.parts(&p.parts);
        }
        _ => {}
    }
    t.mixed()
}

/// Whether a geometry to be written has vertices with Zs and vertices without (nothing is allocated).
pub fn geometry_mixes(g: &EntityGeometry) -> bool {
    let mut t = Tally::default();
    match g {
        EntityGeometry::Point { z, parts, .. } => t.points(*z, parts),
        EntityGeometry::Line { zs, .. } => t.path(zs, 2),
        EntityGeometry::Polyline { pts, zs, parts, .. } => {
            t.path(zs, pts.len());
            t.parts(parts);
        }
        EntityGeometry::Polygon {
            pts,
            zs,
            holes,
            parts,
            ..
        } => {
            t.path(zs, pts.len());
            t.rings(holes);
            t.parts(parts);
        }
        _ => {}
    }
    t.mixed()
}

/// The object's vertices without a Z, in its paths' order (the drawing check's `missing_z`, docs/adr/9407 decision
/// 14): a point, then its other points; a line's two ends; a path, its holes, then each part's path and holes.
pub fn without_z(e: &Entity) -> Vec<Vec2> {
    fn run(out: &mut Vec<Vec2>, pts: &[Vec2], zs: &Option<Vec<Option<f64>>>) {
        match zs {
            None => out.extend_from_slice(pts),
            Some(zs) => out.extend(
                pts.iter()
                    .zip(zs)
                    .filter(|(_, z)| z.is_none())
                    .map(|(p, _)| *p),
            ),
        }
    }
    let mut out = Vec::new();
    match e {
        Entity::Point(p) => {
            out.extend(p.z.is_none().then_some(p.p));
            out.extend(
                p.parts
                    .iter()
                    .flatten()
                    .filter(|q| q.z.is_none())
                    .map(|q| q.p),
            );
        }
        Entity::Line(l) => {
            out.extend(l.za.is_none().then_some(l.a));
            out.extend(l.zb.is_none().then_some(l.b));
        }
        Entity::Polyline(p) | Entity::Polygon(p) => {
            run(&mut out, &p.pts, &p.zs);
            for h in p.holes.iter().flatten() {
                run(&mut out, &h.pts, &h.zs);
            }
            for q in p.parts.iter().flatten() {
                run(&mut out, &q.pts, &q.zs);
                for h in q.holes.iter().flatten() {
                    run(&mut out, &h.pts, &h.zs);
                }
            }
        }
        _ => {}
    }
    out
}

/// A path's Zs as the choice settles them: each vertex without one at `level`, or none at all.
fn settle_path(zs: &mut Option<Vec<Option<f64>>>, n: usize, how: MixedDimensions, level: f64) {
    *zs = match how {
        MixedDimensions::Drop => None,
        MixedDimensions::Work => Some(match zs.take() {
            Some(zs) => zs.into_iter().map(|z| z.or(Some(level))).collect(),
            None => vec![Some(level); n],
        }),
    };
}

fn settle_one(z: &mut Option<f64>, how: MixedDimensions, level: f64) {
    *z = match how {
        MixedDimensions::Drop => None,
        MixedDimensions::Work => z.or(Some(level)),
    };
}

fn settle_rings(holes: &mut Option<Vec<RingGeometry>>, how: MixedDimensions, level: f64) {
    for h in holes.iter_mut().flatten() {
        settle_path(&mut h.zs, h.pts.len(), how, level);
    }
}

fn settle_parts(parts: &mut Option<Vec<AreaPart>>, how: MixedDimensions, level: f64) {
    for q in parts.iter_mut().flatten() {
        settle_path(&mut q.zs, q.pts.len(), how, level);
        settle_rings(&mut q.holes, how, level);
    }
}

fn settle_points(
    z: &mut Option<f64>,
    parts: &mut Option<Vec<PointPart>>,
    how: MixedDimensions,
    level: f64,
) {
    settle_one(z, how, level);
    for q in parts.iter_mut().flatten() {
        settle_one(&mut q.z, how, level);
    }
}

fn settle_path_entity(p: &mut PathEntity, how: MixedDimensions, level: f64) {
    settle_path(&mut p.zs, p.pts.len(), how, level);
    settle_rings(&mut p.holes, how, level);
    settle_parts(&mut p.parts, how, level);
}

/// The object with its Zs as the choice says: every vertex without one takes the working elevation `level`, or every
/// vertex is left without (the object is written in plan).
pub fn settle(e: &mut Entity, how: MixedDimensions, level: f64) {
    match e {
        Entity::Point(p) => settle_points(&mut p.z, &mut p.parts, how, level),
        Entity::Line(l) => {
            settle_one(&mut l.za, how, level);
            settle_one(&mut l.zb, how, level);
        }
        Entity::Polyline(p) | Entity::Polygon(p) => settle_path_entity(p, how, level),
        _ => {}
    }
}

/// [`settle`] for a geometry to be written.
pub fn settle_geometry(g: &mut EntityGeometry, how: MixedDimensions, level: f64) {
    match g {
        EntityGeometry::Point { z, parts, .. } => settle_points(z, parts, how, level),
        EntityGeometry::Line { zs, .. } => settle_path(zs, 2, how, level),
        EntityGeometry::Polyline { pts, zs, parts, .. } => {
            settle_path(zs, pts.len(), how, level);
            settle_parts(parts, how, level);
        }
        EntityGeometry::Polygon {
            pts,
            zs,
            holes,
            parts,
            ..
        } => {
            settle_path(zs, pts.len(), how, level);
            settle_rings(holes, how, level);
            settle_parts(parts, how, level);
        }
        _ => {}
    }
}

/// What a command found about the objects it writes: the ones it must ask about, the ones it wrote without Zs.
#[derive(Default)]
pub(crate) struct Mixing {
    /// The persistent ids of the objects the mixed ones come from (the refusal's `uids`), each once.
    asked: Vec<String>,
    /// How many objects were asked about, for the words.
    count: usize,
    /// How many were written without Zs (`drop`).
    dropped: usize,
}

impl Mixing {
    /// An object that mixes and comes from `from` (its persistent id, if it has one): settled as `how` says, or
    /// noted for the refusal.
    pub(crate) fn object(
        &mut self,
        e: &mut Entity,
        from: Option<String>,
        how: Option<MixedDimensions>,
        level: f64,
    ) {
        match how {
            Some(how) => {
                settle(e, how, level);
                self.dropped += usize::from(how == MixedDimensions::Drop);
            }
            None => self.ask(from),
        }
    }

    /// [`Mixing::object`] for a geometry to be written.
    pub(crate) fn geometry(
        &mut self,
        g: &mut EntityGeometry,
        from: Option<String>,
        how: Option<MixedDimensions>,
        level: f64,
    ) {
        match how {
            Some(how) => {
                settle_geometry(g, how, level);
                self.dropped += usize::from(how == MixedDimensions::Drop);
            }
            None => self.ask(from),
        }
    }

    fn ask(&mut self, from: Option<String>) {
        self.count += 1;
        if let Some(uid) = from
            && !self.asked.contains(&uid)
        {
            self.asked.push(uid);
        }
    }

    /// The refusal when an object was asked about: nothing is written.
    pub(crate) fn refusal(&self, level: f64) -> Result<(), Stop> {
        if self.count == 0 {
            return Ok(());
        }
        Err(Stop::failed(CommandError {
            code: codes::MIXED_DIMENSIONS.into(),
            message: format!(
                "{} nesnede Z'li ve Z'siz köşeler birleşiyor; sonuç sessizce seçilmez. Z'siz köşelere projenin \
                 çalışma kotunu ({level}) vermek için mixedDimensions: \"work\", nesneyi Z'siz yazmak için \"drop\" \
                 verin.",
                self.count
            ),
            path: Some("mixedDimensions".into()),
            uids: self.asked.clone(),
            ..CommandError::default()
        }))
    }

    /// The warning when objects were written without Zs.
    pub(crate) fn warning(&self) -> Option<CommandWarning> {
        (self.dropped > 0).then(|| CommandWarning {
            code: codes::ELEVATION_LOST.into(),
            message: format!(
                "{} nesne Z'siz yazıldı: Z'li ve Z'siz köşeleri birleşiyordu (mixedDimensions: drop).",
                self.dropped
            ),
            path: Some("mixedDimensions".into()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kentos_commands::Vec2;

    fn polyline(zs: Option<Vec<Option<f64>>>) -> EntityGeometry {
        EntityGeometry::Polyline {
            pts: vec![
                Vec2 { x: 0.0, y: 0.0 },
                Vec2 { x: 1.0, y: 0.0 },
                Vec2 { x: 2.0, y: 0.0 },
            ],
            bulges: None,
            zs,
            ms: None,
            parts: None,
            closed: false,
            widths: None,
        }
    }

    #[test]
    fn a_path_mixes_only_with_both() {
        assert!(!geometry_mixes(&polyline(None)));
        assert!(!geometry_mixes(&polyline(Some(vec![Some(1.0); 3]))));
        assert!(!geometry_mixes(&polyline(Some(vec![None; 3]))));
        assert!(geometry_mixes(&polyline(Some(vec![
            Some(1.0),
            None,
            Some(3.0)
        ]))));
    }

    #[test]
    fn a_part_without_zs_beside_a_path_with_them_mixes() {
        let mut g = polyline(Some(vec![Some(1.0); 3]));
        if let EntityGeometry::Polyline { parts, .. } = &mut g {
            *parts = Some(vec![AreaPart {
                pts: vec![Vec2 { x: 5.0, y: 5.0 }, Vec2 { x: 6.0, y: 5.0 }],
                bulges: None,
                holes: None,
                zs: None,
                ms: None,
            }]);
        }
        assert!(geometry_mixes(&g));
        settle_geometry(&mut g, MixedDimensions::Work, 7.5);
        let EntityGeometry::Polyline { zs, parts, .. } = &g else {
            unreachable!()
        };
        assert_eq!(zs.as_deref(), Some(&[Some(1.0); 3][..]));
        assert_eq!(
            parts.as_ref().and_then(|p| p[0].zs.clone()),
            Some(vec![Some(7.5), Some(7.5)])
        );
        assert!(!geometry_mixes(&g));
    }

    #[test]
    fn work_fills_the_gaps_and_drop_takes_every_z() {
        let mut g = polyline(Some(vec![Some(1.0), None, Some(3.0)]));
        settle_geometry(&mut g, MixedDimensions::Work, -2.0);
        assert_eq!(g, polyline(Some(vec![Some(1.0), Some(-2.0), Some(3.0)])));
        let mut g = polyline(Some(vec![Some(1.0), None, Some(3.0)]));
        settle_geometry(&mut g, MixedDimensions::Drop, -2.0);
        assert_eq!(g, polyline(None));
    }

    #[test]
    fn the_refusal_names_the_sources_once() {
        let mut m = Mixing::default();
        assert!(m.refusal(0.0).is_ok());
        let mut g = polyline(Some(vec![Some(1.0), None, Some(3.0)]));
        m.geometry(&mut g, Some("a".into()), None, 0.0);
        m.geometry(&mut g, Some("a".into()), None, 0.0);
        let Err(Stop::Failed(e)) = m.refusal(0.0) else {
            panic!("a refusal")
        };
        assert_eq!(e.code, codes::MIXED_DIMENSIONS);
        assert_eq!(e.path.as_deref(), Some("mixedDimensions"));
        assert_eq!(e.uids, vec!["a".to_owned()]);
    }
}
