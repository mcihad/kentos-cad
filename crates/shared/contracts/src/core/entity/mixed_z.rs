//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, §6): the one rule its readers ask. They are
//! a command that would join them (`mixedDimensions`), the drawing check's `missing_z` and Kot ver's Yol boyunca
//! doldur. The kinds whose points carry Zs are counted: a point (and a multi-point's parts), a line's two ends, a
//! polyline's and an area's paths (their parts and holes too), a spline's points and a NURBS curve's control points, its
//! fit points too when they have Zs (they are kept with it, the control points are the source). A kind in a plane has
//! one Z and never mixes (docs/adr/9407 decision 18); its Z is read and written here too (`plane_z`).

use super::{AreaPart, Entity, PointPart, RingGeometry, Vec2};
use crate::EntityGeometry;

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

    /// A NURBS curve's `n` control points, and its fit points when they have Zs: fit points without are no vertices
    /// without, they are kept with the curve, not its source.
    fn curve(
        &mut self,
        zs: &Option<Vec<Option<f64>>>,
        n: usize,
        fit_zs: &Option<Vec<Option<f64>>>,
    ) {
        self.path(zs, n);
        for z in fit_zs.iter().flatten() {
            self.one(*z);
        }
    }

    fn mixed(&self) -> bool {
        self.with && self.without
    }
}

impl Entity {
    /// Whether the object has vertices with Zs and vertices without (nothing is allocated).
    pub fn mixes_z(&self) -> bool {
        self.tally().mixed()
    }

    /// Whether the object has a Z (nothing is allocated): a vertex's of its points, paths and curves as
    /// [`Entity::mixes_z`] counts them, a kind in a plane's ([`Entity::plane_z`]) or a dimension's points'
    /// (docs/adr/0142, 0143, 9407 decisions 18, 21 and 27). The one answer of the readers that ask whether an object
    /// has elevations (an import's count, a block's plane, a processing tool's note; decision 53).
    pub fn has_z(&self) -> bool {
        match self {
            Entity::Dimension(d) => d.za.is_some() || d.zb.is_some(),
            _ => self.tally().with || self.plane_z().is_some(),
        }
    }

    fn tally(&self) -> Tally {
        let mut t = Tally::default();
        match self {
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
            Entity::Spline(s) => t.path(&s.zs, s.pts.len()),
            Entity::Nurbs(n) => t.curve(&n.zs, n.ctrl.len(), &n.fit_zs),
            _ => {}
        }
        t
    }

    /// The object's vertices without a Z, in its paths' order (the drawing check's `missing_z`, docs/adr/9407
    /// decision 14): a point, then its other points; a line's two ends; a path, its holes, then each part's path and
    /// holes.
    pub fn without_z(&self) -> Vec<Vec2> {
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
        match self {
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
            Entity::Spline(s) => run(&mut out, &s.pts, &s.zs),
            // The control points, then the fit points when they have Zs.
            Entity::Nurbs(n) => {
                run(&mut out, &n.ctrl, &n.zs);
                if let (Some(fit), Some(_)) = (&n.fit, &n.fit_zs) {
                    run(&mut out, fit, &n.fit_zs);
                }
            }
            _ => {}
        }
        out
    }
}

impl EntityGeometry {
    /// Whether a geometry to be written has vertices with Zs and vertices without (nothing is allocated).
    pub fn mixes_z(&self) -> bool {
        let mut t = Tally::default();
        match self {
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
            EntityGeometry::Spline { pts, zs, .. } => t.path(zs, pts.len()),
            EntityGeometry::Nurbs {
                ctrl, zs, fit_zs, ..
            } => t.curve(zs, ctrl.len(), fit_zs),
            _ => {}
        }
        t.mixed()
    }
}

/// What is wrong with a list of points' Zs (docs/adr/9407 decision 18): not one for each of its `points` points
/// (`what` names them: “nokta”, “denetim noktası”), or one not a finite number; none: it holds.
pub fn zs_problem(zs: Option<&[Option<f64>]>, points: usize, what: &str) -> Option<String> {
    let zs = zs?;
    if zs.len() != points {
        return Some(format!(
            "{points} {what} için {} kot verildi; her noktaya bir kot verin, kotsuz noktaya null.",
            zs.len()
        ));
    }
    zs.iter()
        .flatten()
        .any(|z| !z.is_finite())
        .then(|| "Kotlar sonlu sayı olmalı.".into())
}

