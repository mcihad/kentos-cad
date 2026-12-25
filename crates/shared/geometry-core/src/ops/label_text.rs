//! An object's label written as a text (docs/adr/0175 §4, 0212 §4): a text linked to its object at a scale keeps
//! writing the object's label, placed alone as the label engine places it at 1:N. A label's size in CSS px on the paper
//! (25.4/96 mm each) is its text's height on the ground; a one-line label is a text centred where the engine puts its
//! line, a stacked one a multi-line text whose lines are the label's, a curved one starts at its first letter.

use crate::api::json::Json;
use crate::entity::{
    Shape, entity_outline, entity_vertices, label_part, polygon_holes, polygon_ring,
    tessellate_circle,
};
use crate::geometry::Bounds;
use crate::labels::engine::{self, Drawn, Geo, Obstacle, Options, Scene, Unit};
use crate::labels::geom::{Walk, clip_path, clip_ring, pole};
use crate::labels::style::{AreaMode, Class, LineMode, PointMode, read_class};
use crate::labels::text::{letter_width, line_width};
use crate::store::Store;
use crate::text::{Font, TextAlign};
use crate::vec2::Vec2;
use kentos_num::{TAU, cos, hypot, maximum, minimum, sin};

/// CSS px per metre of paper: 96 px an inch.
const PX_PER_M: f64 = 96.0 / 0.0254;
/// How far beyond the object's box its label is placed, px.
const MARGIN: f64 = 256.0;
/// A point symbol's least radius as an obstacle, px.
const SYMBOL_MIN: f64 = 2.0;

/// A label's text: the template's first `{label}` the label, literally (no
/// `$&` and such, as JavaScript's `replace` has); without a template, or
/// with an empty one, the label.
pub fn fill_template(template: Option<&str>, label: &str) -> String {
    match template {
        Some(t) if !t.is_empty() => t.replacen("{label}", label, 1),
        _ => label.to_owned(),
    }
}

/// A label written as a text.
#[derive(Clone, Debug, PartialEq)]
pub struct LabelText {
    pub text: String,
    pub p: Vec2,
    /// On the ground, metres.
    pub height: f64,
    /// Degrees counter-clockwise from east.
    pub rotation: f64,
    pub align: TextAlign,
}

/// One object's label as a text at 1:`scale`, placed alone (nothing else on the page): what a linked text keeps
/// writing as its object changes. `style` is the contract's `LabelStyle`, `point` its layer's point symbol's size
/// (px). None when the engine writes nothing: no text, out of the style's scale range, smaller than its smallest
/// feature, no place inside an area that wants one.
pub fn label_text_of(
    shape: &Shape,
    text: &str,
    style: &Json,
    scale: f64,
    point: f64,
    font: Font,
) -> Option<LabelText> {
    if text.is_empty() || !(scale.is_finite() && scale > 0.0) {
        return None;
    }
    let k = PX_PER_M / scale;
    let cls = read_class(style, None).ok()?;
    // The object's box as a drawing holds it.
    let bounds = {
        let mut store = Store::new();
        store.set_font(font);
        store.put(1.0, "l", true, shape.clone());
        store.get(1.0)?.bounds
    };
    let page = Page {
        x0: bounds.min_x,
        y0: bounds.min_y,
        s: k,
    };
    let (width, height) = (
        (bounds.max_x - bounds.min_x) * k,
        (bounds.max_y - bounds.min_y) * k,
    );
    if !(width >= 0.0) || !(height >= 0.0) || !cls.shown_at(k) {
        return None;
    }
    let least = minimum(bounds.max_x - bounds.min_x, bounds.max_y - bounds.min_y) * k;
    if cls.min_feature_px.is_some_and(|m| least < m) {
        return None;
    }
    let rect = [-MARGIN, -MARGIN, width + MARGIN, height + MARGIN];
    let scene = Scene {
        width,
        height,
        scale: k,
        font,
        units: units(shape, &bounds, text, &cls, point, page, rect)?,
        obstacles: symbol_of(shape, point, page),
        fixed: Vec::new(),
        options: Options {
            unplaced: true,
            hidden: false,
        },
    };
    engine::place(&scene)
        .labels
        .iter()
        .find_map(|l| written(l, page, font, cls.bold))
}

/// The page: the window's lower left and the scale.
#[derive(Clone, Copy)]
struct Page {
    x0: f64,
    y0: f64,
    s: f64,
}

impl Page {
    fn px(&self, p: Vec2) -> Vec2 {
        Vec2::new((p.x - self.x0) * self.s, (p.y - self.y0) * self.s)
    }

