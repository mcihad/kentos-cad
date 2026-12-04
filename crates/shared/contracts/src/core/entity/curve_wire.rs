//! A spline's and a NURBS curve's points as the contract writes and reads them (docs/adr/9407 decision 18,
//! plan/geometri.md GM-27): `pts`, `ctrl` and `fit` each one list of `{x, y, z?}` by the rule of `coord.rs`, the
//! object's and the edit geometry's (`EntityGeometry::Spline`, `::Nurbs`). In memory they keep their places and their
//! Zs side by side, as a path does (`wire.rs`). A text that must stay as it was writes the Zs beside their places
//! (`zs_beside`): a spline's and the control points' `zs`, the fit points' `fitZs`, read back and turned.

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use super::coord::{CoordsOut, Points};
use super::wire::{Zs, none, not, zs_at};
use super::{EntityBase, SplineEntity, Vec2};
use crate::nurbs::NurbsEntity;

/// The words of the fit points' Zs given beside a curve without fit points.
pub const FIT_ZS_ALONE: &str = "Eğrinin uydurma noktası (fit) yok ama uydurma noktalarının kotları (fitZs) verildi. \
                                fitZs'i kaldırın ya da noktalarını fit ile verin.";

// ── A spline ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// A geometry's spline (`EntityGeometry::Spline`): its fields in their order.
type SplineFields = (Vec<Vec2>, bool, Zs);

#[derive(Deserialize)]
struct SplineBodyIn {
    pts: Points,
    closed: bool,
    #[serde(default)]
    zs: Zs,
}

impl SplineBodyIn {
    fn read(self) -> Result<SplineFields, &'static str> {
        let (pts, zs) = self.pts.with_old(self.zs)?;
        Ok((pts, self.closed, zs))
    }
}

#[derive(Serialize)]
struct SplineBodyOut<'a> {
    pts: CoordsOut<'a>,
    closed: &'a bool,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
}

impl<'a> SplineBodyOut<'a> {
    fn of(pts: &'a [Vec2], closed: &'a bool, zs: &'a Zs) -> SplineBodyOut<'a> {
        let (points, apart) = zs_at(zs);
        SplineBodyOut {
            pts: CoordsOut::of(pts, points),
            closed,
            zs: apart,
        }
    }
}

#[derive(Deserialize)]
struct SplineIn {
    #[serde(flatten)]
    base: EntityBase,
    #[serde(flatten)]
    body: SplineBodyIn,
}

#[derive(Serialize)]
struct SplineOut<'a> {
    #[serde(flatten)]
    base: &'a EntityBase,
    #[serde(flatten)]
    body: SplineBodyOut<'a>,
}

impl<'de> Deserialize<'de> for SplineEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<SplineEntity, D::Error> {
        let SplineIn { base, body } = SplineIn::deserialize(d)?;
        let (pts, closed, zs) = body.read().map_err(de::Error::custom)?;
        Ok(SplineEntity {
            base,
            pts,
            closed,
            zs,
        })
    }
}

impl Serialize for SplineEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        SplineOut {
            base: &self.base,
            body: SplineBodyOut::of(&self.pts, &self.closed, &self.zs),
        }
        .serialize(s)
    }
}

pub(crate) fn spline_in<'de, D: Deserializer<'de>>(d: D) -> Result<SplineFields, D::Error> {
    SplineBodyIn::deserialize(d)?
        .read()
        .map_err(de::Error::custom)
}

pub(crate) fn spline_out<S: Serializer>(
    pts: &[Vec2],
    closed: &bool,
    zs: &Zs,
    s: S,
) -> Result<S::Ok, S::Error> {
    SplineBodyOut::of(pts, closed, zs).serialize(s)
}

// ── A NURBS curve ─────────────────────────────────────────────────────────────────────────────────────────────────

/// A geometry's NURBS curve (`EntityGeometry::Nurbs`): its fields in their order, the object's after its base.
type NurbsFields = (
    u32,
    Vec<Vec2>,
    Vec<f64>,
    Option<Vec<f64>>,
    bool,
    bool,
    Option<Vec<Vec2>>,
    Option<[Option<Vec2>; 2]>,
    Option<f64>,
    Zs,
    Zs,
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NurbsBodyIn {
    degree: u32,
    ctrl: Points,
    knots: Vec<f64>,
    #[serde(default)]
    weights: Option<Vec<f64>>,
    #[serde(default)]
    closed: bool,
    #[serde(default)]
    periodic: bool,
    #[serde(default)]
    fit: Option<Points>,
    #[serde(default)]
    tangents: Option<[Option<Vec2>; 2]>,
    #[serde(default)]
    fit_tolerance: Option<f64>,
    #[serde(default)]
    zs: Zs,
    #[serde(default)]
    fit_zs: Zs,
}

impl NurbsBodyIn {
    fn read(self) -> Result<NurbsFields, &'static str> {
        let (ctrl, zs) = self.ctrl.with_old(self.zs)?;
        let (fit, fit_zs) = match self.fit {
            Some(fit) => {
                let (fit, zs) = fit.with_old(self.fit_zs)?;
                (Some(fit), zs)
            }
            None if self.fit_zs.is_some() => return Err(FIT_ZS_ALONE),
            None => (None, None),
        };
        Ok((
            self.degree,
            ctrl,
            self.knots,
            self.weights,
            self.closed,
            self.periodic,
            fit,
            self.tangents,
            self.fit_tolerance,
            zs,
            fit_zs,
        ))
    }
}

