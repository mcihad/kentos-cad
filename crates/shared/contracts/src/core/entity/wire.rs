//! The objects whose points carry Zs as the contract writes and reads them (docs/adr/9407 §5 and decision 16,
//! plan/geometri.md GM-26): a point, a line, a path (a polyline's or an area's) with its holes and parts, a dimension,
//! and a geometry's point, line, polyline, polygon and dimension (`EntityGeometry`). In memory they keep their places
//! and their Zs side by side; here the Zs are written into the points and read out of them by the rule of `coord.rs`,
//! the old fields read and turned.
//!
//! An object is read into its `…In` (serde's derive, the old fields beside the new ones) and turned; it is written
//! through its `…Out`, which borrows its fields, so nothing is copied to write it. The schema and the TypeScript type
//! are the in-memory type's, whose fields say the wire's form (`Coord`) and leave the Zs out.
//!
//! A text that must stay as it was is written with the Zs beside their places, as before (`zs_beside`): the canonical
//! text a v1 drawing's ids come from and the digests a project keeps.

use std::cell::Cell;

use serde::de::{self, Deserializer};
use serde::ser::Serializer;
use serde::{Deserialize, Serialize};

use super::coord::{self, Coord, CoordsOut, Points};
use super::{
    AreaPart, DimensionEntity, DimensionStyle, EntityBase, LineEntity, PathEntity, PointEntity,
    PointPart, RingGeometry, Vec2,
};
use crate::{
    Annotative, ArchInfo, DimensionBreak, DimensionLevel, DimensionLook, DimensionRefs, TextShift,
};

pub(super) fn none<T>(v: &&Option<T>) -> bool {
    v.is_none()
}

fn empty<T>(v: &&[T]) -> bool {
    v.is_empty()
}

pub(super) fn not(v: &&bool) -> bool {
    !**v
}

pub(super) type Zs = Option<Vec<Option<f64>>>;

thread_local! {
    /// Whether the Zs are written beside their places (`zs_beside`).
    static BESIDE: Cell<bool> = const { Cell::new(false) };
}

/// Runs `write` with the Zs written beside their places, as the contract wrote them before they were in the points
/// (docs/adr/9407 decision 16): a point's `z` and a multi-point's other points' `z`, a line's and a dimension's `za`
/// and `zb`, a path's, a hole's and a part's `zs`, a geometry's line's `zs`; no point with a `z`. For a text that must
/// stay as it was written: the canonical text a v1 drawing's ids come from (docs/adr/0014) and the digests a project
/// keeps (a bound layer's, a topology finding's). Only what `write` writes on this thread is written so.
pub fn zs_beside<T>(write: impl FnOnce() -> T) -> T {
    struct Again(bool);
    impl Drop for Again {
        fn drop(&mut self) {
            BESIDE.with(|b| b.set(self.0));
        }
    }
    let _again = Again(BESIDE.with(|b| b.replace(true)));
    write()
}

fn beside() -> bool {
    BESIDE.with(Cell::get)
}

/// A list's Zs where they are written: in its points, or beside them.
pub(super) fn zs_at(zs: &Zs) -> (&Zs, &Zs) {
    if beside() { (NO_ZS, zs) } else { (zs, NO_ZS) }
}

/// Two ends and their Zs where they are written: in the points, or beside them.
fn ends_at(
    a: Vec2,
    b: Vec2,
    za: Option<f64>,
    zb: Option<f64>,
) -> (Coord, Coord, Option<f64>, Option<f64>) {
    if beside() {
        return (Coord::at(a, None), Coord::at(b, None), za, zb);
    }
    let (a, b) = coord::ends_out(a, b, za, zb);
    (a, b, None, None)
}

// ── A hole and a part ─────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct RingIn {
    pts: Points,
    #[serde(default)]
    bulges: Option<Vec<f64>>,
    #[serde(default)]
    zs: Zs,
}

#[derive(Serialize)]
struct RingOut<'a> {
    pts: CoordsOut<'a>,
    #[serde(skip_serializing_if = "none")]
    bulges: &'a Option<Vec<f64>>,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
}

