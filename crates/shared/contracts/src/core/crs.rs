//! The project's own coordinate system (docs/adr/0168 §1): a definition kept with the project's settings (`customCrs`),
//! a transverse Mercator grid or a local plane laid on one. A definition's datum is one of two fields (`datum`,
//! `customDatum`) and a local system's base an EPSG code or a definition, as the Python SDK's types can say them. The
//! KentOS document writes it (docs/specs/kcad-v2.md §6.4.1).

use serde::{Deserialize, Serialize};

/// One of the registry's datums.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub enum RegistryDatum {
    #[serde(rename = "TUREF")]
    Turef,
    #[serde(rename = "ED50")]
    Ed50,
    #[serde(rename = "WGS84")]
    Wgs84,
}

/// An ellipsoid: its name, semi-major axis (m) and inverse flattening.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Ellipsoid {
    pub name: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub semi_major: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub inverse_flattening: f64,
}

/// A datum the project defines: its name and its ellipsoid.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct CustomDatum {
    pub name: String,
    pub ellipsoid: Ellipsoid,
}

/// A definition's datum, whichever of its two fields holds it: the
/// registry's by name (`datum`) or the project's own (`customDatum`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DatumRef<'a> {
    Registry(RegistryDatum),
    Custom(&'a CustomDatum),
}

/// The datum of a definition's two fields; none unless exactly one is set.
fn datum_ref<'a>(
    datum: Option<RegistryDatum>,
    custom: Option<&'a CustomDatum>,
) -> Option<DatumRef<'a>> {
    match (datum, custom) {
        (Some(d), None) => Some(DatumRef::Registry(d)),
        (None, Some(c)) => Some(DatumRef::Custom(c)),
        _ => None,
    }
}

/// A transverse Mercator grid: its origin's latitude (0 when left out),
/// central meridian, scale and false origin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct TmDefinition {
    /// The registry's datum by name; or
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub datum: Option<RegistryDatum>,
    /// the project's own (exactly one of the two).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_datum: Option<Box<CustomDatum>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub latitude_of_origin: Option<f64>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub central_meridian: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub scale_factor: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub false_easting: f64,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
    pub false_northing: f64,
}

impl TmDefinition {
    /// Its datum; none unless exactly one of the two fields is set.
    pub fn datum(&self) -> Option<DatumRef<'_>> {
        datum_ref(self.datum, self.custom_datum.as_deref())
    }
}

/// A local system's coordinates to its base's: base x = a·x + b·y + c,
/// base y = d·x + e·y + f; a similarity turns counter-clockwise (degrees),
/// scales, then shifts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CrsPlane {
    Similarity {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
        east: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
        north: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
        rotation: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        scale: f64,
    },
    Affine {
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        a: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        b: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
        c: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        d: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
        e: f64,
        #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "m")))]
        f: f64,
    },
}

/// A local system's base: a projected system of the registry by its EPSG
/// code (`srid`), or a transverse Mercator the project defines
/// (`definition`); exactly one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CrsBase {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "epsg")))]
    pub srid: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Box<CrsDefinition>>,
}

/// A local system: its base and the plane transform from it to the base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LocalDefinition {
    pub base: CrsBase,
    pub plane: CrsPlane,
}

/// The kind of system a definition is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum CrsSystem {
    Tm(TmDefinition),
    Local(LocalDefinition),
}

/// A coordinate system the project defines (docs/adr/0168 §1): its name
/// and what it is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct CrsDefinition {
    pub name: String,
    pub system: CrsSystem,
}

// ── What a definition may be (docs/specs/kcad-v2.md §6.4.1) ───────────────────────────────────────────────────────

fn finite(values: &[f64]) -> bool {
    values.iter().all(|v| v.is_finite())
}

fn custom_datum_problem(d: &CustomDatum) -> Option<String> {
    let e = &d.ellipsoid;
    if d.name.trim().is_empty() || e.name.trim().is_empty() {
        return Some("datumun ve elipsoidin adı boş olamaz".into());
    }
    let ok = e.semi_major.is_finite()
        && e.semi_major > 0.0
        && e.inverse_flattening.is_finite()
        && e.inverse_flattening > 1.0;
    if !ok {
        return Some(
            "elipsoidin büyük yarı ekseni 0'dan, ters basıklığı 1'den büyük olmalı".into(),
        );
    }
    None
}

/// What is wrong with a definition's datum, or none: exactly one of its two
/// fields, a datum of the project's by its rules.
fn datum_problem(d: Option<DatumRef<'_>>) -> Option<String> {
    match d {
        None => Some("datum ya kayıttaki bir ad ya projenin datumu olur, yalnız biri".into()),
        Some(DatumRef::Registry(_)) => None,
        Some(DatumRef::Custom(c)) => custom_datum_problem(c),
    }
}

impl TmDefinition {
    fn problem(&self) -> Option<String> {
        let lat0 = self.latitude_of_origin.unwrap_or(0.0);
        if !finite(&[
            lat0,
            self.central_meridian,
            self.scale_factor,
            self.false_easting,
            self.false_northing,
        ]) {
            return Some("izdüşümün değerleri sonlu sayılar olmalı".into());
        }
        if self.scale_factor <= 0.0 {
            return Some("ölçek 0'dan büyük olmalı".into());
        }
        if self.central_meridian.abs() > 180.0 || lat0.abs() > 90.0 {
            return Some(
                "orta meridyen −180° ile 180°, başlangıç enlemi −90° ile 90° arasında olmalı"
                    .into(),
            );
        }
        datum_problem(self.datum())
    }
}

impl CrsPlane {
    /// What is wrong with the plane transform, or none: it must not fold the plane.
    pub fn problem(&self) -> Option<String> {
        match *self {
            CrsPlane::Similarity {
                east,
                north,
                rotation,
                scale,
            } => {
                if !finite(&[east, north, rotation, scale]) || scale <= 0.0 {
                    return Some("benzerliğin değerleri sonlu, ölçeği 0'dan büyük olmalı".into());
                }
                None
            }
            CrsPlane::Affine { a, b, c, d, e, f } => {
                if !finite(&[a, b, c, d, e, f]) || a * e - b * d == 0.0 {
                    return Some(
                        "afinin katsayıları sonlu olmalı, düzlemi katlamamalı (a·e − b·d ≠ 0)"
                            .into(),
                    );
                }
                None
            }
        }
    }
}

impl CrsDefinition {
    /// What is wrong with the definition, or none.
    pub fn problem(&self) -> Option<String> {
        self.problem_as(false)
    }

    /// A local system's base may only be a transverse Mercator.
    fn problem_as(&self, base: bool) -> Option<String> {
        if self.name.trim().is_empty() {
            return Some("tanımın adı boş olamaz".into());
        }
        match &self.system {
            CrsSystem::Tm(t) => t.problem(),
            _ if base => Some("yerel sistemin tabanı bir TM izdüşümü olmalı".into()),
            CrsSystem::Local(l) => match (&l.base.srid, &l.base.definition) {
                (Some(0), None) => Some("yerel sistemin tabanı kayıttaki bir sistem olmalı".into()),
                (Some(_), None) => l.plane.problem(),
                (None, Some(d)) => d.problem_as(true).or_else(|| l.plane.problem()),
                _ => Some(
                    "yerel sistemin tabanı ya bir EPSG kodu ya bir tanımdır, yalnız biri".into(),
                ),
            },
        }
    }
}
