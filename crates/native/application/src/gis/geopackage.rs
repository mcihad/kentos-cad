//! A GeoPackage's tables as a drawing's objects and the drawing's layers as GeoPackage tables (docs/adr/0502,
//! plan/gis.md CBS-03, CBS-05, CBS-06): the conversions `file.import.gpkg` and `file.export.gpkg` use, over the
//! `kentos-geopackage` crate. Nothing here writes the document.
//!
//! Geometry: a point and a multi point are a point object (its parts); a line string, a circular string and a compound
//! curve a polyline, each arc of three points its edge's bulge, tan(θ/4), exact; a multi line string and a multi curve
//! a polyline of parts; a polygon and a curve polygon an area with its holes (the closing vertex dropped); a multi
//! polygon and a multi surface an area of parts. Z goes to the vertices' elevations; M to a polyline's measures (an
//! area keeps none: said). A row without geometry, or with an empty one, is a record (docs/adr/0410). A collection is
//! left out, said.
//!
//! Values: NULL is no attribute, an empty text the empty text. How a column reads (docs/adr/0629 §4, [`Reading`]): an
//! integer column holding a value past ±(2⁵³ − 1) is a big integer field; a DATETIME column holding an offset or a
//! fraction a time stamp field (a value without an offset is UTC), else a local date-and-time field without the `Z`;
//! a blob column a binary field (a value past 1 MiB left out, said); KentOS's document of the table
//! (`https://kentos.app/fields/1`) or a database's type (`uuid`, `json`, `jsonb`, `timestamptz`, `numeric`) says a
//! UUID, JSON, time stamp or exact decimal column when its every value is one. Written: a time stamp in UTC.
//!
//! Lasting ids: a row's id is the file's `kentos_uids` (written by KentOS), else UUIDv5 of the table and fid in a
//! namespace of this module: the same row of the same table gets the same id every time.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kentos_commands::LayerGeometry;
use kentos_commands::encoding::base64_encode;
use kentos_commands::identity::uuid_v5;
use kentos_commands::{
    Entity, LayerField, LayerFieldKind, MAX_BINARY, MAX_INTEGER, binary_bytes, check_value,
    instant_moment, instant_utc,
};
use kentos_domain::{Document, Uuid};
use kentos_geopackage as gpkg;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "geopackage/writing.rs"]
mod writing;
use kentos_geopackage::{ColumnKind, Coord, Curve, DataType, GeoPackage, Geometry, Query, Value};
use serde_json::{Value as J, json};
pub use writing::*;

/// The namespace of the ids of rows KentOS did not write (a random UUID, fixed).
const NAMESPACE: [u8; 16] = [
    0x6b, 0x1e, 0x4f, 0x0a, 0x93, 0x27, 0x4c, 0x51, 0x8d, 0x36, 0x2f, 0x7a, 0x10, 0xc4, 0x5e, 0x92,
];

/// A database row's lasting id when the database keeps none (docs/adr/0505): of the database's name, the table
/// (`schema.table`) and the primary key.
pub fn database_row_uid(database: &str, table: &str, key: i64) -> Uuid {
    Uuid::from_bytes(uuid_v5(
        &NAMESPACE,
        format!("pg:{database}/{table}:{key}").as_bytes(),
    ))
}

/// A data layer's row's lasting id while the drawing does not hold it (docs/adr/9124): of the layer's source address,
/// its table and the row's key, the same in every check.
pub fn data_row_uid(address: &str, table: &str, key: i64) -> Uuid {
    Uuid::from_bytes(uuid_v5(
        &NAMESPACE,
        format!("veri:{address}/{table}:{key}").as_bytes(),
    ))
}

/// A row's lasting id when the file keeps none.
pub fn row_uid(table: &str, fid: i64) -> Uuid {
    Uuid::from_bytes(uuid_v5(
        &NAMESPACE,
        format!("gpkg:{table}:{fid}").as_bytes(),
    ))
}

/// A table read.
#[derive(Clone, Debug)]
pub struct TableRead {
    pub name: String,
    /// `gpkg_contents`'s identifier, when it differs from the name.
    pub title: Option<String>,
    pub srs_id: Option<i32>,
    pub fields: Vec<LayerField>,
    /// The objects with their lasting ids; their layer is the table's name.
    pub objects: Vec<(Uuid, Entity)>,
    /// Each object's row, by fid, in the objects' order.
    pub fids: Vec<i64>,
    /// How many rows were read, and of them records.
    pub read: u32,
    pub records: u32,
    /// Rows left out: fid and why.
    pub skipped: Vec<(i64, String)>,
    /// What was not carried, once each.
    pub losses: BTreeSet<String>,
    /// The table's indexes as the layer's (docs/adr/0758 §5).
    pub indexes: Vec<kentos_commands::LayerIndex>,
    /// The geometry type its geometry column declares (`POLYGON`, `MULTILINESTRING` …); none for an attribute table.
    pub geometry: Option<String>,
}

/// The layer type a declared geometry type is (gis-usage-report GIS-008, docs/adr/1074): points, lines (curves too)
/// or areas (curved and multi ones too); none for `GEOMETRY`, a collection or a type KentOS has no family for.
pub fn layer_geometry_of(declared: &str) -> Option<kentos_commands::LayerGeometry> {
    use kentos_commands::LayerGeometry as G;
    let t = declared.trim().to_ascii_uppercase();
    // A Z, M or ZM form is its plain type's (`POINTZ`, `POLYGON Z`).
    let t = t.trim_end_matches(['Z', 'M', ' ']);
    match t {
        "POINT" | "MULTIPOINT" => Some(G::Point),
        "LINESTRING" | "MULTILINESTRING" | "CIRCULARSTRING" | "COMPOUNDCURVE" | "CURVE"
        | "MULTICURVE" => Some(G::Line),
        "POLYGON" | "MULTIPOLYGON" | "CURVEPOLYGON" | "SURFACE" | "MULTISURFACE" | "TRIANGLE"
        | "TIN" | "POLYHEDRALSURFACE" => Some(G::Area),
        _ => None,
    }
}