impl<'de> Deserialize<'de> for RingGeometry {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<RingGeometry, D::Error> {
        let r = RingIn::deserialize(d)?;
        let (pts, zs) = r.pts.with_old(r.zs).map_err(de::Error::custom)?;
        Ok(RingGeometry {
            pts,
            bulges: r.bulges,
            zs,
        })
    }
}

/// A command's holes read as their points say (docs/adr/9407 decision 52): a list some of whose points have a `z` and
/// some none is kept, the missing ones null, so the command refuses it with its own words and the corner's path
/// (`holes[0].pts[2].z`) rather than as input it cannot read. The old `zs` beside points with a `z` is still
/// [`coord::TWICE`].
pub(crate) fn holes_as_given<'de, D: Deserializer<'de>>(
    d: D,
) -> Result<Option<Vec<RingGeometry>>, D::Error> {
    #[derive(Deserialize)]
    struct Given {
        pts: Vec<Coord>,
        #[serde(default)]
        bulges: Option<Vec<f64>>,
        #[serde(default)]
        zs: Zs,
    }
    let holes: Option<Vec<Given>> = Option::deserialize(d)?;
    holes
        .map(|list| {
            list.into_iter()
                .map(|h| {
                    let any = h.pts.iter().any(|c| c.z.is_some());
                    if any && h.zs.is_some() {
                        return Err(de::Error::custom(coord::TWICE));
                    }
                    let zs = if any {
                        Some(h.pts.iter().map(|c| c.z.flatten()).collect())
                    } else {
                        h.zs
                    };
                    Ok(RingGeometry {
                        pts: h.pts.iter().map(Coord::place).collect(),
                        bulges: h.bulges,
                        zs,
                    })
                })
                .collect()
        })
        .transpose()
}

impl Serialize for RingGeometry {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (points, apart) = zs_at(&self.zs);
        RingOut {
            pts: CoordsOut::of(&self.pts, points),
            bulges: &self.bulges,
            zs: apart,
        }
        .serialize(s)
    }
}

#[derive(Deserialize)]
struct AreaPartIn {
    pts: Points,
    #[serde(default)]
    bulges: Option<Vec<f64>>,
    #[serde(default)]
    holes: Option<Vec<RingGeometry>>,
    #[serde(default)]
    zs: Zs,
    #[serde(default)]
    ms: Zs,
}

#[derive(Serialize)]
struct AreaPartOut<'a> {
    pts: CoordsOut<'a>,
    #[serde(skip_serializing_if = "none")]
    bulges: &'a Option<Vec<f64>>,
    #[serde(skip_serializing_if = "none")]
    holes: &'a Option<Vec<RingGeometry>>,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
    #[serde(skip_serializing_if = "none")]
    ms: &'a Zs,
}

impl<'de> Deserialize<'de> for AreaPart {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<AreaPart, D::Error> {
        let p = AreaPartIn::deserialize(d)?;
        let (pts, zs) = p.pts.with_old(p.zs).map_err(de::Error::custom)?;
        Ok(AreaPart {
            pts,
            bulges: p.bulges,
            holes: p.holes,
            zs,
            ms: p.ms,
        })
    }
}

impl Serialize for AreaPart {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (points, apart) = zs_at(&self.zs);
        AreaPartOut {
            pts: CoordsOut::of(&self.pts, points),
            bulges: &self.bulges,
            holes: &self.holes,
            zs: apart,
            ms: &self.ms,
        }
        .serialize(s)
    }
}

// ── A path: a polyline's or an area's own fields, the object's and the geometry's ─────────────────────────────────

#[derive(Deserialize)]
struct PathBodyIn {
    pts: Points,
    #[serde(default)]
    bulges: Option<Vec<f64>>,
    #[serde(default)]
    holes: Option<Vec<RingGeometry>>,
    #[serde(default)]
    zs: Zs,
    #[serde(default)]
    ms: Zs,
    #[serde(default)]
    parts: Option<Vec<AreaPart>>,
    #[serde(default)]
    closed: bool,
    #[serde(default)]
    widths: Option<Vec<[f64; 2]>>,
}

