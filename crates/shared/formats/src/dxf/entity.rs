//! One DXF entity's groups read into a small model the converter works
//! from. Coordinates stay as the file wrote them (object coordinates where
//! DXF uses them); nothing is transformed here. A number that does not read
//! as a finite number makes the whole entity unusable (reported by the
//! caller), never a zero.

use super::hatch::{Hatch, parse_hatch};
use super::lexer::Pair;
use super::raster::Raster;
use super::strings::Decoder;
use super::xdata::{self, Meta};
use crate::num::{parse_int, parse_real};

pub type P3 = [f64; 3];

/// Colour as DXF gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    ByLayer,
    ByBlock,
    Aci(u8),
    /// 0xRRGGBB.
    True(i64),
}

/// Line weight as DXF gives it (group 370): hundredths of a millimetre, or
/// −1 BYLAYER, −2 BYBLOCK, −3 the drawing's default (LWDEFAULT).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Weight {
    ByLayer,
    ByBlock,
    /// The drawing's default weight: the object's own, not its layer's (docs/adr/9507 §5).
    Default,
    /// Millimetres.
    Mm(f64),
}

#[derive(Clone, Debug)]
pub struct Common {
    pub layer: String,
    pub color: Color,
    pub weight: Weight,
    pub extrusion: P3,
    pub paper: bool,
    pub layout: String,
    pub owner: Option<u64>,
    pub invisible: bool,
    /// Its line type's name (6), pattern scale (48) and transparency (440; docs/adr/0260).
    pub line_type: Option<String>,
    pub ltscale: Option<f64>,
    pub transparency: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct Vertex {
    pub p: P3,
    pub bulge: f64,
    pub flags: i64,
    /// The start and end width of the edge leaving it (40, 41; the
    /// polyline's own 40 and 41 when it has none).
    pub widths: [f64; 2],
}

#[derive(Clone, Debug)]
pub enum Kind {
    Line {
        a: P3,
        b: P3,
    },
    Point {
        p: P3,
    },
    Circle {
        c: P3,
        r: f64,
    },
    /// Degrees, counter-clockwise in object coordinates.
    Arc {
        c: P3,
        r: f64,
        a0: f64,
        a1: f64,
    },
    Ellipse {
        c: P3,
        major: P3,
        ratio: f64,
        t0: f64,
        t1: f64,
    },
    LwPolyline {
        pts: Vec<[f64; 2]>,
        bulges: Vec<f64>,
        closed: bool,
        elevation: f64,
        /// Each vertex's edge's start and end width (40, 41), or every
        /// edge's the constant width (43); none when all are 0.
        widths: Option<Vec<[f64; 2]>>,
    },
    Polyline {
        flags: i64,
        verts: Vec<Vertex>,
        elevation: f64,
    },
    Spline {
        flags: i64,
        degree: i64,
        knots: Vec<f64>,
        weights: Vec<f64>,
        ctrl: Vec<P3>,
        fit: Vec<P3>,
        /// The fit points' start and end tangents (12, 13), when the file gives them.
        tangents: [Option<P3>; 2],
        /// How far the curve may pass from its fit points (44).
        fit_tolerance: Option<f64>,
    },
    Text {
        p: P3,
        p2: Option<P3>,
        height: f64,
        rotation: f64,
        text: String,
        halign: i64,
        valign: i64,
        width: f64,
        style: String,
        /// Its own slant (51, degrees), when it says one (docs/adr/0183 §7).
        oblique: Option<f64>,
        hidden: bool,
        /// An ATTRIB's tag (group 2): the insert's attribute it gives a value to;
        /// an ATTDEF's: the attribute it defines; empty for a TEXT.
        tag: String,
        /// An ATTDEF's prompt (group 3; docs/adr/0144 §7): `Some` marks an
        /// attribute definition, its text (group 1) the default.
        prompt: Option<String>,
        /// An ATTDEF whose value is fixed (flag 2): a text of the block.
        constant: bool,
        /// An ATTDEF asked for twice (flag 4), and one that takes its default unasked (8).
        verify: bool,
        preset: bool,
        /// A multiline attribute's lines: the MTEXT embedded in its record (101).
        lines: Option<Box<Kind>>,
        /// An ATTDEF or ATTRIB whose text stays where the definition puts it (280 after its tag).
        locked: bool,
    },
    MText {
        p: P3,
        height: f64,
        attach: i64,
        xdir: Option<P3>,
        rotation: Option<f64>,
        text: String,
        /// Its box's width (41; docs/adr/0182 §5); 0 none.
        width: f64,
        spacing: f64,
        /// Its background fill (90; docs/adr/0145 §7): 1 in its colour, 2 in
        /// the drawing's, 16 a frame alone; 0 none.
        fill: i64,
        style: String,
    },
    /// SOLID and TRACE (object coordinates, corner order 1 2 4 3) or 3DFACE (world, 1 2 3 4).
    Face {
        pts: [P3; 4],
        solid: bool,
    },
    /// `bad_attribs`: attributes that could not be read (reason, line), reported with the insert.
    Insert {
        name: String,
        p: P3,
        scale: P3,
        rotation: f64,
        cols: i64,
        rows: i64,
        dc: f64,
        dr: f64,
        attribs: Vec<Parsed>,
        bad_attribs: Vec<(String, u32)>,
    },
    Hatch(Box<Hatch>),
    /// ACAD_TABLE and other entities drawn by an anonymous block.
    Block {
        block: String,
        what: &'static str,
    },
    /// A DIMENSION, an ARC_DIMENSION or a LARGE_RADIAL_DIMENSION: drawn by
    /// its anonymous block; its definition points give a KentOS dimension
    /// back, or another program's ordinate, arc length or jogged radius as
    /// KentOS's own (`dimension.rs`); its style (3) and the entity's own
    /// changes to it give that one's text height and fill.
    Dimension {
        block: String,
        groups: super::dimension::Groups,
        style: String,
        own_style: super::leaders::DimStyle,
        /// Its own changes to its style's variables (DSTYLE, docs/adr/0183 §7);
        /// boxed: every read entity is kept until the file is emitted.
        overrides: Box<super::styles::DimVars>,
    },
    Xline {
        p: P3,
        dir: P3,
        ray: bool,
    },
    /// A LEADER (docs/adr/0146 §8): its vertices (world coordinates), whether
    /// its arrowhead is drawn (71), its path is a spline (72 = 1) and its last
    /// vertex is a hookline's end (75 = 1); how it was made (73: 0 with an
    /// MTEXT, 1 a tolerance, 2 a block, 3 nothing) and the annotation's handle
    /// (340); its text height (40), the direction its text runs (211),
    /// dimension style (3) and its own changes to that style (ACAD's DSTYLE data).
    Leader {
        pts: Vec<P3>,
        horizontal: Option<P3>,
        arrow: bool,
        spline: bool,
        hook: bool,
        made_with: Option<i64>,
        annotation: Option<u64>,
        height: f64,
        style: String,
        own_style: super::leaders::DimStyle,
    },
    MLeader(Box<super::leaders::MLeader>),
    /// A WIPEOUT (docs/adr/9227): its clip boundary in world coordinates. In the DXF reference's image space a point
    /// (x, y) of the boundary is `insert + (x + ½)·U + (H − y − ½)·V`, H the image's height in pixels (1 for a
    /// wipeout).
    Wipeout {
        ring: Vec<P3>,
        /// Its own groups (docs/adr/9503), which KentOS's data are checked against.
        raster: Box<Raster>,
    },
    /// An IMAGE (docs/adr/9227, 9503): its clip boundary in world coordinates (the image's whole rectangle when it is
    /// not clipped), its IMAGEDEF's handle (340), which names its file, and its own groups.
    Image {
        ring: Vec<P3>,
        def: Option<u64>,
        shown: Box<ImageGroups>,
    },
    /// An OLE2FRAME (docs/adr/9231): an embedded document's frame, its upper left (10) and lower right (11) corners.
    OleFrame {
        a: P3,
        b: P3,
    },
    Unsupported(String),
}

/// An IMAGE's own groups (docs/adr/9503).
#[derive(Clone, Debug)]
pub struct ImageGroups {
    pub raster: Raster,
    /// Its insertion point and its two pixel vectors with their Zs.
    pub p: P3,
    pub u: P3,
    pub v: P3,
    /// Its clip keeps the outside (290).
    pub inverted: bool,
    /// Its brightness or contrast (281, 282) is not the picture's own.
    pub toned: bool,
}

#[derive(Clone, Debug)]
pub struct Parsed {
    pub kind: Kind,
    pub common: Common,
    pub line: u32,
    pub name: String,
    /// The entity's handle (group 5), when it has a readable one.
    pub handle: Option<u64>,
    /// KentOS's extended data, when a KentOS export wrote some (`xdata`).
    pub meta: Option<Meta>,
    /// Its extension dictionary's handle (the `{ACAD_XDICTIONARY` group's 360), an insert's alone (docs/adr/9503).
    pub dictionary: Option<u64>,
    /// Its web address (docs/adr/9503).
    pub link: Option<super::links::Link>,
}

/// Why an entity could not be read.
pub struct Unreadable {
    pub reason: String,
}

pub(super) fn bad(reason: &str) -> Unreadable {
    Unreadable {
        reason: reason.to_string(),
    }
}

/// Reads groups by code, remembering the first bad number.
pub struct Groups<'g, 'a> {
    pub list: &'g [Pair<'a>],
    pub dec: Decoder,
}