    fn world(&self, p: Vec2) -> Vec2 {
        Vec2::new(self.x0 + p.x / self.s, self.y0 + p.y / self.s)
    }
}

/// What kind of label an object takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Point,
    Line,
    Area,
}

fn kind_of(s: &Shape) -> Option<Kind> {
    Some(match s {
        // An opening's label at its centre, as a point's.
        Shape::Point { .. } | Shape::Insert { .. } | Shape::Opening { .. } => Kind::Point,
        Shape::Line { .. } | Shape::Polyline { .. } | Shape::Arc { .. } | Shape::Wall { .. } => {
            Kind::Line
        }
        Shape::Spline { closed, .. } | Shape::Nurbs { closed, .. } => {
            if *closed {
                Kind::Area
            } else {
                Kind::Line
            }
        }
        Shape::Ellipse { t0, t1, .. } => {
            if (t1 - t0).abs() >= TAU - 1e-9 {
                Kind::Area
            } else {
                Kind::Line
            }
        }
        Shape::Polygon { .. }
        | Shape::Circle { .. }
        | Shape::Hatch { .. }
        | Shape::Image { .. }
        | Shape::Raster { .. }
        | Shape::PointCloud { .. } => Kind::Area,
        _ => return None,
    })
}

/// An area's rings in the label part: its outline first, then its holes (world).
fn area_rings(s: &Shape) -> Vec<Vec<Vec2>> {
    let part = label_part(s);
    match part.as_ref() {
        Shape::Polygon { pts, bulges, .. } => {
            let mut rings = vec![polygon_ring(pts, bulges.as_deref())];
            rings.extend(polygon_holes(&part));
            rings
        }
        Shape::Circle { c, r, .. } => vec![tessellate_circle(*c, *r, 64.0)],
        Shape::Hatch { ring, holes, .. } => {
            let mut rings = vec![ring.clone()];
            rings.extend(holes.iter().flatten().cloned());
            rings
        }
        Shape::Image { .. } | Shape::Raster { .. } | Shape::PointCloud { .. } => {
            vec![entity_vertices(&part)]
        }
        other => {
            let mut ring = entity_outline(other, 64.0);
            if ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            vec![ring]
        }
    }
}

/// Every point's symbol keeps labels off it a little.
fn symbol_of(shape: &Shape, point: f64, page: Page) -> Vec<Obstacle> {
    let Shape::Point { p, parts, .. } = shape else {
        return Vec::new();
    };
    let r = maximum(point / 2.0, SYMBOL_MIN);
    std::iter::once(*p)
        .chain(parts.iter().flatten().map(|q| q.p))
        .map(|q| Obstacle {
            owner: 1.0,
            weight: None,
            shape: engine::Shape::Circle(page.px(q), r),
        })
        .collect()
}

/// The object's label units; none for an object that takes no label.
fn units<'a>(
    shape: &Shape,
    bounds: &Bounds,
    text: &'a str,
    cls: &'a Class,
    point: f64,
    page: Page,
    rect: [f64; 4],
) -> Option<Vec<Unit<'a>>> {
    let unit = |geo: Geo, chunk: u32, target: Option<Vec2>| Unit {
        id: 1.0,
        order: 0,
        rank: 0,
        class: 0,
        cls,
        fixed_survey_name: false,
        text,
        chunk,
        geo,
        target,
        pin: None,
        hidden: false,
        uphill: None,
        prefer: None,
    };
    let corner = || {
        let tl = page.px(Vec2::new(bounds.min_x, bounds.max_y));
        vec![unit(Geo::Corner { tl }, 0, None)]
    };
    let px = |pts: &[Vec2]| -> Vec<Vec2> { pts.iter().map(|&p| page.px(p)).collect() };
    Some(match kind_of(shape)? {
        Kind::Point => {
            let p = match shape {
                Shape::Point { p, .. } | Shape::Insert { p, .. } => page.px(*p),
                Shape::Opening { place, .. } => page.px(crate::geom::opening::centre(place)?),
                _ => return None,
            };
            if cls.point == PointMode::Corner {
                return Some(corner());
            }
            let r = if matches!(shape, Shape::Point { .. }) {
                point / 2.0
            } else {
                0.0
            };
            vec![unit(Geo::Point { p, r }, 0, Some(p))]
        }
        Kind::Line => {
            if cls.line == LineMode::Corner {
                return Some(corner());
            }
            let path = px(&entity_outline(&label_part(shape), 64.0));
            path_units(&path, cls, rect, false, &unit)
        }
        Kind::Area => {
            if cls.area == AreaMode::Corner {
                return Some(corner());
            }
            let rings: Vec<Vec<Vec2>> = area_rings(shape).iter().map(|r| px(r)).collect();
            if matches!(cls.area, AreaMode::Perimeter | AreaMode::Boundary) {
                let mut ring = rings.into_iter().next()?;
                if crate::geometry::signed_area(&ring) < 0.0 {
                    ring.reverse();
                }
                if let Some(&first) = ring.first() {
                    ring.push(first);
                }
                return Some(path_units(&ring, cls, rect, true, &unit));
            }
            // A ring inside the window's margin is as clipping would leave it.
            let clipped: Vec<Vec<Vec2>> = rings
                .into_iter()
                .map(|r| {
                    if r.iter().all(|p| {
                        p.x >= rect[0] && p.x <= rect[2] && p.y >= rect[1] && p.y <= rect[3]
                    }) {
                        r
                    } else {
                        clip_ring(&r, rect)
                    }
                })
                .filter(|r| r.len() >= 3)
                .collect();
            let (center, _) = pole(&clipped, 1.0)?;
            let mut bbox = [
                f64::INFINITY,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NEG_INFINITY,
            ];
            for p in clipped.first()? {
                bbox = [
                    minimum(bbox[0], p.x),
                    minimum(bbox[1], p.y),
                    maximum(bbox[2], p.x),
                    maximum(bbox[3], p.y),
                ];
            }
            let geo = Geo::Area {
                rings: clipped,
                pole: center,
                bbox,
            };
            vec![unit(geo, 0, Some(center))]
        }
    })
}

