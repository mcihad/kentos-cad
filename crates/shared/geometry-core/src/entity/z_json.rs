//! The JSON of the shapes whose points carry their Zs (docs/adr/9407 §5 and decision 16, plan/geometri.md GM-26): a
//! point with a multi-point's other points, a line, a polyline and a polygon (their holes' and parts' as `Ring` and
//! `Part` read them), a dimension. The contract's rule, read and written by the core:
//!
//! - A list of points is one (a path's vertices, a hole's, a part's; a line's or a dimension's two points; a point's
//!   place with a multi-point's other points): every point has a `z` when one has, null for one without; none when
//!   none has. A list some of whose points have a `z` is refused ([`MIXED`](crate::coords::MIXED)).
//! - The old fields beside the places (`z`, `za`, `zb`, `zs`) are read and turned, never written; a Z given both ways is
//!   refused ([`TWICE`](crate::coords::TWICE)).
//! - A dimension's third point (`c`) is no point of its list.

use super::{Part, PointPart, Shape};
use crate::api::json::{Flat, FromJson, Json, ToJson, field, read_field};
use crate::coords::{Coords, Place, list_zs, place, read_written};
use crate::geom::arrangement::Ring;
use crate::geom::dimension::Look;
use crate::vec2::Vec2;

const POINT: &[&str] = &["p", "z", "parts"];
const LINE: &[&str] = &["a", "b", "za", "zb"];
const PATH: &[&str] = &["pts", "bulges", "holes", "parts", "zs"];
const DIMENSION: &[&str] = &[
    "a", "b", "offset", "height", "text", "style", "angle", "c", "mask", "za", "zb",
];

/// The JSON names a variant reads, its old ones included.
pub(super) fn field_names(tag: &str) -> &'static [&'static str] {
    match tag {
        "point" => POINT,
        "line" => LINE,
        "polyline" | "polygon" => PATH,
        "dimension" => DIMENSION,
        _ => &[],
    }
}

/// Whether `key` is the variant's: one it reads, or a dimension's look's.
pub(super) fn owns_field(tag: &str, key: &str) -> bool {
    field_names(tag).contains(&key) || (tag == "dimension" && Look::NAMES.contains(&key))
}

pub(super) fn from_json(tag: &str, v: &Json) -> Result<Shape, String> {
    match tag {
        "point" => point(v),
        "line" => {
            let (a, b, [za, zb]) = ends(v)?;
            Ok(Shape::Line { a, b, za, zb })
        }
        "polyline" => {
            let (pts, bulges, holes, parts) = path(v)?;
            // A closed line and its widths are the typed hosts' (`Entity::from_document_json`).
            Ok(Shape::Polyline {
                pts,
                bulges,
                holes,
                parts,
                closed: false,
                widths: None,
            })
        }
        "polygon" => {
            let (pts, bulges, holes, parts) = path(v)?;
            Ok(Shape::Polygon {
                pts,
                bulges,
                holes,
                parts,
            })
        }
        "dimension" => dimension(v),
        other => Err(format!("Shape: bilinmeyen tür “{other}”")),
    }
}

pub(super) fn write_fields(s: &Shape, out: &mut String, first: &mut bool) {
    match s {
        Shape::Point { p, z, parts } => {
            field(out, first, "kind", "point");
            let with = z.is_some() || parts.iter().flatten().any(|q| q.z.is_some());
            field(out, first, "p", &Place(*p, with.then_some(*z)));
            if let Some(parts) = parts {
                field(out, first, "parts", &PointParts(parts, with));
            }
        }
        Shape::Line { a, b, za, zb } => {
            field(out, first, "kind", "line");
            write_ends(out, first, (*a, *za), (*b, *zb));
        }
        Shape::Polyline {
            pts,
            bulges,
            holes,
            parts,
            ..
        } => {
            field(out, first, "kind", "polyline");
            write_path(out, first, pts, bulges, holes, parts);
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            field(out, first, "kind", "polygon");
            write_path(out, first, pts, bulges, holes, parts);
        }
        Shape::Dimension {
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
            look,
        } => {
            field(out, first, "kind", "dimension");
            write_ends(out, first, (*a, *za), (*b, *zb));
            field(out, first, "offset", offset);
            field(out, first, "height", height);
            field(out, first, "text", text);
            field(out, first, "style", style);
            field(out, first, "angle", angle);
            field(out, first, "c", c);
            field(out, first, "mask", mask);
            look.write_flat(out, first);
        }
        // `json_tagged!` gives this module the five above alone.
        _ => {}
    }
}

/// Two points as one list: both with a `z` when either has a Z.
fn write_ends(out: &mut String, first: &mut bool, a: (Vec2, Option<f64>), b: (Vec2, Option<f64>)) {
    let with = a.1.is_some() || b.1.is_some();
    field(out, first, "a", &Place(a.0, with.then_some(a.1)));
    field(out, first, "b", &Place(b.0, with.then_some(b.1)));
}