impl<'g, 'a> Groups<'g, 'a> {
    /// The value of the first group with this code, as a number.
    pub fn num(&self, code: i32) -> Result<Option<f64>, Unreadable> {
        match self.list.iter().find(|p| p.code == code) {
            None => Ok(None),
            Some(p) => parse_real(p.text())
                .map(Some)
                .ok_or_else(|| bad(&format!("sayı okunamadı (grup {code}, satır {})", p.line))),
        }
    }

    pub fn num_or(&self, code: i32, default: f64) -> Result<f64, Unreadable> {
        Ok(self.num(code)?.unwrap_or(default))
    }

    pub fn int(&self, code: i32) -> i64 {
        self.list
            .iter()
            .find(|p| p.code == code)
            .and_then(|p| parse_int(p.text()))
            .unwrap_or(0)
    }

    pub fn has(&self, code: i32) -> bool {
        self.list.iter().any(|p| p.code == code)
    }

    pub fn string(&self, code: i32) -> String {
        self.list
            .iter()
            .find(|p| p.code == code)
            .map(|p| self.dec.string(p.value))
            .unwrap_or_default()
    }

    /// A point from its x code (y is x + 10, z is x + 20).
    pub fn point(&self, x: i32) -> Result<Option<P3>, Unreadable> {
        let Some(px) = self.num(x)? else {
            return Ok(None);
        };
        Ok(Some([
            px,
            self.num_or(x + 10, 0.0)?,
            self.num_or(x + 20, 0.0)?,
        ]))
    }

