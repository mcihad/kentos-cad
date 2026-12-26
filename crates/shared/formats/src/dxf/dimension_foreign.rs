//! Another program's linear, aligned, radius, diameter and angular DIMENSION as KentOS's own (docs/adr/9517): its
//! points by the DXF reference, taken only when KentOS writes the value the file shows and draws what its style asks
//! for. A dimension that does not come through is drawn by its block, as before.
//!
//! The points (groups): a linear one's (type 0) and an aligned one's (1) measured points 13 and 14, a point of its line
//! 10, a linear one's direction 50; an angle's between two lines (2) the lines 13–14 and 15–10, a point of its arc 16;
//! an angle's of three points (5) its arms' ends 13 and 14, its vertex 15, a point of its arc 10; a diameter's (3) the
//! circle's far side 10 and near side 15; a radius's (4) the centre 10 and the circle 15. 11 is the value's middle.

use kentos_contracts::{DimensionEntity, DimensionStyle, EntityBase, TextShift, Vec2};
use kentos_geometry_core::geom::dimension::dimension_offset_at;

use super::dimension::{
    ALIGNED, ANGULAR_3P, DIAMETER, Groups, RADIUS, ROTATED, TYPE, geom, layout,
};
use super::strings::mtext_lines;
use super::xdata::caret_decode;
use crate::dimension_text::{Units, dimension_value};
use crate::geom::v;
use crate::math::{atan2, hypot, norm_angle, sin_cos_deg};

/// An angle between two lines (group 70).
const ANGULAR_2L: i64 = 2;
/// How far the value's middle may be from where KentOS puts it before it counts as moved, times the value's height:
/// the programs' own text gaps differ by less.
const SETTLED: f64 = 0.25;
/// A letter's width as the layout estimates a value's, times the value's height.
const LETTER: f64 = 0.6;
/// How far a value's direction may be from KentOS's, degrees.
const TURNED: f64 = 0.5;

/// What the dimension's own block writes: the one text in it.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub text: String,
    /// Its direction, degrees.
    pub rotation: f64,
}

/// Why a dimension stays its block's lines, in the report's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Left {
    /// Its points are missing or measure nothing.
    Points,
    /// Its style draws what KentOS's dimension does not.
    Style,
    /// KentOS would write another value.
    Value,
    /// Its value is written in another direction.
    Direction,
}

impl Left {
    pub fn why(self) -> &'static str {
        match self {
            Left::Points => {
                "ölçü noktaları eksik ya da KentOS bu ölçüyü çizemiyor; bloğunun çizgileri ve değeriyle alındı"
            }
            Left::Style => {
                "stilinin çizdiği (gizli ya da sabit boylu uzatma çizgisi, ayrı oklar, tolerans, alternatif birim) KentOS ölçüsünde yok; bloğunun çizgileri ve değeriyle alındı"
            }
            Left::Value => {
                "KentOS bu ölçünün değerini dosyadaki gibi yazamıyor; bloğunun çizgileri ve değeriyle alındı"
            }
            Left::Direction => {
                "değeri ölçü çizgisi boyunca yazılmamış; bloğunun çizgileri ve değeriyle alındı"
            }
        }
    }
}

/// Whether `g` is a kind this module takes.
pub fn is_common(g: &Groups) -> bool {
    g.entity == "DIMENSION"
        && matches!(
            g.flags & TYPE,
            ROTATED | ALIGNED | ANGULAR_2L | DIAMETER | RADIUS | ANGULAR_3P
        )
}

/// Whether `g` measures an angle.
pub fn is_angle(g: &Groups) -> bool {
    g.entity == "DIMENSION" && matches!(g.flags & TYPE, ANGULAR_2L | ANGULAR_3P)
}

