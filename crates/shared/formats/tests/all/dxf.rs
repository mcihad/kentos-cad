//! The DXF reader on the files in `fixtures/formats/v1/` (each built to
//! test one feature; the WASM test `apps/web/src/io/formats.wasm.test.ts` reads the
//! same files): every entity kind, object coordinate systems, nested and
//! array inserts, hatches with islands, dimensions, and files that are not
//! DXF at all. Expected values are worked out by hand from the file.

use kentos_contracts::{
    BlockId, DxfReadOptions, Entity, GradientShape, HatchPatternType, ImportResult, LeaderArrow,
    LineType, PatternLine, TextAlign, Vec2,
};
use kentos_formats::dxf;
use kentos_formats::math::{cos, sin};

// The tests by topic (plan/bakim.md BK-40).
mod annotations;
mod objects;

const PI: f64 = std::f64::consts::PI;

pub(super) fn fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../../fixtures/formats/v1/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn read(name: &str) -> ImportResult {
    dxf::read(&fixture(name), &DxfReadOptions::default()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Read with Blokları patlat: every insert opened into its objects, as before blocks (docs/adr/0144 §5).
fn opened(name: &str) -> ImportResult {
    let opts = DxfReadOptions {
        explode_blocks: true,
        ..DxfReadOptions::default()
    };
    dxf::read(&fixture(name), &opts).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn near(a: Vec2, b: Vec2) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

fn v(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

fn count(r: &ImportResult, kind: &str) -> u32 {
    r.report.counts.get(kind).copied().unwrap_or(0)
}

pub(super) fn skipped(r: &ImportResult, what: &str) -> Option<String> {
    r.report
        .skipped
        .iter()
        .find(|s| s.what == what)
        .map(|s| s.reason.clone())
}

/// The definitions `hatch-patterns.dxf` was made from: turned and scaled
/// there (Python), unturned and unscaled here by the reader.
fn family(angle: f64, origin: [f64; 2], offset: [f64; 2], dashes: &[f64]) -> PatternLine {
    PatternLine {
        angle,
        origin,
        offset,
        dashes: dashes.to_vec(),
    }
}

fn same_families(got: &[PatternLine], want: &[PatternLine]) -> bool {
    let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
    got.len() == want.len()
        && got.iter().zip(want).all(|(g, w)| {
            close(g.angle, w.angle)
                && close(g.origin[0], w.origin[0])
                && close(g.origin[1], w.origin[1])
                && close(g.offset[0], w.offset[0])
                && close(g.offset[1], w.offset[1])
                && g.dashes.len() == w.dashes.len()
                && g.dashes.iter().zip(&w.dashes).all(|(a, b)| close(*a, *b))
        })
}

fn text_width(text: &str) -> f64 {
    use kentos_geometry_core::text::{Font, width_em};
    width_em(text, Font::from_id("arimo"))
}

/// A DXF file from its sections, each a list of (code, value) groups.
pub(super) fn dxf_of(sections: &[(&str, Vec<(i32, String)>)]) -> Vec<u8> {
    let mut t = String::new();
    for (name, groups) in sections {
        t.push_str(&format!("  0\nSECTION\n  2\n{name}\n"));
        for (code, value) in groups {
            t.push_str(&format!("{code:>3}\n{value}\n"));
        }
        t.push_str("  0\nENDSEC\n");
    }
    t.push_str("  0\nEOF\n");
    t.into_bytes()
}

pub(super) fn groups(list: &[(i32, &str)]) -> Vec<(i32, String)> {
    list.iter().map(|(c, v)| (*c, v.to_string())).collect()
}

/// A line's two elevations.
fn ends(e: &Entity) -> (Option<f64>, Option<f64>) {
    match e {
        Entity::Line(l) => (l.za, l.zb),
        other => panic!("not a line: {other:?}"),
    }
}

/// A path's or an area's vertex elevations.
fn heights(e: &Entity) -> Option<Vec<Option<f64>>> {
    match e {
        Entity::Polyline(p) | Entity::Polygon(p) => p.zs.clone(),
        other => panic!("not a path: {other:?}"),
    }
}

/// Every vertex has this elevation, one of `n`.
fn all(z: f64, n: usize) -> Option<Vec<Option<f64>>> {
    Some(vec![Some(z); n])
}

/// A note of the report by what it is about.
fn noted(r: &ImportResult, what: &str) -> Option<String> {
    r.report
        .notes
        .iter()
        .find(|s| s.what == what)
        .map(|s| s.reason.clone())
}

/// A text as the texts' test reads it: words, place, height, turn, alignment,
/// width factor and mask.
type Placed<'a> = (
    &'a str,
    Vec2,
    f64,
    f64,
    Option<TextAlign>,
    Option<f64>,
    bool,
);

fn placed(e: &Entity) -> Placed<'_> {
    let Entity::Text(t) = e else {
        panic!("not a text: {e:?}")
    };
    (
        t.text.as_str(),
        t.p,
        t.height,
        t.rotation,
        t.align,
        t.width_factor,
        t.mask,
    )
}

/// A leader's vertices, note, height, turn, arrowhead and mask.
type Leader<'a> = (
    Vec<Vec2>,
    Option<&'a str>,
    f64,
    f64,
    Option<LeaderArrow>,
    bool,
);

fn leader(e: &Entity) -> Leader<'_> {
    let Entity::Leader(l) = e else {
        panic!("not a leader: {e:?}")
    };
    (
        l.pts.clone(),
        l.text.as_deref(),
        l.height,
        l.rotation,
        l.arrow,
        l.mask,
    )
}

/// An LTYPE record of `n` alternating dashes and gaps, hand-written tags.
fn long_ltype(name: &str, n: usize) -> String {
    let mut out = format!(
        "0\nLTYPE\n2\n{name}\n70\n0\n3\n{n} öğe\n72\n65\n73\n{n}\n40\n{}\n",
        n as f64
    );
    for i in 0..n {
        let len = if i % 2 == 0 { 1.5 } else { -0.5 };
        out.push_str(&format!("49\n{len}\n74\n0\n"));
    }
    out
}
