//! A drawing object (`Entity`, the contract) as a stored feature and back
//! (CLAUDE.md §15, docs/adr/0006).
//!
//! - Point, line, straight polyline and straight polygon (a multi-part area
//!   a MultiPolygon, docs/adr/0143; a multi-part polyline a MultiLineString,
//!   a multi-point object without elevations a MultiPoint, docs/adr/0174)
//!   without vertex elevations: the PostGIS geometry is the source, written
//!   and read as ISO WKB (every bit kept). A point keeps its Z in it; an
//!   object with vertex elevations keeps its definition (docs/adr/0142).
//! - Everything else: `cad_definition` (the entity's geometric fields exactly
//!   as in the contract) is the source; the geometry is its projection
//!   (`projection`: linear within `PROJECTION_TOLERANCE`, with its Zs when
//!   every position has one, docs/adr/9407 decision 31), null for
//!   construction lines and rays, which have no finite geometry. A block
//!   insert's is the collection of its block's objects placed, each
//!   projected as that object is (docs/adr/0144 §5).
//!
//! Negative zero becomes zero on the way in (PostgreSQL's numeric has none),
//! so every kind round-trips to exactly the value that was accepted.

use kentos_contracts::{BlockDefinition, Entity};
use kentos_data::geom::{Coord, Curve, Geometry, read_wkb};
use kentos_formats::blocks::Placing;
use serde_json::{Map, Value};

mod projection;

pub use projection::{PROJECTION_TOLERANCE, PROJECTION_VERSION, projected};

/// Coordinates and sizes beyond this are refused as garbage (TM coordinates reach 4.5·10⁶ m).
const MAX_ABS: f64 = 1e9;
const MAX_POINTS: usize = 1_000_000;
const BASE_KEYS: [&str; 19] = [
    "kind",
    "id",
    "layerId",
    "color",
    "attrs",
    "label",
    "symbol",
    "lineWeight",
    "labelPins",
    "attachments",
    "lineType",
    "lineTypeScale",
    "transparency",
    "order",
    "wipeout",
    "linePattern",
    "symbolPlace",
    "symbolOf",
    "planPart",
];

/// An object's look's keys (docs/adr/0260, an area's mask docs/adr/0310, a pattern docs/adr/0313, a placed symbol's
/// size and turn docs/adr/9377, the object its symbol reads docs/adr/9378, its part in the zoning plan docs/adr/9255):
/// a column of their own, `look`. A point, a straight line and an area keep their geometry as source, so what their
/// geometry cannot hold is here or nowhere (plan/bakim.md BK-91).
const LOOK_KEYS: [&str; 9] = [
    "lineType",
    "lineTypeScale",
    "transparency",
    "order",
    "wipeout",
    "linePattern",
    "symbolPlace",
    "symbolOf",
    "planPart",
];

/// A feature row's content (without ids, versions and audit columns).
#[derive(Clone, Debug, PartialEq)]
pub struct Stored {
    pub layer_id: String,
    pub kind: String,
    pub source_kind: &'static str,
    /// Its PostGIS geometry as ISO WKB, without an SRID: the row's (`ST_GeomFromWKB(geom, srid)`).
    pub geom: Option<Vec<u8>>,
    pub cad_definition: Option<Value>,
    pub properties: Value,
    pub label: Option<String>,
    pub color: Option<String>,
    pub symbol: Option<String>,
    /// Its own line weight, mm (docs/adr/0139); none: its layer's.
    pub line_weight: Option<f64>,
    /// Its labels pinned by hand, as the contract writes them (docs/adr/0212 §2); none: no pins.
    pub label_pins: Option<Value>,
    /// Its photos and documents, as the contract writes them (docs/adr/0225 §1); none: no attachments.
    pub attachments: Option<Value>,
    /// Its line type, line type scale, transparency and drawing order (docs/adr/0260), an
    /// object of the contract's keys; none: none of them.
    pub look: Option<Value>,
}

/// The fields whose numbers are data, not coordinates or sizes: a raster's dataset (its dimensions' values, as a
/// time in milliseconds; docs/adr/0243) and a point cloud's point counts (docs/adr/0207) may pass ±10⁹.
const DATA_KEYS: [&str; 2] = ["dataset", "count"];

/// Makes every number sign-free at zero and checks its size (not under [`DATA_KEYS`]); counts points.
fn normalize(v: &mut Value, where_: &str) -> Result<(), String> {
    normalize_in(v, where_, true)
}