/// A file read.
#[derive(Clone, Debug)]
pub struct Read {
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
    pub tables: Vec<TableRead>,
    /// Each srs id the tables use, with its organization and id (`EPSG`, 5256), none for an undefined one.
    pub systems: BTreeMap<i32, Option<(String, i32)>>,
    /// The heights' system of an srs id whose definition is compound (docs/adr/0631 §4).
    pub verticals: BTreeMap<i32, kentos_formats::vertical::VerticalCrs>,
}

fn coord_json(c: &Coord) -> J {
    json!({ "x": c.x, "y": c.y })
}

/// The bulge, tan(θ/4), of the arc from `a` through `m` to `b` (counter-clockwise positive; docs/adr/1071), from the
/// angle at `m` rather than the circle's centre: with u = a − m and v = b − m, θ/4 = (π − ∠amb)/2, so the bulge is
/// (v × u) / (|u||v| − u·v). Only differences of the points enter, so map coordinates lose nothing, and
/// three nearly straight points (a buffer's few-micrometre arc) give a bulge near 0 instead of a far centre's
/// rounding; an arc past 180° keeps its sweep and direction. None when two points are one or `a` and `b` meet (a
/// whole circle: one bulge cannot say it).
fn arc_bulge(a: &Coord, m: &Coord, b: &Coord) -> Option<f64> {
    let (ux, uy) = (a.x - m.x, a.y - m.y);
    let (vx, vy) = (b.x - m.x, b.y - m.y);
    let lu = kentos_num::hypot(ux, uy);
    let lv = kentos_num::hypot(vx, vy);
    // Counter-clockwise a → m → b turns left: (m − a) × (b − a), which is v × u.
    let turn = vx * uy - vy * ux;
    let under = lu * lv - (ux * vx + uy * vy);
    if lu == 0.0 || lv == 0.0 || under.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let bulge = turn / under;
    bulge.is_finite().then_some(bulge)
}

/// A curve as vertices, each with its edge's bulge, elevation and measure (the last vertex's bulge 0).
#[derive(Default)]
struct Walk {
    pts: Vec<Coord>,
    bulges: Vec<f64>,
}

impl Walk {
    fn push(&mut self, c: Coord, bulge_before: Option<f64>) {
        if let (Some(b), Some(last)) = (bulge_before, self.bulges.last_mut()) {
            *last = b;
        }
        if self.pts.last().is_some_and(|p| p.x == c.x && p.y == c.y) {
            return;
        }
        self.pts.push(c);
        self.bulges.push(0.0);
    }

    fn add(&mut self, c: &Curve) {
        match c {
            Curve::Line(p) => {
                for q in p {
                    self.push(*q, (!self.pts.is_empty()).then_some(0.0));
                }
            }
            Curve::Arc(p) => {
                if let Some(first) = p.first() {
                    self.push(*first, None);
                }
                let mut i = 0;
                while i + 2 < p.len() {
                    let b = arc_bulge(&p[i], &p[i + 1], &p[i + 2]).unwrap_or(0.0);
                    self.push(p[i + 2], Some(b));
                    i += 2;
                }
            }
            Curve::Compound(parts) => parts.iter().for_each(|c| self.add(c)),
        }
    }

    /// A closed ring: the closing vertex dropped, its bulge the last edge's.
    fn close(mut self) -> Walk {
        if self.pts.len() > 1
            && let (Some(f), Some(l)) = (self.pts.first(), self.pts.last())
            && f.x == l.x
            && f.y == l.y
        {
            // The edge into the dropped vertex is the closing edge: its bulge stays on the vertex before it.
            self.pts.pop();
            self.bulges.pop();
        }
        self
    }

    fn of(c: &Curve) -> Walk {
        let mut p = Walk::default();
        p.add(c);
        p
    }
}

fn path_fields(p: &Walk, measures: bool, out: &mut serde_json::Map<String, J>) {
    out.insert(
        "pts".into(),
        J::Array(p.pts.iter().map(coord_json).collect()),
    );
    if p.bulges.iter().any(|b| *b != 0.0) {
        out.insert("bulges".into(), json!(p.bulges));
    }
    if p.pts.iter().any(|c| c.z.is_some_and(f64::is_finite)) {
        out.insert(
            "zs".into(),
            J::Array(
                p.pts
                    .iter()
                    .map(|c| c.z.filter(|z| z.is_finite()).map_or(J::Null, |z| json!(z)))
                    .collect(),
            ),
        );
    }
    if measures && p.pts.iter().any(|c| c.m.is_some_and(f64::is_finite)) {
        out.insert(
            "ms".into(),
            J::Array(
                p.pts
                    .iter()
                    .map(|c| c.m.filter(|m| m.is_finite()).map_or(J::Null, |m| json!(m)))
                    .collect(),
            ),
        );
    }
}

fn ring_json(p: &Walk) -> J {
    let mut m = serde_json::Map::new();
    path_fields(p, false, &mut m);
    J::Object(m)
}

fn has_m(c: &Curve) -> bool {
    let p = Walk::of(c);
    p.pts.iter().any(|c| c.m.is_some_and(f64::is_finite))
}

/// One surface's outer ring and holes as JSON fields.
fn surface_fields(rings: &[Curve], out: &mut serde_json::Map<String, J>) {
    let mut it = rings.iter().map(|r| Walk::of(r).close());
    if let Some(outer) = it.next() {
        path_fields(&outer, false, out);
    }
    let holes: Vec<J> = it.map(|h| ring_json(&h)).collect();
    if !holes.is_empty() {
        out.insert("holes".into(), J::Array(holes));
    }
}

