//! Tables written to a GeoPackage (geopackage.rs re-exports it).

use super::*;

/// A table written.
#[derive(Clone, Debug, PartialEq)]
pub struct TableWritten {
    pub table: String,
    /// The layer the rows are the objects of; none for a table output (docs/adr/0551 §3).
    pub layer: Option<String>,
    /// The tool's output a table holds; none for a layer's table.
    pub output: Option<String>,
    pub rows: u32,
    pub geometry: Option<String>,
    /// Whether the geometry column holds Z and M: 0 none, 1 every row, 2 some rows.
    pub z: u8,
    pub m: u8,
    /// Each column's attribute and the column it was written to (they differ when the name had to change).
    pub columns: Vec<(String, String)>,
    /// A table of the file's the write took out and wrote again (docs/adr/0549).
    pub replaced: bool,
    /// The layer's indexes written over it (docs/adr/0758 §5).
    pub indexes: u32,
    /// A table of the file's the rows were added to (`Clash::Append`, docs/adr/9191): its columns, style and
    /// relations are the file's.
    pub appended: bool,
    /// Objects not added because the table has their lasting id already (`Clash::Append`).
    pub already: u32,
    /// The layer's attributes the table has no column for, left out (`Clash::Append`).
    pub left_out: Vec<String>,
}

/// What [`write`] wrote.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Written {
    pub tables: Vec<TableWritten>,
    /// Objects not written, by kind.
    pub left: BTreeMap<String, u32>,
    /// Curves written as chords.
    pub approximated: u32,
    /// Attributes written under another column name (a name the table had in another case): table, from, to.
    pub renamed: Vec<(String, String, String)>,
    /// The batches the rows went in (docs/adr/0549).
    pub batches: u32,
    /// The relations and the `layer_styles` looks written beside the tables (docs/adr/0627 §6, §7; [`write`] only).
    pub profile: crate::gpkg_profile::ProfileWritten,
    /// What of the layers' indexes the file could not hold as given (docs/adr/0758 §5).
    pub index_notes: Vec<String>,
    /// What the written objects break of their fields' rules, a line a field (docs/adr/1075).
    pub rule_notes: Vec<String>,
    /// The tables of a file written into that the write did not touch (docs/adr/9191; `gpkg_into::write_into` only).
    pub kept: Vec<String>,
}

pub(super) fn c2(p: &kentos_commands::Vec2, z: Option<f64>, m: Option<f64>) -> Coord {
    Coord {
        x: p.x,
        y: p.y,
        z,
        m,
    }
}

pub(super) fn at<T: Copy>(v: &Option<Vec<Option<T>>>, i: usize) -> Option<T> {
    v.as_ref().and_then(|v| v.get(i).copied().flatten())
}

/// A path's vertices and bulges as a curve: straight runs as lines, each bulged edge an arc through its middle.
pub(super) fn curve_of(
    pts: &[kentos_commands::Vec2],
    bulges: Option<&Vec<f64>>,
    zs: &Option<Vec<Option<f64>>>,
    ms: &Option<Vec<Option<f64>>>,
    closed: bool,
) -> Curve {
    let n = pts.len();
    let edges = if closed { n } else { n.saturating_sub(1) };
    let coord = |i: usize| c2(&pts[i % n], at(zs, i % n), at(ms, i % n));
    let bulge = |i: usize| bulges.and_then(|b| b.get(i)).copied().unwrap_or(0.0);
    if (0..edges).all(|i| bulge(i) == 0.0) {
        let mut line: Vec<Coord> = (0..n).map(coord).collect();
        if closed && n > 0 {
            line.push(coord(0));
        }
        return Curve::Line(line);
    }
    let mut parts: Vec<Curve> = Vec::new();
    let mut run: Vec<Coord> = vec![coord(0)];
    for i in 0..edges {
        let (a, b) = (coord(i), coord(i + 1));
        let k = bulge(i);
        if k == 0.0 {
            run.push(b);
        } else {
            if run.len() > 1 {
                parts.push(Curve::Line(std::mem::take(&mut run)));
            }
            // The arc's middle: the chord's middle moved by its sagitta, to the right for a positive bulge.
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let mid = Coord {
                x: (a.x + b.x) / 2.0 + dy * k / 2.0,
                y: (a.y + b.y) / 2.0 - dx * k / 2.0,
                z: match (a.z, b.z) {
                    (Some(p), Some(q)) => Some((p + q) / 2.0),
                    _ => a.z.or(b.z),
                },
                m: match (a.m, b.m) {
                    (Some(p), Some(q)) => Some((p + q) / 2.0),
                    _ => a.m.or(b.m),
                },
            };
            parts.push(Curve::Arc(vec![a, mid, b]));
            run = vec![b];
        }
    }
    if run.len() > 1 {
        parts.push(Curve::Line(run));
    }
    if parts.len() == 1 {
        return parts.pop().unwrap_or(Curve::Line(Vec::new()));
    }
    Curve::Compound(parts)
}

pub(super) fn rings_of(
    pts: &[kentos_commands::Vec2],
    bulges: Option<&Vec<f64>>,
    zs: &Option<Vec<Option<f64>>>,
    holes: Option<&Vec<kentos_commands::RingGeometry>>,
) -> Vec<Curve> {
    let mut out = vec![curve_of(pts, bulges, zs, &None, true)];
    for h in holes.into_iter().flatten() {
        out.push(curve_of(&h.pts, h.bulges.as_ref(), &h.zs, &None, true));
    }
    out
}

