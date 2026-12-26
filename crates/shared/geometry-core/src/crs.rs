//! Where a drawing's point lies on the earth, read from the project's projected coordinate system: its latitude and
//! longitude (the sun's place, docs/adr/8177) and true north there (the north arrow and an IFC file's `TrueNorth`,
//! docs/adr/0721 §3). The system is a transverse Mercator grid (`geodesy`), of any origin, or a local plane laid on
//! one (docs/adr/0168 §1). Coordinates are only read: nothing is moved from one system into another. The reference is
//! PROJ (`scripts/fixtures/tm_cases.py`, fixtures/geodesy/v1/tm-place.json).

use crate::geodesy::{Tm, tm_forward, tm_inverse};
use crate::vec2::Vec2;
use kentos_num::PI;

/// A local plane → its base grid: base x = a·x + b·y + c, base y = d·x + e·y + f.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Plane {
    /// Turned by `rotation` degrees counter-clockwise, scaled, then shifted.
    Similarity {
        east: f64,
        north: f64,
        rotation: f64,
        scale: f64,
    },
    Affine {
        a: f64,
        b: f64,
        c: f64,
        d: f64,
        e: f64,
        f: f64,
    },
}

impl Plane {
    /// The six coefficients [a, b, c, d, e, f].
    pub fn coefficients(&self) -> [f64; 6] {
        match *self {
            Plane::Similarity {
                east,
                north,
                rotation,
                scale,
            } => {
                let th = rotation * (PI / 180.0);
                let (c, s) = (kentos_num::cos(th), kentos_num::sin(th));
                [scale * c, -scale * s, east, scale * s, scale * c, north]
            }
            Plane::Affine { a, b, c, d, e, f } => [a, b, c, d, e, f],
        }
    }

    /// A point of the plane on its base.
    pub fn forward(&self, p: Vec2) -> Vec2 {
        let [a, b, c, d, e, f] = self.coefficients();
        Vec2::new(a * p.x + b * p.y + c, d * p.x + e * p.y + f)
    }

    /// A point of the base on the plane, as PROJ's reverse `affine` step finds it (the inverse matrix first); none
    /// when the transform folds the plane.
    pub fn inverse(&self, p: Vec2) -> Option<Vec2> {
        let [a, b, c, d, e, f] = self.coefficients();
        let det = a * e - b * d;
        if det == 0.0 || !det.is_finite() {
            return None;
        }
        let (ia, ib, id, ie) = (e / det, -b / det, -d / det, a / det);
        let (x, y) = (p.x - c, p.y - f);
        Some(Vec2::new(ia * x + ib * y, id * x + ie * y))
    }
}

/// A projected coordinate system: its grid, the latitude of the grid's origin and the local plane laid on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct System {
    pub tm: Tm,
    /// Degrees; 0 for the registry's zones, whose northings start at the equator.
    pub latitude_of_origin: f64,
    /// The drawing's own plane on the grid; none when the drawing is in the grid's coordinates.
    pub plane: Option<Plane>,
}

impl System {
    /// How far north of the equator the origin's latitude puts the grid (m), without the false northing.
    fn origin_northing(&self) -> Option<f64> {
        if self.latitude_of_origin == 0.0 {
            return Some(0.0);
        }
        let at = tm_forward(&self.tm, self.latitude_of_origin, self.tm.central_meridian)?;
        Some(at.y - self.tm.false_northing)
    }

    /// The latitude and longitude (degrees) of the drawing's point on the system's own datum; none where the grid does
    /// not reach.
    pub fn geographic_of(&self, p: Vec2) -> Option<(f64, f64)> {
        let p = self.plane.map_or(p, |plane| plane.forward(p));
        tm_inverse(&self.tm, p.x, p.y + self.origin_northing()?)
    }

    /// The drawing's point at a latitude and longitude.
    fn point_at(&self, lat: f64, lon: f64) -> Option<Vec2> {
        let p = tm_forward(&self.tm, lat, lon)?;
        let p = Vec2::new(p.x, p.y - self.origin_northing()?);
        match self.plane {
            Some(plane) => plane.inverse(p),
            None => Some(p),
        }
    }

    /// True north at a point of the drawing (docs/adr/0721 §3): the angle, radians counter-clockwise, from the drawing's
    /// up (+y) to the meridian through the point, northwards: the grid's meridian convergence, turned by the local
    /// plane. Read from the meridian's points a ten-thousandth of a degree either side of the point's latitude; none
    /// where the system does not reach the point or within a degree of a pole.
    pub fn true_north(&self, p: Vec2) -> Option<f64> {
        const STEP: f64 = 1e-4;
        let (lat, lon) = self.geographic_of(p)?;
        if lat.abs() > 89.0 {
            return None;
        }
        let (a, b) = (
            self.point_at(lat - STEP, lon)?,
            self.point_at(lat + STEP, lon)?,
        );
        let angle = kentos_num::atan2(a.x - b.x, b.y - a.y);
        angle.is_finite().then_some(angle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_goes_there_and_back() {
        let planes = [
            Plane::Similarity {
                east: 492_345.678,
                north: 4_422_345.678,
                rotation: 12.5,
                scale: 1.000_012,
            },
            Plane::Affine {
                a: 1.000_02,
                b: -0.0003,
                c: 412_345.0,
                d: 0.000_25,
                e: 0.999_98,
                f: 4_512_345.0,
            },
        ];
        for plane in planes {
            let p = Vec2::new(1234.567, -876.543);
            let back = plane.inverse(plane.forward(p)).expect("a plane");
            assert!(
                (back.x - p.x).abs() < 1e-8 && (back.y - p.y).abs() < 1e-8,
                "{back:?}"
            );
        }
        let flat = Plane::Affine {
            a: 1.0,
            b: 2.0,
            c: 0.0,
            d: 2.0,
            e: 4.0,
            f: 0.0,
        };
        assert_eq!(flat.inverse(Vec2::new(1.0, 1.0)), None);
    }
}