#[derive(Serialize)]
struct PathBodyOut<'a> {
    pts: CoordsOut<'a>,
    #[serde(skip_serializing_if = "none")]
    bulges: &'a Option<Vec<f64>>,
    #[serde(skip_serializing_if = "none")]
    holes: &'a Option<Vec<RingGeometry>>,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
    #[serde(skip_serializing_if = "none")]
    ms: &'a Zs,
    #[serde(skip_serializing_if = "none")]
    parts: &'a Option<Vec<AreaPart>>,
    #[serde(skip_serializing_if = "not")]
    closed: &'a bool,
    #[serde(skip_serializing_if = "none")]
    widths: &'a Option<Vec<[f64; 2]>>,
}

/// What a path leaves out: a polyline's holes, an area's measures, closing and widths.
const NO_HOLES: &Option<Vec<RingGeometry>> = &None;
const NO_ZS: &Zs = &None;
const NO_WIDTHS: &Option<Vec<[f64; 2]>> = &None;
const OPEN: &bool = &false;

#[derive(Deserialize)]
struct PathIn {
    #[serde(rename = "spaceSeparator", default)]
    space_separator: Option<Box<ArchInfo>>,
    #[serde(flatten)]
    base: EntityBase,
    #[serde(flatten)]
    body: PathBodyIn,
}

#[derive(Serialize)]
struct PathOut<'a> {
    #[serde(rename = "spaceSeparator", skip_serializing_if = "none")]
    space_separator: &'a Option<Box<ArchInfo>>,
    #[serde(flatten)]
    base: &'a EntityBase,
    #[serde(flatten)]
    body: PathBodyOut<'a>,
}

impl<'de> Deserialize<'de> for PathEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<PathEntity, D::Error> {
        let PathIn {
            space_separator,
            base,
            body,
        } = PathIn::deserialize(d)?;
        let (pts, zs) = body.pts.with_old(body.zs).map_err(de::Error::custom)?;
        Ok(PathEntity {
            space_separator,
            base,
            pts,
            bulges: body.bulges,
            holes: body.holes,
            zs,
            ms: body.ms,
            parts: body.parts,
            closed: body.closed,
            widths: body.widths,
        })
    }
}

impl Serialize for PathEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (points, apart) = zs_at(&self.zs);
        PathOut {
            space_separator: &self.space_separator,
            base: &self.base,
            body: PathBodyOut {
                pts: CoordsOut::of(&self.pts, points),
                bulges: &self.bulges,
                holes: &self.holes,
                zs: apart,
                ms: &self.ms,
                parts: &self.parts,
                closed: &self.closed,
                widths: &self.widths,
            },
        }
        .serialize(s)
    }
}

/// A geometry's polyline (`EntityGeometry::Polyline`): its fields in their order.
type PolylineFields = (
    Vec<Vec2>,
    Option<Vec<f64>>,
    Zs,
    Zs,
    Option<Vec<AreaPart>>,
    bool,
    Option<Vec<[f64; 2]>>,
);

pub(crate) fn polyline_in<'de, D: Deserializer<'de>>(d: D) -> Result<PolylineFields, D::Error> {
    let b = PathBodyIn::deserialize(d)?;
    let (pts, zs) = b.pts.with_old(b.zs).map_err(de::Error::custom)?;
    Ok((pts, b.bulges, zs, b.ms, b.parts, b.closed, b.widths))
}

// serde gives a variant's writer each of its fields.
#[allow(clippy::too_many_arguments)]
pub(crate) fn polyline_out<S: Serializer>(
    pts: &[Vec2],
    bulges: &Option<Vec<f64>>,
    zs: &Zs,
    ms: &Zs,
    parts: &Option<Vec<AreaPart>>,
    closed: &bool,
    widths: &Option<Vec<[f64; 2]>>,
    s: S,
) -> Result<S::Ok, S::Error> {
    let (points, apart) = zs_at(zs);
    PathBodyOut {
        pts: CoordsOut::of(pts, points),
        bulges,
        holes: NO_HOLES,
        zs: apart,
        ms,
        parts,
        closed,
        widths,
    }
    .serialize(s)
}