/// What an object becomes: a geometry, a row without one (a record), or nothing (its kind), and whether it was
/// written as chords.
pub(crate) enum Row {
    Geometry(Geometry, bool),
    Record,
    Left(&'static str),
}

pub(crate) fn row_of(e: &Entity) -> Row {
    use kentos_commands::Entity as E;
    match e {
        E::Record(_) => Row::Record,
        E::Point(p) => {
            let first = c2(&p.p, p.z, None);
            match &p.parts {
                Some(parts) if !parts.is_empty() => {
                    let mut all = vec![first];
                    all.extend(parts.iter().map(|q| c2(&q.p, q.z, None)));
                    Row::Geometry(Geometry::MultiPoint(all), false)
                }
                _ => Row::Geometry(Geometry::Point(Some(first)), false),
            }
        }
        E::Line(l) => Row::Geometry(
            Geometry::Curve(Curve::Line(vec![
                c2(&l.a, l.za, None),
                c2(&l.b, l.zb, None),
            ])),
            false,
        ),
        E::Polyline(p) => {
            let first = curve_of(&p.pts, p.bulges.as_ref(), &p.zs, &p.ms, p.closed);
            match &p.parts {
                Some(parts) if !parts.is_empty() => {
                    let mut all = vec![first];
                    all.extend(
                        parts
                            .iter()
                            .map(|q| curve_of(&q.pts, q.bulges.as_ref(), &q.zs, &q.ms, false)),
                    );
                    Row::Geometry(Geometry::MultiCurve(all), false)
                }
                _ => Row::Geometry(Geometry::Curve(first), false),
            }
        }
        E::Polygon(p) => {
            let first = rings_of(&p.pts, p.bulges.as_ref(), &p.zs, p.holes.as_ref());
            match &p.parts {
                Some(parts) if !parts.is_empty() => {
                    let mut all = vec![first];
                    all.extend(
                        parts
                            .iter()
                            .map(|q| rings_of(&q.pts, q.bulges.as_ref(), &q.zs, q.holes.as_ref())),
                    );
                    Row::Geometry(Geometry::MultiPolygon(all), false)
                }
                _ => Row::Geometry(Geometry::Polygon(first), false),
            }
        }
        // A circle, an arc and an ellipse lie in their plane: every position at its Z (docs/adr/9407 decision 28).
        E::Circle(c) => {
            let p = |dx: f64, dy: f64| Coord {
                z: c.z,
                ..Coord::xy(c.c.x + dx, c.c.y + dy)
            };
            let r = c.r;
            Row::Geometry(
                Geometry::Polygon(vec![Curve::Arc(vec![
                    p(r, 0.0),
                    p(0.0, r),
                    p(-r, 0.0),
                    p(0.0, -r),
                    p(r, 0.0),
                ])]),
                false,
            )
        }
        E::Arc(a) => {
            let mut sweep = (a.a1 - a.a0).rem_euclid(std::f64::consts::TAU);
            if sweep == 0.0 {
                sweep = std::f64::consts::TAU;
            }
            let q = |t: f64| Coord {
                z: a.z,
                ..Coord::xy(
                    a.c.x + a.r * kentos_num::cos(t),
                    a.c.y + a.r * kentos_num::sin(t),
                )
            };
            Row::Geometry(
                Geometry::Curve(Curve::Arc(vec![
                    q(a.a0),
                    q(a.a0 + sweep / 2.0),
                    q(a.a0 + sweep),
                ])),
                false,
            )
        }
        E::Ellipse(_) | E::Spline(_) | E::Nurbs(_) => {
            let shape = crate::geometry::shape(e);
            // Each position at the curve's Z there: an ellipse's plane, a spline's and a NURBS curve's along it
            // (docs/adr/9407 decision 28); an XY curve's without one.
            let at = |(p, z): (kentos_geometry_core::Vec2, Option<f64>)| Coord {
                z,
                ..Coord::xy(p.x, p.y)
            };
            let areas = kentos_geometry_core::ops::areas::areas_of_entity(&shape);
            if let Some(a) = areas.first() {
                let mut ring: Vec<Coord> = a.outer.pts.with_z().map(at).collect();
                if let Some(f) = ring.first().copied() {
                    ring.push(f);
                }
                return Row::Geometry(Geometry::Polygon(vec![Curve::Line(ring)]), true);
            }
            let mut line: Vec<Coord> = Vec::new();
            let mut add = |c: Coord| {
                if line
                    .last()
                    .is_none_or(|q| q.x != c.x || q.y != c.y || q.z != c.z)
                {
                    line.push(c);
                }
            };
            match kentos_geometry_core::ops::edges::curve_chords(&shape) {
                // An open spline's or NURBS curve's chords with its Zs.
                Some((pts, _)) if pts.has_z() => pts.with_z().map(at).for_each(&mut add),
                _ => {
                    let plane = shape.plane_z();
                    for ed in &kentos_geometry_core::ops::edges::entity_edges(&shape) {
                        for t in [0.0, 1.0] {
                            let p = kentos_geometry_core::geom::intersect::point_at(ed, t);
                            add(at((p, plane)));
                        }
                    }
                }
            }
            if line.len() < 2 {
                return Row::Left("eğri");
            }
            Row::Geometry(Geometry::Curve(Curve::Line(line)), true)
        }
        other => Row::Left(match other {
            E::Text(_) => "yazı",
            E::Dimension(_) => "ölçü",
            E::Insert(_) => "blok",
            E::Hatch(_) => "tarama",
            E::Leader(_) => "kılavuz",
            E::Table(_) => "tablo",
            E::Image(_) => "resim",
            E::Raster(_) => "raster",
            E::PointCloud(_) => "nokta bulutu",
            E::Xline(_) | E::Ray(_) => "yardımcı çizgi",
            _ => "başka nesne",
        }),
    }
}

/// An object's geometry as a table's row holds it (a GeoPackage's, a CSV's WKT: docs/adr/0522): none for a record;
/// `Err` the kind's word for an object a table has no geometry for. The flag: curves written as chords.
pub fn geometry_of(e: &Entity) -> Result<Option<(Geometry, bool)>, &'static str> {
    match row_of(e) {
        Row::Geometry(g, chords) => Ok(Some((g, chords))),
        Row::Record => Ok(None),
        Row::Left(word) => Err(word),
    }
}

/// The family a geometry belongs to, for the column's type.
pub(super) fn family(g: &Geometry) -> (u8, bool, bool) {
    // (0 point, 1 line, 2 surface, 3 other; multi; curved)
    match g {
        Geometry::Point(_) => (0, false, false),
        Geometry::MultiPoint(_) => (0, true, false),
        Geometry::Curve(c) => (1, false, c.is_curved()),
        Geometry::MultiCurve(cs) => (1, true, cs.iter().any(Curve::is_curved)),
        Geometry::Polygon(r) => (2, false, r.iter().any(Curve::is_curved)),
        Geometry::MultiPolygon(p) => (2, true, p.iter().flatten().any(Curve::is_curved)),
        Geometry::Collection(_) => (3, true, false),
    }
}

/// The column's type and the geometries fitted to it (singles made multi where the column is).
pub(crate) fn fit(geoms: &mut [Option<Geometry>]) -> Option<String> {
    let mut fams = Families::default();
    for g in geoms.iter().flatten() {
        fams.add(family(g));
    }
    let name = fams.type_name()?;
    for g in geoms.iter_mut().flatten() {
        let old = std::mem::replace(g, Geometry::Point(None));
        *g = conform(old, &name);
    }
    Some(name)
}

pub(crate) fn column_of(f: &LayerField) -> gpkg::Column {
    let kind = match f.kind {
        LayerFieldKind::Text => ColumnKind::Text(f.length),
        LayerFieldKind::Integer => ColumnKind::Integer,
        LayerFieldKind::Decimal => ColumnKind::Real,
        LayerFieldKind::Date => ColumnKind::Date,
        LayerFieldKind::DateTime => ColumnKind::DateTime,
        LayerFieldKind::Boolean => ColumnKind::Boolean,
        LayerFieldKind::Time => ColumnKind::Text(None),
        // docs/adr/0629 §4: a big integer is INTEGER (64 bits), a time stamp DATETIME in UTC, binary a BLOB; a UUID and
        // JSON are text, KentOS's document of the table says what they are.
        LayerFieldKind::BigInt => ColumnKind::Integer,
        LayerFieldKind::Instant => ColumnKind::DateTime,
        LayerFieldKind::Uuid => ColumnKind::Text(Some(36)),
        LayerFieldKind::Json => ColumnKind::Text(None),
        LayerFieldKind::Binary => ColumnKind::Blob(None),
    };
    gpkg::Column {
        name: f.name.clone(),
        decl: String::new(),
        kind,
        not_null: false,
        default: None,
    }
}