/// The stretches of a path inside `rect` along it: `(from, to)` lengths.
fn inside_stretches(walk: &Walk, rect: [f64; 4]) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for i in 0..walk.pts.len().saturating_sub(1) {
        let (a, b) = (walk.pts[i], walk.pts[i + 1]);
        let pieces = clip_path(&[a, b], rect);
        let len = walk.at[i + 1] - walk.at[i];
        for piece in pieces {
            let (s, e) = (piece[0], piece[piece.len() - 1]);
            let t0 = hypot(s.x - a.x, s.y - a.y) / len;
            let t1 = hypot(e.x - a.x, e.y - a.y) / len;
            let (from, to) = (walk.at[i] + t0 * len, walk.at[i] + t1 * len);
            match out.last_mut() {
                Some(last) if from <= last.1 + 1e-9 => last.1 = maximum(last.1, to),
                _ => out.push((from, to)),
            }
        }
    }
    out
}

/// A path's units: its repeated pieces, or its longest stretch in the window.
fn path_units<'a>(
    px: &[Vec2],
    cls: &Class,
    rect: [f64; 4],
    outline: bool,
    unit: &dyn Fn(Geo, u32, Option<Vec2>) -> Unit<'a>,
) -> Vec<Unit<'a>> {
    let repeat = if outline {
        cls.outline_repeat()
    } else {
        cls.repeat
    };
    if let Some(r) = repeat.filter(|r| *r > 0.0) {
        let walk = Walk::new(px);
        let len = walk.length();
        let mut chunks: Vec<u32> = Vec::new();
        for (from, to) in inside_stretches(&walk, rect) {
            let (k0, k1) = ((from / r).floor() as u32, (to / r).floor() as u32);
            for k in k0..=k1 {
                if !chunks.contains(&k) {
                    chunks.push(k);
                }
            }
        }
        chunks.sort_unstable();
        return chunks
            .into_iter()
            .filter_map(|k| {
                let s0 = f64::from(k) * r;
                let s1 = minimum(s0 + r, len);
                if s1 <= s0 {
                    return None;
                }
                let target = walk.point((s0 + s1) / 2.0);
                let geo = Geo::Path {
                    walk: walk.clone(),
                    s0,
                    s1,
                    interior: outline,
                };
                Some(unit(geo, k, Some(target)))
            })
            .collect();
    }
    let mut best: Option<Walk> = None;
    for p in &clip_path(px, rect) {
        let w = Walk::new(p);
        if best.as_ref().is_none_or(|b| w.length() > b.length()) {
            best = Some(w);
        }
    }
    best.map(|walk| {
        let len = walk.length();
        let target = walk.point(len / 2.0);
        let geo = Geo::Path {
            walk,
            s0: 0.0,
            s1: len,
            interior: outline,
        };
        unit(geo, 0, Some(target))
    })
    .into_iter()
    .collect()
}