fn write_path(
    out: &mut String,
    first: &mut bool,
    pts: &Coords,
    bulges: &Option<Vec<f64>>,
    holes: &Option<Vec<Ring>>,
    parts: &Option<Vec<Part>>,
) {
    field(out, first, "pts", pts);
    field(out, first, "bulges", bulges);
    field(out, first, "holes", holes);
    field(out, first, "parts", parts);
}

/// A field's error with its name.
fn at(name: &'static str) -> impl Fn(String) -> String {
    move |e| format!("“{name}”: {e}")
}

/// Two points as one list, with the old `za` and `zb` beside them.
fn ends(v: &Json) -> Result<(Vec2, Vec2, [Option<f64>; 2]), String> {
    let (a, az) = place(v.get("a")).map_err(at("a"))?;
    let (b, bz) = place(v.get("b")).map_err(at("b"))?;
    let zs = list_zs(&[az, bz], &[read_field(v, "za")?, read_field(v, "zb")?])?;
    Ok((a, b, [zs[0], zs[1]]))
}

type PathFields = (
    Coords,
    Option<Vec<f64>>,
    Option<Vec<Ring>>,
    Option<Vec<Part>>,
);

fn path(v: &Json) -> Result<PathFields, String> {
    Ok((
        read_written(v.get("pts"), v.get("zs"))?,
        read_field(v, "bulges")?,
        read_field(v, "holes")?,
        read_field(v, "parts")?,
    ))
}

/// A point's place and a multi-point's other points, one list.
fn point(v: &Json) -> Result<Shape, String> {
    let (p, pz) = place(v.get("p")).map_err(at("p"))?;
    let z = read_field(v, "z")?;
    let parts = match v.get("parts") {
        Json::Null => None,
        Json::Arr(items) => Some(items),
        _ => return Err("“parts”: dizi bekleniyordu".into()),
    };
    let Some(items) = parts else {
        let zs = list_zs(&[pz], &[z])?;
        return Ok(Shape::Point {
            p,
            z: zs[0],
            parts: None,
        });
    };
    let mut places = Vec::with_capacity(items.len());
    let mut keys = Vec::with_capacity(items.len() + 1);
    let mut old = Vec::with_capacity(items.len() + 1);
    keys.push(pz);
    old.push(z);
    for item in items {
        let (q, qz) = place(item.get("p")).map_err(at("parts"))?;
        places.push(q);
        keys.push(qz);
        old.push(read_field(item, "z").map_err(at("parts"))?);
    }
    let zs = list_zs(&keys, &old)?;
    Ok(Shape::Point {
        p,
        z: zs[0],
        parts: Some(
            places
                .into_iter()
                .zip(&zs[1..])
                .map(|(p, z)| PointPart { p, z: *z })
                .collect(),
        ),
    })
}

fn dimension(v: &Json) -> Result<Shape, String> {
    let (a, b, [za, zb]) = ends(v)?;
    Ok(Shape::Dimension {
        a,
        b,
        offset: read_field(v, "offset")?,
        height: read_field(v, "height")?,
        text: read_field(v, "text")?,
        style: read_field(v, "style")?,
        angle: read_field(v, "angle")?,
        c: read_field(v, "c")?,
        mask: read_field(v, "mask")?,
        za,
        zb,
        look: Flat::read_flat(v)?,
    })
}

/// A multi-point's other points in its list: each `{p}`, its `p` with a `z` when the list has Zs.
struct PointParts<'a>(&'a [PointPart], bool);

impl ToJson for PointParts<'_> {
    fn write_json(&self, out: &mut String) {
        out.push('[');
        for (i, q) in self.0.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('{');
            let mut first = true;
            field(out, &mut first, "p", &Place(q.p, self.1.then_some(q.z)));
            out.push('}');
        }
        out.push(']');
    }
}

/// A multi-point's point alone, its own list: its `p` with a `z` when it has one; the old `z` beside it read.
impl FromJson for PointPart {
    fn from_json(v: &Json) -> Result<PointPart, String> {
        let (p, pz) = place(v.get("p")).map_err(at("p"))?;
        let zs = list_zs(&[pz], &[read_field(v, "z")?])?;
        Ok(PointPart { p, z: zs[0] })
    }
}

impl ToJson for PointPart {
    fn write_json(&self, out: &mut String) {
        out.push('{');
        let mut first = true;
        field(out, &mut first, "p", &Place(self.p, self.z.map(Some)));
        out.push('}');
    }
}

/// A part's ring with its old `zs` beside it read; written with its Zs in its points.
impl FromJson for Part {
    fn from_json(v: &Json) -> Result<Part, String> {
        if !matches!(v, Json::Obj(_)) {
            return Err("Part nesnesi bekleniyordu".into());
        }
        Ok(Part {
            pts: read_written(v.get("pts"), v.get("zs"))?,
            bulges: read_field(v, "bulges")?,
            holes: read_field(v, "holes")?,
        })
    }
}

crate::json_struct!(out Part { pts, bulges, holes });
