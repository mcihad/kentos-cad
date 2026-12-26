//! KentOS's own extended data (application "KENTOS", group 1001) on the
//! objects and layers the DXF writer produces: what DXF cannot hold but a
//! KentOS import needs to get the same drawing back. Other programs keep
//! it with the object (the application is registered in the APPID table)
//! and draw the object as the plain DXF it also is.
//!
//! Every item is a list, so a reader skips what it does not know:
//!
//! ```text
//! 1001 KENTOS
//! 1002 {  1000 label    <string>                 1002 }   the object's label (parcel number, point name)
//! 1002 {  1000 attr     <string> <string>        1002 }   one GIS attribute: key, value (an INSERT's ATTRIBs hold its block's, docs/adr/0144 §7)
//! 1002 {  1000 symbol   <string>                 1002 }   the library symbol drawn for it
//! 1002 {  1000 symbolplace <json>                1002 }   a point's own symbol size and turn as KentOS holds it (docs/adr/9377)
//! 1002 {  1000 color    <string>                 1002 }   the colour as the app names it ("fg", "#7fb2e5")
//! 1002 {  1000 weight   1040 <mm>                1002 }   the object's own line weight, exactly (370 holds the nearest DXF one)
//! 1002 {  1000 hole     1005 <handle>            1002 }   a ring of the polygon with that handle
//! 1002 {  1000 curve    1070 <0|1>               1002 }   a SPLINE through its fit points is KentOS's curve (1: closed)
//! 1002 {  1000 line                              1002 }   a closed LWPOLYLINE or POLYLINE is a closed line, not an area (docs/adr/0258 §1)
//! 1002 {  1000 arc      1040 <a0> 1040 <a1>      1002 }   the arc's angles in radians, exactly
//! 1002 {  1000 pattern  1040 <angle> 1040 <gap>  1002 }   the hatch's angle and spacing, exactly
//! 1002 {  1000 hatch    <json>                   1002 }   a hatch's pattern or gradient as KentOS holds it, exactly (docs/adr/0186 §9)
//! 1002 {  1000 turn     1040 <radians>         1002 }   an INSERT's turn, exactly (docs/adr/0144 §5)
//! 1002 {  1000 z                                 1002 }   the object's elevations are data, even when all 0 (a point's, a line's, a path's,
//!                                                         a curve's, a plane's: docs/adr/9407 decision 27)
//! 1002 {  1000 noz      <hex string>             1002 }   the vertices with no elevation, while the others have one: a bit each (docs/adr/0142)
//! 1002 {  1000 mask                              1002 }   the text is drawn over a mask of the drawing's background (docs/adr/0145; DXF's TEXT has none)
//! 1002 {  1000 fit      1040 <factor>            1002 }   the TEXT is in KentOS's own face: its 41 is its width factor times this, Arial's fit (docs/adr/8046 §2)
//! 1002 {  1000 height   1040 <em>                1002 }   the text's own height (an em), when its 40 (the capitals' height) divided back does not give it exactly (docs/adr/8046 §3)
//! 1002 {  1000 spacing  1040 <factor>            1002 }   an MTEXT's own line spacing, when its 44 times its face's share does not give it back exactly (docs/adr/8046 §3)
//! 1002 {  1000 at       1040 <x> 1040 <y>        1002 }   an aligned text's own point, when its file point (lowered so its baseline stays) raised back does not give it exactly (docs/adr/8046 §3)
//! 1002 {  1000 arrow    <string>                 1002 }   a LEADER's arrowhead DXF cannot name (its arrow block's name taken; docs/adr/0146 §8, 0205 §7)
//! 1002 {  1000 arrowsize 1040 <times>            1002 }   a LEADER's arrowhead's length over its height, exactly (DIMASZ over 40 rounds it; docs/adr/0205 §7)
//! 1002 {  1000 note     <string>                 1002 }   a LEADER's note, exactly (when its MTEXT's notation cannot say it)
//! 1002 {  1000 noteturn 1040 <degrees>           1002 }   a LEADER's note's turn, exactly (its MTEXT's direction rounds it)
//! 1002 {  1000 face     <json>                   1002 }   a TEXT's or an MTEXT's style and face as KentOS writes them (docs/adr/0183 §7)
//! 1002 {  1000 look     <json>                   1002 }   a DIMENSION's style and look, its style's id and its value's writing
//! 1002 {  1000 tablestyle <json>                 1002 }   a TABLESTYLE object is this project table style, exactly (docs/adr/1128 §3)
//! 1002 {  1000 tablestyleref 1005 <handle>       1002 }   a table's INSERT follows the TABLESTYLE object with that handle (docs/adr/1128 §3)
//! 1002 {  1000 dimension <style> 1040 <offset> 1040 <height>
//!         [1002 { 1000 text <string> 1002 }] [1002 { 1000 center 1040 <x> 1040 <y> 1002 }]
//!         [1002 { 1000 za 1040 <metres> 1002 }] [1002 { 1000 zb 1040 <metres> 1002 }]
//!                                                1002 }   a DIMENSION (an ARC_DIMENSION, a LARGE_RADIAL_DIMENSION)
//!                                                         is this KentOS dimension; its points' Zs (docs/adr/0147 §8,
//!                                                         9407 decision 27)
//! ```
//!
//! A string is one 1000 group, or its pieces in a nested 1002 list when it
//! is longer than a group may be (255 bytes); control characters and the
//! caret are in DXF's caret notation ("^J", "^ "). Values that DXF itself
//! rounds (angles in degrees, pattern offsets) are used by the reader only
//! while they agree with the entity's own data: an edit in another program
//! wins over stale extended data.