// ── A kind in a plane (docs/adr/9407 decision 18) ──

impl Entity {
    /// Whether its kind lies in one level plane: a circle, an arc, an ellipse, a text, a hatch, a block placing, a
    /// leader, a table or an image (docs/adr/9407 decision 18), with a Z or without.
    pub fn in_a_plane(&self) -> bool {
        matches!(
            self,
            Entity::Circle(_)
                | Entity::Arc(_)
                | Entity::Ellipse(_)
                | Entity::Text(_)
                | Entity::Hatch(_)
                | Entity::Insert(_)
                | Entity::Leader(_)
                | Entity::Table(_)
                | Entity::Image(_)
        )
    }

    /// Its plane's Z: a circle's, an arc's, an ellipse's, a text's, a hatch's, a block placing's, a leader's, a
    /// table's or an image's (docs/adr/9407 decision 18); none for an XY one and for the other kinds.
    pub fn plane_z(&self) -> Option<f64> {
        match self {
            Entity::Circle(e) => e.z,
            Entity::Arc(e) => e.z,
            Entity::Ellipse(e) => e.z,
            Entity::Text(e) => e.z,
            Entity::Hatch(e) => e.z,
            Entity::Insert(e) => e.z,
            Entity::Leader(e) => e.z,
            Entity::Table(e) => e.z,
            Entity::Image(e) => e.image.z,
            _ => None,
        }
    }

    /// Its plane's Z to write: the kinds of [`Entity::plane_z`]; none for the other kinds.
    pub fn plane_z_mut(&mut self) -> Option<&mut Option<f64>> {
        match self {
            Entity::Circle(e) => Some(&mut e.z),
            Entity::Arc(e) => Some(&mut e.z),
            Entity::Ellipse(e) => Some(&mut e.z),
            Entity::Text(e) => Some(&mut e.z),
            Entity::Hatch(e) => Some(&mut e.z),
            Entity::Insert(e) => Some(&mut e.z),
            Entity::Leader(e) => Some(&mut e.z),
            Entity::Table(e) => Some(&mut e.z),
            Entity::Image(e) => Some(&mut e.image.z),
            _ => None,
        }
    }
}

impl EntityGeometry {
    /// Its plane's Z, a kind in a plane's as [`Entity::plane_z`]; none for the other kinds.
    pub fn plane_z(&self) -> Option<f64> {
        match self {
            EntityGeometry::Circle { z, .. }
            | EntityGeometry::Arc { z, .. }
            | EntityGeometry::Ellipse { z, .. }
            | EntityGeometry::Text { z, .. }
            | EntityGeometry::Hatch { z, .. }
            | EntityGeometry::Insert { z, .. }
            | EntityGeometry::Leader { z, .. }
            | EntityGeometry::Table { z, .. } => *z,
            EntityGeometry::Image(image) => image.z,
            _ => None,
        }
    }

    /// Its plane's Z to write, a kind in a plane's as [`Entity::plane_z_mut`]; none for the other kinds.
    pub fn plane_z_mut(&mut self) -> Option<&mut Option<f64>> {
        match self {
            EntityGeometry::Circle { z, .. }
            | EntityGeometry::Arc { z, .. }
            | EntityGeometry::Ellipse { z, .. }
            | EntityGeometry::Text { z, .. }
            | EntityGeometry::Hatch { z, .. }
            | EntityGeometry::Insert { z, .. }
            | EntityGeometry::Leader { z, .. }
            | EntityGeometry::Table { z, .. } => Some(z),
            EntityGeometry::Image(image) => Some(&mut image.z),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(!polyline(None).mixes_z());
        assert!(!polyline(Some(vec![Some(1.0); 3])).mixes_z());
        assert!(!polyline(Some(vec![None; 3])).mixes_z());
        assert!(polyline(Some(vec![Some(1.0), None, Some(3.0)])).mixes_z());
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
        assert!(g.mixes_z());
    }
}