/// A NURBS curve's fields as written, borrowed; its Zs in its points or beside them (`zs_beside`).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NurbsBodyOut<'a> {
    degree: &'a u32,
    ctrl: CoordsOut<'a>,
    knots: &'a [f64],
    #[serde(skip_serializing_if = "none")]
    weights: &'a Option<Vec<f64>>,
    #[serde(skip_serializing_if = "not")]
    closed: &'a bool,
    #[serde(skip_serializing_if = "not")]
    periodic: &'a bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    fit: Option<CoordsOut<'a>>,
    #[serde(skip_serializing_if = "none")]
    tangents: &'a Option<[Option<Vec2>; 2]>,
    #[serde(skip_serializing_if = "none")]
    fit_tolerance: &'a Option<f64>,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
    #[serde(skip_serializing_if = "none")]
    fit_zs: &'a Zs,
}

/// A NURBS curve's fields, borrowed from the object or the geometry.
struct Nurbs<'a> {
    degree: &'a u32,
    ctrl: &'a [Vec2],
    knots: &'a [f64],
    weights: &'a Option<Vec<f64>>,
    closed: &'a bool,
    periodic: &'a bool,
    fit: &'a Option<Vec<Vec2>>,
    tangents: &'a Option<[Option<Vec2>; 2]>,
    fit_tolerance: &'a Option<f64>,
    zs: &'a Zs,
    fit_zs: &'a Zs,
}

impl<'a> Nurbs<'a> {
    fn out(self) -> NurbsBodyOut<'a> {
        let (ctrl_zs, zs) = zs_at(self.zs);
        let (fit_points_zs, fit_zs) = zs_at(self.fit_zs);
        NurbsBodyOut {
            degree: self.degree,
            ctrl: CoordsOut::of(self.ctrl, ctrl_zs),
            knots: self.knots,
            weights: self.weights,
            closed: self.closed,
            periodic: self.periodic,
            fit: self.fit.as_deref().map(|f| CoordsOut::of(f, fit_points_zs)),
            tangents: self.tangents,
            fit_tolerance: self.fit_tolerance,
            zs,
            fit_zs,
        }
    }
}

#[derive(Deserialize)]
struct NurbsIn {
    #[serde(flatten)]
    base: EntityBase,
    #[serde(flatten)]
    body: NurbsBodyIn,
}

#[derive(Serialize)]
struct NurbsOut<'a> {
    #[serde(flatten)]
    base: &'a EntityBase,
    #[serde(flatten)]
    body: NurbsBodyOut<'a>,
}

impl<'de> Deserialize<'de> for NurbsEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<NurbsEntity, D::Error> {
        let NurbsIn { base, body } = NurbsIn::deserialize(d)?;
        let (
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            fit,
            tangents,
            fit_tolerance,
            zs,
            fit_zs,
        ) = body.read().map_err(de::Error::custom)?;
        Ok(NurbsEntity {
            base,
            degree,
            ctrl,
            knots,
            weights,
            closed,
            periodic,
            fit,
            tangents,
            fit_tolerance,
            zs,
            fit_zs,
        })
    }
}

impl Serialize for NurbsEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        NurbsOut {
            base: &self.base,
            body: Nurbs {
                degree: &self.degree,
                ctrl: &self.ctrl,
                knots: &self.knots,
                weights: &self.weights,
                closed: &self.closed,
                periodic: &self.periodic,
                fit: &self.fit,
                tangents: &self.tangents,
                fit_tolerance: &self.fit_tolerance,
                zs: &self.zs,
                fit_zs: &self.fit_zs,
            }
            .out(),
        }
        .serialize(s)
    }
}

pub(crate) fn nurbs_in<'de, D: Deserializer<'de>>(d: D) -> Result<NurbsFields, D::Error> {
    NurbsBodyIn::deserialize(d)?
        .read()
        .map_err(de::Error::custom)
}

// serde gives a variant's writer each of its fields.
#[allow(clippy::too_many_arguments)]
pub(crate) fn nurbs_out<S: Serializer>(
    degree: &u32,
    ctrl: &[Vec2],
    knots: &[f64],
    weights: &Option<Vec<f64>>,
    closed: &bool,
    periodic: &bool,
    fit: &Option<Vec<Vec2>>,
    tangents: &Option<[Option<Vec2>; 2]>,
    fit_tolerance: &Option<f64>,
    zs: &Zs,
    fit_zs: &Zs,
    s: S,
) -> Result<S::Ok, S::Error> {
    Nurbs {
        degree,
        ctrl,
        knots,
        weights,
        closed,
        periodic,
        fit,
        tangents,
        fit_tolerance,
        zs,
        fit_zs,
    }
    .out()
    .serialize(s)
}