/// The geometry's fields of an object's JSON and its kind; none for a geometry the drawing has no object for.
fn geometry_json(
    g: &Geometry,
    losses: &mut BTreeSet<String>,
) -> Option<(&'static str, serde_json::Map<String, J>)> {
    let mut m = serde_json::Map::new();
    match g {
        Geometry::Point(Some(c)) => {
            m.insert("p".into(), coord_json(c));
            if let Some(z) = c.z.filter(|z| z.is_finite()) {
                m.insert("z".into(), json!(z));
            }
            if c.m.is_some() {
                losses.insert("noktanın ölçüsü (M) alınmadı".into());
            }
            Some(("point", m))
        }
        Geometry::MultiPoint(ps) if !ps.is_empty() => {
            let first = ps[0];
            m.insert("p".into(), coord_json(&first));
            if let Some(z) = first.z.filter(|z| z.is_finite()) {
                m.insert("z".into(), json!(z));
            }
            if ps.len() > 1 {
                let parts: Vec<J> = ps[1..]
                    .iter()
                    .map(|c| {
                        let mut q = serde_json::Map::new();
                        q.insert("p".into(), coord_json(c));
                        if let Some(z) = c.z.filter(|z| z.is_finite()) {
                            q.insert("z".into(), json!(z));
                        }
                        J::Object(q)
                    })
                    .collect();
                m.insert("parts".into(), J::Array(parts));
            }
            Some(("point", m))
        }
        Geometry::Curve(c) => {
            let p = Walk::of(c);
            if p.pts.len() < 2 {
                return None;
            }
            path_fields(&p, true, &mut m);
            Some(("polyline", m))
        }
        Geometry::MultiCurve(cs) if !cs.is_empty() => {
            let mut paths = cs.iter().map(Walk::of).filter(|p| p.pts.len() >= 2);
            let first = paths.next()?;
            path_fields(&first, true, &mut m);
            let parts: Vec<J> = paths
                .map(|p| {
                    let mut q = serde_json::Map::new();
                    path_fields(&p, true, &mut q);
                    J::Object(q)
                })
                .collect();
            if !parts.is_empty() {
                m.insert("parts".into(), J::Array(parts));
            }
            Some(("polyline", m))
        }
        Geometry::Polygon(rings) if !rings.is_empty() => {
            if rings.iter().any(has_m) {
                losses.insert("alanın köşelerinin ölçüsü (M) alınmadı: alan rota değildir".into());
            }
            surface_fields(rings, &mut m);
            Some(("polygon", m))
        }
        Geometry::MultiPolygon(polys) if !polys.is_empty() => {
            if polys.iter().flatten().any(has_m) {
                losses.insert("alanın köşelerinin ölçüsü (M) alınmadı: alan rota değildir".into());
            }
            let mut it = polys.iter().filter(|r| !r.is_empty());
            let first = it.next()?;
            surface_fields(first, &mut m);
            let parts: Vec<J> = it
                .map(|rings| {
                    let mut q = serde_json::Map::new();
                    surface_fields(rings, &mut q);
                    J::Object(q)
                })
                .collect();
            if !parts.is_empty() {
                m.insert("parts".into(), J::Array(parts));
            }
            Some(("polygon", m))
        }
        _ => None,
    }
}

/// A data layer's value as the drawing's attributes keep it (docs/adr/9101 §6): a text, a number as the source wrote
/// it, yes or no as `true`/`false`, a date and time to the second; none for an empty value, a number that is not
/// finite and bytes.
pub fn attribute_text(v: &kentos_data::Value) -> Option<String> {
    use kentos_data::Value;
    Some(match v {
        Value::Null => return None,
        Value::Bool(b) => if *b { "true" } else { "false" }.to_owned(),
        Value::Real(r) if !r.is_finite() => return None,
        Value::DateTime(t) => t.chars().take(19).collect(),
        Value::Blob(_) => return None,
        other => other.to_string(),
    })
}

/// A row of a data layer's table as an object of the layer `layer` (docs/adr/9101 §6): drawn as the view asks for it,
/// never written into the drawing. `id` is its place in the part being built, `attrs` its values as the drawing's
/// attributes keep them. None for a geometry the drawing has no object for (an empty one, a collection).
pub fn object_of(
    g: &Geometry,
    layer: &str,
    id: u32,
    attrs: serde_json::Map<String, J>,
) -> Option<Entity> {
    let mut losses = BTreeSet::new();
    let (kind, fields) = geometry_json(g, &mut losses)?;
    let mut e = serde_json::Map::with_capacity(fields.len() + 4);
    e.insert("id".into(), json!(id));
    e.insert("layerId".into(), J::String(layer.to_owned()));
    e.insert("attrs".into(), J::Object(attrs));
    e.extend(fields);
    e.insert("kind".into(), J::String(kind.into()));
    serde_json::from_value(J::Object(e)).ok()
}

/// KentOS's document of a table's fields (docs/adr/0629 §4): the kinds a GeoPackage's column types do not say,
/// `{"kinds": {"column": "kind"}}`, on the table.
pub const FIELDS_STANDARD: &str = "https://kentos.app/fields/1";

/// How a column's cells read into the drawing (docs/adr/0629 §4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reading {
    /// docs/adr/0502's rules.
    Plain,
    /// 64-bit whole numbers: a big integer field.
    Big,
    /// Times with their offsets (none: UTC): a time stamp field.
    Instant,
    Uuid,
    Json,
    /// Numbers written exactly (a database's `numeric`): a decimal field.
    Exact,
    /// Bytes: a binary field.
    Binary,
}

/// What a column's declared type says of its values (a database's type; a GeoPackage's are all plain).
fn hint_of_decl(decl: &str) -> Option<LayerFieldKind> {
    let d = decl.trim().to_ascii_lowercase();
    let base = d.split('(').next().unwrap_or_default().trim();
    match base {
        "uuid" => Some(LayerFieldKind::Uuid),
        "json" | "jsonb" => Some(LayerFieldKind::Json),
        "timestamptz" | "timestamp with time zone" => Some(LayerFieldKind::Instant),
        "numeric" | "decimal" => Some(LayerFieldKind::Decimal),
        _ => None,
    }
}