    pub fn point_or_zero(&self, x: i32) -> Result<P3, Unreadable> {
        Ok(self.point(x)?.unwrap_or([0.0, 0.0, 0.0]))
    }
}

/// Every value of a repeated point code in order (control points, leader vertices).
fn points(list: &[Pair<'_>], x: i32) -> Result<Vec<P3>, Unreadable> {
    let mut out: Vec<P3> = Vec::new();
    for p in list {
        let v = || {
            parse_real(p.text()).ok_or_else(|| {
                bad(&format!(
                    "sayı okunamadı (grup {}, satır {})",
                    p.code, p.line
                ))
            })
        };
        if p.code == x {
            out.push([v()?, 0.0, 0.0]);
        } else if (p.code == x + 10 || p.code == x + 20)
            && let Some(last) = out.last_mut()
        {
            last[if p.code == x + 10 { 1 } else { 2 }] = v()?;
        }
    }
    Ok(out)
}

fn reals(list: &[Pair<'_>], code: i32) -> Result<Vec<f64>, Unreadable> {
    list.iter()
        .filter(|p| p.code == code)
        .map(|p| {
            parse_real(p.text())
                .ok_or_else(|| bad(&format!("sayı okunamadı (grup {code}, satır {})", p.line)))
        })
        .collect()
}

/// The groups before extended data (1001) and embedded objects (101): what
/// follows uses the same codes for other things (an embedded object's 10 is
/// not the entity's point).
fn own_groups<'g, 'a>(list: &'g [Pair<'a>]) -> &'g [Pair<'a>] {
    let end = list
        .iter()
        .position(|p| p.code == 1001 || p.code == 101)
        .unwrap_or(list.len());
    &list[..end]
}