/// A placed label as a text; none for one without lines or letters.
fn written(l: &engine::Label, page: Page, font: Font, bold: bool) -> Option<LabelText> {
    let k = page.s;
    match &l.drawn {
        Drawn::Curved { text, letters } => {
            // From half the first letter's advance before its middle, along the letter.
            let (p, angle, i) = letters.first()?;
            let letter = text.chars().nth(*i as usize);
            let half = -letter.map_or(0.0, |c| letter_width(c, font, bold, l.size)) / 2.0 / k;
            let (at, a) = (page.world(*p), angle.to_degrees().to_radians());
            Some(LabelText {
                text: text.clone(),
                p: Vec2::new(at.x + half * cos(a), at.y + half * sin(a)),
                height: l.size / k,
                rotation: 0.0,
                align: TextAlign::MiddleLeft,
            })
        }
        Drawn::Straight { c, angle, lines } => {
            let (first, _) = lines.first()?;
            let rotation = angle.to_degrees();
            let place = |d: &Vec2| {
                let (ux, uy) = (cos(*angle), sin(*angle));
                page.world(Vec2::new(
                    c.x + d.x * ux - d.y * uy,
                    c.y + d.x * uy + d.y * ux,
                ))
            };
            let at = place(first);
            let (p, align) = if lines.len() == 1 {
                (at, TextAlign::MiddleCenter)
            } else {
                // The lines' alignment from where the first stands in the block: its middle off the block's by half
                // the gap.
                let mid = page.world(*c);
                let a = rotation.to_radians();
                let (c, s) = (cos(a), sin(a));
                let along = ((at.x - mid.x) * c + (at.y - mid.y) * s) * k;
                let gap = (l.w - line_width(&lines[0].1, font, bold, l.size)) / 2.0;
                let (align, shift) = if gap > 1e-6 && (along + gap).abs() < 1e-6 {
                    (TextAlign::MiddleLeft, -l.w / 2.0)
                } else if gap > 1e-6 && (along - gap).abs() < 1e-6 {
                    (TextAlign::MiddleRight, l.w / 2.0)
                } else {
                    (TextAlign::MiddleCenter, 0.0)
                };
                let p = Vec2::new(mid.x + shift / k * c, mid.y + shift / k * s);
                (p, align)
            };
            let words: Vec<&str> = lines.iter().map(|(_, t)| t.as_str()).collect();
            Some(LabelText {
                text: words.join("\n"),
                p,
                height: l.size / k,
                rotation,
                align,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coords::Coords;

    #[test]
    fn a_template_is_filled_literally_once() {
        assert_eq!(fill_template(None, "101"), "101");
        assert_eq!(fill_template(Some(""), "101"), "101");
        assert_eq!(fill_template(Some("No: {label}"), "101"), "No: 101");
        assert_eq!(fill_template(Some("{label}/{label}"), "7"), "7/{label}");
        assert_eq!(fill_template(Some("Ada"), "7"), "Ada");
        // JavaScript's replace would write the template's text for `$&`.
        assert_eq!(fill_template(Some("[{label}]"), "a$&b"), "[a$&b]");
    }

    /// A linked text's place is the object's label placed alone: as the engine places it with nothing else on the page
    /// (docs/adr/0175 §4).
    #[test]
    fn one_objects_label_is_the_stores_for_it_alone() {
        let parcel = Shape::Polygon {
            pts: Coords::plane(vec![
                Vec2::new(0.0, 0.0),
                Vec2::new(30.0, 0.0),
                Vec2::new(30.0, 20.0),
                Vec2::new(0.0, 20.0),
            ]),
            bulges: None,
            holes: None,
            parts: None,
        };
        let style = Json::parse(r#"{"placement":"center","size":10,"grow":1,"maxSize":14,"template":"Ada {label}","minFeaturePx":26}"#).unwrap();
        let font = Font::from_id("overpass");
        let alone = label_text_of(&parcel, "Ada 12", &style, 1000.0, 0.0, font).expect("a text");
        // At 1:1000 (3.78 px/m) the size is 10 + 3.78, its height on the ground 13.78 / 3.78 m; the pole is the middle.
        let k = PX_PER_M / 1000.0;
        assert!((alone.height - (10.0 + k) / k).abs() < 1e-9);
        assert!(
            (alone.p.x - 15.0).abs() < 0.5 && (alone.p.y - 10.0).abs() < 0.5,
            "{:?}",
            alone.p
        );
        assert_eq!(
            (alone.text.as_str(), alone.align, alone.rotation),
            ("Ada 12", TextAlign::MiddleCenter, 0.0)
        );
        // No text, and too small at 1:10000 (20 m × 0.38 px/m under 26 px): none.
        assert_eq!(label_text_of(&parcel, "", &style, 1000.0, 0.0, font), None);
        assert_eq!(
            label_text_of(&parcel, "Ada 12", &style, 10000.0, 0.0, font),
            None
        );
    }
}