/// A time stamp's text in UTC (`…SS[.k…]Z`) with its fraction's digits filled to three, six or nine.
pub(super) fn in_thousandths(t: &str) -> String {
    let Some((head, frac)) = t.strip_suffix('Z').and_then(|b| b.split_once('.')) else {
        return t.to_owned();
    };
    let width = frac.len().div_ceil(3) * 3;
    format!("{head}.{frac:0<width$}Z")
}

pub(crate) fn cell(text: Option<&String>, kind: &ColumnKind) -> Value {
    let Some(t) = text else {
        return Value::Null;
    };
    match kind {
        ColumnKind::Integer => t
            .parse::<i64>()
            .map_or_else(|_| Value::Text(t.clone()), Value::Integer),
        ColumnKind::Real => t
            .parse::<f64>()
            .map_or_else(|_| Value::Text(t.clone()), Value::Real),
        ColumnKind::Boolean => match t.as_str() {
            "true" => Value::Integer(1),
            "false" => Value::Integer(0),
            _ => Value::Text(t.clone()),
        },
        ColumnKind::DateTime if t.len() == 19 => Value::Text(format!("{t}Z")),
        // A time stamp in UTC: the same moment (docs/adr/0629 §4), its fraction in milliseconds as the GeoPackage
        // standard writes them (finer digits in threes).
        ColumnKind::DateTime => {
            Value::Text(instant_utc(t).map_or_else(|| t.clone(), |u| in_thousandths(&u)))
        }
        ColumnKind::Blob(_) => binary_bytes(t).map_or_else(|| Value::Text(t.clone()), Value::Blob),
        _ => Value::Text(t.clone()),
    }
}

/// The project's coordinate system as a GeoPackage's (its EPSG code and WKT); the undefined cartesian one for a local
/// project.
pub(crate) fn srs_of(doc: &Document) -> gpkg::Srs {
    let srid = doc.settings().srid;
    let found = kentos_project::crs::system(srid).and_then(|s| {
        let core = s.transform_system()?;
        let wkt = kentos_geometry_core::crs::text::write_wkt(&s.name, &core, None)?;
        Some(gpkg::Srs {
            name: s.name.clone(),
            id: srid as i32,
            organization: "EPSG".into(),
            organization_id: srid as i32,
            definition: wkt,
            description: None,
        })
    });
    found.unwrap_or(gpkg::Srs {
        name: "Undefined cartesian SRS".into(),
        id: -1,
        organization: "NONE".into(),
        organization_id: -1,
        definition: "undefined".into(),
        description: None,
    })
}

/// How many rows a write holds at once (docs/adr/0549 §2): the objects become rows, the rows go into the file and
/// are let go, a batch at a time.
pub const BATCH_ROWS: usize = 5_000;

/// What a write does with a table the file already has (docs/adr/0549 §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clash {
    /// Refuse: nothing is written.
    Refuse,
    /// The feature or attribute table of that name is taken out of the file and written again; no other table is
    /// touched.
    Replace,
    /// A layer's rows are added to the feature or attribute table of that name, its columns, style and relations
    /// kept (docs/adr/9191): the layer's attributes it has no column for are left out, an object whose lasting id it
    /// has is not added again. Refused when the table cannot hold the rows (another geometry family, system, Z or M,
    /// a NOT NULL column the layer does not fill). A tool's table is never added to: it is refused as taken.
    Append,
}

/// What a write asks of its host between batches: whether to stop, and where it has come to (rows done of rows).
pub struct Flow<'a> {
    pub stopped: &'a dyn Fn() -> bool,
    pub progress: &'a dyn Fn(u64, u64),
}

pub(super) fn never() -> bool {
    false
}

pub(super) fn ignore(_: u64, _: u64) {}

impl Flow<'static> {
    /// A write nothing stops and nothing watches.
    pub fn none() -> Flow<'static> {
        Flow {
            stopped: &never,
            progress: &ignore,
        }
    }
}

/// Why a write stopped without finishing: nothing of it is in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WriteStop {
    /// The host asked to stop between two batches.
    Cancelled,
    /// A name the file has already: with `replaceable` a feature or attribute table (`Clash::Replace` takes it out),
    /// otherwise a table of another kind (a tile table, an extension's, an unregistered one) no write replaces.
    Taken { table: String, replaceable: bool },
    /// The file's spatial reference system of the id is another one than the drawing's.
    Srs(String),
    /// A table of the file the rows cannot go into (`Clash::Append`, docs/adr/9191): the refusal's code
    /// (`geometry_mismatch`, `crs_mismatch`, `source_not_null`) and why.
    Unfit { code: &'static str, message: String },
    /// SQLite, or the file, said no.
    Failed(String),
}

impl From<gpkg::Error> for WriteStop {
    fn from(e: gpkg::Error) -> WriteStop {
        WriteStop::Failed(e.0)
    }
}

/// The geometry families a table's rows hold, enough to say its column's type.
#[derive(Default)]
pub(super) struct Families {
    pub(super) first: Option<u8>,
    pub(super) mixed: bool,
    pub(super) multi: bool,
    pub(super) curved: bool,
}

impl Families {
    pub(super) fn add(&mut self, f: (u8, bool, bool)) {
        match self.first {
            None => self.first = Some(f.0),
            Some(first) if first != f.0 => self.mixed = true,
            _ => {}
        }
        self.multi |= f.1;
        self.curved |= f.2;
    }

    /// The column's type: none for a table without geometries.
    pub(super) fn type_name(&self) -> Option<String> {
        let first = self.first?;
        if self.mixed {
            return Some("GEOMETRY".into());
        }
        Some(
            match (first, self.multi, self.curved) {
                (0, false, _) => "POINT",
                (0, true, _) => "MULTIPOINT",
                (1, false, false) => "LINESTRING",
                (1, false, true) => "COMPOUNDCURVE",
                (1, true, false) => "MULTILINESTRING",
                (1, true, true) => "MULTICURVE",
                (2, false, false) => "POLYGON",
                (2, false, true) => "CURVEPOLYGON",
                (2, true, false) => "MULTIPOLYGON",
                (2, true, true) => "MULTISURFACE",
                _ => "GEOMETRY",
            }
            .into(),
        )
    }
}

/// A geometry made to fit a column of type `name` (a single made multi where the column is, an arc's line a compound
/// curve): what [`fit`] does to each.
pub(super) fn conform(g: Geometry, name: &str) -> Geometry {
    match (name, g) {
        ("MULTIPOINT", Geometry::Point(Some(p))) => Geometry::MultiPoint(vec![p]),
        ("MULTILINESTRING" | "MULTICURVE", Geometry::Curve(c)) => Geometry::MultiCurve(vec![c]),
        ("MULTIPOLYGON" | "MULTISURFACE", Geometry::Polygon(r)) => Geometry::MultiPolygon(vec![r]),
        ("COMPOUNDCURVE", Geometry::Curve(c @ (Curve::Line(_) | Curve::Arc(_)))) => {
            Geometry::Curve(Curve::Compound(vec![c]))
        }
        (_, other) => other,
    }
}