/// A text as the kind's canonical text, when it is one (a time stamp without an offset is UTC).
fn canonical_as(kind: LayerFieldKind, t: &str) -> Option<String> {
    let field = LayerField::new("", kind);
    let t = t.trim();
    if t.is_empty() {
        return None;
    }
    match check_value(&field, t) {
        Ok(v) if !v.is_empty() => Some(v),
        _ if kind == LayerFieldKind::Instant => check_value(&field, &format!("{t}Z"))
            .ok()
            .filter(|v| !v.is_empty()),
        _ => None,
    }
}

/// Whether a DATETIME text holds more than a local field keeps: an offset other than `Z`, or a fraction.
fn zoned(t: &str) -> bool {
    t.len() > 19 && &t[19..] != "Z"
}

/// The reading of column `i` with `rows`' values, a document's kind `hint` beside its declared type's.
fn reading_of(
    c: &gpkg::Column,
    i: usize,
    rows: &[gpkg::Row],
    hint: Option<LayerFieldKind>,
) -> Reading {
    let hint = hint.or_else(|| hint_of_decl(&c.decl));
    // A type that says its times are local (a Parquet timestamp not adjusted to UTC): a fraction makes no moment.
    let local = matches!(
        c.decl.trim().to_ascii_lowercase().as_str(),
        "timestamp" | "timestamp without time zone"
    );
    let texts = || {
        rows.iter().filter_map(move |r| match &r.values[i] {
            Value::Text(t) => Some(t.as_str()),
            _ => None,
        })
    };
    let all_fit = |kind| {
        rows.iter().all(|r| match &r.values[i] {
            Value::Null => true,
            Value::Text(t) => canonical_as(kind, t).is_some(),
            Value::Integer(_) => kind == LayerFieldKind::BigInt,
            _ => false,
        })
    };
    match (&c.kind, hint) {
        (ColumnKind::Blob(_), _) => Reading::Binary,
        (ColumnKind::Integer, Some(LayerFieldKind::BigInt)) => Reading::Big,
        (ColumnKind::Integer, _)
            if rows.iter().any(
                |r| matches!(r.values[i], Value::Integer(v) if v.unsigned_abs() > MAX_INTEGER),
            ) =>
        {
            Reading::Big
        }
        (ColumnKind::DateTime, Some(LayerFieldKind::Instant)) => Reading::Instant,
        (ColumnKind::DateTime, _) if !local && texts().any(zoned) => Reading::Instant,
        (ColumnKind::Text(_) | ColumnKind::Other(_), Some(kind)) if all_fit(kind) => match kind {
            LayerFieldKind::Uuid => Reading::Uuid,
            LayerFieldKind::Json => Reading::Json,
            LayerFieldKind::Instant => Reading::Instant,
            LayerFieldKind::BigInt => Reading::Big,
            LayerFieldKind::Decimal => Reading::Exact,
            _ => Reading::Plain,
        },
        _ => Reading::Plain,
    }
}

/// The kinds KentOS's document gives a table's columns (docs/adr/0629 §4); none without one.
pub(crate) fn field_hints(
    gp: &GeoPackage,
    table: &str,
) -> Result<BTreeMap<String, LayerFieldKind>, String> {
    let mut out = BTreeMap::new();
    for (standard, text) in gp.metadata(table).map_err(|e| e.0)? {
        if standard != FIELDS_STANDARD {
            continue;
        }
        let Ok(doc) = serde_json::from_str::<J>(&text) else {
            continue;
        };
        for (column, kind) in doc["kinds"].as_object().into_iter().flatten() {
            if let Some(k) = kind.as_str().and_then(LayerFieldKind::from_name) {
                out.insert(column.clone(), k);
            }
        }
    }
    Ok(out)
}

/// KentOS's document of the kinds of a table's columns its types do not say (docs/adr/0629 §4); none when every field
/// is of a kind a GeoPackage says itself.
pub(crate) fn field_document(
    fields: &[LayerField],
    columns: &[(String, String)],
) -> Option<String> {
    let kinds: serde_json::Map<String, J> = fields
        .iter()
        .filter(|f| f.kind.is_wide())
        .filter_map(|f| {
            let column = columns.iter().find(|(k, _)| *k == f.name)?;
            Some((column.1.clone(), J::String(f.kind.name().to_owned())))
        })
        .collect();
    (!kinds.is_empty()).then(|| json!({ "kinds": kinds }).to_string())
}

/// A field of a column read so; none for a blob column read plainly (never: a blob is binary).
fn field_of(c: &gpkg::Column, reading: Reading) -> Option<LayerField> {
    let (kind, length) = match (reading, &c.kind) {
        (Reading::Big, _) => (LayerFieldKind::BigInt, None),
        (Reading::Instant, _) => (LayerFieldKind::Instant, None),
        (Reading::Uuid, _) => (LayerFieldKind::Uuid, None),
        (Reading::Json, _) => (LayerFieldKind::Json, None),
        (Reading::Exact, _) => (LayerFieldKind::Decimal, None),
        (Reading::Binary, _) => (LayerFieldKind::Binary, None),
        (Reading::Plain, ColumnKind::Integer) => (LayerFieldKind::Integer, None),
        (Reading::Plain, ColumnKind::Real) => (LayerFieldKind::Decimal, None),
        (Reading::Plain, ColumnKind::Boolean) => (LayerFieldKind::Boolean, None),
        (Reading::Plain, ColumnKind::Date) => (LayerFieldKind::Date, None),
        (Reading::Plain, ColumnKind::DateTime) => (LayerFieldKind::DateTime, None),
        (Reading::Plain, ColumnKind::Text(n)) => (LayerFieldKind::Text, *n),
        (Reading::Plain, ColumnKind::Blob(_)) => return None,
        (Reading::Plain, ColumnKind::Other(_)) => (LayerFieldKind::Text, None),
    };
    let mut f = json!({ "name": c.name, "kind": kind });
    if let Some(n) = length {
        f["length"] = json!(n);
    }
    // A database's numeric(p, s) keeps s decimals (docs/adr/0755 §3): the field takes no more, so a constraint judged
    // on its value judges what the table holds.
    if kind == LayerFieldKind::Decimal
        && let Some(s) = numeric_scale(&c.decl)
    {
        f["scale"] = json!(s);
    }
    // The table's rules (docs/adr/0750): NOT NULL without a default is a required field; a literal default is the
    // field's, a new object takes it; a default the database works out (`now()`, `uuidv7()`) it gives a new row itself.
    if c.not_null && c.default.is_none() {
        f["required"] = json!(true);
    }
    if let Some(d) = c
        .default
        .as_deref()
        .and_then(literal_default)
        .and_then(|t| default_as(kind, &t))
    {
        f["default"] = json!(d);
    }
    serde_json::from_value(f).ok()
}