/// A geometry's area (`EntityGeometry::Polygon`): its fields in their order.
type PolygonFields = (
    Vec<Vec2>,
    Option<Vec<f64>>,
    Option<Vec<RingGeometry>>,
    Zs,
    Option<Vec<AreaPart>>,
);

pub(crate) fn polygon_in<'de, D: Deserializer<'de>>(d: D) -> Result<PolygonFields, D::Error> {
    let b = PathBodyIn::deserialize(d)?;
    let (pts, zs) = b.pts.with_old(b.zs).map_err(de::Error::custom)?;
    Ok((pts, b.bulges, b.holes, zs, b.parts))
}

pub(crate) fn polygon_out<S: Serializer>(
    pts: &[Vec2],
    bulges: &Option<Vec<f64>>,
    holes: &Option<Vec<RingGeometry>>,
    zs: &Zs,
    parts: &Option<Vec<AreaPart>>,
    s: S,
) -> Result<S::Ok, S::Error> {
    let (points, apart) = zs_at(zs);
    PathBodyOut {
        pts: CoordsOut::of(pts, points),
        bulges,
        holes,
        zs: apart,
        ms: NO_ZS,
        parts,
        closed: OPEN,
        widths: NO_WIDTHS,
    }
    .serialize(s)
}

// ── A point: its place and a multi-point's other points, one list ────────────────────────────────────────────────

#[derive(Deserialize)]
struct PartIn {
    p: Coord,
    #[serde(default)]
    z: Option<f64>,
}

#[derive(Serialize)]
struct PartOut {
    p: Coord,
    #[serde(skip_serializing_if = "Option::is_none")]
    z: Option<f64>,
}

#[derive(Deserialize)]
struct PointBodyIn {
    p: Coord,
    #[serde(default)]
    z: Option<f64>,
    #[serde(default)]
    parts: Option<Vec<PartIn>>,
}

type PointFields = (Vec2, Option<f64>, Option<Vec<PointPart>>);

impl PointBodyIn {
    fn read(self) -> Result<PointFields, &'static str> {
        let Some(parts) = self.parts else {
            return Ok((self.p.place(), coord::one(&self.p, self.z)?, None));
        };
        let coords: Vec<Coord> = std::iter::once(self.p)
            .chain(parts.iter().map(|q| q.p))
            .collect();
        let old: Vec<Option<f64>> = std::iter::once(self.z)
            .chain(parts.iter().map(|q| q.z))
            .collect();
        let zs = coord::points_in(&coords, &old)?;
        let parts = parts
            .iter()
            .zip(&zs[1..])
            .map(|(q, z)| PointPart {
                p: q.p.place(),
                z: *z,
            })
            .collect();
        Ok((self.p.place(), zs[0], Some(parts)))
    }
}

#[derive(Serialize)]
struct PointBodyOut {
    p: Coord,
    #[serde(skip_serializing_if = "Option::is_none")]
    z: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parts: Option<Vec<PartOut>>,
}

impl PointBodyOut {
    fn of(p: &Vec2, z: &Option<f64>, parts: &Option<Vec<PointPart>>) -> PointBodyOut {
        let apart = beside();
        let with = !apart && (z.is_some() || parts.iter().flatten().any(|q| q.z.is_some()));
        let at = |p: Vec2, z: Option<f64>| PartOut {
            p: Coord::at(p, with.then_some(z)),
            z: z.filter(|_| apart),
        };
        let PartOut { p, z } = at(*p, *z);
        PointBodyOut {
            p,
            z,
            parts: parts
                .as_ref()
                .map(|ps| ps.iter().map(|q| at(q.p, q.z)).collect()),
        }
    }
}