/// A table a tool made (a summary, a report: `{ columns, rows }`), to be written as an attribute table (docs/adr/0551
/// §3). Its cells are the text the tool shows; a tool that says its columns' kinds and gives their plain values
/// (`kinds`, `values`: docs/adr/9136) gets typed columns, whole numbers as INTEGER and the others as REAL, the numbers as
/// they are, not as shown. A free text report stays text.
#[derive(Clone, Debug, PartialEq)]
pub struct TextTable {
    /// The tool's output the table is.
    pub output: String,
    /// Its name; the table is called so (made one the file's names do not already hold).
    pub label: String,
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// Each column's kind, when the tool says them (none: every column text).
    pub kinds: Vec<CellKind>,
    /// The cells' plain values, when the tool gives them: a number, a text or nothing; read with `kinds`.
    pub values: Vec<Vec<J>>,
}

/// A table column's kind as a tool says it (docs/adr/9136).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKind {
    Text,
    Integer,
    Real,
}

impl CellKind {
    /// The kind a tool's word names: `integer`, `real`, else text.
    pub fn of(word: &str) -> CellKind {
        match word {
            "integer" => CellKind::Integer,
            "real" => CellKind::Real,
            _ => CellKind::Text,
        }
    }
}

impl TextTable {
    /// Column `j`'s kind: text unless the tool said another and gave every row's plain values.
    pub(super) fn kind(&self, j: usize) -> CellKind {
        if self.values.len() != self.rows.len() {
            return CellKind::Text;
        }
        self.kinds.get(j).copied().unwrap_or(CellKind::Text)
    }

    /// Row `i`'s cell `j` as written: its plain value in a typed column (a whole number that does not fit, or a text
    /// where a number should be, written as nothing would lose it: such a column is text), else its shown text.
    pub(super) fn cell(&self, i: usize, j: usize) -> Value {
        let shown = || {
            self.rows
                .get(i)
                .and_then(|r| r.get(j))
                .map_or(Value::Null, |c| Value::Text(c.clone()))
        };
        let plain = self.values.get(i).and_then(|r| r.get(j));
        match (self.kind(j), plain) {
            (CellKind::Text, _) | (_, None) => shown(),
            (_, Some(J::Null)) => Value::Null,
            (CellKind::Integer, Some(v)) => v.as_i64().map_or_else(shown, Value::Integer),
            (CellKind::Real, Some(v)) => v.as_f64().map_or_else(shown, Value::Real),
        }
    }

    /// Whether every plain value of column `j` reads as its kind says: else the column is written as text.
    pub(super) fn typed(&self, j: usize) -> bool {
        let kind = self.kind(j);
        kind != CellKind::Text
            && self.values.iter().all(|r| match r.get(j) {
                None | Some(J::Null) => true,
                Some(v) => match kind {
                    CellKind::Integer => v.as_i64().is_some(),
                    _ => v.as_f64().is_some(),
                },
            })
    }
}

/// A text table's table, worked out before any of it is written.
pub(super) struct TextPlan {
    pub(super) output: String,
    pub(super) table: String,
    pub(super) columns: Vec<gpkg::Column>,
    /// The header each column reads.
    pub(super) headers: Vec<String>,
    pub(super) rows: usize,
    pub(super) replaces: bool,
}

/// One layer's table, worked out before any of it is written.
pub(super) struct Plan {
    pub(super) layer: String,
    pub(super) table: String,
    pub(super) type_name: Option<String>,
    pub(super) z: u8,
    pub(super) m: u8,
    pub(super) columns: Vec<gpkg::Column>,
    /// The attribute each column reads.
    pub(super) keys: Vec<String>,
    /// The rows written: with `append`, the objects the table does not have yet.
    pub(super) rows: u32,
    pub(super) replaces: bool,
    /// The file's table the rows are added to (`Clash::Append`, docs/adr/9191).
    pub(super) append: Option<crate::gpkg_into::Append>,
    /// The objects not added because the table has their lasting id.
    pub(super) already: u32,
}

/// The layer's indexes over the table just written (docs/adr/0758 §5): each over the columns its fields went to, how
/// many; what the file cannot hold as given said in `notes` (a unique one the rows break made plain, empty values taken
/// as the same, which SQLite does not do).
pub(super) fn write_indexes(
    doc: &Document,
    p: &Plan,
    session: &gpkg::Session<'_>,
    notes: &mut Vec<String>,
) -> Result<u32, WriteStop> {
    let Some(node) = doc.layers().get(&p.layer) else {
        return Ok(0);
    };
    let mut made = 0;
    for x in &node.indexes {
        let columns: Option<Vec<String>> = x
            .fields
            .iter()
            .map(|k| {
                let f = node.fields.iter().find(|f| f.key() == k)?;
                let i = p.keys.iter().position(|a| *a == f.name)?;
                Some(p.columns[i].name.clone())
            })
            .collect();
        let Some(columns) = columns else {
            notes.push(format!(
                "“{}” tablosunun “{}” dizini yazılmadı: alanlarından biri tabloda sütun değil",
                p.table, x.name
            ));
            continue;
        };
        let written = session.create_index(&p.table, &x.name, &columns, x.unique)?;
        made += 1;
        if x.unique && !written.unique {
            notes.push(format!(
                "“{}” tablosunun “{}” dizini tekil yazılamadı: yazılan değerler dosyada yineleniyor (KentOS boş metni değer saymaz, SQLite sayar); düz dizin yazıldı",
                p.table, x.name
            ));
        } else if x.nulls_equal {
            notes.push(format!(
                "“{}” tablosunun “{}” dizini boşları aynı saymıyor: SQLite boş değerleri hep farklı sayar",
                p.table, x.name
            ));
        }
    }
    // A Tekil field is a unique index another program keeps (docs/adr/1075), unless an index of the layer says it
    // already; the rows breaking it leave it plain and say so.
    for f in node.fields.iter().filter(|f| f.unique) {
        let Some(i) = p.keys.iter().position(|a| *a == f.name) else {
            continue;
        };
        let column = p.columns[i].name.clone();
        let said = node
            .indexes
            .iter()
            .any(|x| x.unique && x.fields.len() == 1 && x.fields[0] == f.key());
        if said {
            continue;
        }
        let name = format!("kentos_tekil_{}_{}", p.table, column);
        let written = session.create_index(&p.table, &name, &[column], true)?;
        if !written.unique {
            notes.push(format!(
                "“{}” tablosunun tekil “{}” alanı tekil dizin olarak yazılamadı: değerler yineleniyor; düz dizin yazıldı",
                p.table, f.name
            ));
        }
    }
    Ok(made)
}

/// Writes the layers (by id; every layer with objects when empty) to a new GeoPackage at `path`.
pub fn write(doc: &Document, layers: &[String], path: &Path) -> Result<Written, String> {
    write_flow(doc, layers, path, &Flow::none()).map_err(|stop| stop_words(&stop))
}

