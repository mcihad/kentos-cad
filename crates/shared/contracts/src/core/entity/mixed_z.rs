//! Vertices with Zs and vertices without in one object (docs/adr/9407 §4, §6): the one rule its readers ask. They are
//! a command that would join them (`mixedDimensions`), the drawing check's `missing_z` and Kot ver's Yol boyunca
//! doldur. Only the kinds with Zs in the contract are counted: a point (and a multi-point's parts), a
//! line's two ends, a polyline's and an area's paths (their parts and holes too). The others have none yet (GM-27).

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

    fn mixed(&self) -> bool {
        self.with && self.without
    }
}

impl Entity {
    /// Whether the object has vertices with Zs and vertices without (nothing is allocated).
    pub fn mixes_z(&self) -> bool {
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
            _ => {}
        }
        t.mixed()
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
            _ => {}
        }
        t.mixed()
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