#[derive(Deserialize)]
struct PointIn {
    #[serde(flatten)]
    base: EntityBase,
    #[serde(flatten)]
    body: PointBodyIn,
}

#[derive(Serialize)]
struct PointOut<'a> {
    #[serde(flatten)]
    base: &'a EntityBase,
    #[serde(flatten)]
    body: PointBodyOut,
}

impl<'de> Deserialize<'de> for PointEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<PointEntity, D::Error> {
        let PointIn { base, body } = PointIn::deserialize(d)?;
        let (p, z, parts) = body.read().map_err(de::Error::custom)?;
        Ok(PointEntity { base, p, z, parts })
    }
}

impl Serialize for PointEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        PointOut {
            base: &self.base,
            body: PointBodyOut::of(&self.p, &self.z, &self.parts),
        }
        .serialize(s)
    }
}

/// A multi-point's point alone, its own list: `z` when it has one.
impl<'de> Deserialize<'de> for PointPart {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<PointPart, D::Error> {
        let q = PartIn::deserialize(d)?;
        Ok(PointPart {
            p: q.p.place(),
            z: coord::one(&q.p, q.z).map_err(de::Error::custom)?,
        })
    }
}

impl Serialize for PointPart {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let apart = beside();
        PartOut {
            p: Coord::at(self.p, self.z.filter(|_| !apart).map(Some)),
            z: self.z.filter(|_| apart),
        }
        .serialize(s)
    }
}

pub(crate) fn point_in<'de, D: Deserializer<'de>>(d: D) -> Result<PointFields, D::Error> {
    PointBodyIn::deserialize(d)?
        .read()
        .map_err(de::Error::custom)
}

pub(crate) fn point_out<S: Serializer>(
    p: &Vec2,
    z: &Option<f64>,
    parts: &Option<Vec<PointPart>>,
    s: S,
) -> Result<S::Ok, S::Error> {
    PointBodyOut::of(p, z, parts).serialize(s)
}

// ── A line ───────────────────────────────────────────────────────────────────────────────────────────────────────

#[derive(Deserialize)]
struct LineIn {
    #[serde(flatten)]
    base: EntityBase,
    a: Coord,
    b: Coord,
    #[serde(default)]
    za: Option<f64>,
    #[serde(default)]
    zb: Option<f64>,
    #[serde(default)]
    ma: Option<f64>,
    #[serde(default)]
    mb: Option<f64>,
}

#[derive(Serialize)]
struct LineOut<'a> {
    #[serde(flatten)]
    base: &'a EntityBase,
    a: Coord,
    b: Coord,
    #[serde(skip_serializing_if = "Option::is_none")]
    za: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zb: Option<f64>,
    #[serde(skip_serializing_if = "none")]
    ma: &'a Option<f64>,
    #[serde(skip_serializing_if = "none")]
    mb: &'a Option<f64>,
}

impl<'de> Deserialize<'de> for LineEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<LineEntity, D::Error> {
        let l = LineIn::deserialize(d)?;
        let (za, zb) = coord::ends_with_old(&l.a, &l.b, l.za, l.zb).map_err(de::Error::custom)?;
        Ok(LineEntity {
            base: l.base,
            a: l.a.place(),
            b: l.b.place(),
            za,
            zb,
            ma: l.ma,
            mb: l.mb,
        })
    }
}

impl Serialize for LineEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (a, b, za, zb) = ends_at(self.a, self.b, self.za, self.zb);
        LineOut {
            base: &self.base,
            a,
            b,
            za,
            zb,
            ma: &self.ma,
            mb: &self.mb,
        }
        .serialize(s)
    }
}

/// A geometry's line (`EntityGeometry::Line`): its ends' Zs are its two `zs` (null one without), absent when none is
/// given, so an edit keeps each end's (docs/adr/9407 decision 11).
#[derive(Deserialize)]
struct GeometryLineIn {
    a: Coord,
    b: Coord,
    #[serde(default)]
    zs: Zs,
    #[serde(default)]
    ms: Zs,
}