/// What a stopped write says.
pub fn stop_words(stop: &WriteStop) -> String {
    match stop {
        WriteStop::Failed(why) | WriteStop::Srs(why) => why.clone(),
        WriteStop::Unfit { message, .. } => message.clone(),
        WriteStop::Cancelled => "yazma durduruldu".to_owned(),
        WriteStop::Taken { table, .. } => format!("“{table}” tablosu var"),
    }
}

/// [`write`], asking `flow` before each batch (docs/adr/9191): stopped, the file at `path` is left part written for
/// its owner to throw away.
pub fn write_flow(
    doc: &Document,
    layers: &[String],
    path: &Path,
    flow: &Flow<'_>,
) -> Result<Written, WriteStop> {
    let mut gp = GeoPackage::create(path)?;
    let session = gp.session()?;
    let out = write_in(doc, layers, &session, None, BATCH_ROWS, flow)?;
    session.commit()?;
    let mut out = out;
    // The project's relations between the tables and the layers' looks as `layer_styles`' defaults (docs/adr/0627).
    out.profile = crate::gpkg_profile::write_profile(
        doc,
        &out.tables,
        &mut gp,
        &crate::gis_derive::utc_now(),
    )
    .map_err(WriteStop::Failed)?;
    gp.close()?;
    Ok(out)
}

/// The layers' tables written in `session`, a batch of rows at a time (docs/adr/0549): its tables, rows, spatial
/// indexes and lasting ids, not yet committed. `clash` is how a table the file already has is met (none: the file is
/// new, and names that meet inside the write get `_2`, `_3` …); `batch` the rows held at once; `flow` is asked before
/// each batch and told how far it has come. Stopped or failed, the session is left for its owner to roll back.
pub fn write_in(
    doc: &Document,
    layers: &[String],
    session: &gpkg::Session<'_>,
    clash: Option<Clash>,
    batch: usize,
    flow: &Flow<'_>,
) -> Result<Written, WriteStop> {
    write_with_tables(doc, layers, &[], session, clash, batch, flow)
}

/// [`write_in`] with a tool's table outputs written too, each as an attribute table after the layers' (docs/adr/0551 §3).
pub fn write_with_tables(
    doc: &Document,
    layers: &[String],
    tables: &[TextTable],
    session: &gpkg::Session<'_>,
    clash: Option<Clash>,
    batch: usize,
    flow: &Flow<'_>,
) -> Result<Written, WriteStop> {
    let srs = srs_of(doc);
    if let Some(have) = session.srs(srs.id)?
        && (have.organization != srs.organization || have.organization_id != srs.organization_id)
    {
        return Err(WriteStop::Srs(format!(
            "Dosyada {} kimlikli koordinat sistemi {}:{}, çizimin sistemi {}:{}; farklı sistemin tablosu bu dosyaya eklenmez.",
            srs.id, have.organization, have.organization_id, srs.organization, srs.organization_id
        )));
    }
    session.add_srs(&srs)?;
    let mut out = Written::default();
    let (plans, text_plans) = plan(doc, layers, tables, session, clash, &mut out)?;
    let written_layers: Vec<String> = plans.iter().map(|p| p.layer.clone()).collect();
    out.rule_notes = crate::gpkg_fields::rule_breaks(doc, &written_layers);
    let total: u64 = plans.iter().map(|p| u64::from(p.rows)).sum::<u64>()
        + text_plans.iter().map(|p| p.rows as u64).sum::<u64>();
    let mut done = 0u64;
    for p in &plans {
        if (flow.stopped)() {
            return Err(WriteStop::Cancelled);
        }
        if p.replaces {
            session.drop_table(&p.table)?;
        }
        // A table of the file's the rows are added to (docs/adr/9191): its columns and its geometry column's type.
        let (mut w, columns, keys, type_name) = match &p.append {
            Some(a) => (
                session.continue_table(&a.have, a.columns.clone())?,
                &a.columns,
                &a.keys,
                a.have
                    .geometry
                    .as_ref()
                    .map(|g| g.type_name.to_ascii_uppercase()),
            ),
            None => {
                let def = gpkg::TableDef {
                    name: p.table.clone(),
                    data_type: if p.type_name.is_some() {
                        DataType::Features
                    } else {
                        DataType::Attributes
                    },
                    identifier: Some(p.table.clone()),
                    description: None,
                    srs_id: p.type_name.as_ref().map(|_| srs.id),
                    geometry: p.type_name.clone().map(|t| gpkg::GeometryColumn {
                        name: "geom".into(),
                        type_name: t,
                        z: p.z,
                        m: p.m,
                    }),
                    columns: p.columns.clone(),
                };
                (
                    session.start_table(&def)?,
                    &p.columns,
                    &p.keys,
                    p.type_name.clone(),
                )
            }
        };
        let mut rows: Vec<gpkg::NewRow> = Vec::with_capacity(batch.min(p.rows as usize));
        let mut uids: Vec<String> = Vec::with_capacity(rows.capacity());
        let mut objects = doc.by_layer_with_uids(&p.layer);
        loop {
            rows.clear();
            uids.clear();
            for (uid, e) in objects.by_ref() {
                // An object the table has already (its lasting id) is not added again.
                if p.append
                    .as_ref()
                    .is_some_and(|a| a.uids.contains(&uid.to_string()))
                {
                    continue;
                }
                let geometry = match row_of(e) {
                    Row::Geometry(g, _) => Some(match &type_name {
                        Some(name) => conform(g, name),
                        None => g,
                    }),
                    Row::Record => None,
                    Row::Left(_) => continue,
                };
                rows.push(gpkg::NewRow {
                    fid: None,
                    geometry,
                    values: columns
                        .iter()
                        .zip(keys)
                        .map(|(c, k)| cell(e.base().attrs.get(k), &c.kind))
                        .collect(),
                });
                uids.push(uid.to_string());
                if rows.len() >= batch.max(1) {
                    break;
                }
            }
            if rows.is_empty() {
                break;
            }
            if (flow.stopped)() {
                return Err(WriteStop::Cancelled);
            }
            session.append(&mut w, &rows, Some(&uids))?;
            out.batches += 1;
            done += rows.len() as u64;
            (flow.progress)(done, total);
        }
        session.finish_table(w)?;
        // An appended table's indexes are the file's.
        let indexes = match &p.append {
            Some(_) => 0,
            None => write_indexes(doc, p, session, &mut out.index_notes)?,
        };
        let geometry = p.append.as_ref().map_or_else(
            || p.type_name.clone().map(|t| (t, p.z, p.m)),
            |a| {
                a.have
                    .geometry
                    .as_ref()
                    .map(|g| (g.type_name.clone(), g.z, g.m))
            },
        );
        out.tables.push(TableWritten {
            table: p
                .append
                .as_ref()
                .map_or_else(|| p.table.clone(), |a| a.have.name.clone()),
            layer: Some(p.layer.clone()),
            output: None,
            rows: p.rows,
            z: geometry.as_ref().map_or(0, |g| g.1),
            m: geometry.as_ref().map_or(0, |g| g.2),
            geometry: geometry.map(|g| g.0),
            columns: keys
                .iter()
                .zip(columns)
                .map(|(k, c)| (k.clone(), c.name.clone()))
                .collect(),
            replaced: p.replaces,
            indexes,
            appended: p.append.is_some(),
            already: p.already,
            left_out: p
                .append
                .as_ref()
                .map(|a| a.left_out.clone())
                .unwrap_or_default(),
        });
    }
    for (p, t) in text_plans.iter().zip(tables) {
        if (flow.stopped)() {
            return Err(WriteStop::Cancelled);
        }
        if p.replaces {
            session.drop_table(&p.table)?;
        }
        let def = gpkg::TableDef {
            name: p.table.clone(),
            data_type: DataType::Attributes,
            identifier: Some(p.table.clone()),
            description: None,
            srs_id: None,
            geometry: None,
            columns: p.columns.clone(),
        };
        let mut w = session.start_table(&def)?;
        let mut written_rows = 0usize;
        for chunk in t.rows.chunks(batch.max(1)) {
            if (flow.stopped)() {
                return Err(WriteStop::Cancelled);
            }
            let rows: Vec<gpkg::NewRow> = chunk
                .iter()
                .map(|r| {
                    let at = written_rows;
                    written_rows += 1;
                    gpkg::NewRow {
                        fid: None,
                        geometry: None,
                        values: (0..p.columns.len())
                            .map(|j| match p.columns[j].kind {
                                ColumnKind::Integer | ColumnKind::Real => t.cell(at, j),
                                _ => r.get(j).map_or(Value::Null, |c| Value::Text(c.clone())),
                            })
                            .collect(),
                    }
                })
                .collect();
            session.append(&mut w, &rows, None)?;
            out.batches += 1;
            done += rows.len() as u64;
            (flow.progress)(done, total);
        }
        session.finish_table(w)?;
        out.tables.push(TableWritten {
            table: p.table.clone(),
            layer: None,
            output: Some(p.output.clone()),
            rows: p.rows as u32,
            geometry: None,
            z: 0,
            m: 0,
            columns: p
                .headers
                .iter()
                .zip(&p.columns)
                .map(|(h, c)| (h.clone(), c.name.clone()))
                .collect(),
            replaced: p.replaces,
            indexes: 0,
            appended: false,
            already: 0,
            left_out: Vec::new(),
        });
    }
    Ok(out)
}