/// The decimals a `numeric(p, s)` or `decimal(p, s)` type keeps, when they are a field's (at most
/// [`kentos_commands::MAX_SCALE`]).
fn numeric_scale(decl: &str) -> Option<u32> {
    let d = decl.trim().to_ascii_lowercase();
    let inner = d
        .strip_prefix("numeric")
        .or_else(|| d.strip_prefix("decimal"))?
        .trim()
        .strip_prefix('(')?
        .strip_suffix(')')?;
    let (_, s) = inner.split_once(',')?;
    s.trim()
        .parse::<u32>()
        .ok()
        .filter(|s| *s <= kentos_commands::MAX_SCALE)
}

/// A column's default as a value, when it is a literal (docs/adr/0750): a quoted text (`'İlçe'`,
/// `'İlçe'::character varying`), a number (`0`, `(-1)`, `2.5::numeric`), `true` or `false`, as PostgreSQL's
/// `pg_get_expr` and SQLite's `table_info` write it; none for NULL and for an expression the database works out
/// (`now()`, `uuidv7()`, `nextval(…)`, `CURRENT_TIMESTAMP`), which it gives a new row itself.
pub fn literal_default(sql: &str) -> Option<String> {
    let mut t = sql.trim();
    while t.len() >= 2 && t.starts_with('(') && t.ends_with(')') && closes_last(t) {
        t = t[1..t.len() - 1].trim();
    }
    let t = before_cast(t).trim();
    if let Some(rest) = t.strip_prefix('\'') {
        let mut out = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(c) = chars.next() {
            if c != '\'' {
                out.push(c);
            } else if chars.peek() == Some(&'\'') {
                chars.next();
                out.push('\'');
            } else {
                return chars.next().is_none().then_some(out);
            }
        }
        return None;
    }
    match t.to_ascii_lowercase().as_str() {
        "true" => return Some("true".into()),
        "false" => return Some("false".into()),
        _ => {}
    }
    let n = t.trim_start_matches('(').trim_end_matches(')').trim();
    let numeric = !n.is_empty()
        && n.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E'))
        && n.parse::<f64>().is_ok_and(f64::is_finite);
    numeric.then(|| n.to_owned())
}

/// Whether the `(` that starts `t` closes at its last character (not `(a) + (b)`), quotes skipped.
fn closes_last(t: &str) -> bool {
    let mut depth = 0i32;
    let mut quoted = false;
    for (i, c) in t.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => {
                depth -= 1;
                if depth == 0 {
                    return i + 1 == t.len();
                }
            }
            _ => {}
        }
    }
    false
}

/// `t` before its first cast (`::`) outside quotes and parentheses.
fn before_cast(t: &str) -> &str {
    let mut depth = 0i32;
    let mut quoted = false;
    let bytes = t.as_bytes();
    for (i, c) in t.char_indices() {
        match c {
            '\'' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            ':' if !quoted && depth == 0 && bytes.get(i + 1) == Some(&b':') => return &t[..i],
            _ => {}
        }
    }
    t
}

/// A literal default in the canonical text of the field's kind; none when it does not read as one. A boolean's
/// `0` and `1` are SQLite's false and true.
fn default_as(kind: LayerFieldKind, t: &str) -> Option<String> {
    let t = match (kind, t) {
        (LayerFieldKind::Boolean, "0") => "false",
        (LayerFieldKind::Boolean, "1") => "true",
        _ => t,
    };
    if t.is_empty() && kind == LayerFieldKind::Text {
        return None;
    }
    canonical_as(kind, t)
}

/// A cell as the attribute it reads as on a layer whose field for its column is of `field`'s kind (docs/adr/0750): the
/// values a table gave a new row's columns left to their defaults.
pub(crate) fn field_text(
    v: &Value,
    c: &gpkg::Column,
    field: Option<LayerFieldKind>,
) -> Option<String> {
    let mut quiet = BTreeSet::new();
    value_text(v, &c.kind, reading_for(field), &mut quiet, &c.name)
}

/// The reading a layer's field of `field`'s kind gives its column (a plain one when the layer has no such field).
fn reading_for(field: Option<LayerFieldKind>) -> Reading {
    match field {
        Some(LayerFieldKind::BigInt) => Reading::Big,
        Some(LayerFieldKind::Instant) => Reading::Instant,
        Some(LayerFieldKind::Uuid) => Reading::Uuid,
        Some(LayerFieldKind::Json) => Reading::Json,
        Some(LayerFieldKind::Binary) => Reading::Binary,
        // A blob column the layer has no field for is not read (docs/adr/0512): only the same with the same.
        _ => Reading::Plain,
    }
}

