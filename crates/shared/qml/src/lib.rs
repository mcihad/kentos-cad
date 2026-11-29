//! A layer's style as a QML layer style file, `.qml` (docs/adr/0555, plan/gis.md CBS-17): the QML's `renderer-v2`
//! with its single symbol, categorized, graduated and rule-based renderers, and its simple fill, simple line, simple
//! marker and centroid fill symbol layers. Unlike SLD (docs/adr/0516) a QML says what its reader draws: sizes keep their
//! unit (mm, pixel, metres in map units), a symbol keeps its opacity, a disabled layer stays disabled, rules nest.
//! What KentOS's style has and these classes have not (a hatch, a gradient, a pattern, a marker line, an SVG or text
//! marker, a data-defined value, an expression the filter grammar cannot say) is named, never dropped in silence;
//! read back, what QML has and KentOS has not (another symbol layer class, a label, a data-defined property) is
//! named too.
//!
//! A QML is for one geometry type: the layer's objects choose it (areas before lines before points). Rule filters are
//! QML expressions: `"Ad" = 'x'` where KentOS writes `[Ad] = 'x'`; both go through the filter grammar SLD's writer
//! and reader share (`sld::Filter`). QML turns markers clockwise, KentOS counter-clockwise.

use std::fmt::Write as _;

use serde_json::{Map, Value, json};

use kentos_formats::sld::{
    self, Filter, Lit, Op, colour, colour_with, esc, field_of, filter_text, num, parse_filter,
    parse_qgis, round3,
};
pub use kentos_formats::sld::{Kinds, Read, StyleAsset, Written};

mod labels;
mod thematic;
// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod read;
mod values;
pub use read::*;
pub use values::*;

/// A point (1/72 inch), mm.
const POINT_MM: f64 = 25.4 / 72.0;

/// KentOS's marker shapes and QML's names for them; the others are named lost.
const SHAPES: [(&str, &str); 15] = [
    ("circle", "circle"),
    ("square", "square"),
    ("diamond", "diamond"),
    ("triangle", "triangle"),
    ("pentagon", "pentagon"),
    ("hexagon", "hexagon"),
    ("octagon", "octagon"),
    ("star", "star"),
    ("cross", "cross"),
    ("x", "cross2"),
    ("line", "line"),
    ("arrow", "arrow"),
    ("arrowhead", "filled_arrowhead"),
    ("chevron", "arrowhead"),
    ("semicircle", "semi_circle"),
];

/// QML's names KentOS draws as another shape of its own (read only).
const SHAPES_IN: [(&str, &str); 3] = [
    ("equilateral_triangle", "triangle"),
    ("quarter_circle", "quartercircle"),
    ("cross_fill", "cross"),
];

// ─── Expressions ──────────────────────────────────────────────────────────────────────────────────────

/// A filter as QML's expression.
fn qgis_text(f: &Filter) -> String {
    let field = |n: &str| format!("\"{}\"", n.replace('"', "\"\""));
    let lit = |l: &Lit| match l {
        Lit::Num(n) => num(*n),
        Lit::Text(s) => format!("'{}'", s.replace('\'', "''")),
    };
    let wrap = |p: &Filter, in_and: bool| match p {
        Filter::Or(_) if in_and => format!("({})", qgis_text(p)),
        Filter::And(_) if !in_and => format!("({})", qgis_text(p)),
        _ => qgis_text(p),
    };
    match f {
        Filter::Cmp(op, n, l) => {
            let op = if *op == Op::Ne { "<>" } else { op_text(*op) };
            format!("{} {op} {}", field(n), lit(l))
        }
        Filter::Between(n, a, b) => format!("{} BETWEEN {} AND {}", field(n), num(*a), num(*b)),
        Filter::Null(n) => format!("{} IS NULL", field(n)),
        Filter::Like(n, p) => format!("{} LIKE '{}'", field(n), p.replace('\'', "''")),
        Filter::And(parts) => parts
            .iter()
            .map(|p| wrap(p, true))
            .collect::<Vec<_>>()
            .join(" AND "),
        Filter::Or(parts) => parts
            .iter()
            .map(|p| wrap(p, false))
            .collect::<Vec<_>>()
            .join(" OR "),
        Filter::Not(inner) => match &**inner {
            Filter::Null(n) => format!("{} IS NOT NULL", field(n)),
            other => format!("NOT ({})", qgis_text(other)),
        },
    }
}

fn op_text(op: Op) -> &'static str {
    match op {
        Op::Eq => "=",
        Op::Ne => "<>",
        Op::Lt => "<",
        Op::Le => "<=",
        Op::Gt => ">",
        Op::Ge => ">=",
    }
}

// ─── Writing ──────────────────────────────────────────────────────────────────────────────────────────

/// A KentOS unit as QML's.
fn unit_out(unit: &str) -> &'static str {
    match unit {
        "m" => "RenderMetersInMapUnits",
        "px" => "Pixel",
        _ => "MM",
    }
}

/// A colour as a QML writes it, `r,g,b,a`.
fn rgba(v: &Value) -> Option<String> {
    let (rgb, a) = colour(v)?;
    let h = &rgb[1..];
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(0);
    Some(format!(
        "{},{},{},{}",
        c(0),
        c(2),
        c(4),
        (a * 255.0).round() as u8
    ))
}

/// The `<Option type="Map">` of a symbol layer.
fn options(pairs: &[(&str, String)], pad: &str) -> String {
    let mut s = format!("{pad}<Option type=\"Map\">\n");
    for (k, v) in pairs {
        let _ = writeln!(
            s,
            "{pad}  <Option name=\"{k}\" type=\"QString\" value=\"{}\"/>",
            esc(v)
        );
    }
    let _ = writeln!(s, "{pad}</Option>");
    s
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod exchange_tests;