/// The tables the layers make, worked out from one look at their objects: what is left out or written as chords,
/// each table's name, type, Z and M, its columns and the attribute each reads, how many rows; and what the file
/// already has under those names. Nothing is written.
pub(super) fn plan(
    doc: &Document,
    layers: &[String],
    tables: &[TextTable],
    session: &gpkg::Session<'_>,
    clash: Option<Clash>,
    out: &mut Written,
) -> Result<(Vec<Plan>, Vec<TextPlan>), WriteStop> {
    let ids: Vec<String> = if layers.is_empty() {
        doc.layers().leaves().iter().map(|n| n.id.clone()).collect()
    } else {
        layers.to_vec()
    };
    // The table KentOS keeps lasting ids in is no table of a layer.
    let mut names: BTreeSet<String> = [gpkg::UIDS_EXTENSION.to_owned()].into();
    let mut plans = Vec::new();
    for id in ids {
        let Some(node) = doc.layers().get(&id) else {
            continue;
        };
        let mut fams = Families::default();
        let (mut z, mut m) = (false, false);
        let (mut all_z, mut all_m) = (true, true);
        let mut rows = 0u32;
        let mut extra: BTreeSet<String> = BTreeSet::new();
        for (_, e) in doc.by_layer_with_uids(&id) {
            match row_of(e) {
                Row::Geometry(g, chords) => {
                    if chords {
                        out.approximated += 1;
                    }
                    fams.add(family(&g));
                    let (gz, gm) = g.dims();
                    z |= gz;
                    m |= gm;
                    all_z &= gz;
                    all_m &= gm;
                }
                Row::Record => {}
                Row::Left(kind) => {
                    *out.left.entry(kind.into()).or_default() += 1;
                    continue;
                }
            }
            rows += 1;
            extra.extend(e.base().attrs.keys().cloned());
        }
        // A layer without objects is written when it is asked for by name and its type or fields make a table to
        // fill (a field team's empty template, docs/adr/1076): an empty table of its type with its columns.
        let template = rows == 0
            && !layers.is_empty()
            && (matches!(
                node.geometry,
                Some(LayerGeometry::Point | LayerGeometry::Line | LayerGeometry::Area)
            ) || !node.fields.is_empty());
        if rows == 0 && !template {
            continue;
        }
        let flag = |any: bool, all: bool| -> u8 {
            if !any {
                0
            } else if all {
                1
            } else {
                2
            }
        };
        // Each attribute's column: the field's, else a text column. SQLite's names are one whatever their case, so a
        // name the table has already (`Ada` beside `ada`, `fid`, `geom`) gets `_2`, `_3` …; `keys` is the attribute
        // each column reads.
        let mut columns: Vec<gpkg::Column> = Vec::new();
        let mut keys: Vec<String> = Vec::new();
        let mut taken: BTreeSet<String> = ["fid".to_owned(), "geom".to_owned()].into();
        let mut add = |name: &str,
                       kind: ColumnKind,
                       columns: &mut Vec<gpkg::Column>,
                       keys: &mut Vec<String>| {
            if keys.iter().any(|k| k == name) {
                return;
            }
            let mut col = name.to_owned();
            let mut n = 2;
            while !taken.insert(col.to_ascii_lowercase()) {
                col = format!("{name}_{n}");
                n += 1;
            }
            keys.push(name.to_owned());
            columns.push(gpkg::Column {
                name: col,
                decl: String::new(),
                kind,
                not_null: false,
                default: None,
            });
        };
        for f in &node.fields {
            add(&f.name, column_of(f).kind, &mut columns, &mut keys);
        }
        for k in extra {
            add(&k, ColumnKind::Text(None), &mut columns, &mut keys);
        }
        for (c, k) in columns.iter().zip(&keys) {
            if &c.name != k {
                out.renamed
                    .push((node.name.clone(), k.clone(), c.name.clone()));
            }
        }
        // A required field every object fills is a NOT NULL column (docs/adr/1075): another program keeps it so.
        for (c, k) in columns.iter_mut().zip(&keys) {
            let required = node.fields.iter().any(|f| f.name == *k && f.required);
            if required
                && doc
                    .by_layer_with_uids(&id)
                    .all(|(_, e)| e.base().attrs.get(k).is_some_and(|v| !v.trim().is_empty()))
            {
                c.not_null = true;
            }
        }
        let (table, meet) = table_name(&node.name, "katman", &mut names, session, clash)?;
        let type_name = fams.type_name().or_else(|| match node.geometry {
            Some(LayerGeometry::Point) => Some("POINT".into()),
            Some(LayerGeometry::Line) => Some("LINESTRING".into()),
            Some(LayerGeometry::Area) => Some("POLYGON".into()),
            _ => None,
        });
        let (z, m) = (flag(z, all_z), flag(m, all_m));
        // Rows added to the file's table (docs/adr/9191): checked against it before anything is written; its own
        // column names, so none of the layer's renamings is said.
        let (append, already) = match meet {
            Meet::Append => {
                // Only the rows' own geometries have to fit: a layer of records alone has none.
                let rows_type = fams.type_name();
                let (a, already) = crate::gpkg_into::append_plan(
                    session,
                    doc,
                    &id,
                    &table,
                    rows_type.as_deref(),
                    z,
                    m,
                    &columns,
                    &keys,
                    srs_of(doc).id,
                )?;
                out.renamed.retain(|(t, _, _)| *t != node.name);
                (Some(a), already)
            }
            _ => (None, 0),
        };
        plans.push(Plan {
            layer: id.clone(),
            table,
            type_name,
            z,
            m,
            columns,
            keys,
            rows: rows - already,
            replaces: meet == Meet::Replace,
            append,
            already,
        });
    }
    let mut text_plans = Vec::new();
    for t in tables {
        // A tool's table is never added to (docs/adr/9191): one the file has is refused as taken.
        let clash = clash.map(|c| if c == Clash::Append { Clash::Refuse } else { c });
        let (table, meet) = table_name(&t.label, "tablo", &mut names, session, clash)?;
        let replaces = meet == Meet::Replace;
        // Each header's column: SQLite's names are one whatever their case, so a repeated header (or `fid`) gets
        // `_2`, `_3` …; an empty one is `sutun_N`.
        let mut taken: BTreeSet<String> = ["fid".to_owned()].into();
        let mut columns = Vec::with_capacity(t.columns.len());
        for (i, h) in t.columns.iter().enumerate() {
            let base = if h.trim().is_empty() {
                format!("sutun_{}", i + 1)
            } else {
                h.trim().to_owned()
            };
            let mut col = base.clone();
            let mut n = 2;
            while !taken.insert(col.to_ascii_lowercase()) {
                col = format!("{base}_{n}");
                n += 1;
            }
            // A number the tool gave plain is a number in the file (docs/adr/9136).
            let kind = match (t.typed(i), t.kind(i)) {
                (true, CellKind::Integer) => ColumnKind::Integer,
                (true, CellKind::Real) => ColumnKind::Real,
                _ => ColumnKind::Text(None),
            };
            columns.push(gpkg::Column {
                name: col,
                decl: String::new(),
                kind,
                not_null: false,
                default: None,
            });
        }
        text_plans.push(TextPlan {
            output: t.output.clone(),
            table,
            headers: t.columns.clone(),
            columns,
            rows: t.rows.len(),
            replaces,
        });
    }
    Ok((plans, text_plans))
}