/// The dimension with `look` (its style's, in the file's unit) and the value's height `height`, `capitals` its
/// capitals'; `units` the project's, `value_scale` the metres of a file unit. `shown` is what its block writes, none for a dimension
/// without a block: its own points and style are all there is of it.
#[allow(clippy::too_many_arguments)]
pub fn common(
    g: &Groups,
    base: EntityBase,
    height: f64,
    capitals: f64,
    mask: bool,
    look: kentos_contracts::DimensionLook,
    units: &Units,
    value_scale: f64,
    shown: Option<&Shown>,
) -> Result<DimensionEntity, Left> {
    let points = points(g).ok_or(Left::Points)?;
    // Extension lines at a slant of their own.
    if g.oblique.is_some_and(|o| o != 0.0) {
        return Err(Left::Style);
    }
    let mut d = DimensionEntity {
        annotative: None,
        text_shift: None,
        breaks: Vec::new(),
        base,
        a: points.a,
        b: points.b,
        offset: 0.0,
        height,
        text: None,
        style: Some(points.style),
        angle: points.angle,
        c: points.c,
        mask,
        // The points' own heights, where the file gives them.
        za: points.za.filter(|z| *z != 0.0),
        zb: points.zb.filter(|z| *z != 0.0),
        refs: None,
        look,
        level: None,
    };
    if d.za.is_some() != d.zb.is_some() {
        d.za = points.za;
        d.zb = points.zb;
    }
    let through = kentos_geometry_core::Vec2::new(points.through.x, points.through.y);
    d.offset = dimension_offset_at(&geom(&d), through);
    if !(d.height > 0.0) || !d.offset.is_finite() {
        return Err(Left::Points);
    }
    // A radius's and a diameter's line goes under the whole of a value past the circle, not to its middle.
    if matches!(
        points.style,
        DimensionStyle::Radius | DimensionStyle::Diameter
    ) && d.offset > 0.0
    {
        let letters = shown.map_or(0, |s| s.text.chars().count());
        d.offset += LETTER * d.height * letters as f64 / 2.0;
    }
    let l = layout(&d).ok_or(Left::Points)?;
    let value = if l.unit == "angle" {
        l.value
    } else {
        l.value * value_scale
    };
    // The text over the value: as it is with its `<>`, else the value alone when that is what the file shows.
    let own = (!g.text.is_empty()).then(|| mtext_lines(&caret_decode(&g.text)).join("\n"));
    // The value is in metres here; the look's increment turns to them with the drawing, later.
    let mut in_metres = d.look.clone();
    if let Some(r) = in_metres.options.as_mut().and_then(|o| o.round.as_mut()) {
        *r *= value_scale;
    }
    let written = |text: Option<&str>| {
        plain(&dimension_value(
            units, l.prefix, l.unit, value, &in_metres, text,
        ))
    };
    d.text = match shown {
        None => own,
        Some(s) => {
            let file = plain(&s.text);
            if file.is_empty() {
                return Err(Left::Value);
            }
            match own {
                Some(t) if written(Some(&t)) == file => Some(t),
                own if own.as_deref().is_none_or(|t| t.contains("<>")) && written(None) == file => {
                    None
                }
                _ => return Err(Left::Value),
            }
        }
    };
    if let Some(s) = shown {
        let turned = (s.rotation - l.rotation).rem_euclid(360.0);
        if turned > TURNED && turned < 360.0 - TURNED {
            return Err(Left::Direction);
        }
    }
    d.text_shift = g.p11.and_then(|p| moved(p, &l, capitals, height));
    Ok(d)
}

/// What a text says without its spaces, the diameter's signs as one: programs put a space after R and Ø or none.
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            '\u{2300}' | '\u{2205}' => 'Ø',
            c => c,
        })
        .collect()
}

/// Where the file has the value's middle `p` against KentOS's place for it, when it was moved from there.
fn moved(
    p: Vec2,
    l: &kentos_geometry_core::geom::dimension::DimensionLayout,
    capitals: f64,
    height: f64,
) -> Option<TextShift> {
    // The point a program writes when it has none.
    if p.x == 0.0 && p.y == 0.0 {
        return None;
    }
    let (s, c) = sin_cos_deg(l.rotation);
    let (dx, dy) = (p.x - l.text_at.x, p.y - l.text_at.y);
    let settled = |x: f64| if x.abs() > SETTLED * height { x } else { 0.0 };
    let shift = TextShift {
        along: settled(dx * c + dy * s),
        across: settled(dy * c - dx * s - capitals / 2.0),
    };
    (shift.along != 0.0 || shift.across != 0.0).then_some(shift)
}

struct Points {
    a: Vec2,
    b: Vec2,
    c: Option<Vec2>,
    style: DimensionStyle,
    angle: Option<f64>,
    /// A point its line, its arc or its leader's end goes through.
    through: Vec2,
    za: Option<f64>,
    zb: Option<f64>,
}