#[derive(Serialize)]
struct GeometryLineOut<'a> {
    a: Coord,
    b: Coord,
    #[serde(skip_serializing_if = "none")]
    zs: &'a Zs,
    #[serde(skip_serializing_if = "none")]
    ms: &'a Zs,
}

type LineFields = (Vec2, Vec2, Zs, Zs);

pub(crate) fn line_in<'de, D: Deserializer<'de>>(d: D) -> Result<LineFields, D::Error> {
    let l = GeometryLineIn::deserialize(d)?;
    let zs = match (coord::ends_in(&l.a, &l.b).map_err(de::Error::custom)?, l.zs) {
        (Some(_), Some(_)) => return Err(de::Error::custom(coord::TWICE)),
        (Some([za, zb]), None) => Some(vec![za, zb]),
        (None, old) => old,
    };
    Ok((l.a.place(), l.b.place(), zs, l.ms))
}

pub(crate) fn line_out<S: Serializer>(
    a: &Vec2,
    b: &Vec2,
    zs: &Zs,
    ms: &Zs,
    s: S,
) -> Result<S::Ok, S::Error> {
    if beside() {
        return GeometryLineOut {
            a: Coord::at(*a, None),
            b: Coord::at(*b, None),
            zs,
            ms,
        }
        .serialize(s);
    }
    // Zs that are not two are no line's (docs/adr/9407 decision 6): written without.
    let two = zs.as_deref().filter(|z| z.len() == 2);
    GeometryLineOut {
        a: Coord::at(*a, two.map(|z| z[0])),
        b: Coord::at(*b, two.map(|z| z[1])),
        zs: NO_ZS,
        ms,
    }
    .serialize(s)
}

// ── A dimension: its own fields, the object's and the geometry's ─────────────────────────────────────────────────

#[derive(Deserialize)]
struct DimensionBodyIn {
    a: Coord,
    b: Coord,
    offset: f64,
    height: f64,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    style: Option<DimensionStyle>,
    #[serde(default)]
    angle: Option<f64>,
    #[serde(default)]
    c: Option<Vec2>,
    #[serde(default)]
    mask: bool,
    #[serde(default)]
    za: Option<f64>,
    #[serde(default)]
    zb: Option<f64>,
    #[serde(default)]
    refs: Option<Box<DimensionRefs>>,
    #[serde(default, rename = "textShift")]
    text_shift: Option<TextShift>,
    #[serde(default)]
    breaks: Vec<DimensionBreak>,
    #[serde(flatten)]
    look: DimensionLook,
    #[serde(default)]
    annotative: Option<Box<Annotative>>,
    #[serde(default)]
    level: Option<Box<DimensionLevel>>,
}

/// A dimension's own fields in their order, as `EntityGeometry::Dimension` holds them.
type DimensionFields = (
    Vec2,
    Vec2,
    f64,
    f64,
    Option<String>,
    Option<DimensionStyle>,
    Option<f64>,
    Option<Vec2>,
    bool,
    Option<f64>,
    Option<f64>,
    Option<Box<DimensionRefs>>,
    Option<TextShift>,
    Vec<DimensionBreak>,
    DimensionLook,
    Option<Box<Annotative>>,
    Option<Box<DimensionLevel>>,
);

impl DimensionBodyIn {
    fn read(self) -> Result<DimensionFields, &'static str> {
        let (za, zb) = coord::ends_with_old(&self.a, &self.b, self.za, self.zb)?;
        Ok((
            self.a.place(),
            self.b.place(),
            self.offset,
            self.height,
            self.text,
            self.style,
            self.angle,
            self.c,
            self.mask,
            za,
            zb,
            self.refs,
            self.text_shift,
            self.breaks,
            self.look,
            self.annotative,
            self.level,
        ))
    }
}