/// How a write meets a name the file has (docs/adr/0549 §1, 9191).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Meet {
    Free,
    Replace,
    Append,
}

/// A table's name: the wanted one (`prefix_` in front when it is empty or reserved), made one the write has not given
/// yet (`_2`, `_3` …), and how the file meets it: free, taken by a feature or attribute table the write replaces or
/// adds to, or refused (docs/adr/0549 §1).
pub(super) fn table_name(
    wanted: &str,
    prefix: &str,
    names: &mut BTreeSet<String>,
    session: &gpkg::Session<'_>,
    clash: Option<Clash>,
) -> Result<(String, Meet), WriteStop> {
    let mut table = wanted.trim().to_owned();
    if table.is_empty()
        || table.to_ascii_lowercase().starts_with("gpkg_")
        || table.starts_with("rtree_")
    {
        table = format!("{prefix}_{table}");
    }
    let base = table.clone();
    let mut k = 2;
    while !names.insert(table.to_ascii_lowercase()) {
        table = format!("{base}_{k}");
        k += 1;
    }
    let mut meet = Meet::Free;
    if let Some(clash) = clash {
        match session.taken(&table)? {
            gpkg::Taken::Free => {}
            gpkg::Taken::Data(_) if clash == Clash::Replace => meet = Meet::Replace,
            gpkg::Taken::Data(_) if clash == Clash::Append => meet = Meet::Append,
            gpkg::Taken::Data(_) => {
                return Err(WriteStop::Taken {
                    table,
                    replaceable: true,
                });
            }
            gpkg::Taken::Other => {
                return Err(WriteStop::Taken {
                    table,
                    replaceable: false,
                });
            }
        }
    }
    Ok((table, meet))
}

// ── One object against a table (docs/adr/0503) ─────────────────────────────

/// What a layer and its table are compared on: an object's kind, geometry and attributes (not its look). Its Zs are
/// beside its places, as the contract wrote them before they were in the points (docs/adr/9407 decision 16): the
/// layer's digest a project keeps (`sources::layer_digest`) stays as it was.
pub fn essence(e: &Entity) -> J {
    const KEYS: [&str; 11] = [
        "kind", "attrs", "p", "z", "parts", "pts", "bulges", "zs", "ms", "holes", "closed",
    ];
    let mut out = serde_json::Map::new();
    if let J::Object(m) = kentos_commands::zs_beside(|| serde_json::to_value(e)).unwrap_or(J::Null)
    {
        for (k, v) in m {
            if KEYS.contains(&k.as_str()) {
                out.insert(k, v);
            }
        }
    }
    J::Object(out)
}

/// `e` with `from`'s kind, geometry and attributes, its look kept (a row read again into a bound layer).
pub fn with_essence(e: &Entity, from: &Entity) -> Option<Entity> {
    let J::Object(mut old) = serde_json::to_value(e).ok()? else {
        return None;
    };
    let J::Object(new) = essence(from) else {
        return None;
    };
    for k in [
        "kind", "attrs", "p", "z", "parts", "pts", "bulges", "zs", "ms", "holes", "closed",
        "widths", "a", "b", "za", "zb", "c", "r", "a0", "a1",
    ] {
        old.remove(k);
    }
    old.extend(new);
    serde_json::from_value(J::Object(old)).ok()
}

