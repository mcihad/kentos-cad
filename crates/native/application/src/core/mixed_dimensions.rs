//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4). A command that joins them does not decide
//! silently: its input's `mixedDimensions` gives the ones without the project's working elevation (`work`) or writes
//! the object without Zs (`drop`, with `elevation_lost`); without a choice it refuses (`mixed_dimensions`, status
//! `needs_input`) and writes nothing. An object that already mixed before the edit (data written before the rule,
//! §6) is not asked about again; the drawing's check lists it.
//!
//! Whether an object mixes is the contract's one rule (`Entity::mixes_z`, `EntityGeometry::mixes_z`), which the
//! drawing check and Kot ver's Yol boyunca doldur ask too.

use kentos_commands::{
    AreaPart, CommandError, CommandWarning, Entity, EntityGeometry, MixedDimensions, PathEntity,
    PointPart, RingGeometry,
};

use crate::checks::Stop;
use crate::codes;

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

/// A NURBS curve's Zs (docs/adr/9407 decision 18): its control points' as a path's; its fit points' too when they have
/// any, which the rule counts only then (`Entity::mixes_z`); dropped with the rest.
fn settle_curve(
    zs: &mut Option<Vec<Option<f64>>>,
    n: usize,
    fit_zs: &mut Option<Vec<Option<f64>>>,
    how: MixedDimensions,
    level: f64,
) {
    settle_path(zs, n, how, level);
    if fit_zs.is_some() {
        settle_path(fit_zs, 0, how, level);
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
        Entity::Spline(s) => settle_path(&mut s.zs, s.pts.len(), how, level),
        Entity::Nurbs(n) => settle_curve(&mut n.zs, n.ctrl.len(), &mut n.fit_zs, how, level),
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
        EntityGeometry::Spline { pts, zs, .. } => settle_path(zs, pts.len(), how, level),
        EntityGeometry::Nurbs {
            ctrl, zs, fit_zs, ..
        } => settle_curve(zs, ctrl.len(), fit_zs, how, level),
        _ => {}
    }
}

/// The question about `count` objects, the ones of `uids` among them: nothing is written.
fn asking(count: usize, uids: Vec<String>, level: f64) -> Stop {
    Stop::failed(CommandError {
        code: codes::MIXED_DIMENSIONS.into(),
        message: format!(
            "{count} nesnede Z'li ve Z'siz köşeler birleşiyor; sonuç sessizce seçilmez. Z'siz köşelere projenin \
             çalışma kotunu ({level}) vermek için mixedDimensions: \"work\", nesneyi Z'siz yazmak için \"drop\" \
             verin."
        ),
        path: Some("mixedDimensions".into()),
        uids,
        ..CommandError::default()
    })
}

/// The question about the one object `uid`, for a command that settles its Zs before it builds the object: a curve
/// through points with Zs and points without has no Z to solve (docs/adr/9407 decision 25).
pub(crate) fn asked(uid: &str, level: f64) -> Stop {
    asking(1, vec![uid.to_owned()], level)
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
        Err(asking(self.count, self.asked.clone(), level))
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
    fn work_gives_a_part_without_zs_the_level_and_the_path_no_longer_mixes() {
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
        assert!(g.mixes_z());
        settle_geometry(&mut g, MixedDimensions::Work, 7.5);
        let EntityGeometry::Polyline { zs, parts, .. } = &g else {
            unreachable!()
        };
        assert_eq!(zs.as_deref(), Some(&[Some(1.0); 3][..]));
        assert_eq!(
            parts.as_ref().and_then(|p| p[0].zs.clone()),
            Some(vec![Some(7.5), Some(7.5)])
        );
        assert!(!g.mixes_z());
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