fn common(list: &[Pair<'_>], dec: Decoder) -> Result<Common, Unreadable> {
    let g = Groups { list, dec };
    let color = match (g.has(420), g.has(62)) {
        (true, _) => Color::True(g.int(420)),
        (false, true) => match g.int(62) {
            0 => Color::ByBlock,
            256 => Color::ByLayer,
            n => Color::Aci(u8::try_from(n.unsigned_abs().min(255)).unwrap_or(7)),
        },
        _ => Color::ByLayer,
    };
    // A weight that does not read as a whole number, or a negative other than the three, is the layer's.
    let weight = match list
        .iter()
        .find(|p| p.code == 370)
        .and_then(|p| parse_int(p.text()))
    {
        Some(-2) => Weight::ByBlock,
        Some(-3) => Weight::Default,
        Some(n) if (0..=10_000).contains(&n) => Weight::Mm(n as f64 / 100.0),
        _ => Weight::ByLayer,
    };
    let layer = g.string(8);
    Ok(Common {
        layer: if layer.trim().is_empty() {
            "0".to_string()
        } else {
            layer
        },
        color,
        weight,
        extrusion: [
            g.num_or(210, 0.0)?,
            g.num_or(220, 0.0)?,
            g.num_or(230, 1.0)?,
        ],
        paper: g.int(67) == 1
            || (!g.string(410).is_empty() && !g.string(410).eq_ignore_ascii_case("Model")),
        layout: g.string(410),
        owner: u64::from_str_radix(g.string(330).trim(), 16).ok(),
        invisible: g.int(60) == 1,
        line_type: g.has(6).then(|| g.string(6)),
        ltscale: list
            .iter()
            .find(|p| p.code == 48)
            .and_then(|p| crate::num::parse_real(p.text())),
        transparency: g.has(440).then(|| g.int(440)),
    })
}

/// An MTEXT's groups.
fn mtext(g: &Groups<'_, '_>) -> Result<Kind, Unreadable> {
    // The text is split over 3 groups (250-character chunks) and a final 1.
    let mut text = String::new();
    for p in g.list.iter().filter(|p| p.code == 3 || p.code == 1) {
        text.push_str(&g.dec.string(p.value));
    }
    Ok(Kind::MText {
        p: g.point_or_zero(10)?,
        height: g.num_or(40, 0.0)?,
        attach: g.int(71),
        xdir: g.point(11)?,
        rotation: g.num(50)?,
        text,
        width: g.num_or(41, 0.0)?,
        spacing: g.num_or(44, 1.0)?,
        fill: g.int(90),
        style: g.string(7),
    })
}

/// The MTEXT embedded in a multiline attribute's record; none where there is none to read.
fn embedded_lines(all: &[Pair<'_>], dec: Decoder) -> Option<Box<Kind>> {
    let from = all.iter().position(|p| p.code == 101)? + 1;
    let list = &all[from..];
    let end = list.iter().position(|p| p.code == 1001);
    let g = Groups {
        list: &list[..end.unwrap_or(list.len())],
        dec,
    };
    match mtext(&g) {
        Ok(Kind::MText { text, .. }) if text.trim().is_empty() => None,
        Ok(m) => Some(Box::new(m)),
        Err(_) => None,
    }
}

/// An entity from its type name and groups; `after` are the VERTEX or ATTRIB entities that followed it.
pub fn parse(
    name: &str,
    line: u32,
    list: &[Pair<'_>],
    dec: Decoder,
    after: Vec<(u32, Vec<Pair<'_>>)>,
    fit_data_in_hatch_splines: bool,
) -> Result<Parsed, Unreadable> {
    let meta = xdata_of(list, dec);
    let link = extended(list, dec).and_then(|g| super::links::Link::read(&g));
    let all = list;
    let list = own_groups(list);
    let common = common(list, dec)?;
    let g = Groups { list, dec };
    // The group of an insert's extension dictionary, where its clipping is (docs/adr/9503).
    let dictionary = (name == "INSERT")
        .then(|| {
            let at = list.iter().position(|p| p.is(102, "{ACAD_XDICTIONARY"))?;
            let h = list[at..].iter().find(|p| p.code == 360)?;
            u64::from_str_radix(h.text(), 16).ok()
        })
        .flatten();
    let kind = match name {
        "LINE" => Kind::Line {
            a: g.point_or_zero(10)?,
            b: g.point_or_zero(11)?,
        },
        "POINT" => Kind::Point {
            p: g.point_or_zero(10)?,
        },
        "CIRCLE" => Kind::Circle {
            c: g.point_or_zero(10)?,
            r: g.num_or(40, 0.0)?,
        },
        "ARC" => Kind::Arc {
            c: g.point_or_zero(10)?,
            r: g.num_or(40, 0.0)?,
            a0: g.num_or(50, 0.0)?,
            a1: g.num_or(51, 360.0)?,
        },
        "ELLIPSE" => Kind::Ellipse {
            c: g.point_or_zero(10)?,
            major: g.point_or_zero(11)?,
            ratio: g.num_or(40, 1.0)?,
            t0: g.num_or(41, 0.0)?,
            t1: g.num_or(42, crate::math::TAU)?,
        },
        "LWPOLYLINE" => {
            let mut pts: Vec<[f64; 2]> = Vec::new();
            let mut bulges: Vec<f64> = Vec::new();
            let mut widths: Vec<[f64; 2]> = Vec::new();
            let constant = g.num_or(43, 0.0)?;
            let variable = list.iter().any(|p| matches!(p.code, 40 | 41));
            for p in list {
                let v = || {
                    parse_real(p.text()).ok_or_else(|| {
                        bad(&format!(
                            "sayı okunamadı (grup {}, satır {})",
                            p.code, p.line
                        ))
                    })
                };
                match p.code {
                    10 => {
                        pts.push([v()?, 0.0]);
                        bulges.push(0.0);
                        widths.push([0.0, 0.0]);
                    }
                    20 => {
                        if let Some(last) = pts.last_mut() {
                            last[1] = v()?;
                        }
                    }
                    42 => {
                        if let Some(last) = bulges.last_mut() {
                            *last = v()?;
                        }
                    }
                    // A vertex's own widths (docs/adr/0258 §2).
                    40 | 41 => {
                        let w = v()?;
                        if let Some(last) = widths.last_mut() {
                            last[usize::from(p.code == 41)] = w;
                        }
                    }
                    _ => {}
                }
            }
            // The vertices' own widths when any is given, else the constant width for every edge.
            let widths = if variable {
                Some(widths)
            } else if constant != 0.0 {
                Some(vec![[constant, constant]; pts.len()])
            } else {
                None
            };
            Kind::LwPolyline {
                pts,
                bulges,
                closed: g.int(70) & 1 == 1,
                elevation: g.num_or(38, 0.0)?,
                widths,
            }
        }
        "POLYLINE" => {
            let mut verts = Vec::new();
            // The polyline's default widths, a vertex's own when it has them (docs/adr/0258 §2).
            let (start, end) = (g.num_or(40, 0.0)?, g.num_or(41, 0.0)?);
            for (_, vl) in &after {
                let vg = Groups {
                    list: own_groups(vl),
                    dec,
                };
                verts.push(Vertex {
                    p: vg.point_or_zero(10)?,
                    bulge: vg.num_or(42, 0.0)?,
                    flags: vg.int(70),
                    widths: [vg.num_or(40, start)?, vg.num_or(41, end)?],
                });
            }
            Kind::Polyline {
                flags: g.int(70),
                verts,
                elevation: g.point_or_zero(10)?[2],
            }
        }
        "SPLINE" => Kind::Spline {
            flags: g.int(70),
            degree: g.int(71),
            knots: reals(list, 40)?,
            weights: reals(list, 41)?,
            ctrl: points(list, 10)?,
            fit: points(list, 11)?,
            tangents: [g.point(12)?, g.point(13)?],
            fit_tolerance: g.num(44)?,
        },
        "TEXT" | "ATTRIB" | "ATTDEF" => {
            let attribute = name != "TEXT";
            Kind::Text {
                p: g.point_or_zero(10)?,
                p2: g.point(11)?,
                height: g.num_or(40, 0.0)?,
                rotation: g.num_or(50, 0.0)?,
                text: g.string(1),
                halign: g.int(72),
                valign: if attribute { g.int(74) } else { g.int(73) },
                width: g.num_or(41, 1.0)?,
                style: g.string(7),
                oblique: g.num(51)?,
                hidden: attribute && g.int(70) & 1 == 1,
                tag: if attribute {
                    g.string(2)
                } else {
                    String::new()
                },
                prompt: (name == "ATTDEF").then(|| g.string(3)),
                constant: name == "ATTDEF" && g.int(70) & 2 == 2,
                verify: name == "ATTDEF" && g.int(70) & 4 == 4,
                preset: name == "ATTDEF" && g.int(70) & 8 == 8,
                lines: attribute.then(|| embedded_lines(all, dec)).flatten(),
                // An earlier 280 is the record's version.
                locked: attribute
                    && list
                        .iter()
                        .skip_while(|p| p.code != 2)
                        .find(|p| p.code == 280)
                        .is_some_and(|p| parse_int(p.text()) == Some(1)),
            }
        }
        "MTEXT" => mtext(&g)?,
        "SOLID" | "TRACE" | "3DFACE" => {
            let a = g.point_or_zero(10)?;
            let b = g.point_or_zero(11)?;
            let c = g.point_or_zero(12)?;
            let d = g.point(13)?.unwrap_or(c);
            Kind::Face {
                pts: [a, b, c, d],
                solid: name != "3DFACE",
            }
        }
        "INSERT" => {
            let mut attribs = Vec::new();
            let mut bad_attribs = Vec::new();
            for (l, al) in after {
                match parse("ATTRIB", l, &al, dec, Vec::new(), fit_data_in_hatch_splines) {
                    Ok(a) => attribs.push(a),
                    Err(u) => bad_attribs.push((u.reason, l)),
                }
            }
            Kind::Insert {
                name: g.string(2),
                p: g.point_or_zero(10)?,
                scale: [g.num_or(41, 1.0)?, g.num_or(42, 1.0)?, g.num_or(43, 1.0)?],
                rotation: g.num_or(50, 0.0)?,
                cols: g.int(70).max(1),
                rows: g.int(71).max(1),
                dc: g.num_or(44, 0.0)?,
                dr: g.num_or(45, 0.0)?,
                attribs,
                bad_attribs,
            }
        }
        "HATCH" => {
            let mut h =
                parse_hatch(list, fit_data_in_hatch_splines, &g.dec).map_err(|r| bad(&r))?;
            h.background = super::hatch::background_of(all, &g.dec);
            Kind::Hatch(Box::new(h))
        }
        "DIMENSION" | "ARC_DIMENSION" | "LARGE_RADIAL_DIMENSION" => {
            // A definition point that cannot be read leaves the dimension to its block, as any other's.
            let xy = |x: i32| {
                g.point(x)
                    .ok()
                    .flatten()
                    .map(|p| crate::geom::v(p[0], p[1]))
            };
            // Group 70 is the dimension's type in its first subclass (AcDbDimension);
            // an ARC_DIMENSION's second (AcDbArcDimension) says whether it is partial.
            let flags = list
                .iter()
                .find(|p| p.code == 70)
                .and_then(|p| crate::num::parse_int(p.text()))
                .unwrap_or(0);
            Kind::Dimension {
                block: g.string(2),
                groups: super::dimension::Groups {
                    entity: name.to_string(),
                    flags,
                    p10: xy(10),
                    p13: xy(13),
                    p14: xy(14),
                    p15: xy(15),
                    p11: xy(11),
                    p16: xy(16),
                    zs: [10, 13, 14, 15].map(|x| g.point(x).ok().flatten().map(|p| p[2])),
                    angle: g.num(50).ok().flatten(),
                    oblique: g.num(52).ok().flatten(),
                    text: g.string(1),
                },
                style: g.string(3),
                own_style: super::leaders::own_style(all),
                overrides: Box::new(super::styles::dim_overrides(all, dec)),
            }
        }
        "ACAD_TABLE" => Kind::Block {
            block: g.string(2),
            what: "Tablo (ACAD_TABLE)",
        },
        "XLINE" | "RAY" => Kind::Xline {
            p: g.point_or_zero(10)?,
            dir: g.point_or_zero(11)?,
            ray: name == "RAY",
        },
        "LEADER" => Kind::Leader {
            pts: points(list, 10)?,
            horizontal: g.point(211)?,
            arrow: !g.has(71) || g.int(71) != 0,
            spline: g.int(72) == 1,
            hook: g.int(75) == 1,
            made_with: g.has(73).then(|| g.int(73)),
            annotation: list
                .iter()
                .find(|p| p.code == 340)
                .and_then(|p| u64::from_str_radix(p.text(), 16).ok())
                .filter(|h| *h != 0),
            height: g.num_or(40, 0.0)?,
            style: g.string(3),
            own_style: super::leaders::own_style(all),
        },
        "MULTILEADER" | "MLEADER" => Kind::MLeader(Box::new(super::leaders::mleader(list, dec)?)),
        "WIPEOUT" | "IMAGE" => {
            let insert = g.point_or_zero(10)?;
            let (u, v) = (g.point_or_zero(11)?, g.point_or_zero(12)?);
            let (width, height) = (g.num_or(13, 1.0)?, g.num_or(23, 1.0)?);
            let mut clip: Vec<P3> = points(list, 14)?;
            // An image not clipped (280 = 0) shows its whole rectangle; a wipeout is always its clip.
            let bare = name == "IMAGE" && (g.int(280) == 0 || clip.is_empty());
            if bare {
                clip = vec![[-0.5, -0.5, 0.0], [width - 0.5, height - 0.5, 0.0]];
            }
            // A rectangular clip (71 = 1, or two points) gives two opposite corners.
            if clip.len() == 2 {
                let (a, b) = (clip[0], clip[1]);
                clip = vec![a, [b[0], a[1], 0.0], b, [a[0], b[1], 0.0]];
            }
            let raster = Raster {
                p: crate::geom::v(insert[0], insert[1]),
                u: crate::geom::v(u[0], u[1]),
                v: crate::geom::v(v[0], v[1]),
                px: (width, height),
                clip: (!bare).then(|| {
                    let mut c: Vec<_> = clip.iter().map(|p| crate::geom::v(p[0], p[1])).collect();
                    // A boundary closes by its first corner again.
                    if c.len() > 3 && c.first() == c.last() {
                        c.pop();
                    }
                    c
                }),
                fade: g.int(283),
            };
            let ring = clip
                .iter()
                .map(|c| {
                    let (s, t) = (c[0] + 0.5, height - c[1] - 0.5);
                    [
                        insert[0] + s * u[0] + t * v[0],
                        insert[1] + s * u[1] + t * v[1],
                        insert[2] + s * u[2] + t * v[2],
                    ]
                })
                .collect();
            if name == "IMAGE" {
                let def = list
                    .iter()
                    .find(|p| p.code == 340)
                    .and_then(|p| u64::from_str_radix(p.text().trim(), 16).ok())
                    .filter(|h| *h != 0);
                let tone = |code: i32| g.has(code) && g.int(code) != 50;
                Kind::Image {
                    ring,
                    def,
                    shown: Box::new(ImageGroups {
                        raster,
                        p: insert,
                        u,
                        v,
                        inverted: g.int(290) == 1,
                        toned: tone(281) || tone(282),
                    }),
                }
            } else {
                Kind::Wipeout {
                    ring,
                    raster: Box::new(raster),
                }
            }
        }
        "OLE2FRAME" => Kind::OleFrame {
            a: g.point_or_zero(10)?,
            b: g.point_or_zero(11)?,
        },
        other => Kind::Unsupported(other.to_string()),
    };
    Ok(Parsed {
        kind,
        common,
        line,
        name: name.to_string(),
        handle: u64::from_str_radix(g.string(5).trim(), 16).ok(),
        meta,
        dictionary,
        link,
    })
}

/// The KENTOS extended data among a record's groups (entity or table record).
pub fn xdata_of(list: &[Pair<'_>], dec: Decoder) -> Option<Meta> {
    xdata::read(&extended(list, dec)?)
}

/// A record's extended data, every application's.
fn extended(list: &[Pair<'_>], dec: Decoder) -> Option<Vec<(i32, String)>> {
    let start = list.iter().position(|p| p.code == 1001)?;
    let own = list[start..].iter().filter(|p| p.code >= 1000);
    Some(own.map(|p| (p.code, dec.string(p.value))).collect())
}