use std::collections::BTreeMap;

use crate::num::{dxf_real, parse_int, parse_real};

/// The registered application name.
pub const APP: &str = "KENTOS";

/// The application DXF files keep a hatch's background colour under (docs/adr/9382): its one 1071 is the colour's method in
/// the top byte (0xC2 a colour of its own, its red, green and blue below; 0xC3 a palette index below) as a signed
/// 32-bit number. Yellow by its palette index is 0xC3000002, written −1023410174.
pub const HATCH_BACKGROUND_APP: &str = "HATCHBACKGROUNDCOLOR";

/// A hatch background's `#RRGGBB` as its 1071: 0xC2RRGGBB, signed.
pub fn hatch_background_value(colour: &str) -> Option<i32> {
    let hex = colour.strip_prefix('#').filter(|h| h.len() == 6)?;
    let rgb = u32::from_str_radix(hex, 16).ok()?;
    Some((0xC200_0000u32 | rgb) as i32)
}

/// A 1071 as a hatch background's `#RRGGBB`: a colour of its own, or a palette index's colour; none for another method.
pub fn hatch_background_colour(value: i64) -> Option<String> {
    let v = (value as u32) as u64;
    match v >> 24 {
        0xC2 => Some(format!("#{:06X}", v & 0xFF_FFFF)),
        0xC3 => {
            let index = u8::try_from(v & 0xFF)
                .ok()
                .filter(|i| (1..=255).contains(i))?;
            let [r, g, b] = super::aci::rgb(index);
            Some(format!("#{r:02X}{g:02X}{b:02X}"))
        }
        _ => None,
    }
}

/// Bytes of one string group at most (DXF allows 255).
const PIECE: usize = 250;
/// Extended data a DXF reader keeps per object at most (16 KB), with room to spare.
pub const MAX_BYTES: usize = 16_000;
/// Lists nest at most this deep (a string's pieces are one level).
const MAX_DEPTH: usize = 8;