fn normalize_in(v: &mut Value, where_: &str, bounded: bool) -> Result<(), String> {
    match v {
        Value::Number(n) => {
            let f = n
                .as_f64()
                .ok_or_else(|| format!("{where_}: sayı okunamadı"))?;
            if bounded && f.abs() > MAX_ABS {
                return Err(format!("{where_}: {f} çok büyük (en çok ±10⁹)"));
            }
            if f == 0.0 && f.is_sign_negative() {
                *v = Value::from(0.0);
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .try_for_each(|x| normalize_in(x, where_, bounded))?,
        Value::Object(map) => map.iter_mut().try_for_each(|(k, x)| {
            normalize_in(x, where_, bounded && !DATA_KEYS.contains(&k.as_str()))
        })?,
        _ => {}
    }
    Ok(())
}

fn check_len(what: &str, n: usize, min: usize) -> Result<(), String> {
    if n < min {
        return Err(format!("{what} en az {min} köşe ister ({n} verildi)"));
    }
    if n > MAX_POINTS {
        return Err(format!("{what} en çok {MAX_POINTS} köşe olabilir"));
    }
    Ok(())
}

/// A closed ring's corners: three, or two when one of its two edges is an arc (a bulge that is not 0), the desktop's
/// rule (docs/adr/0069, `ring_closes`; docs/adr/0563 §4).
fn check_ring_len(what: &str, n: usize, bulges: &Option<Vec<f64>>) -> Result<(), String> {
    let arc = |i: usize| {
        bulges
            .as_ref()
            .and_then(|b| b.get(i))
            .is_some_and(|b| *b != 0.0)
    };
    if n == 2 && (arc(0) || arc(1)) {
        return Ok(());
    }
    if n == 2 {
        return Err(format!(
            "{what} en az 3 köşe ister; kenarlarından biri yaysa 2 yeter, bu ikisi de düz ({n} verildi)"
        ));
    }
    check_len(what, n, 3)
}

fn check_bulges(what: &str, bulges: &Option<Vec<f64>>, points: usize) -> Result<(), String> {
    match bulges {
        Some(b) if b.len() > points => Err(format!(
            "{what}: yay sayısı ({}) köşe sayısından ({points}) fazla",
            b.len()
        )),
        _ => Ok(()),
    }
}

/// A text's or an attribute definition's width factor, when it has one (docs/adr/0145).
fn width_factor(w: Option<f64>) -> Result<(), String> {
    match w {
        Some(w) if !kentos_contracts::width_factor_ok(w) => Err(format!(
            "Yazının genişlik çarpanı {w}; 0'dan büyük, en çok {} olmalı",
            kentos_contracts::MAX_WIDTH_FACTOR
        )),
        _ => Ok(()),
    }
}

fn positive(what: &str, v: f64) -> Result<(), String> {
    if v > 0.0 {
        Ok(())
    } else {
        Err(format!("{what} sıfırdan büyük olmalı"))
    }
}

/// Rules the contract's types cannot say: point counts, positive sizes, text
/// lengths. A block's object may have no layer of its own (`""`, the block's,
/// docs/adr/0144).
fn validate(e: &Entity, in_block: bool) -> Result<(), String> {
    use Entity::*;
    let base = e.base();
    // An annotation's scales (docs/adr/0323).
    if let Some(why) = kentos_contracts::annotative_problem(e) {
        return Err(why);
    }
    if (base.layer_id.is_empty() && !in_block) || base.layer_id.len() > 200 {
        return Err("katman kimliği boş ya da çok uzun".into());
    }
    if let Some(w) = base.line_weight
        && !(0.0..=kentos_contracts::MAX_LINE_WEIGHT).contains(&w)
    {
        return Err(format!(
            "çizgi kalınlığı {w} mm; 0 ile {} arasında olmalı",
            kentos_contracts::MAX_LINE_WEIGHT
        ));
    }
    // Labels pinned by hand (docs/adr/0212 §2): the drawing's objects only, by the contract's rules.
    if !base.label_pins.is_empty() {
        if in_block {
            return Err("blok tanımının nesnesinde etiket iğnesi olmaz".into());
        }
        if let Some(problem) = kentos_contracts::pins_problem(&base.label_pins) {
            return Err(problem);
        }
    }
    // Its look (docs/adr/0260): by the contract's rules, `byLayer` a block's object's only.
    if let Some(problem) = kentos_contracts::look_problem(
        &base.look,
        base.color.is_some(),
        base.line_weight.is_some(),
        in_block,
    ) {
        return Err(problem);
    }
    if let Some(problem) = kentos_contracts::wipeout_problem(&base.look, e.kind()) {
        return Err(problem);
    }
    // A placed symbol, a bound symbol (docs/adr/9377, 9378), a hatch's background (docs/adr/9382) and a part of the
    // zoning plan (docs/adr/9255) by the file's rules: the project's snapshot is written as the file, whose writer
    // refuses what breaks them.
    let has_symbol = base.symbol.is_some();
    if let Some(problem) = kentos_contracts::symbol_place_problem(&base.look, e.kind(), has_symbol)
        .or_else(|| kentos_contracts::symbol_of_problem(&base.look, e.kind(), has_symbol, in_block))
        .or_else(|| kentos_contracts::background_problem(&base.look, e.kind()))
        .or_else(|| kentos_contracts::plan_part_problem(&base.look, e.kind(), in_block))
    {
        return Err(problem);
    }
    // Photos and documents (docs/adr/0225 §1): the drawing's objects only, by the contract's rules.
    if !base.attachments.is_empty() {
        if in_block {
            return Err("blok tanımının nesnesinde ek olmaz".into());
        }
        if let Some(problem) = kentos_contracts::attachments_problem(&base.attachments) {
            return Err(problem);
        }
    }
    if base.attrs.len() > 500
        || base
            .attrs
            .iter()
            .any(|(k, v)| k.is_empty() || k.len() > 200 || v.len() > 10_000)
    {
        return Err(
            "öznitelikler sınırı aşıyor (en çok 500 alan, ad 200, değer 10 000 karakter)".into(),
        );
    }
    if base.label.as_ref().is_some_and(|l| l.len() > 1000)
        || base.color.as_ref().is_some_and(|c| c.len() > 64)
        || base.symbol.as_ref().is_some_and(|s| s.len() > 200)
    {
        return Err("etiket, renk ya da sembol çok uzun".into());
    }
    match e {
        Polyline(x) => {
            check_len("Çoklu çizgi", x.pts.len(), 2)?;
            check_bulges("Çoklu çizgi", &x.bulges, x.pts.len())?;
            if x.holes.is_some() {
                return Err("Çoklu çizginin adası olamaz".into());
            }
            // A multi-part polyline's other parts, each as its own path (docs/adr/0174).
            for p in x.parts.iter().flatten() {
                check_len("Çoklu çizginin parçası", p.pts.len(), 2)?;
                check_bulges("Çoklu çizginin parçası", &p.bulges, p.pts.len())?;
                if p.holes.is_some() {
                    return Err("Çoklu çizginin parçasının adası olamaz".into());
                }
            }
        }
        Polygon(x) => {
            check_ring_len("Alan", x.pts.len(), &x.bulges)?;
            check_bulges("Alan", &x.bulges, x.pts.len())?;
            for h in x.holes.iter().flatten() {
                check_ring_len("Ada", h.pts.len(), &h.bulges)?;
                check_bulges("Ada", &h.bulges, h.pts.len())?;
            }
            // A multi-part area's other parts, each as the area's own ring (docs/adr/0143).
            for p in x.parts.iter().flatten() {
                check_ring_len("Alanın parçası", p.pts.len(), &p.bulges)?;
                check_bulges("Alanın parçası", &p.bulges, p.pts.len())?;
                for h in p.holes.iter().flatten() {
                    check_ring_len("Ada", h.pts.len(), &h.bulges)?;
                    check_bulges("Ada", &h.bulges, h.pts.len())?;
                }
            }
        }
        Circle(x) => positive("Yarıçap", x.r)?,
        Arc(x) => positive("Yarıçap", x.r)?,
        Ellipse(x) => {
            if !(x.ratio > 0.0 && x.ratio <= 1.0) {
                return Err("Elipsin eksen oranı 0 ile 1 arasında olmalı".into());
            }
            positive("Büyük eksen", kentos_num::hypot(x.major.x, x.major.y))?;
        }
        Spline(x) => check_len("Eğri", x.pts.len(), 2)?,
        // A NURBS curve's numbers make a curve (docs/adr/0259 §1).
        Nurbs(x) => {
            if let Some(why) = x.problem() {
                return Err(why);
            }
        }
        Xline(x) | Ray(x) => positive("Doğrultu", kentos_num::hypot(x.dir.x, x.dir.y))?,
        Text(x) => {
            positive("Yazı yüksekliği", x.height)?;
            if x.text.len() > 10_000 {
                return Err("Yazı en çok 10 000 karakter olabilir".into());
            }
            width_factor(x.width_factor)?;
        }
        Dimension(x) => {
            positive("Ölçü yazısı yüksekliği", x.height)?;
            dimension_rules(x)?;
        }
        Hatch(x) => {
            check_len("Tarama sınırı", x.ring.len(), 3)?;
            for h in x.holes.iter().flatten() {
                check_len("Tarama adası", h.len(), 3)?;
            }
            positive("Tarama aralığı", x.pattern.spacing)?;
            // Its exact boundary in the contract's form (docs/adr/0328 §1).
            if let Some(words) = x
                .boundary
                .as_deref()
                .and_then(kentos_contracts::boundary_problem)
            {
                return Err(words);
            }
        }
        // Its block is the project's: the commit checks it is there (docs/adr/0144 §5).
        Insert(x) => {
            if !kentos_contracts::blocks::scale_ok(x.scale) {
                return Err("Blok ölçeği pozitif bir sayı olmalı".into());
            }
        }
        // The file's rules (docs/adr/0146 §3): two vertices, a height, a note that is not empty.
        Leader(x) => {
            check_len("Kılavuz", x.pts.len(), 2)?;
            positive("Kılavuz yüksekliği", x.height)?;
            match &x.text {
                Some(t) if t.is_empty() => {
                    return Err(
                        "Kılavuzun notu boş olamaz; notsuz kılavuzda not alanı yazılmaz".into(),
                    );
                }
                Some(t) if t.len() > 10_000 => {
                    return Err("Kılavuzun notu en çok 10 000 karakter olabilir".into());
                }
                _ => {}
            }
        }
        // A multi-point object's points (docs/adr/0174).
        Point(x) => {
            if let Some(parts) = &x.parts {
                check_len("Çok noktalı nesne", parts.len() + 1, 1)?;
            }
        }
        Line(_) => {}
        // The file's rules (docs/adr/0184 §1): rows, columns and cells in their bounds; the drawing's only.
        Table(x) => {
            if in_block {
                return Err("Blok tanımında tablo olamaz".into());
            }
            if let Some((_, why)) = x.problem() {
                return Err(why);
            }
            if let Some((_, why)) = x.face.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0339 §4): its path, width and components; the drawing's only.
        Wall(x) => {
            if in_block {
                return Err("Blok tanımında duvar olamaz".into());
            }
            if let Some((_, why)) = x.wall.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0342 §1): its rings, height and texts; the drawing's only.
        Space(x) => {
            if in_block {
                return Err("Blok tanımında mahal olamaz".into());
            }
            if let Some((_, why)) = x.space.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0722 §1): its rings, thickness, top, edge and texts; the drawing's only.
        Mass(x) => {
            if in_block {
                return Err("Blok tanımında kütle olamaz".into());
            }
            if let Some((_, why)) = x.mass.problem() {
                return Err(why);
            }
        }
        Slab(x) => {
            if in_block {
                return Err("Blok tanımında döşeme olamaz".into());
            }
            if let Some((_, why)) = x.slab.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0343 §1); the drawing's only.
        Grid(x) => {
            if in_block {
                return Err("Blok tanımında aks olamaz".into());
            }
            if let Some((_, why)) = x.grid.problem() {
                return Err(why);
            }
        }
        Column(x) => {
            if in_block {
                return Err("Blok tanımında kolon olamaz".into());
            }
            if let Some((_, why)) = x.column.problem() {
                return Err(why);
            }
        }
        Stair(x) => {
            if in_block {
                return Err("Blok tanımında merdiven olamaz".into());
            }
            if let Some((_, why)) = x.stair.problem() {
                return Err(why);
            }
        }
        Ramp(x) => {
            if in_block {
                return Err("Blok tanımında rampa olamaz".into());
            }
            if let Some((_, why)) = x.ramp.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/8041 §1); the drawing's only.
        Beam(x) => {
            if in_block {
                return Err("Blok tanımında kiriş olamaz".into());
            }
            if let Some((_, why)) = x.beam.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/8044 §1); the drawing's only.
        Roof(x) => {
            if in_block {
                return Err("Blok tanımında çatı olamaz".into());
            }
            if let Some((_, why)) = x.roof.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/8045 §3); the drawing's only.
        Railing(x) => {
            if in_block {
                return Err("Blok tanımında korkuluk olamaz".into());
            }
            if let Some((_, why)) = x.railing.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0344 §1); the drawing's only.
        Tag(x) => {
            if in_block {
                return Err("Blok tanımında etiket olamaz".into());
            }
            if let Some((_, why)) = x.tag.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0345 §1); the drawing's only.
        ViewMark(x) => {
            if in_block {
                return Err("Blok tanımında görünüm işareti olamaz".into());
            }
            if let Some((_, why)) = x.mark.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0341 §1): its wall, place, width, leaves and jambs; the drawing's only.
        Opening(x) => {
            if in_block {
                return Err("Blok tanımında açıklık olamaz".into());
            }
            if let Some((_, why)) = x.opening.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0192 §1): its size, one source, clip and opacity; the drawing's only.
        Image(x) => {
            if in_block {
                return Err("Blok tanımında resim olamaz".into());
            }
            if let Some(why) = x.image.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0204 §2): its affine, size, bands, one source, look and opacity;
        // the drawing's only.
        Raster(x) => {
            if in_block {
                return Err("Blok tanımında raster olamaz".into());
            }
            if let Some(why) = x.raster.problem() {
                return Err(why);
            }
        }
        // The file's rules (docs/adr/0207 §3): its files, bounds, points, look and opacity; the
        // drawing's only.
        PointCloud(x) => {
            if in_block {
                return Err("Blok tanımında nokta bulutu olamaz".into());
            }
            if let Some(why) = x.cloud.problem() {
                return Err(why);
            }
        }
        // A record has no geometry (docs/adr/0410 §5); the drawing's only.
        Record(_) => {
            if in_block {
                return Err("Blok tanımında geometrisiz kayıt olamaz".into());
            }
        }
    }
    Ok(())
}

/// The file's rules for a dimension's style (docs/adr/0147 §3): what a style
/// needs, and what only a slope has.
fn dimension_rules(x: &kentos_contracts::DimensionEntity) -> Result<(), String> {
    use kentos_contracts::DimensionStyle::{ArcLength, Elevation, Jogged, Ordinate, Slope};
    match x.style {
        Some(ArcLength | Jogged) if x.c.is_none() => {
            return Err("Yay uzunluğu ve kırıklı yarıçap ölçüsünün merkezi (c) olmalı".into());
        }
        Some(Slope) if x.za.is_none() || x.zb.is_none() => {
            return Err("Eğim ölçüsünün iki kotu (za, zb) olmalı".into());
        }
        Some(Ordinate) if x.angle.is_some_and(|a| a != 0.0 && a != 90.0) => {
            return Err("Koordinat ölçüsünün ekseni 0 (Y) ya da 90 (X) olmalı".into());
        }
        // A level's one elevation (docs/adr/0322).
        Some(Elevation) if x.za.is_none() || x.zb.is_some() => {
            return Err("Kot ölçüsünün bir kotu (za) olmalı, zb olmamalı".into());
        }
        _ => {}
    }
    if !matches!(x.style, Some(Slope | Elevation)) && (x.za.is_some() || x.zb.is_some()) {
        return Err("Kot (za, zb) yalnız eğim ve kot ölçüsünde yazılır".into());
    }
    Ok(())
}

/// Whether the geometry alone holds the object: no arcs, no empty hole or
/// part list, and no vertex elevation (the geometry is 2D, docs/adr/0142);
/// a multi-part area's parts likewise (docs/adr/0143).
fn geometry_is_source(e: &Entity) -> bool {
    let flat =
        |bulges: &Option<Vec<f64>>, zs: &Option<Vec<Option<f64>>>| bulges.is_none() && zs.is_none();
    let area = |bulges, zs, holes: &Option<Vec<kentos_contracts::RingGeometry>>| {
        flat(bulges, zs)
            && holes
                .as_ref()
                .is_none_or(|hs| !hs.is_empty() && hs.iter().all(|h| flat(&h.bulges, &h.zs)))
    };
    match e {
        // A multi-point object's MultiPoint is flat: none of its points may have an elevation (docs/adr/0174).
        Entity::Point(x) => x
            .parts
            .as_ref()
            .is_none_or(|ps| !ps.is_empty() && x.z.is_none() && ps.iter().all(|q| q.z.is_none())),
        // A route's measures (docs/adr/0224 §1) are the source's as its elevations are: the projection is 2D.
        Entity::Line(x) => x.za.is_none() && x.zb.is_none() && x.ma.is_none() && x.mb.is_none(),
        // A closed or wide polyline (docs/adr/0258) keeps its definition: the geometry holds neither.
        Entity::Polyline(x) => {
            flat(&x.bulges, &x.zs)
                && !x.closed
                && x.widths.is_none()
                && x.ms.is_none()
                && x.holes.is_none()
                // A room separator's role (docs/adr/0650) is not in the geometry either.
                && x.space_separator.is_none()
                && x.parts.as_ref().is_none_or(|ps| {
                    !ps.is_empty()
                        && ps
                            .iter()
                            .all(|q| flat(&q.bulges, &q.zs) && q.ms.is_none() && q.holes.is_none())
                })
        }
        Entity::Polygon(x) => {
            area(&x.bulges, &x.zs, &x.holes)
                && x.parts.as_ref().is_none_or(|ps| {
                    !ps.is_empty() && ps.iter().all(|p| area(&p.bulges, &p.zs, &p.holes))
                })
        }
        _ => false,
    }
}

/// A block definition as it is stored (docs/adr/0144 §5): its numbers
/// without the sign of zero and in range, each of its objects one the
/// server keeps; the definition and its JSON. The rules over the project's
/// definitions (names, known blocks, cycles, depth) are the commit's.
pub fn to_stored_block(block: &BlockDefinition) -> Result<(BlockDefinition, Value), String> {
    let mut value = serde_json::to_value(block).map_err(|e| e.to_string())?;
    normalize(&mut value, "blok")?;
    let block: BlockDefinition =
        serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    if block.name.chars().count() > 255 {
        return Err("Blok adı en çok 255 karakter olabilir".into());
    }
    for (i, e) in block.entities.iter().enumerate() {
        validate(e, true).map_err(|why| format!("{}. nesnesi: {why}", i + 1))?;
    }
    for (i, a) in block.attributes.iter().enumerate() {
        width_factor(a.width_factor).map_err(|why| format!("{}. özniteliği: {why}", i + 1))?;
    }
    Ok((block, value))
}

/// Checks an object and turns it into a feature row's content; a block
/// insert's geometry from the project's `blocks` (whether its block is there
/// is the commit's check).
pub fn to_stored(entity: &Entity, blocks: &Placing) -> Result<Stored, String> {
    let mut value = serde_json::to_value(entity).map_err(|e| e.to_string())?;
    normalize(&mut value, "nesne")?;
    let entity: Entity = serde_json::from_value(value.clone()).map_err(|e| e.to_string())?;
    validate(&entity, false)?;
    let Value::Object(mut map) = value else {
        unreachable!("an entity serializes to an object")
    };
    let kind = map
        .get("kind")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let text =
        |m: &Map<String, Value>, k: &str| m.get(k).and_then(Value::as_str).map(str::to_string);
    let layer_id = text(&map, "layerId").unwrap_or_default();
    let (label, color, symbol) = (
        text(&map, "label"),
        text(&map, "color"),
        text(&map, "symbol"),
    );
    let line_weight = map.get("lineWeight").and_then(Value::as_f64);
    let label_pins = map
        .get("labelPins")
        .filter(|p| p.as_array().is_some_and(|a| !a.is_empty()))
        .cloned();
    let attachments = map
        .get("attachments")
        .filter(|p| p.as_array().is_some_and(|a| !a.is_empty()))
        .cloned();
    let look: Map<String, Value> = LOOK_KEYS
        .iter()
        .filter_map(|k| map.get(*k).map(|v| ((*k).to_string(), v.clone())))
        .collect();
    let look = (!look.is_empty()).then_some(Value::Object(look));
    let properties = map
        .get("attrs")
        .cloned()
        .unwrap_or_else(|| Value::Object(Map::new()));
    let geom = projected(&entity, blocks);
    let (source_kind, cad_definition) = if geometry_is_source(&entity) {
        ("geom", None)
    } else {
        for k in BASE_KEYS {
            map.remove(k);
        }
        ("cad", Some(Value::Object(map)))
    };
    Ok(Stored {
        layer_id,
        kind,
        source_kind,
        geom,
        cad_definition,
        properties,
        label,
        color,
        symbol,
        line_weight,
        label_pins,
        attachments,
        look,
    })
}

fn xy(c: &Coord) -> Value {
    serde_json::json!({ "x": c.x, "y": c.y })
}

fn ring_value(r: &[Coord]) -> Value {
    Value::Array(r.iter().map(xy).collect())
}

/// A line string's positions; none for an arc or a compound curve, which no source geometry has.
fn straight(c: &Curve) -> Option<&[Coord]> {
    match c {
        Curve::Line(q) => Some(q),
        _ => None,
    }
}

/// A polygon's rings read back open: WKB closes each, its first position again at its end.
fn open_rings(rings: &[Curve]) -> Option<Vec<&[Coord]>> {
    rings
        .iter()
        .map(|r| match straight(r)? {
            q if q.len() >= 2 && q.first() == q.last() => Some(&q[..q.len() - 1]),
            _ => None,
        })
        .collect()
}

/// An area's (or a part's) `pts` and `holes` from its rings, the outline first.
fn area_value(m: &mut Map<String, Value>, rings: &[&[Coord]]) {
    m.insert("pts".into(), ring_value(rings[0]));
    if rings.len() > 1 {
        let holes: Vec<Value> = rings[1..]
            .iter()
            .map(|r| serde_json::json!({ "pts": ring_value(r) }))
            .collect();
        m.insert("holes".into(), Value::Array(holes));
    }
}

/// A source geometry's object fields: a point's place with its Z, the others' in plan (an object with vertex
/// elevations keeps its definition, docs/adr/0142); none for a geometry no source object has.
fn source_fields(kind: &str, g: &Geometry) -> Option<Map<String, Value>> {
    let [(any_z, _), (any_m, _)] = g.dims_of_all();
    if any_m || (any_z && !matches!(g, Geometry::Point(_))) {
        return None;
    }
    let mut m = Map::new();
    match (kind, g) {
        ("point", Geometry::Point(Some(c))) => {
            m.insert("p".into(), xy(c));
            if let Some(z) = c.z {
                m.insert("z".into(), z.into());
            }
        }
        ("line", Geometry::Curve(Curve::Line(l))) if l.len() == 2 => {
            m.insert("a".into(), xy(&l[0]));
            m.insert("b".into(), xy(&l[1]));
        }
        ("polyline", Geometry::Curve(Curve::Line(l))) => {
            m.insert("pts".into(), ring_value(l));
        }
        // The first member is the object's own, the others its parts (docs/adr/0174).
        ("polyline", Geometry::MultiCurve(lines)) if lines.len() > 1 => {
            let lines: Vec<&[Coord]> = lines.iter().map(straight).collect::<Option<_>>()?;
            m.insert("pts".into(), ring_value(lines[0]));
            let parts = lines[1..]
                .iter()
                .map(|l| serde_json::json!({ "pts": ring_value(l) }));
            m.insert("parts".into(), Value::Array(parts.collect()));
        }
        ("point", Geometry::MultiPoint(points)) if points.len() > 1 => {
            m.insert("p".into(), xy(&points[0]));
            let parts = points[1..]
                .iter()
                .map(|q| serde_json::json!({ "p": xy(q) }));
            m.insert("parts".into(), Value::Array(parts.collect()));
        }
        ("polygon", Geometry::Polygon(rings)) if !rings.is_empty() => {
            area_value(&mut m, &open_rings(rings)?);
        }
        // The first member is the area's own rings, the others its parts (docs/adr/0143).
        ("polygon", Geometry::MultiPolygon(polygons))
            if polygons.len() > 1 && polygons.iter().all(|p| !p.is_empty()) =>
        {
            let polygons: Vec<Vec<&[Coord]>> = polygons
                .iter()
                .map(|rings| open_rings(rings))
                .collect::<Option<_>>()?;
            area_value(&mut m, &polygons[0]);
            let parts = polygons[1..].iter().map(|rings| {
                let mut part = Map::new();
                area_value(&mut part, rings);
                Value::Object(part)
            });
            m.insert("parts".into(), Value::Array(parts.collect()));
        }
        _ => return None,
    }
    Some(m)
}

/// Rebuilds the object from a feature row (`entity.id` is 0: the client numbers objects itself).
pub fn from_stored(s: &Stored) -> Result<Entity, String> {
    let mut map = match (s.source_kind, &s.cad_definition) {
        ("cad", Some(Value::Object(def))) => def.clone(),
        ("geom", _) => {
            let bytes = s.geom.as_deref().ok_or("kaynak geometri yok")?;
            let g = read_wkb(bytes).map_err(|e| e.to_string())?;
            source_fields(&s.kind, &g)
                .ok_or_else(|| format!("{} nesnesinin geometrisi beklenmedik: {g:?}", s.kind))?
        }
        _ => return Err("nesne tanımı bozuk".into()),
    };
    map.insert("kind".into(), s.kind.clone().into());
    map.insert("id".into(), 0.into());
    map.insert("layerId".into(), s.layer_id.clone().into());
    map.insert("attrs".into(), s.properties.clone());
    for (k, v) in [
        ("label", &s.label),
        ("color", &s.color),
        ("symbol", &s.symbol),
    ] {
        if let Some(v) = v {
            map.insert(k.into(), v.clone().into());
        }
    }
    if let Some(w) = s.line_weight {
        map.insert("lineWeight".into(), w.into());
    }
    if let Some(p) = &s.label_pins {
        map.insert("labelPins".into(), p.clone());
    }
    if let Some(a) = &s.attachments {
        map.insert("attachments".into(), a.clone());
    }
    if let Some(Value::Object(look)) = &s.look {
        for (k, v) in look {
            map.insert(k.clone(), v.clone());
        }
    }
    serde_json::from_value(Value::Object(map)).map_err(|e| format!("nesne okunamadı: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entity(json: Value) -> Entity {
        serde_json::from_value(json).unwrap()
    }

    /// A project without block definitions.
    fn none() -> Placing {
        Placing::new(&[])
    }

    /// A row's geometry as the data drivers read it.
    fn geometry(s: &Stored) -> Geometry {
        read_wkb(s.geom.as_deref().unwrap()).unwrap()
    }

    /// A block insert (docs/adr/0144 §5): its source is its definition, its
    /// geometry its block's objects placed (a quarter turn, exact);
    /// an unknown block's is an empty collection (the commit refuses it).
    #[test]
    fn an_insert_is_its_blocks_objects_placed() {
        let block: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "018f3a2b-0000-7000-8000-000000000001", "name": "Direk", "base": { "x": 1, "y": 2 },
            "entities": [
                { "kind": "point", "id": 1, "layerId": "", "attrs": {}, "p": { "x": 1, "y": 3 }, "z": 5 },
                { "kind": "line", "id": 2, "layerId": "", "attrs": {}, "a": { "x": 1, "y": 2 }, "b": { "x": 3, "y": 2 } }
            ]
        }))
        .unwrap();
        let (block, _) = to_stored_block(&block).unwrap();
        let placing = Placing::new(std::slice::from_ref(&block));
        let insert = entity(
            serde_json::json!({ "kind": "insert", "id": 9, "layerId": "cizim", "attrs": { "No": "7" },
            "block": "018f3a2b-0000-7000-8000-000000000001", "p": { "x": 100, "y": 200 }, "scale": 2, "rotation": std::f64::consts::FRAC_PI_2 }),
        );
        let s = to_stored(&insert, &placing).unwrap();
        assert_eq!((s.kind.as_str(), s.source_kind), ("insert", "cad"));
        assert_eq!(s.properties, serde_json::json!({ "No": "7" }));
        // (1, 3) is (0, 1) from the base: scaled (0, 2), turned (−2, 0); the line (0, 0)–(2, 0): (0, 0)–(0, 4). The
        // point has a Z and the line none: the collection is in plan (docs/adr/9407 decision 31).
        assert_eq!(
            geometry(&s),
            Geometry::Collection(vec![
                Geometry::Point(Some(Coord::xy(98.0, 200.0))),
                Geometry::Curve(Curve::Line(vec![
                    Coord::xy(100.0, 200.0),
                    Coord::xy(100.0, 204.0)
                ])),
            ])
        );
        assert_eq!(back(&s, 9), insert);
        let unknown = geometry(&to_stored(&insert, &none()).unwrap());
        assert_eq!(unknown, Geometry::Collection(Vec::new()));
        let zero = entity(
            serde_json::json!({ "kind": "insert", "id": 9, "layerId": "cizim", "attrs": {},
            "block": "018f3a2b-0000-7000-8000-000000000001", "p": { "x": 0, "y": 0 }, "scale": 0, "rotation": 0 }),
        );
        assert!(to_stored(&zero, &placing).unwrap_err().contains("ölçeği"));
    }

    /// A definition keeps its objects as a file does (the block's own layer
    /// `""` too), its numbers without the sign of zero; a bad object is refused by its place.
    #[test]
    fn a_block_definition_is_stored_as_its_objects_are() {
        let block: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "018f3a2b-0000-7000-8000-000000000002", "name": "Ağaç", "base": { "x": -0.0, "y": 0 },
            "entities": [ { "kind": "circle", "id": 1, "layerId": "", "attrs": {}, "c": { "x": 0, "y": 0 }, "r": 1 } ]
        }))
        .unwrap();
        let (stored, value) = to_stored_block(&block).unwrap();
        assert_eq!(stored.name, "Ağaç");
        assert!(value["base"]["x"].as_f64().unwrap().is_sign_positive());
        let bad: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "018f3a2b-0000-7000-8000-000000000003", "name": "Bozuk", "base": { "x": 0, "y": 0 },
            "entities": [
                { "kind": "circle", "id": 1, "layerId": "", "attrs": {}, "c": { "x": 0, "y": 0 }, "r": 1 },
                { "kind": "circle", "id": 2, "layerId": "", "attrs": {}, "c": { "x": 0, "y": 0 }, "r": 0 }
            ]
        }))
        .unwrap();
        assert!(
            to_stored_block(&bad)
                .unwrap_err()
                .starts_with("2. nesnesi: ")
        );
    }

    #[test]
    fn simple_shapes_keep_their_geometry_as_source() {
        let line = entity(
            serde_json::json!({ "kind": "line", "id": 7, "layerId": "cizim", "attrs": { "Ad": "x" },
            "a": { "x": 486512.34, "y": 4420210.5 }, "b": { "x": 486520.0, "y": -0.0 } }),
        );
        let s = to_stored(&line, &none()).unwrap();
        assert_eq!((s.source_kind, s.kind.as_str()), ("geom", "line"));
        assert!(s.cad_definition.is_none());
        let back = from_stored(&s).unwrap();
        let Entity::Line(l) = &back else { panic!() };
        assert_eq!(l.b.y.to_bits(), 0.0f64.to_bits());
        assert_eq!(l.base.id, 0);
        assert_eq!(l.base.attrs["Ad"], "x");
    }

    #[test]
    fn an_objects_label_pins_are_a_column_of_their_own() {
        // docs/adr/0212 §2: a point keeps its geometry as source and has no definition to hold them.
        let point = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
            "p": { "x": 487000, "y": 4420000 },
            "labelPins": [{ "class": "No", "at": { "x": -8, "y": 6 }, "rotation": 20 }, { "hidden": true }] }),
        );
        let s = to_stored(&point, &none()).unwrap();
        assert_eq!(s.source_kind, "geom");
        assert_eq!(
            s.label_pins,
            Some(
                serde_json::json!([{ "class": "No", "at": { "x": -8.0, "y": 6.0 }, "rotation": 20.0 }, { "hidden": true }])
            )
        );
        assert_eq!(
            from_stored(&s).unwrap().base().label_pins,
            point.base().label_pins
        );
        // A circle's definition does not hold them twice.
        let circle = entity(
            serde_json::json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {},
            "c": { "x": 0, "y": 0 }, "r": 2, "labelPins": [{ "hidden": true }] }),
        );
        let s = to_stored(&circle, &none()).unwrap();
        assert!(
            s.cad_definition
                .as_ref()
                .unwrap()
                .get("labelPins")
                .is_none()
        );
        assert_eq!(
            from_stored(&s).unwrap().base().label_pins,
            circle.base().label_pins
        );
        // Without any, none; against the contract's rules, refused.
        let plain = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 0, "y": 0 } }),
        );
        assert_eq!(to_stored(&plain, &none()).unwrap().label_pins, None);
        let turned_only = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
            "p": { "x": 0, "y": 0 }, "labelPins": [{ "rotation": 20 }] }),
        );
        assert_eq!(
            to_stored(&turned_only, &none()).unwrap_err(),
            "etiket iğnesinin açısı yerle birlikte verilir"
        );
    }

    #[test]
    fn a_blocks_object_has_no_label_pins() {
        // docs/adr/0212 §2: pins are the drawing's objects', as the file's reader says.
        let block: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "018f3a2b-0000-7000-8000-000000000001", "name": "Direk", "base": { "x": 0, "y": 0 },
            "entities": [{ "kind": "point", "id": 1, "layerId": "", "attrs": {}, "p": { "x": 1, "y": 3 },
                           "labelPins": [{ "hidden": true }] }]
        }))
        .unwrap();
        let err = to_stored_block(&block).unwrap_err();
        assert!(
            err.contains("blok tanımının nesnesinde etiket iğnesi olmaz"),
            "{err}"
        );
    }

    #[test]
    fn an_objects_look_is_a_column_of_its_own() {
        // docs/adr/0260: the line type, its scale, transparency and order go in `look`, not the definition.
        let line = entity(
            serde_json::json!({ "kind": "line", "id": 1, "layerId": "a", "attrs": {},
            "a": { "x": 0, "y": 0 }, "b": { "x": 1, "y": 0 },
            "lineType": "dashed", "lineTypeScale": 2.5, "transparency": 0.5, "order": -3 }),
        );
        let s = to_stored(&line, &none()).unwrap();
        assert_eq!(
            s.look,
            Some(
                serde_json::json!({ "lineType": "dashed", "lineTypeScale": 2.5, "transparency": 0.5, "order": -3 })
            )
        );
        assert_eq!(from_stored(&s).unwrap().base().look, line.base().look);
        let arc = entity(
            serde_json::json!({ "kind": "arc", "id": 1, "layerId": "a", "attrs": {},
            "c": { "x": 0, "y": 0 }, "r": 2, "a0": 0, "a1": 1, "transparency": 0.25 }),
        );
        let s = to_stored(&arc, &none()).unwrap();
        assert!(
            s.cad_definition
                .as_ref()
                .is_some_and(|d| d.get("transparency").is_none())
        );
        assert_eq!(from_stored(&s).unwrap().base().look, arc.base().look);
        let wrong = entity(
            serde_json::json!({ "kind": "line", "id": 1, "layerId": "a", "attrs": {},
            "a": { "x": 0, "y": 0 }, "b": { "x": 1, "y": 0 }, "transparency": 0.95 }),
        );
        assert!(to_stored(&wrong, &none()).is_err());
    }

    #[test]
    fn a_points_placed_and_bound_symbol_are_in_its_look() {
        // plan/bakim.md BK-91: the point keeps its geometry as source; its symbol's size and turn (docs/adr/9377) and
        // the object its symbol reads (docs/adr/9378) are lost unless `look` keeps them.
        let of = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d3e20";
        let place = serde_json::json!({ "size": 2.5, "unit": "world", "angle": -90.0 });
        let point = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "a", "attrs": {},
            "p": { "x": 500021.25, "y": 4400002.5 }, "symbol": "genel.nokta.altyapi.elektrik-diregi",
            "symbolPlace": place, "symbolOf": of }),
        );
        let s = to_stored(&point, &none()).unwrap();
        assert_eq!((s.source_kind, &s.cad_definition), ("geom", &None));
        assert_eq!(
            s.look,
            Some(serde_json::json!({ "symbolPlace": place, "symbolOf": of }))
        );
        assert_eq!(from_stored(&s).unwrap().base().look, point.base().look);
        // A row written before keeps them in its definition (a point with elevated parts): it still reads.
        let parts = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "a", "attrs": {},
            "p": { "x": 1, "y": 2 }, "z": 3, "parts": [{ "p": { "x": 4, "y": 5 }, "z": 6 }],
            "symbol": "genel.nokta.doga.agac", "symbolPlace": place }),
        );
        let mut s = to_stored(&parts, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        let def = s
            .cad_definition
            .as_mut()
            .and_then(Value::as_object_mut)
            .unwrap();
        assert!(def.get("symbolPlace").is_none());
        def.insert("symbolPlace".into(), place.clone());
        s.look = None;
        assert_eq!(from_stored(&s).unwrap().base().look, parts.base().look);
        // The file's rules: only a point with its own symbol has either; a background is a hatch's.
        for (mut wrong, why) in [
            (
                serde_json::json!({ "kind": "line", "a": { "x": 0, "y": 0 }, "b": { "x": 1, "y": 0 },
                    "symbol": "genel.nokta.doga.agac", "symbolPlace": place }),
                "yalnız noktada olur",
            ),
            (
                serde_json::json!({ "kind": "point", "p": { "x": 0, "y": 0 }, "symbolOf": of }),
                "kendi sembolü yok",
            ),
            (
                serde_json::json!({ "kind": "point", "p": { "x": 0, "y": 0 }, "symbol": "genel.nokta.doga.agac",
                    "symbolPlace": { "size": 0.0, "unit": "paper" } }),
                "0'dan büyük",
            ),
            (
                serde_json::json!({ "kind": "polygon", "pts": [{ "x": 0, "y": 0 }, { "x": 1, "y": 0 },
                    { "x": 0, "y": 1 }], "background": "#FFFFFF" }),
                "yalnız taramada olur",
            ),
        ] {
            wrong["id"] = 1.into();
            wrong["layerId"] = "a".into();
            wrong["attrs"] = serde_json::json!({});
            let err = to_stored(&entity(wrong), &none()).unwrap_err();
            assert!(err.contains(why), "{err}");
        }
    }

    #[test]
    fn a_plan_part_is_in_the_look_of_an_object_whose_geometry_is_its_source() {
        // docs/adr/9255: a road's straight centre line and a block keep their geometry as source; their part in the
        // zoning plan is lost unless `look` keeps it.
        let road = entity(
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "a", "attrs": { "Genislik": "15" },
            "pts": [{ "x": 500000, "y": 4400000 }, { "x": 500120.5, "y": 4400000 }], "closed": false,
            "planPart": "road" }),
        );
        let s = to_stored(&road, &none()).unwrap();
        assert_eq!((s.source_kind, &s.cad_definition), ("geom", &None));
        assert_eq!(s.look, Some(serde_json::json!({ "planPart": "road" })));
        assert_eq!(from_stored(&s).unwrap().base().look, road.base().look);
        let block = entity(
            serde_json::json!({ "kind": "polygon", "id": 2, "layerId": "a", "attrs": { "Kullanim": "konut" },
            "pts": [{ "x": 0, "y": 0 }, { "x": 40, "y": 0 }, { "x": 40, "y": 30 }], "planPart": "block" }),
        );
        let s = to_stored(&block, &none()).unwrap();
        assert_eq!(s.look, Some(serde_json::json!({ "planPart": "block" })));
        assert_eq!(from_stored(&s).unwrap().base().look, block.base().look);
        // The file's rules: a part is a drawing's object of a kind that can be it.
        let mut text = serde_json::json!({ "kind": "text", "id": 3, "layerId": "a", "attrs": {},
            "p": { "x": 0, "y": 0 }, "text": "Ada 12", "height": 2.5, "rotation": 0, "planPart": "block" });
        let err = to_stored(&entity(text.clone()), &none()).unwrap_err();
        assert!(err.contains("yalnız şu türlerde olur"), "{err}");
        text["planPart"] = serde_json::Value::Null;
        assert!(to_stored(&entity(text), &none()).is_ok());
    }

    #[test]
    fn an_objects_attachments_are_a_column_of_their_own() {
        // docs/adr/0225 §1: a point keeps its geometry as source and has no definition to hold them.
        let list = serde_json::json!([
            { "name": "Tapu", "file": "belgeler/101-5.pdf", "note": "2019" },
            { "name": "Ön cephe", "asset": "resim-00c1f77f23c38466" },
            { "name": "Kurum sayfası", "url": "https://kurum.example/parsel/101-5" }
        ]);
        let point = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
            "p": { "x": 487000, "y": 4420000 }, "attachments": list }),
        );
        let s = to_stored(&point, &none()).unwrap();
        assert_eq!(s.source_kind, "geom");
        assert_eq!(s.attachments, Some(list));
        assert_eq!(
            from_stored(&s).unwrap().base().attachments,
            point.base().attachments
        );
        // An area's definition does not hold them twice.
        let area = entity(
            serde_json::json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {},
            "c": { "x": 0, "y": 0 }, "r": 2, "attachments": [{ "name": "Foto", "file": "a.jpg" }] }),
        );
        let s = to_stored(&area, &none()).unwrap();
        assert!(
            s.cad_definition
                .as_ref()
                .unwrap()
                .get("attachments")
                .is_none()
        );
        assert_eq!(
            from_stored(&s).unwrap().base().attachments,
            area.base().attachments
        );
        // Without any, none; against the contract's rules, refused.
        let plain = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 0, "y": 0 } }),
        );
        assert_eq!(to_stored(&plain, &none()).unwrap().attachments, None);
        let ftp = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
            "p": { "x": 0, "y": 0 }, "attachments": [{ "name": "Tapu", "url": "ftp://a.org/a.pdf" }] }),
        );
        assert_eq!(
            to_stored(&ftp, &none()).unwrap_err(),
            "“Tapu” ekinin adresi http:// ya da https:// ile başlamalı ve boşluk içermemeli"
        );
    }

    #[test]
    fn a_blocks_object_has_no_attachments() {
        // docs/adr/0225 §1: attachments are the drawing's objects', as the file's reader says.
        let block: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "018f3a2b-0000-7000-8000-000000000001", "name": "Direk", "base": { "x": 0, "y": 0 },
            "entities": [{ "kind": "point", "id": 1, "layerId": "", "attrs": {}, "p": { "x": 1, "y": 3 },
                           "attachments": [{ "name": "Foto", "file": "a.jpg" }] }]
        }))
        .unwrap();
        let err = to_stored_block(&block).unwrap_err();
        assert!(err.contains("blok tanımının nesnesinde ek olmaz"), "{err}");
    }

    #[test]
    fn an_objects_own_line_weight_is_a_column_of_its_own() {
        // docs/adr/0139: a line keeps its geometry as source and has no definition to hold it.
        let line = entity(
            serde_json::json!({ "kind": "line", "id": 1, "layerId": "p", "attrs": {}, "lineWeight": 0.35,
            "a": { "x": 0, "y": 0 }, "b": { "x": 10, "y": 0 } }),
        );
        let s = to_stored(&line, &none()).unwrap();
        assert_eq!((s.source_kind, s.line_weight), ("geom", Some(0.35)));
        assert_eq!(from_stored(&s).unwrap().base().line_weight, Some(0.35));
        // A circle's definition does not hold it twice.
        let circle = entity(
            serde_json::json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {}, "lineWeight": 0.0,
            "c": { "x": 0, "y": 0 }, "r": 2 }),
        );
        let s = to_stored(&circle, &none()).unwrap();
        assert_eq!(s.line_weight, Some(0.0));
        assert!(
            s.cad_definition
                .as_ref()
                .unwrap()
                .get("lineWeight")
                .is_none()
        );
        assert_eq!(from_stored(&s).unwrap().base().line_weight, Some(0.0));
        // Without one, none; past 100 mm, refused.
        let plain = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 0, "y": 0 } }),
        );
        assert_eq!(to_stored(&plain, &none()).unwrap().line_weight, None);
        let heavy = entity(
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {}, "lineWeight": 101.0, "p": { "x": 0, "y": 0 } }),
        );
        assert!(
            to_stored(&heavy, &none())
                .unwrap_err()
                .contains("çizgi kalınlığı")
        );
    }

    /// The object read back, its id as it went in (the client numbers objects itself).
    fn back(s: &Stored, id: u32) -> Entity {
        let mut again = from_stored(s).unwrap();
        again.base_mut().id = id;
        again
    }

    /// A closed or wide polyline (docs/adr/0258): straight as it is, its
    /// definition is its source, as the geometry holds neither; a closed
    /// one's line returns to its start.
    #[test]
    fn a_closed_or_wide_polyline_keeps_its_definition() {
        let pts = serde_json::json!([{ "x": 0, "y": 0 }, { "x": 4, "y": 0 }, { "x": 4, "y": 3 }]);
        let closed = entity(
            serde_json::json!({ "kind": "polyline", "id": 3, "layerId": "c", "attrs": {},
            "pts": pts, "closed": true }),
        );
        let wide = entity(
            serde_json::json!({ "kind": "polyline", "id": 3, "layerId": "c", "attrs": {},
            "pts": pts, "widths": [[0.5, 0.5], [0.5, 0.25], [0, 0]] }),
        );
        for e in [&closed, &wide] {
            let s = to_stored(e, &none()).unwrap();
            assert_eq!((s.source_kind, s.kind.as_str()), ("cad", "polyline"));
            assert_eq!(&back(&s, 3), e);
        }
        let line = |e: &Entity| {
            let s = to_stored(e, &none()).unwrap();
            geometry(&s)
        };
        let corner = Coord::xy;
        assert_eq!(
            line(&closed),
            Geometry::Curve(Curve::Line(vec![
                corner(0.0, 0.0),
                corner(4.0, 0.0),
                corner(4.0, 3.0),
                corner(0.0, 0.0)
            ]))
        );
        assert_eq!(
            line(&wide),
            Geometry::Curve(Curve::Line(vec![
                corner(0.0, 0.0),
                corner(4.0, 0.0),
                corner(4.0, 3.0)
            ]))
        );
    }

    #[test]
    fn a_multi_part_area_is_a_multi_polygon() {
        // docs/adr/0143: straight, its MultiPolygon is the source, every part and hole kept.
        let two = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": { "Ada": "101" },
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }, { "x": 30, "y": 10 }],
                "holes": [{ "pts": [{ "x": 25, "y": 1 }, { "x": 28, "y": 1 }, { "x": 28, "y": 4 }] }] }] }),
        );
        let s = to_stored(&two, &none()).unwrap();
        assert_eq!(s.source_kind, "geom");
        let g = geometry(&s);
        assert!(matches!(&g, Geometry::MultiPolygon(p) if p.len() == 2 && p[1].len() == 2));
        assert_eq!(back(&s, 1), two);
        // With an elevation or an arc, the definition is the source and the projection still every part.
        let arced = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }, { "x": 30, "y": 10 }], "bulges": [0, 0.5, 0] }] }),
        );
        let s = to_stored(&arced, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        let g = geometry(&s);
        assert!(matches!(&g, Geometry::MultiPolygon(p) if p.len() == 2));
        assert_eq!(back(&s, 1), arced);
        let high = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }, { "x": 30, "y": 10 }], "zs": [1.5, null, 2.0] }] }),
        );
        let s = to_stored(&high, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        assert_eq!(back(&s, 1), high);
        // An empty part list is kept as it is.
        let empty = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }], "parts": [] }),
        );
        assert_eq!(back(&to_stored(&empty, &none()).unwrap(), 1), empty);
        // A part is refused as the area's own ring would be; a polyline has none.
        let thin = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }] }] }),
        );
        assert!(
            to_stored(&thin, &none())
                .unwrap_err()
                .contains("Alanın parçası")
        );
    }

    #[test]
    fn a_multi_part_polyline_and_a_multi_point_object_are_multi_geometries() {
        // docs/adr/0174: straight and flat, the MultiLineString or the MultiPoint is the source.
        let road = entity(
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": { "Ad": "Yol" },
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }, { "x": 30, "y": 10 }] }] }),
        );
        let s = to_stored(&road, &none()).unwrap();
        assert_eq!(s.source_kind, "geom");
        let g = geometry(&s);
        assert!(
            matches!(&g, Geometry::MultiCurve(l) if l.len() == 2 && matches!(&l[1], Curve::Line(q) if q.len() == 3))
        );
        assert_eq!(back(&s, 1), road);
        let marks = entity(
            serde_json::json!({ "kind": "point", "id": 2, "layerId": "p", "attrs": {},
            "p": { "x": 0, "y": 0 }, "parts": [{ "p": { "x": 5, "y": 5 } }, { "p": { "x": 6, "y": 7 } }] }),
        );
        let s = to_stored(&marks, &none()).unwrap();
        assert_eq!(s.source_kind, "geom");
        let g = geometry(&s);
        assert!(matches!(&g, Geometry::MultiPoint(p) if p.len() == 3));
        assert_eq!(back(&s, 2), marks);
        // With an arc or an elevation, the definition is the source and the projection still every part.
        for json in [
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }],
                "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }], "bulges": [0.5, 0] }] }),
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }],
                "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }], "zs": [1.5, null] }] }),
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
                "p": { "x": 0, "y": 0 }, "z": 100, "parts": [{ "p": { "x": 5, "y": 5 } }] }),
            serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {},
                "p": { "x": 0, "y": 0 }, "parts": [{ "p": { "x": 5, "y": 5 }, "z": -0.5 }] }),
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }], "parts": [] }),
        ] {
            let e = entity(json);
            let s = to_stored(&e, &none()).unwrap();
            assert_eq!(s.source_kind, "cad", "{e:?}");
            assert_eq!(back(&s, 1), e);
        }
        // A part is refused as the polyline's own path would be; it has no holes.
        let short = entity(
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }], "parts": [{ "pts": [{ "x": 20, "y": 0 }] }] }),
        );
        assert!(
            to_stored(&short, &none())
                .unwrap_err()
                .contains("Çoklu çizginin parçası")
        );
        let holed = entity(
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }],
            "parts": [{ "pts": [{ "x": 20, "y": 0 }, { "x": 30, "y": 0 }],
                "holes": [{ "pts": [{ "x": 21, "y": 1 }, { "x": 22, "y": 1 }, { "x": 22, "y": 2 }] }] }] }),
        );
        assert!(
            to_stored(&holed, &none())
                .unwrap_err()
                .contains("adası olamaz")
        );
    }

    #[test]
    fn vertex_elevations_keep_the_definition() {
        // docs/adr/0142: the geometry is 2D; a line's ends, a path's or an area's vertices keep theirs.
        for json in [
            serde_json::json!({ "kind": "line", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 10, "y": 0 }, "za": 12.5 }),
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }], "zs": [null, -0.5] }),
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }],
                "holes": [{ "pts": [{ "x": 5, "y": 1 }, { "x": 8, "y": 1 }, { "x": 8, "y": 4 }], "zs": [1, 2, 3] }] }),
        ] {
            let e = entity(json);
            let s = to_stored(&e, &none()).unwrap();
            assert_eq!(s.source_kind, "cad", "{e:?}");
            assert_eq!(back(&s, 1), e);
        }
    }

    #[test]
    fn vertex_measures_keep_the_definition() {
        // docs/adr/0224 §1: a route's measures are the source's, as its elevations; the projection stays 2D.
        for json in [
            serde_json::json!({ "kind": "line", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 10, "y": 0 }, "mb": 1000.5 }),
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }], "ms": [0, null] }),
            serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }],
                "parts": [{ "pts": [{ "x": 0, "y": 5 }, { "x": 10, "y": 5 }], "ms": [10, 20] }] }),
        ] {
            let e = entity(json);
            let s = to_stored(&e, &none()).unwrap();
            assert_eq!(s.source_kind, "cad", "{e:?}");
            assert_eq!(back(&s, 1), e);
        }
    }

    #[test]
    fn arcs_and_empty_hole_lists_keep_the_definition() {
        let bulged = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 10, "y": 0 }, { "x": 10, "y": 10 }], "bulges": [0, 0.5, 0] }),
        );
        let s = to_stored(&bulged, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        assert!(s.geom.is_some());
        let def = s.cad_definition.as_ref().unwrap();
        assert!(def.get("layerId").is_none() && def.get("bulges").is_some());
        let mut again = from_stored(&s).unwrap();
        if let Entity::Polygon(x) = &mut again {
            x.base.id = 1;
        }
        assert_eq!(again, bulged);
        let empty_holes = entity(
            serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 1, "y": 0 }, { "x": 1, "y": 1 }], "holes": [] }),
        );
        assert_eq!(to_stored(&empty_holes, &none()).unwrap().source_kind, "cad");
    }

    #[test]
    fn construction_lines_have_no_geometry() {
        let x = entity(
            serde_json::json!({ "kind": "xline", "id": 1, "layerId": "y", "attrs": {}, "p": { "x": 1, "y": 2 }, "dir": { "x": 1, "y": 0 } }),
        );
        let s = to_stored(&x, &none()).unwrap();
        assert!(s.geom.is_none() && s.source_kind == "cad");
    }

    #[test]
    fn broken_objects_are_refused_with_a_reason() {
        let cases = [
            (
                serde_json::json!({ "kind": "polygon", "id": 1, "layerId": "p", "attrs": {}, "pts": [{ "x": 0, "y": 0 }, { "x": 1, "y": 0 }] }),
                "en az 3",
            ),
            (
                serde_json::json!({ "kind": "circle", "id": 1, "layerId": "p", "attrs": {}, "c": { "x": 0, "y": 0 }, "r": 0 }),
                "Yarıçap",
            ),
            (
                serde_json::json!({ "kind": "polyline", "id": 1, "layerId": "p", "attrs": {}, "pts": [{ "x": 0, "y": 0 }, { "x": 1, "y": 0 }], "bulges": [0, 0, 1] }),
                "yay sayısı",
            ),
            (
                serde_json::json!({ "kind": "point", "id": 1, "layerId": "", "attrs": {}, "p": { "x": 0, "y": 0 } }),
                "katman",
            ),
            (
                serde_json::json!({ "kind": "point", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 2e9, "y": 0 } }),
                "çok büyük",
            ),
            (
                serde_json::json!({ "kind": "ellipse", "id": 1, "layerId": "p", "attrs": {}, "c": { "x": 0, "y": 0 }, "major": { "x": 1, "y": 0 }, "ratio": 1.5, "t0": 0, "t1": 0 }),
                "oranı",
            ),
            (
                serde_json::json!({ "kind": "text", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 0, "y": 0 }, "text": "A", "height": 2.5, "rotation": 0, "widthFactor": 0 }),
                "genişlik çarpanı",
            ),
        ];
        for (json, why) in cases {
            let err = to_stored(&entity(json), &none()).unwrap_err();
            assert!(err.contains(why), "{err}");
        }
    }

    /// A text's alignment, width factor and mask are kept with it (docs/adr/0145);
    /// an attribute definition's width factor is checked as a text's.
    #[test]
    fn a_texts_extras_are_kept_and_checked() {
        let t = entity(
            serde_json::json!({ "kind": "text", "id": 1, "layerId": "p", "attrs": {}, "p": { "x": 3, "y": 4 }, "text": "Ada 1284",
            "height": 2.5, "rotation": 30, "align": "middleCenter", "widthFactor": 0.8, "mask": true }),
        );
        let s = to_stored(&t, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        let mut again = from_stored(&s).unwrap();
        if let Entity::Text(x) = &mut again {
            x.base.id = 1;
        }
        assert_eq!(again, t);
        let block: BlockDefinition = serde_json::from_value(serde_json::json!({
            "id": "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d0003", "name": "Rögar", "base": { "x": 0, "y": 0 }, "entities": [],
            "attributes": [{ "tag": "NO", "p": { "x": 0, "y": 0 }, "height": 0.5, "rotation": 0, "align": "topLeft", "widthFactor": 150 }]
        }))
        .unwrap();
        let err = to_stored_block(&block).unwrap_err();
        assert!(
            err.contains("1. özniteliği") && err.contains("genişlik çarpanı"),
            "{err}"
        );
    }

    /// A leader (docs/adr/0146): its definition is the source, every field
    /// kept; its geometry the line through its vertices; the file's rules.
    #[test]
    fn a_leader_is_kept_and_projected_as_its_line() {
        let l = entity(
            serde_json::json!({ "kind": "leader", "id": 1, "layerId": "p", "attrs": {},
            "pts": [{ "x": 0, "y": 0 }, { "x": 4, "y": 3 }, { "x": 9, "y": 3 }], "text": "Ø150 PVC",
            "height": 2, "rotation": 30, "arrow": "open", "mask": true }),
        );
        let s = to_stored(&l, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        let g = geometry(&s);
        assert!(
            matches!(&g, Geometry::Curve(Curve::Line(p)) if p.len() == 3 && p[2].x == 9.0 && p[2].y == 3.0),
            "{g:?}"
        );
        assert_eq!(back(&s, 1), l);
        for (json, words) in [
            (
                serde_json::json!({ "kind": "leader", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }], "height": 2, "rotation": 0 }),
                "Kılavuz",
            ),
            (
                serde_json::json!({ "kind": "leader", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 4, "y": 3 }], "height": 0, "rotation": 0 }),
                "Kılavuz yüksekliği",
            ),
            (
                serde_json::json!({ "kind": "leader", "id": 1, "layerId": "p", "attrs": {},
                "pts": [{ "x": 0, "y": 0 }, { "x": 4, "y": 3 }], "text": "", "height": 2, "rotation": 0 }),
                "notu boş",
            ),
        ] {
            let err = to_stored(&entity(json), &none()).unwrap_err();
            assert!(err.contains(words), "{words}: {err}");
        }
    }

    /// The new dimensions (docs/adr/0147): kept with every field, projected
    /// as their defining points; the file's rules.
    #[test]
    fn the_new_dimensions_are_kept_and_checked() {
        let d = entity(
            serde_json::json!({ "kind": "dimension", "id": 1, "layerId": "p", "attrs": {},
            "a": { "x": 0, "y": 0 }, "b": { "x": 40, "y": 0 }, "offset": 1.5, "height": 2,
            "style": "slope", "za": 105.25, "zb": 104.75, "mask": true }),
        );
        let s = to_stored(&d, &none()).unwrap();
        assert_eq!(s.source_kind, "cad");
        assert_eq!(back(&s, 1), d);
        for (json, words) in [
            (
                serde_json::json!({ "kind": "dimension", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 4, "y": 3 }, "offset": 1, "height": 2, "style": "arcLength" }),
                "merkezi (c)",
            ),
            (
                serde_json::json!({ "kind": "dimension", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 4, "y": 3 }, "offset": 1, "height": 2, "style": "slope", "za": 1 }),
                "iki kotu",
            ),
            (
                serde_json::json!({ "kind": "dimension", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 4, "y": 3 }, "offset": 1, "height": 2, "za": 1 }),
                "yalnız eğim",
            ),
            (
                serde_json::json!({ "kind": "dimension", "id": 1, "layerId": "p", "attrs": {},
                "a": { "x": 0, "y": 0 }, "b": { "x": 4, "y": 3 }, "offset": 0, "height": 2,
                "style": "ordinate", "angle": 45 }),
                "0 (Y) ya da 90 (X)",
            ),
        ] {
            let err = to_stored(&entity(json), &none()).unwrap_err();
            assert!(err.contains(words), "{words}: {err}");
        }
    }
}