/// Shortest text of a double that reads back to it, without an exponent.
fn decimal_text(r: f64) -> String {
    let s = format!("{r}");
    if s.contains('e') || s.contains('E') {
        format!("{r:.17}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    } else {
        s
    }
}

/// A cell as the attribute's text; none for NULL.
fn value_text(
    v: &Value,
    kind: &ColumnKind,
    reading: Reading,
    losses: &mut BTreeSet<String>,
    col: &str,
) -> Option<String> {
    let as_kind = |k: LayerFieldKind, t: &str| canonical_as(k, t).unwrap_or_else(|| t.to_owned());
    match (reading, v) {
        (_, Value::Null) => return None,
        (Reading::Big, Value::Integer(i)) => return Some(i.to_string()),
        (Reading::Big, Value::Text(t)) => return Some(as_kind(LayerFieldKind::BigInt, t)),
        (Reading::Instant, Value::Text(t)) => return Some(as_kind(LayerFieldKind::Instant, t)),
        (Reading::Uuid, Value::Text(t)) => return Some(as_kind(LayerFieldKind::Uuid, t)),
        (Reading::Json, Value::Text(t)) => return Some(as_kind(LayerFieldKind::Json, t)),
        (Reading::Exact, Value::Text(t)) => return Some(as_kind(LayerFieldKind::Decimal, t)),
        (Reading::Binary, Value::Blob(b)) if b.len() > MAX_BINARY => {
            losses.insert(format!(
                "“{col}” sütununun 1 MiB'ı aşan ikili değerleri alınmadı"
            ));
            return None;
        }
        (Reading::Binary, Value::Blob(b)) => return Some(base64_encode(b)),
        _ => {}
    }
    let wide = reading == Reading::Big;
    match (v, kind) {
        (Value::Null, _) => None,
        (Value::Integer(i), ColumnKind::Boolean) => {
            Some(if *i != 0 { "true" } else { "false" }.into())
        }
        (Value::Integer(i), _) if wide => Some(i.to_string()),
        (Value::Integer(i), ColumnKind::Real) => Some(decimal_text(*i as f64)),
        (Value::Integer(i), _) => Some(i.to_string()),
        (Value::Real(r), _) if r.is_finite() => Some(decimal_text(*r)),
        (Value::Real(_), _) => {
            losses.insert(format!("“{col}” sütununun sonlu olmayan sayıları alınmadı"));
            None
        }
        (Value::Text(t), ColumnKind::DateTime) => {
            // `YYYY-MM-DDTHH:MM:SS[.fff][Z|±hh:mm]`: the local field keeps the date and time of day.
            let base: String = t.chars().take(19).collect();
            if t.len() > 19 {
                let rest = &t[19..];
                if rest != "Z" && !rest.is_empty() {
                    losses.insert(format!(
                        "“{col}” sütununun saat dilimi ya da saniyenin kesri alınmadı: tarih ve saat alanı yerel saattir"
                    ));
                }
            }
            Some(base.replace(' ', "T"))
        }
        (Value::Text(t), _) => Some(t.clone()),
        (Value::Blob(_), _) => {
            losses.insert(format!("“{col}” sütununun ikili değerleri alınmadı"));
            None
        }
    }
}

/// A cell as the attribute's text by its column's declared type alone (docs/adr/0634 §1): a derived row taken back.
pub(crate) fn cell_text(v: &Value, kind: &ColumnKind) -> Option<String> {
    let mut losses = BTreeSet::new();
    value_text(v, kind, Reading::Plain, &mut losses, "")
}

/// Whether two cells of a column mean the same to the drawing (plan/gis.md CBS-06, docs/adr/0512): both read to the same
/// attribute text. An integer is compared by its digits (past 2⁵³ as well), a double by the text it reads back to, a
/// time by its date and time of day (a zone the drawing does not keep is not a change: a row is not written over for
/// it), NULL only with NULL.
pub(crate) fn same_cell(a: &Value, b: &Value, kind: &ColumnKind) -> bool {
    same_cell_as(a, b, kind, None)
}

/// [`same_cell`] for the layer's field of `field`'s kind (docs/adr/0629 §4): a time stamp is the same moment, a UUID the
/// same digits, JSON the same canonical text, binary the same bytes.
pub(crate) fn same_cell_as(
    a: &Value,
    b: &Value,
    kind: &ColumnKind,
    field: Option<LayerFieldKind>,
) -> bool {
    let reading = reading_for(field);
    if reading == Reading::Binary {
        return a == b;
    }
    let mut quiet = BTreeSet::new();
    let (ta, tb) = (
        value_text(a, kind, reading, &mut quiet, ""),
        value_text(b, kind, reading, &mut quiet, ""),
    );
    if reading == Reading::Instant
        && let (Some(x), Some(y)) = (&ta, &tb)
        && let (Some(mx), Some(my)) = (instant_moment(x), instant_moment(y))
    {
        return mx == my;
    }
    ta == tb
}

/// Reads the tables `wanted` names (every feature and attribute table when none).
pub fn read(path: &Path, wanted: Option<&[String]>) -> Result<Read, String> {
    read_in(path, wanted, None).map_err(String::from)
}

/// [`read`], only the rows whose box meets `area` (in the tables' own system; docs/adr/0510) when one is given.
pub fn read_in(
    path: &Path,
    wanted: Option<&[String]>,
    area: Option<[f64; 4]>,
) -> Result<Read, crate::table_fault::TableFault> {
    // The file's digest read a piece at a time: a large file is not held whole beside its rows (plan/gis.md CBS-42),
    // and known again while the file is the same (docs/adr/0597).
    let (size, sha256) = crate::file_digest::sha256(path)
        .map_err(|e| format!("“{}” okunamadı: {e}", path.display()))?;
    let gp = GeoPackage::open(path, false).map_err(|e| e.0)?;
    let layers = gp.layers().map_err(|e| e.0)?;
    if let Some(w) = wanted
        && let Some(missing) = w.iter().find(|t| !layers.iter().any(|l| &l.name == *t))
    {
        return Err(crate::table_fault::TableFault::Missing(missing.clone()));
    }
    // The `layer_styles` table and the related tables' mappings are no data of their own: their content comes in as the layers'
    // looks and reference fields (docs/adr/0627 §6, §7); such a table is read only when it is named.
    let beside: BTreeSet<String> = match wanted {
        Some(_) => BTreeSet::new(),
        None => gp.side_tables().map_err(|e| e.0)?,
    };
    let mut tables = Vec::new();
    let mut systems = BTreeMap::new();
    let mut verticals = BTreeMap::new();
    for layer in layers {
        let chosen = match wanted {
            Some(w) => w.contains(&layer.name),
            None => {
                matches!(layer.data_type, DataType::Features | DataType::Attributes)
                    && !beside.contains(&layer.name)
            }
        };
        if !chosen {
            continue;
        }
        if let Some(id) = layer.srs_id
            && !systems.contains_key(&id)
        {
            let srs = gp
                .srs(id)
                .map_err(|e| e.0)?
                .filter(|s| s.definition != "undefined" && id > 0);
            let org = srs.as_ref().map(|s| {
                let org = (s.organization.to_ascii_uppercase(), s.organization_id);
                if org.0 == "EPSG" {
                    return org;
                }
                // A compound system a writer keeps under its own id (organization NONE): its horizontal half's EPSG code
                // from its definition, as a .prj's is read (docs/adr/0631 §4).
                match kentos_formats::shp::prj::read(s.definition.as_bytes()).srid {
                    Some(code) if s.definition.to_ascii_uppercase().starts_with("COMPD_CS") => {
                        ("EPSG".to_owned(), i32::try_from(code).unwrap_or(0))
                    }
                    _ => org,
                }
            });
            if let Some(v) = srs
                .as_ref()
                .and_then(|s| kentos_formats::vertical::vertical_of(&s.definition))
            {
                verticals.insert(id, v);
            }
            systems.insert(id, org);
        }
        let rows = gp
            .rows(
                &layer,
                &Query {
                    bbox: area,
                    ..Query::default()
                },
            )
            .map_err(|e| e.0)?;
        // A part's rows take only their own lasting ids, not the table's every one (docs/adr/0597).
        let uids = match area {
            Some(_) => {
                let fids: Vec<i64> = rows.iter().map(|r| r.fid).collect();
                gp.uids_of(&layer.name, &fids)
            }
            None => gp.uids(&layer.name),
        }
        .map_err(|e| e.0)?;
        let name = layer.name.clone();
        let hints = field_hints(&gp, &layer.name)?;
        let mut table =
            table_of_rows_hinted(&layer, &rows, &uids, &|fid| row_uid(&name, fid), &hints)?;
        // The fields' rules the file keeps: KentOS's own document, else the schema extension (docs/adr/1075).
        crate::gpkg_fields::take_rules(&gp, &layer.name, &mut table.fields)?;
        // The table's indexes (docs/adr/0758 §5); one that cannot be read is no index of the layer.
        let read = gp.indexes(&layer.name).unwrap_or_default();
        table.indexes = layer_indexes_of(&layer.name, &table.fields, &read);
        tables.push(table);
    }
    Ok(Read {
        file: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        bytes: size,
        sha256,
        tables,
        systems,
        verticals,
    })
}

/// Rows worth another thread when made into objects (docs/adr/0757 §2).
const ROWS_SPLIT: usize = 1 << 11;

/// A table's row made into an object: its lasting id, the object, its row's fid and whether it is a record; or its
/// fid and why it was left out. Nearly every row is an object, moved on as it is: boxing it would allocate once more
/// for each.
#[allow(clippy::large_enum_variant)]
enum Made {
    Object(Uuid, Entity, i64, bool),
    Skipped(i64, String),
}

/// A part of the rows made into objects, with the losses said on the way; or the first refusal.
type Part = Result<(Vec<Made>, BTreeSet<String>), String>;

/// A table's rows as the drawing's objects (docs/adr/0502 §3; a PostGIS table's too, docs/adr/0505): each row an
/// object or a record with its lasting id (`uids`, else `uid_of` its fid), the columns as fields, what does not come
/// over said.
pub fn table_of_rows(
    layer: &gpkg::Layer,
    rows: &[gpkg::Row],
    uids: &std::collections::HashMap<i64, String>,
    uid_of: &(dyn Fn(i64) -> Uuid + Sync),
) -> Result<TableRead, String> {
    table_of_rows_hinted(layer, rows, uids, uid_of, &BTreeMap::new())
}

/// [`table_of_rows`] with the kinds a document of the file gives its columns (`hints`, by column name; docs/adr/0629
/// §4).
pub fn table_of_rows_hinted(
    layer: &gpkg::Layer,
    rows: &[gpkg::Row],
    uids: &std::collections::HashMap<i64, String>,
    uid_of: &(dyn Fn(i64) -> Uuid + Sync),
    hints: &BTreeMap<String, LayerFieldKind>,
) -> Result<TableRead, String> {
    let mut losses = BTreeSet::new();
    let wide: Vec<Reading> = layer
        .columns
        .iter()
        .enumerate()
        .map(|(i, c)| reading_of(c, i, rows, hints.get(&c.name).copied()))
        .collect();
    let mut fields = Vec::new();
    for (c, w) in layer.columns.iter().zip(&wide) {
        match field_of(c, *w) {
            Some(f) => fields.push(f),
            None => {
                losses.insert(format!("“{}” ikili sütunu alınmadı", c.name));
            }
        }
    }
    // A row as an object, or why it is left out; the losses it had said into `losses`.
    let convert = |row: &gpkg::Row, losses: &mut BTreeSet<String>| -> Result<Made, String> {
        let mut attrs = serde_json::Map::new();
        for ((c, v), w) in layer.columns.iter().zip(&row.values).zip(&wide) {
            if let Some(t) = value_text(v, &c.kind, *w, losses, &c.name) {
                attrs.insert(c.name.clone(), J::String(t));
            }
        }
        let mut e = serde_json::Map::new();
        e.insert("id".into(), json!(0));
        e.insert("layerId".into(), J::String(layer.name.clone()));
        e.insert("attrs".into(), J::Object(attrs));
        let kind = match &row.geometry {
            None => "record",
            Some(Err(why)) => {
                return Ok(Made::Skipped(
                    row.fid,
                    format!("geometrisi okunamadı: {why}"),
                ));
            }
            Some(Ok(g)) if g.is_empty() => "record",
            Some(Ok(g)) => match geometry_json(g, losses) {
                Some((kind, fields)) => {
                    e.extend(fields);
                    kind
                }
                None => {
                    return Ok(Made::Skipped(
                        row.fid,
                        format!("{} geometrisinin çizimde karşılığı yok", g.type_name()),
                    ));
                }
            },
        };
        e.insert("kind".into(), J::String(kind.into()));
        let entity: Entity = serde_json::from_value(J::Object(e)).map_err(|why| {
            format!(
                "“{}” tablosunun {} numaralı satırı: {why}",
                layer.name, row.fid
            )
        })?;
        let uid = uids
            .get(&row.fid)
            .and_then(|u| Uuid::parse_str(u).ok())
            .unwrap_or_else(|| uid_of(row.fid));
        Ok(Made::Object(uid, entity, row.fid, kind == "record"))
    };
    // The rows split across the machine's threads (docs/adr/0757 §2: a bound table's 50 000 rows of 28 columns took
    // 0,66 s on one), each part's objects in the rows' order and the first refusal in that order.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let parts: Vec<Part> = if threads < 2 || rows.len() < ROWS_SPLIT {
        let mut part_losses = BTreeSet::new();
        vec![
            rows.iter()
                .map(|row| convert(row, &mut part_losses))
                .collect::<Result<Vec<_>, _>>()
                .map(|made| (made, part_losses)),
        ]
    } else {
        let piece = rows.len().div_ceil(threads);
        let convert = &convert;
        std::thread::scope(|scope| {
            let handles: Vec<_> = rows
                .chunks(piece)
                .map(|part| {
                    scope.spawn(move || {
                        let mut part_losses = BTreeSet::new();
                        part.iter()
                            .map(|row| convert(row, &mut part_losses))
                            .collect::<Result<Vec<_>, _>>()
                            .map(|made| (made, part_losses))
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|h| {
                    h.join()
                        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
                })
                .collect()
        })
    };
    let mut objects = Vec::with_capacity(rows.len());
    let mut fids = Vec::with_capacity(rows.len());
    let mut skipped = Vec::new();
    let mut records = 0;
    for part in parts {
        let (made, part_losses) = part?;
        losses.extend(part_losses);
        for m in made {
            match m {
                Made::Object(uid, entity, fid, record) => {
                    records += u32::from(record);
                    objects.push((uid, entity));
                    fids.push(fid);
                }
                Made::Skipped(fid, why) => skipped.push((fid, why)),
            }
        }
    }
    Ok(TableRead {
        title: layer.identifier.clone().filter(|i| i != &layer.name),
        name: layer.name.clone(),
        srs_id: layer.srs_id,
        fields,
        objects,
        fids,
        read: rows.len() as u32,
        records,
        skipped,
        losses,
        indexes: Vec::new(),
        geometry: layer.geometry.as_ref().map(|g| g.type_name.clone()),
    })
}

/// A table's indexes as the layer's (docs/adr/0758 §5): an index over columns that are all its fields (not the fid,
/// not the geometry, none holding bytes), named without the table's name before it; a UNIQUE constraint's by its
/// columns. A name met again gets a number after it; the same columns twice are one index, unique when either was.
pub(crate) fn layer_indexes_of(
    table: &str,
    fields: &[LayerField],
    read: &[gpkg::indexes::Index],
) -> Vec<kentos_commands::LayerIndex> {
    let most = kentos_commands::MAX_NAME;
    let mut out: Vec<kentos_commands::LayerIndex> = Vec::new();
    for x in read {
        // KentOS's unique index of a Tekil field is the field's rule, not an index of the layer (docs/adr/1075).
        if x.name.starts_with("kentos_tekil_") {
            continue;
        }
        let Some(keys) = x
            .columns
            .iter()
            .map(|c| {
                fields
                    .iter()
                    .find(|f| f.name == *c && f.kind != LayerFieldKind::Binary)
                    .map(|f| f.key().to_owned())
            })
            .collect::<Option<Vec<String>>>()
        else {
            continue;
        };
        if keys.is_empty() || keys.len() > kentos_commands::MOST_INDEX_FIELDS {
            continue;
        }
        if let Some(same) = out.iter_mut().find(|o| o.fields == keys) {
            same.unique |= x.unique;
            continue;
        }
        let prefix = format!("{table}_");
        let given = if x.constraint {
            x.columns.join(", ")
        } else {
            x.name
                .get(..prefix.len())
                .filter(|p| p.eq_ignore_ascii_case(&prefix) && x.name.len() > prefix.len())
                .map_or(x.name.clone(), |_| x.name[prefix.len()..].to_owned())
        };
        let clean: String = given.chars().filter(|c| !c.is_control()).collect();
        let mut base: String = kentos_commands::trim_white(&clean)
            .chars()
            .take(most)
            .collect();
        base = kentos_commands::trim_white(&base).to_owned();
        if base.is_empty() {
            base = "dizin".into();
        }
        let mut name = base.clone();
        let mut n = 1;
        while out
            .iter()
            .any(|o| kentos_commands::fold(&o.name) == kentos_commands::fold(&name))
        {
            n += 1;
            let tail = format!(" {n}");
            let head: String = base.chars().take(most - tail.chars().count()).collect();
            name = format!("{}{tail}", kentos_commands::trim_white(&head));
        }
        out.push(kentos_commands::LayerIndex {
            name,
            fields: keys,
            unique: x.unique,
            nulls_equal: false,
        });
        if out.len() == kentos_commands::MOST_LAYER_INDEXES {
            break;
        }
    }
    out
}

// ── The drawing's layers as tables ──────────────────────────────────────────

#[cfg(test)]
#[path = "geopackage_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "geopackage_arc_tests.rs"]
mod arc_tests;