/// What an object's or a layer's KENTOS data says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Meta {
    pub label: Option<String>,
    pub attrs: BTreeMap<String, String>,
    pub symbol: Option<String>,
    pub color: Option<String>,
    /// The object's own line weight in mm when its 370 rounds it (docs/adr/0139).
    pub line_weight: Option<f64>,
    /// Handle of the polygon this closed polyline is a hole of.
    pub hole_of: Option<u64>,
    /// The SPLINE is KentOS's curve through its fit points; true: closed.
    pub curve: Option<bool>,
    /// The closed LWPOLYLINE or POLYLINE is a closed line, not an area
    /// (docs/adr/0258 §1), whatever the reader's `closedPolylines` says.
    pub line: bool,
    /// Arc angles in radians.
    pub arc: Option<(f64, f64)>,
    /// Hatch angle (degrees) and spacing.
    pub pattern: Option<(f64, f64)>,
    /// A hatch's pattern or gradient as the contract's JSON (docs/adr/0186
    /// §9): the families, the angle and scale DXF's groups round.
    pub hatch: Option<String>,
    /// A point's own symbol size and turn as the contract's JSON (`look.symbolPlace`, docs/adr/9377).
    pub symbol_place: Option<String>,
    /// An insert's turn in radians (its 50 holds degrees).
    pub turn: Option<f64>,
    /// The object's elevations are data even when they are all 0: a DXF
    /// point, line or 3D polyline with nothing but zeros has none, unless told.
    pub z: bool,
    /// The vertices (in the order written) that have no elevation while the
    /// object has some: DXF writes them as 0. Ascending, without repeats.
    pub no_z: Vec<usize>,
    /// The DIMENSION is a KentOS dimension (`dimension.rs`).
    pub dimension: Option<DimMeta>,
    /// The TEXT is drawn over a mask (docs/adr/0145 §7).
    pub mask: bool,
    /// The TEXT is in KentOS's own face, written in Standard (Arial elsewhere): its 41 holds its width factor times
    /// this factor, Barlow's width over Arial's (docs/adr/8046 §2).
    pub fit: Option<f64>,
    /// The text's own height (an em), when the file's capitals' height divided back by its face's share does not give it
    /// exactly (docs/adr/8046 §3).
    pub height: Option<f64>,
    /// An MTEXT's own line spacing, when the file's 44 times its face's share does not give it back exactly
    /// (docs/adr/8046 §3).
    pub spacing: Option<f64>,
    /// An aligned text's own point, when the file's (lowered by its capitals' share, docs/adr/8046 §3) raised back
    /// does not give it exactly.
    pub at: Option<(f64, f64)>,
    /// A LEADER's arrowhead by the app's name, when DXF cannot say it
    /// (docs/adr/0146 §8), its note and the note's turn (degrees), exactly.
    pub arrow: Option<String>,
    /// A LEADER's arrowhead's length over its height (docs/adr/0205 §7),
    /// when DIMASZ over its height does not give it back exactly.
    pub arrow_size: Option<f64>,
    pub note: Option<String>,
    pub note_turn: Option<f64>,
    /// A text's style and face, a dimension's style and look, as the
    /// contract's JSON (docs/adr/0183 §7): what STYLE, DIMSTYLE and DSTYLE
    /// say only in part (the style's id, open and dot arrowheads, a unit).
    pub face: Option<String>,
    pub look: Option<String>,
    /// A table's own fields as the contract's JSON (docs/adr/0184 §7): its
    /// INSERT draws it with lines and texts, KentOS reads the table back.
    pub table: Option<String>,
    /// A text along a curve's own fields as the contract's JSON (docs/adr/0196
    /// §5): its INSERT draws its letters, KentOS reads the text back.
    pub along: Option<String>,
    /// A multi-line text's indents, tab stops and columns as the contract's JSON (docs/adr/0324 §4): MTEXT's
    /// `\p` holds the indents and tabs, not the columns KentOS lays out.
    pub layout: Option<String>,
    /// A text's fields as the contract's JSON (docs/adr/0325 §1): other programs read their letters, the values last
    /// written; KentOS reads the bindings back.
    pub fields: Option<String>,
    /// A leader's other arms as their points' JSON (docs/adr/0326 §1); each is also a LEADER of its own, which a
    /// reader of KentOS's data leaves out (`arm`).
    pub arms: Option<String>,
    /// The LEADER is another arm of a leader written before it.
    pub arm: bool,
    /// The INSERT draws a KentOS object as a block (a dimension's or a leader's look, docs/adr/0327 §6): the object
    /// as the contract's JSON, which KentOS reads back.
    pub object: Option<String>,
    /// A TABLESTYLE object's project table style as the contract's JSON (docs/adr/1128 §3): its groups say it in part.
    pub table_style: Option<String>,
    /// A table's INSERT: the handle of the TABLESTYLE object its table follows (docs/adr/1128 §3).
    pub table_style_ref: Option<u64>,
    /// An insert's ATTRIB tags KentOS wrote for attribute names DXF's tags cannot hold (docs/adr/4380: white space as
    /// "_", a tag taken before "_2" …): tag → name. Read back, the ATTRIB under the tag takes the name, its value the
    /// file's.
    pub tag_names: BTreeMap<String, String>,
    /// A picture's own fields without its source, as the contract's JSON (docs/adr/9502): the IMAGE's vectors round
    /// them.
    pub picture: Option<String>,
    /// A mask's own outline and frame as JSON (docs/adr/9502): the WIPEOUT's box rounds its corners, its frame is every
    /// mask's.
    pub wipeout: Option<String>,
    /// A clipped insert's own clipping as JSON (docs/adr/9502): the filter says no frame, and not that the outside is
    /// kept.
    pub clip: Option<String>,
    /// A text of one line over a mask, written as an MTEXT: its own place, height and turn as JSON (docs/adr/9502).
    pub one_line: Option<String>,
}

/// A STYLE record's `face` when KentOS wrote it for a styleless face
/// (`KENTOS_‹AİLE›`): texts naming it follow no style of the project.
pub const STYLELESS: &str = "styleless";

/// What a DXF dimension does not say of a KentOS dimension. The reader
/// takes it only while the DIMENSION's own points agree with it.
#[derive(Clone, Debug, PartialEq)]
pub struct DimMeta {
    /// The style as the app names it ("" when it has none: aligned).
    pub style: String,
    pub offset: f64,
    pub height: f64,
    /// The dimension's own text, exactly (group 1 holds it in MTEXT's notation).
    pub text: Option<String>,
    /// A diameter dimension's centre (the DIMENSION holds two points on the circle).
    pub center: Option<(f64, f64)>,
    /// Its points' Zs, metres: a slope's two elevations (docs/adr/0147 §8: DXF has no slope dimension), a level mark's
    /// one, another kind's its points' (docs/adr/9407 decisions 26, 27).
    pub za: Option<f64>,
    pub zb: Option<f64>,
}

impl Meta {
    pub fn is_empty(&self) -> bool {
        self == &Meta::default()
    }
}

// ── Writing ─────────────────────────────────────────────────────────────