fn points(g: &Groups) -> Option<Points> {
    let [z10, z13, z14, z15] = g.zs;
    let far = |p: Vec2, q: Vec2| hypot(p.x - q.x, p.y - q.y);
    let two = |style: DimensionStyle, angle: Option<f64>| {
        Some(Points {
            a: g.p13?,
            b: g.p14?,
            c: None,
            style,
            angle,
            through: g.p10?,
            za: z13,
            zb: z14,
        })
    };
    let points = match g.flags & TYPE {
        ROTATED => two(DimensionStyle::Linear, Some(g.angle.unwrap_or(0.0)))?,
        ALIGNED => two(DimensionStyle::Aligned, None)?,
        RADIUS => {
            let (c, b) = (g.p10?, g.p15?);
            Points {
                a: c,
                b,
                c: None,
                style: DimensionStyle::Radius,
                angle: None,
                // Its line ends where the value is, past the circle or within it.
                through: g.p11.unwrap_or(b),
                za: z10,
                zb: z15,
            }
        }
        DIAMETER => {
            let (p, q) = (g.p10?, g.p15?);
            // The value is on the side of its middle.
            let b = match g.p11 {
                Some(t) if far(t, p) < far(t, q) => p,
                _ => q,
            };
            Points {
                a: v((p.x + q.x) / 2.0, (p.y + q.y) / 2.0),
                b,
                c: None,
                style: DimensionStyle::Diameter,
                angle: None,
                through: g.p11.unwrap_or(b),
                za: z15,
                zb: z15,
            }
        }
        ANGULAR_3P => {
            let (a, b, c, on) = (g.p13?, g.p14?, g.p15?, g.p10?);
            // The arc runs counter-clockwise from the first arm: the one the file's point is on.
            let (a, b, za, zb) = if within(c, a, b, on) {
                (a, b, z13, z14)
            } else {
                (b, a, z14, z13)
            };
            angle(a, b, c, on, za, zb)
        }
        ANGULAR_2L => {
            let (first, second) = ([g.p13?, g.p14?], [g.p15?, g.p10?]);
            let on = g.p16?;
            let c = crossing(first, second)?;
            let (a, b) = arms(c, first, second, on)?;
            angle(a, b, c, on, None, None)
        }
        _ => return None,
    };
    let finite = |p: Vec2| p.x.is_finite() && p.y.is_finite();
    (finite(points.a) && finite(points.b) && points.c.is_none_or(finite) && finite(points.through))
        .then_some(points)
}

fn angle(a: Vec2, b: Vec2, c: Vec2, on: Vec2, za: Option<f64>, zb: Option<f64>) -> Points {
    Points {
        a,
        b,
        c: Some(c),
        style: DimensionStyle::Angular,
        angle: None,
        through: on,
        za,
        zb,
    }
}

/// Whether `on` is on the arc counter-clockwise about `c` from `a` to `b`.
fn within(c: Vec2, a: Vec2, b: Vec2, on: Vec2) -> bool {
    let at = |p: Vec2| atan2(p.y - c.y, p.x - c.x);
    let from = at(a);
    norm_angle(at(on) - from) <= norm_angle(at(b) - from)
}

/// Where two lines cross; none for parallel ones.
fn crossing(first: [Vec2; 2], second: [Vec2; 2]) -> Option<Vec2> {
    let vector = |[p, q]: [Vec2; 2]| v(q.x - p.x, q.y - p.y);
    let (u, w) = (vector(first), vector(second));
    let between = v(second[0].x - first[0].x, second[0].y - first[0].y);
    let turn = u.x * w.y - u.y * w.x;
    if !(turn.abs() > 1e-12 * hypot(u.x, u.y) * hypot(w.x, w.y)) {
        return None;
    }
    let t = (between.x * w.y - between.y * w.x) / turn;
    let c = v(first[0].x + u.x * t, first[0].y + u.y * t);
    (c.x.is_finite() && c.y.is_finite()).then_some(c)
}

/// The two lines' ends that hold the arc's point `on` between them, counter-clockwise: of a line, its end farthest
/// from the crossing on the arm's side. None when neither end of a line is on that side: its arm is not drawn by it.
fn arms(c: Vec2, first: [Vec2; 2], second: [Vec2; 2], on: Vec2) -> Option<(Vec2, Vec2)> {
    let arm = |line: [Vec2; 2], ahead: bool| {
        let u = v(line[1].x - line[0].x, line[1].y - line[0].y);
        let along = |p: Vec2| {
            let s = (p.x - c.x) * u.x + (p.y - c.y) * u.y;
            if ahead { s } else { -s }
        };
        let [p, q] = line;
        let far = if along(p) > along(q) { p } else { q };
        (along(far) > 0.0).then_some(far)
    };
    let mut found = None;
    for (f, s) in [(true, true), (true, false), (false, true), (false, false)] {
        let (Some(p), Some(q)) = (arm(first, f), arm(second, s)) else {
            continue;
        };
        for (a, b) in [(p, q), (q, p)] {
            let at = |p: Vec2| atan2(p.y - c.y, p.x - c.x);
            let sweep = norm_angle(at(b) - at(a));
            if sweep < std::f64::consts::PI && within(c, a, b, on) {
                found = Some((a, b));
            }
        }
    }
    found
}