#[derive(Serialize)]
struct DimensionBodyOut<'a> {
    a: Coord,
    b: Coord,
    offset: &'a f64,
    height: &'a f64,
    #[serde(skip_serializing_if = "none")]
    text: &'a Option<String>,
    #[serde(skip_serializing_if = "none")]
    style: &'a Option<DimensionStyle>,
    #[serde(skip_serializing_if = "none")]
    angle: &'a Option<f64>,
    #[serde(skip_serializing_if = "none")]
    c: &'a Option<Vec2>,
    #[serde(skip_serializing_if = "not")]
    mask: &'a bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    za: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    zb: Option<f64>,
    #[serde(skip_serializing_if = "none")]
    refs: &'a Option<Box<DimensionRefs>>,
    #[serde(rename = "textShift", skip_serializing_if = "none")]
    text_shift: &'a Option<TextShift>,
    #[serde(skip_serializing_if = "empty")]
    breaks: &'a [DimensionBreak],
    #[serde(flatten)]
    look: &'a DimensionLook,
    #[serde(skip_serializing_if = "none")]
    annotative: &'a Option<Box<Annotative>>,
    #[serde(skip_serializing_if = "none")]
    level: &'a Option<Box<DimensionLevel>>,
}

#[derive(Deserialize)]
struct DimensionIn {
    #[serde(flatten)]
    base: EntityBase,
    #[serde(flatten)]
    body: DimensionBodyIn,
}

#[derive(Serialize)]
struct DimensionOut<'a> {
    #[serde(flatten)]
    base: &'a EntityBase,
    #[serde(flatten)]
    body: DimensionBodyOut<'a>,
}

impl<'de> Deserialize<'de> for DimensionEntity {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<DimensionEntity, D::Error> {
        let DimensionIn { base, body } = DimensionIn::deserialize(d)?;
        let (
            a,
            b,
            offset,
            height,
            text,
            style,
            angle,
            c,
            mask,
            za,
            zb,
            refs,
            text_shift,
            breaks,
            look,
            annotative,
            level,
        ) = body.read().map_err(de::Error::custom)?;
        Ok(DimensionEntity {
            base,
            a,
            b,
            offset,
            height,
            text,
            style,
            angle,
            c,
            mask,
            za,
            zb,
            refs,
            text_shift,
            breaks,
            look,
            annotative,
            level,
        })
    }
}

impl Serialize for DimensionEntity {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let (a, b, za, zb) = ends_at(self.a, self.b, self.za, self.zb);
        DimensionOut {
            base: &self.base,
            body: DimensionBodyOut {
                a,
                b,
                offset: &self.offset,
                height: &self.height,
                text: &self.text,
                style: &self.style,
                angle: &self.angle,
                c: &self.c,
                mask: &self.mask,
                za,
                zb,
                refs: &self.refs,
                text_shift: &self.text_shift,
                breaks: &self.breaks,
                look: &self.look,
                annotative: &self.annotative,
                level: &self.level,
            },
        }
        .serialize(s)
    }
}

pub(crate) fn dimension_in<'de, D: Deserializer<'de>>(d: D) -> Result<DimensionFields, D::Error> {
    DimensionBodyIn::deserialize(d)?
        .read()
        .map_err(de::Error::custom)
}

// serde gives a variant's writer each of its fields.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dimension_out<S: Serializer>(
    a: &Vec2,
    b: &Vec2,
    offset: &f64,
    height: &f64,
    text: &Option<String>,
    style: &Option<DimensionStyle>,
    angle: &Option<f64>,
    c: &Option<Vec2>,
    mask: &bool,
    za: &Option<f64>,
    zb: &Option<f64>,
    refs: &Option<Box<DimensionRefs>>,
    text_shift: &Option<TextShift>,
    breaks: &[DimensionBreak],
    look: &DimensionLook,
    annotative: &Option<Box<Annotative>>,
    level: &Option<Box<DimensionLevel>>,
    s: S,
) -> Result<S::Ok, S::Error> {
    let (a, b, za, zb) = ends_at(*a, *b, *za, *zb);
    DimensionBodyOut {
        a,
        b,
        offset,
        height,
        text,
        style,
        angle,
        c,
        mask,
        za,
        zb,
        refs,
        text_shift,
        breaks,
        look,
        annotative,
        level,
    }
    .serialize(s)
}