/// Vertex numbers (ascending) as a bit mask in hex: character `k` holds the
/// vertices 4k to 4k + 3, the lowest as its lowest bit. A fixed size however
/// many vertices are named.
fn mask_encode(indices: &[usize]) -> String {
    let len = indices.iter().max().map_or(0, |m| m / 4 + 1);
    let mut nibbles = vec![0u8; len];
    for &i in indices {
        nibbles[i / 4] |= 1 << (i % 4);
    }
    nibbles
        .iter()
        .map(|n| char::from_digit(u32::from(*n), 16).unwrap_or('0'))
        .collect()
}

/// The vertex numbers a mask names (anything that is not a hex digit names
/// none). No more of it is read than a writer can give an object (`MAX_BYTES`).
fn mask_decode(mask: &str) -> Vec<usize> {
    let mut out = Vec::new();
    for (k, c) in mask.chars().take(MAX_BYTES).enumerate() {
        let n = c.to_digit(16).unwrap_or(0);
        out.extend((0..4).filter(|j| n & (1 << j) != 0).map(|j| 4 * k + j));
    }
    out
}

/// A string in DXF's caret notation: control characters as "^" and the
/// character 64 above, the caret itself as "^ ".
pub fn caret_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        push_encoded(c, &mut out);
    }
    out
}

fn push_encoded(c: char, out: &mut String) {
    match c {
        '^' => out.push_str("^ "),
        '\u{0}'..='\u{1F}' => {
            out.push('^');
            out.push(char::from(c as u8 + 64));
        }
        _ => out.push(c),
    }
}

/// The string groups of one value: a single 1000 group, or its pieces in a
/// nested list (never splitting a character or a caret pair).
fn string(s: &str, out: &mut Vec<(i32, String)>) {
    let mut pieces: Vec<String> = vec![String::new()];
    let mut unit = String::new();
    for c in s.chars() {
        unit.clear();
        push_encoded(c, &mut unit);
        if let Some(last) = pieces.last_mut() {
            if last.len() + unit.len() > PIECE {
                pieces.push(unit.clone());
            } else {
                last.push_str(&unit);
            }
        }
    }
    if pieces.len() == 1 {
        out.push((1000, pieces.pop().unwrap_or_default()));
    } else {
        out.push((1002, "{".into()));
        out.extend(pieces.into_iter().map(|p| (1000, p)));
        out.push((1002, "}".into()));
    }
}

fn item(tag: &str, out: &mut Vec<(i32, String)>, values: impl FnOnce(&mut Vec<(i32, String)>)) {
    out.push((1002, "{".into()));
    out.push((1000, tag.into()));
    values(out);
    out.push((1002, "}".into()));
}