/// A geometry fitted to a column of type `name`: a single made multi where the column is, an arc's curve a compound
/// curve; the reason when the column cannot hold it (another family, or an arc in a straight-edged column).
pub fn fit_one(g: Geometry, name: &str) -> Result<Geometry, String> {
    let name = name.to_ascii_uppercase();
    if name == "GEOMETRY" {
        return Ok(g);
    }
    let (fam, _, curved) = family(&g);
    let (want, linear) = match name.as_str() {
        "POINT" | "MULTIPOINT" => (0, true),
        "LINESTRING" | "MULTILINESTRING" => (1, true),
        "CIRCULARSTRING" | "COMPOUNDCURVE" | "CURVE" | "MULTICURVE" => (1, false),
        "POLYGON" | "MULTIPOLYGON" => (2, true),
        "CURVEPOLYGON" | "SURFACE" | "MULTISURFACE" => (2, false),
        _ => return Ok(g),
    };
    if fam != want {
        return Err(format!(
            "{} geometrisi {name} sütununa yazılamaz",
            g.type_name()
        ));
    }
    if curved && linear {
        return Err(format!(
            "yaylı {} {name} sütununa kesin yazılamaz",
            g.type_name()
        ));
    }
    let mut one = [Some(g)];
    let multi = name.starts_with("MULTI");
    if let Some(g) = one[0].take() {
        one[0] = Some(match (multi, g) {
            (true, Geometry::Point(Some(p))) => Geometry::MultiPoint(vec![p]),
            (true, Geometry::Curve(c)) => Geometry::MultiCurve(vec![c]),
            (true, Geometry::Polygon(r)) => Geometry::MultiPolygon(vec![r]),
            (false, Geometry::MultiPoint(mut p)) if p.len() == 1 => Geometry::Point(p.pop()),
            (false, Geometry::MultiCurve(mut c)) if c.len() == 1 => {
                Geometry::Curve(c.pop().unwrap_or(Curve::Line(Vec::new())))
            }
            (false, Geometry::MultiPolygon(mut p)) if p.len() == 1 => {
                Geometry::Polygon(p.pop().unwrap_or_default())
            }
            (
                false,
                g @ (Geometry::MultiPoint(_) | Geometry::MultiCurve(_) | Geometry::MultiPolygon(_)),
            ) => {
                return Err(format!(
                    "çok parçalı {} {name} sütununa yazılamaz",
                    g.type_name()
                ));
            }
            (_, Geometry::Curve(c @ (Curve::Line(_) | Curve::Arc(_))))
                if name == "COMPOUNDCURVE" =>
            {
                Geometry::Curve(Curve::Compound(vec![c]))
            }
            (_, g) => g,
        });
    }
    one[0].take().ok_or_else(|| "geometri yok".to_owned())
}

/// Why a geometry cannot go into a geometry column whose Z and M are prohibited (0), mandatory (1) or optional (2)
/// (docs/adr/0584 §2): elevations or measures where the column takes none, none where it takes them always, or some
/// vertices with and some without (a WKB has one dimension: the rest would be made up or dropped). None when it fits;
/// nothing is dropped or made up on the way.
pub fn dims_problem(g: &Geometry, z: u8, m: u8) -> Option<String> {
    z_problem(g, z).or_else(|| m_problem(g, m))
}

/// What a geometry's places are called in a message (docs/adr/9407 decision 54): a point (a text's too) has no
/// vertex, a multi-point has points.
enum Places {
    Point,
    Points,
    Vertices,
}

impl Places {
    fn of(g: &Geometry) -> Places {
        match g {
            Geometry::Point(_) => Places::Point,
            Geometry::MultiPoint(_) => Places::Points,
            _ => Places::Vertices,
        }
    }

    /// Where the column asks for it: “”, “her noktada ”, “her köşede ”.
    fn each(&self) -> &'static str {
        match self {
            Places::Point => "",
            Places::Points => "her noktada ",
            Places::Vertices => "her köşede ",
        }
    }
}

/// [`dims_problem`]'s Z alone (docs/adr/9407 decision 28): a data layer's save asks it, and [`m_problem`] after it, an
/// export only where it does not write Z as asked; each says the Kot ver way that mends the object.
pub fn z_problem(g: &Geometry, z: u8) -> Option<String> {
    let [(any_z, all_z), _] = g.dims_of_all();
    let places = Places::of(g);
    if any_z && z == 0 {
        return Some("nesnenin kotları var, tablonun geometri sütunu Z almaz; kotları kaldırın (Kot ver › Kotu kaldır) ya da Z'li bir tabloya yazın".into());
    }
    if any_z && !all_z {
        return Some(match places {
            Places::Vertices => "bazı köşelerin kotu var, bazılarının yok (eksik kot); tabloya ya her köşe kotuyla ya hiçbiri kotsuz yazılır: eksik kotları doldurun (Kot ver › Yol boyunca doldur)",
            _ => "bazı noktaların kotu var, bazılarının yok (eksik kot); tabloya ya her nokta kotuyla ya hiçbiri kotsuz yazılır: eksik kotları verin (Kot ver)",
        }.into());
    }
    if !any_z && z == 1 {
        let to = match places {
            Places::Point => "noktaya",
            Places::Points => "noktalara",
            Places::Vertices => "köşelere",
        };
        return Some(format!(
            "nesnenin kotu yok, tablonun geometri sütunu {}Z ister; {to} kot verin (Kot ver › Sabit)",
            places.each()
        ));
    }
    None
}

/// [`dims_problem`]'s M alone, Z's three rules for measures (docs/adr/0584 §2, plan/geometri.md GM-37). A route's
/// measures are given by calibrating it; a point's are not (docs/adr/9407 decision 54).
pub fn m_problem(g: &Geometry, m: u8) -> Option<String> {
    let [_, (any_m, all_m)] = g.dims_of_all();
    let places = Places::of(g);
    if any_m && m == 0 {
        return Some(
            "nesnenin ölçüleri (M) var, tablonun geometri sütunu M almaz; M'li bir tabloya yazın"
                .into(),
        );
    }
    if any_m && !all_m {
        return Some(
            match places {
                Places::Vertices => {
                    "bazı köşelerin ölçüsü (M) var, bazılarının yok; rotayı kalibre edin"
                }
                _ => "bazı noktaların ölçüsü (M) var, bazılarının yok; tabloya ya her nokta ölçüsüyle ya hiçbiri ölçüsüz yazılır",
            }
            .into(),
        );
    }
    if !any_m && m == 1 {
        let mend = match places {
            Places::Vertices => "rotayı kalibre edin",
            _ => "M almayan bir tabloya yazın",
        };
        return Some(format!(
            "nesnenin ölçüsü (M) yok, tablonun geometri sütunu {}M ister; {mend}",
            places.each()
        ));
    }
    None
}

/// An object as a row of a table with `columns` and a geometry column of type `geometry`: its geometry fitted, its
/// attributes by column (the name, else the name in another case). `Ok(None)`: a kind the table has no geometry for.
pub fn row_for(
    e: &Entity,
    columns: &[gpkg::Column],
    geometry: Option<&str>,
) -> Result<Option<gpkg::NewRow>, String> {
    let g = match row_of(e) {
        Row::Left(_) => return Ok(None),
        Row::Record => None,
        Row::Geometry(g, _) => match geometry {
            Some(t) => Some(fit_one(g, t)?),
            None => return Err("öznitelik tablosuna geometrili nesne yazılamaz".into()),
        },
    };
    let attrs = &e.base().attrs;
    let values = columns
        .iter()
        .map(|c| {
            let v = attrs.get(&c.name).or_else(|| {
                attrs
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(&c.name))
                    .map(|(_, v)| v)
            });
            cell(v, &c.kind)
        })
        .collect();
    Ok(Some(gpkg::NewRow {
        fid: None,
        geometry: g,
        values,
    }))
}

/// A column's field kind, as the import reads it plainly by its type (docs/adr/0629 §4: a blob's binary).
pub fn column_kind(c: &gpkg::Column) -> Option<LayerFieldKind> {
    let reading = if matches!(c.kind, ColumnKind::Blob(_)) {
        Reading::Binary
    } else {
        Reading::Plain
    };
    field_of(c, reading).map(|f| f.kind)
}