/// The groups of `meta`, "1001 KENTOS" first; empty when there is nothing to say.
pub fn groups(meta: &Meta) -> Vec<(i32, String)> {
    let mut out: Vec<(i32, String)> = Vec::new();
    if meta.is_empty() {
        return out;
    }
    out.push((1001, APP.into()));
    if let Some(l) = &meta.label {
        item("label", &mut out, |o| string(l, o));
    }
    for (k, v) in &meta.attrs {
        item("attr", &mut out, |o| {
            string(k, o);
            string(v, o);
        });
    }
    for (tag, name) in &meta.tag_names {
        item("tagname", &mut out, |o| {
            string(tag, o);
            string(name, o);
        });
    }
    if let Some(s) = &meta.symbol {
        item("symbol", &mut out, |o| string(s, o));
    }
    if let Some(c) = &meta.color {
        item("color", &mut out, |o| string(c, o));
    }
    if let Some(w) = meta.line_weight {
        item("weight", &mut out, |o| o.push((1040, dxf_real(w))));
    }
    if let Some(h) = meta.hole_of {
        item("hole", &mut out, |o| o.push((1005, format!("{h:X}"))));
    }
    if let Some(closed) = meta.curve {
        item("curve", &mut out, |o| {
            o.push((1070, if closed { "1" } else { "0" }.into()))
        });
    }
    if meta.line {
        item("line", &mut out, |_| {});
    }
    if meta.arm {
        item("arm", &mut out, |_| {});
    }
    if let Some(a) = &meta.object {
        item("object", &mut out, |o| string(a, o));
    }
    if let Some(a) = &meta.arms {
        item("arms", &mut out, |o| string(a, o));
    }
    if let Some((a0, a1)) = meta.arc {
        item("arc", &mut out, |o| {
            o.push((1040, dxf_real(a0)));
            o.push((1040, dxf_real(a1)));
        });
    }
    if let Some((angle, spacing)) = meta.pattern {
        item("pattern", &mut out, |o| {
            o.push((1040, dxf_real(angle)));
            o.push((1040, dxf_real(spacing)));
        });
    }
    if let Some(turn) = meta.turn {
        item("turn", &mut out, |o| o.push((1040, dxf_real(turn))));
    }
    if meta.z {
        item("z", &mut out, |_| {});
    }
    if !meta.no_z.is_empty() {
        item("noz", &mut out, |o| string(&mask_encode(&meta.no_z), o));
    }
    if meta.mask {
        item("mask", &mut out, |_| {});
    }
    if let Some(f) = meta.fit {
        item("fit", &mut out, |o| o.push((1040, dxf_real(f))));
    }
    if let Some(h) = meta.height {
        item("height", &mut out, |o| o.push((1040, dxf_real(h))));
    }
    if let Some(s) = meta.spacing {
        item("spacing", &mut out, |o| o.push((1040, dxf_real(s))));
    }
    if let Some((x, y)) = meta.at {
        item("at", &mut out, |o| {
            o.push((1040, dxf_real(x)));
            o.push((1040, dxf_real(y)));
        });
    }
    if let Some(a) = &meta.arrow {
        item("arrow", &mut out, |o| string(a, o));
    }
    if let Some(k) = meta.arrow_size {
        item("arrowsize", &mut out, |o| o.push((1040, dxf_real(k))));
    }
    if let Some(n) = &meta.note {
        item("note", &mut out, |o| string(n, o));
    }
    if let Some(t) = meta.note_turn {
        item("noteturn", &mut out, |o| o.push((1040, dxf_real(t))));
    }
    if let Some(f) = &meta.face {
        item("face", &mut out, |o| string(f, o));
    }
    if let Some(l) = &meta.look {
        item("look", &mut out, |o| string(l, o));
    }
    if let Some(t) = &meta.table {
        item("table", &mut out, |o| string(t, o));
    }
    if let Some(t) = &meta.table_style {
        item("tablestyle", &mut out, |o| string(t, o));
    }
    if let Some(h) = meta.table_style_ref {
        item("tablestyleref", &mut out, |o| {
            o.push((1005, format!("{h:X}")))
        });
    }
    if let Some(l) = &meta.layout {
        item("layout", &mut out, |o| string(l, o));
    }
    if let Some(f) = &meta.fields {
        item("fields", &mut out, |o| string(f, o));
    }
    if let Some(c) = &meta.along {
        item("along", &mut out, |o| string(c, o));
    }
    if let Some(h) = &meta.hatch {
        item("hatch", &mut out, |o| string(h, o));
    }
    if let Some(p) = &meta.symbol_place {
        item("symbolplace", &mut out, |o| string(p, o));
    }
    for (tag, json) in [
        ("picture", &meta.picture),
        ("wipeout", &meta.wipeout),
        ("clip", &meta.clip),
        ("oneline", &meta.one_line),
    ] {
        if let Some(json) = json {
            item(tag, &mut out, |o| string(json, o));
        }
    }
    if let Some(d) = &meta.dimension {
        item("dimension", &mut out, |o| {
            string(&d.style, o);
            o.push((1040, dxf_real(d.offset)));
            o.push((1040, dxf_real(d.height)));
            if let Some(t) = &d.text {
                item("text", o, |o| string(t, o));
            }
            if let Some((x, y)) = d.center {
                item("center", o, |o| {
                    o.push((1040, dxf_real(x)));
                    o.push((1040, dxf_real(y)));
                });
            }
            for (tag, z) in [("za", d.za), ("zb", d.zb)] {
                if let Some(z) = z {
                    item(tag, o, |o| o.push((1040, dxf_real(z))));
                }
            }
        });
    }
    out
}

/// Whether an object's KentOS data stays within what a DXF reader keeps.
pub fn fits(meta: &Meta) -> bool {
    size(&groups(meta)) <= MAX_BYTES
}

/// About how many bytes a DXF reader counts for these groups (the limit is 16 KB per object).
pub fn size(groups: &[(i32, String)]) -> usize {
    groups.iter().map(|(_, v)| v.len() + 4).sum()
}

// ── Reading ─────────────────────────────────────────────────────────────

/// DXF's caret notation back to characters: "^" and a character from "@"
/// to "_" is the control character 64 below it, "^ " a caret. Anything else
/// after a caret stays as written.
pub fn caret_decode(s: &str) -> String {
    if !s.contains('^') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '^' {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some(' ') => {
                chars.next();
                out.push('^');
            }
            Some(n @ '@'..='_') => {
                chars.next();
                out.push(char::from(n as u8 - 64));
            }
            _ => out.push('^'),
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
enum Value {
    Str(String),
    Real(f64),
    Int(i64),
    Handle(u64),
    List(Vec<Value>),
}

/// Passes over a list nested too deep to read, up to its closing "}".
fn skip_list(groups: &[(i32, String)], i: &mut usize) {
    let mut level = 1usize;
    while let Some((code, v)) = groups.get(*i) {
        *i += 1;
        if *code == 1002 {
            match v.trim() {
                "{" => level += 1,
                "}" => {
                    level -= 1;
                    if level == 0 {
                        return;
                    }
                }
                _ => {}
            }
        }
    }
}

/// The values of a list up to its closing "}" (or the end), from `groups[*i]`.
fn list(groups: &[(i32, String)], i: &mut usize, depth: usize) -> Vec<Value> {
    let mut out = Vec::new();
    while let Some((code, v)) = groups.get(*i) {
        *i += 1;
        match *code {
            1002 if v.trim() == "}" => break,
            1002 if v.trim() == "{" => {
                if depth >= MAX_DEPTH {
                    skip_list(groups, i);
                } else {
                    out.push(Value::List(list(groups, i, depth + 1)));
                }
            }
            1000 => out.push(Value::Str(caret_decode(v))),
            1040..=1042 => {
                if let Some(x) = parse_real(v) {
                    out.push(Value::Real(x));
                }
            }
            1070 | 1071 => {
                if let Some(x) = parse_int(v) {
                    out.push(Value::Int(x));
                }
            }
            1005 => {
                if let Ok(h) = u64::from_str_radix(v.trim(), 16) {
                    out.push(Value::Handle(h));
                }
            }
            _ => {}
        }
    }
    out
}

/// A string value: one string, or the pieces of a nested list.
fn text(v: Option<&Value>) -> Option<String> {
    match v? {
        Value::Str(s) => Some(s.clone()),
        Value::List(parts) => parts
            .iter()
            .map(|p| match p {
                Value::Str(s) => Some(s.as_str()),
                _ => None,
            })
            .collect::<Option<Vec<&str>>>()
            .map(|p| p.concat()),
        _ => None,
    }
}

fn real(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Real(x) => Some(*x),
        _ => None,
    }
}

/// Reads the KENTOS data among an object's groups (code, decoded value):
/// the groups after "1001 KENTOS" up to the next application. None when
/// there is none; items and values it does not know are passed over.
pub fn read(groups: &[(i32, String)]) -> Option<Meta> {
    let start = groups
        .iter()
        .position(|(c, v)| *c == 1001 && v.trim().eq_ignore_ascii_case(APP))?
        + 1;
    let end = groups[start..]
        .iter()
        .position(|(c, _)| *c == 1001)
        .map_or(groups.len(), |k| start + k);
    let own = &groups[start..end];
    let mut m = Meta::default();
    let mut i = 0;
    while i < own.len() {
        let (code, v) = &own[i];
        i += 1;
        if !(*code == 1002 && v.trim() == "{") {
            continue;
        }
        let values = list(own, &mut i, 1);
        let Some(Value::Str(tag)) = values.first() else {
            continue;
        };
        let (a, b) = (values.get(1), values.get(2));
        match tag.as_str() {
            "label" => m.label = text(a).or(m.label),
            "attr" => {
                if let (Some(k), Some(v)) = (text(a), text(b)) {
                    m.attrs.insert(k, v);
                }
            }
            "tagname" => {
                if let (Some(tag), Some(name)) = (text(a), text(b)) {
                    m.tag_names.insert(tag, name);
                }
            }
            "symbol" => m.symbol = text(a).or(m.symbol),
            "color" => m.color = text(a).or(m.color),
            "weight" => m.line_weight = real(a).or(m.line_weight),
            "hole" => {
                if let Some(Value::Handle(h)) = a {
                    m.hole_of = Some(*h);
                }
            }
            "curve" => {
                if let Some(Value::Int(n)) = a {
                    m.curve = Some(*n != 0);
                }
            }
            "arc" => {
                if let (Some(x), Some(y)) = (real(a), real(b)) {
                    m.arc = Some((x, y));
                }
            }
            "at" => {
                if let (Some(x), Some(y)) = (real(a), real(b)) {
                    m.at = Some((x, y));
                }
            }
            "pattern" => {
                if let (Some(x), Some(y)) = (real(a), real(b)) {
                    m.pattern = Some((x, y));
                }
            }
            "turn" => m.turn = real(a).or(m.turn),
            "z" => m.z = true,
            "line" => m.line = true,
            "arm" => m.arm = true,
            "arms" => m.arms = text(a).or(m.arms),
            "object" => m.object = text(a).or(m.object),
            "noz" => m.no_z = text(a).map(|t| mask_decode(&t)).unwrap_or_default(),
            "mask" => m.mask = true,
            "fit" => m.fit = real(a).or(m.fit),
            "height" => m.height = real(a).or(m.height),
            "spacing" => m.spacing = real(a).or(m.spacing),
            "arrow" => m.arrow = text(a).or(m.arrow),
            "note" => m.note = text(a).or(m.note),
            "face" => m.face = text(a).or(m.face),
            "look" => m.look = text(a).or(m.look),
            "table" => m.table = text(a).or(m.table),
            "tablestyle" => m.table_style = text(a).or(m.table_style),
            "tablestyleref" => {
                if let Some(Value::Handle(h)) = a {
                    m.table_style_ref = Some(*h);
                }
            }
            "along" => m.along = text(a).or(m.along),
            "layout" => m.layout = text(a).or(m.layout),
            "fields" => m.fields = text(a).or(m.fields),
            "hatch" => m.hatch = text(a).or(m.hatch),
            "symbolplace" => m.symbol_place = text(a).or(m.symbol_place),
            "picture" => m.picture = text(a).or(m.picture),
            "wipeout" => m.wipeout = text(a).or(m.wipeout),
            "clip" => m.clip = text(a).or(m.clip),
            "oneline" => m.one_line = text(a).or(m.one_line),
            "noteturn" => m.note_turn = real(a).or(m.note_turn),
            "arrowsize" => m.arrow_size = real(a).or(m.arrow_size),
            "dimension" => m.dimension = dimension(&values).or(m.dimension),
            _ => {}
        }
    }
    Some(m)
}

/// A "dimension" item: the style, offset and height, then tagged lists.
fn dimension(values: &[Value]) -> Option<DimMeta> {
    let mut d = DimMeta {
        style: text(values.get(1))?,
        offset: real(values.get(2))?,
        height: real(values.get(3))?,
        text: None,
        center: None,
        za: None,
        zb: None,
    };
    for v in values.iter().skip(4) {
        let Value::List(inner) = v else { continue };
        match inner.first() {
            Some(Value::Str(tag)) if tag == "text" => d.text = text(inner.get(1)),
            Some(Value::Str(tag)) if tag == "center" => {
                d.center = real(inner.get(1)).zip(real(inner.get(2)));
            }
            Some(Value::Str(tag)) if tag == "za" => d.za = real(inner.get(1)),
            Some(Value::Str(tag)) if tag == "zb" => d.zb = real(inner.get(1)),
            _ => {}
        }
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    /// A hatch's background as DXF files keep it (docs/adr/9382): its own colour as 0xC2RRGGBB, signed; the palette's
    /// yellow as the reference file says it (−1023410174 = 0xC3000002); by layer (0xC0) no background.
    #[test]
    fn a_hatch_background_is_the_files_colour_number() {
        let v = super::hatch_background_value("#A8D08D").expect("a colour");
        assert_eq!(v as u32, 0xC2A8_D08D);
        assert!(v < 0);
        assert_eq!(
            super::hatch_background_colour(i64::from(v)).as_deref(),
            Some("#A8D08D")
        );
        assert_eq!(
            super::hatch_background_colour(-1_023_410_174).as_deref(),
            Some("#FFFF00")
        );
        assert_eq!(
            super::hatch_background_colour(0xC000_0000u32 as i32 as i64),
            None
        );
        assert_eq!(super::hatch_background_value("#a8d08"), None);
    }

    use super::*;

    fn g(list: &[(i32, &str)]) -> Vec<(i32, String)> {
        list.iter().map(|(c, s)| (*c, s.to_string())).collect()
    }

    #[test]
    fn everything_written_reads_back() {
        let mut attrs = BTreeMap::new();
        attrs.insert("Parsel".to_string(), "12".to_string());
        attrs.insert("Not".to_string(), "iki\nsatır ^ ve ^J".to_string());
        attrs.insert("Uzun".to_string(), "ğ".repeat(400));
        let meta = Meta {
            layout: None,
            fields: Some("[]".into()),
            arms: Some("[[[1,2]]]".into()),
            arm: true,
            object: Some("{\"kind\":\"leader\"}".into()),
            label: Some("attr".into()),
            attrs,
            symbol: Some("mpyy.konut".into()),
            symbol_place: Some(r#"{"size":3.0,"unit":"paper","angle":30.0}"#.into()),
            color: Some("fg-dim".into()),
            line_weight: Some(0.1 + 0.23),
            hole_of: Some(0x2F),
            curve: Some(true),
            line: true,
            arc: Some((0.1 + 0.2, -1.0 / 3.0)),
            pattern: Some((45.0, 2.5e-3)),
            turn: Some(0.1),
            z: true,
            no_z: vec![0, 3, 4, 9, 4001],
            dimension: Some(DimMeta {
                style: "diameter".into(),
                offset: 0.1 + 0.2,
                height: 2.5,
                text: Some("Ø {12} \\P ^".into()),
                center: Some((452_345.123, 4_412_345.678)),
                za: Some(102.4),
                zb: Some(101.15),
            }),
            mask: true,
            arrow: Some("dot".into()),
            arrow_size: Some(0.1 + 0.2),
            note: Some("Ø150 \\ {PVC}".into()),
            note_turn: Some(29.999_999_999_999_996),
            face: Some(r#"{"textStyle":"a","font":"arimo","bold":true}"#.into()),
            fit: Some(0.921),
            height: Some(1.0 / 3.0),
            spacing: Some(1.5),
            at: Some((452_345.123, 4_412_345.678)),
            look: Some(r#"{"arrow":"dot","prefix":"Ø ^ \\"}"#.into()),
            table: Some(r#"{"p":{"x":1,"y":2},"cells":[["Ad","ğ ^ \\"]]}"#.into()),
            table_style: Some(r#"{"name":"Metraj ^","title":{"height":3.5}}"#.into()),
            table_style_ref: Some(0x2A7),
            picture: Some(r#"{"p":{"x":500000.1,"y":4400000.2},"width":40,"height":20,"rotation":0.1}"#.into()),
            wipeout: Some(r#"{"frame":false,"pts":[{"x":1,"y":2}]}"#.into()),
            clip: Some(r#"{"clip":{"boundary":[{"x":1,"y":2}],"inverted":true}}"#.into()),
            one_line: Some(r#"{"height":2.5}"#.into()),
            tag_names: BTreeMap::from([("Bakım_notu".into(), "Bakım notu".into())]),
            along: Some(r#"{"text":"Dere ^","height":2,"path":{"pts":[{"x":20,"y":0}],"bulges":[0.3]}}"#.into()),
            hatch: Some(r#"{"type":"pattern","angle":30,"spacing":1,"name":"ANSI31","scale":0.5,"lines":[{"angle":45,"origin":[0,0],"offset":[0,3.175]}]}"#.into()),
        };
        let out = groups(&meta);
        assert_eq!(out[0], (1001, "KENTOS".to_string()));
        // No group holds more than a piece; a long value came in pieces.
        assert!(out.iter().all(|(_, v)| v.len() <= PIECE));
        assert!(
            out.iter()
                .any(|(c, v)| *c == 1000 && v == "iki^Jsatır ^  ve ^ J")
        );
        assert_eq!(read(&out), Some(meta));
        assert!(groups(&Meta::default()).is_empty());
    }

    #[test]
    fn unknown_items_other_applications_and_stray_groups_are_passed_over() {
        let list = g(&[
            (1001, "ACAD"),
            (1000, "label"),
            (1000, "başka program"),
            (1001, "KENTOS"),
            (1000, "label"),
            (1002, "{"),
            (1000, "yeni-bir-şey"),
            (1002, "{"),
            (1000, "label"),
            (1000, "iç içe"),
            (1002, "}"),
            (1040, "1.5"),
            (1002, "}"),
            (1002, "{"),
            (1000, "attr"),
            (1000, "Ada"),
            (1002, "{"),
            (1000, "bir "),
            (1000, "iki"),
            (1002, "}"),
            (1002, "}"),
            (1002, "{"),
            (1000, "hole"),
            (1005, "zz"),
            (1002, "}"),
            (1001, "OTHER"),
            (1002, "{"),
            (1000, "label"),
            (1000, "not ours"),
            (1002, "}"),
        ]);
        let m = read(&list).expect("KENTOS data");
        assert_eq!(m.label, None);
        assert_eq!(m.attrs.get("Ada").map(String::as_str), Some("bir iki"));
        assert_eq!(m.hole_of, None);
        assert_eq!(read(&g(&[(1001, "ACAD"), (1000, "x")])), None);
        // Unbalanced lists end with the data.
        let m = read(&g(&[
            (1001, "KENTOS"),
            (1002, "{"),
            (1000, "label"),
            (1000, "yarım"),
        ]))
        .expect("data");
        assert_eq!(m.label.as_deref(), Some("yarım"));
    }

    #[test]
    fn a_mask_names_its_vertices_and_only_them() {
        assert_eq!(mask_encode(&[]), "");
        assert_eq!(mask_encode(&[0]), "1");
        assert_eq!(mask_encode(&[1, 3]), "a");
        assert_eq!(mask_encode(&[0, 1, 2, 3, 4]), "f1");
        for indices in [
            vec![],
            vec![0],
            vec![7],
            vec![0, 1, 2, 3],
            vec![5, 6, 4000, 4001],
        ] {
            assert_eq!(mask_decode(&mask_encode(&indices)), indices);
        }
        // A size that grows with the highest vertex, not with how many are named; letters other than hex digits name none.
        assert_eq!(mask_encode(&[4000]).len(), 1001);
        assert_eq!(mask_decode("z1G"), vec![4]);
        let meta = Meta {
            no_z: vec![1, 2],
            ..Meta::default()
        };
        assert_eq!(read(&groups(&meta)), Some(meta));
    }

    #[test]
    fn caret_notation() {
        assert_eq!(caret_encode("a^b\tc\n"), "a^ b^Ic^J");
        assert_eq!(caret_decode("a^ b^Ic^J"), "a^b\tc\n");
        // A caret before anything else stays (stacked fractions in MTEXT: "\S1^;").
        assert_eq!(caret_decode("x^2 ^; ^"), "x^2 ^; ^");
        for s in ["", "^", "^^", "a\u{1}b", "Çağ ^ \r\n"] {
            assert_eq!(caret_decode(&caret_encode(s)), s, "{s:?}");
        }
    }
}
