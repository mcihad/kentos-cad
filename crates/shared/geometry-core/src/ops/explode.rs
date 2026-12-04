//! Explode: a compound entity breaks into simple
//! ones. Paths become lines and arcs (holes included), a spline a polyline
//! through its curve, a dimension lines, an arc, its filled arrowheads and
//! dots (solid hatches) and its text, a patterned hatch its lines, a leader
//! its line, its arrowhead and its note, a table its lines and each cell's
//! words (docs/adr/0184 §2). The
//! dimension's value text comes in already formatted (project units belong
//! to the app), and is used only when the dimension has no text of its own.
//! The pieces of an object in a level plane lie in it, a dimension's in the
//! plane its points share (docs/adr/9407 decisions 18 and 26).

use crate::api::Op;
use crate::coords::Coords;
use crate::entity::{Entity, HatchPattern, Shape, dimension_geom};
use crate::geom::arc::norm_angle;
use crate::geom::bulge::{bulge_arc, bulge_at};
use crate::geom::curve_outline::spline_outline;
use crate::geom::dimension::layout_dimension;
use crate::geom::hatch::hatch_lines;
use crate::geom::hatch_pattern::pattern_pieces;
use crate::geom::intersect::Edge;
use crate::geom::leader;
use crate::op;
use crate::ops::curve_cuts::Cut;
use crate::ops::edges::curve_chords;
use crate::text::{Font, width_em};
use crate::vec2::Vec2;
use kentos_num::{PI, cos, hypot, maximum, sin};

/// The most lines and points a pattern's hatch explodes into (docs/adr/0186 §8).
pub const EXPLODE_PIECES: usize = 20_000;

fn line(a: Vec2, b: Vec2) -> Entity {
    Entity::new(Shape::Line {
        a,
        b,
        za: None,
        zb: None,
    })
}

/// How dense an exploded curve's vertices are (docs/adr/0308): equal pieces along it, this many, none longer than a
/// length, or as few as keep every chord within a distance of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Density {
    Count(u32),
    Step(f64),
    Deviation(f64),
}

/// A circle's, an arc's or an ellipse's chords' largest distance from it when no density is given, metres.
pub const DEVIATION: f64 = 0.01;
/// The most vertices one curve explodes into.
pub const MAX_VERTICES: u32 = 100_000;

/// The smallest radius of curvature of a curve: the circle's or the arc's radius, an ellipse's b²/a, a spline's or
/// a NURBS curve's least circumradius of three successive vertices of its fine chords (0.1 mm).
fn least_radius(e: &Shape, outline: &[Vec2]) -> f64 {
    match e {
        Shape::Circle { r, .. } | Shape::Arc { r, .. } => *r,
        Shape::Ellipse { major, ratio, .. } => {
            let a = hypot(major.x, major.y);
            a * ratio * ratio
        }
        _ => outline
            .windows(3)
            .filter_map(|w| {
                let (a, b, c) = (w[0], w[1], w[2]);
                let cross = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
                (cross.abs() > 0.0).then(|| {
                    let ab = hypot(b.x - a.x, b.y - a.y);
                    let bc = hypot(c.x - b.x, c.y - b.y);
                    let ca = hypot(a.x - c.x, a.y - c.y);
                    (ab * bc * ca) / (2.0 * cross.abs())
                })
            })
            .fold(f64::INFINITY, kentos_num::minimum),
    }
}

/// A curve (circle, arc, ellipse or elliptical arc, spline, NURBS curve) as a polyline whose vertices lie on it, its
/// pieces equal in length along it, as many as `density` asks (docs/adr/0308); closed when the curve is. Lengths, the
/// step and the deviation are the plan's; each vertex has the curve's Z there (docs/adr/9407 decisions 18 and 21). None
/// for anything else.
pub fn curve_polyline(e: &Shape, density: Density) -> Option<Result<Shape, String>> {
    if !matches!(
        e,
        Shape::Circle { .. }
            | Shape::Arc { .. }
            | Shape::Ellipse { .. }
            | Shape::Spline { .. }
            | Shape::Nurbs { .. }
    ) {
        return None;
    }
    let path = crate::ops::path::path_of(e)?;
    let closed = path.closed;
    let length = path.length;
    let least = if closed { 3 } else { 1 };
    let n: f64 = match density {
        Density::Count(k) => f64::from(k),
        Density::Step(step) => {
            if !(step > 0.0 && step.is_finite()) {
                return Some(Err("Aralık sıfırdan büyük olmalı.".into()));
            }
            (length / step).ceil()
        }
        Density::Deviation(tol) => {
            if !(tol > 0.0 && tol.is_finite()) {
                return Some(Err("Sapma sıfırdan büyük olmalı.".into()));
            }
            // The curve's fine chords in plan, 0.1 mm (a NURBS curve's at the drawing's tolerance).
            let outline: Vec<Vec2> = match e {
                Shape::Spline { pts, closed } => spline_outline(pts, *closed),
                _ => crate::entity::entity_outline(e, 64.0),
            };
            let r = least_radius(e, &outline);
            if r.is_finite() && r > 0.0 {
                // A chord of an arc of radius r subtending θ lies within r(1 − cos θ/2) of it.
                let theta = 2.0 * kentos_num::acos((1.0 - tol / r).clamp(-1.0, 1.0));
                (length / maximum(r * theta, f64::MIN_POSITIVE)).ceil()
            } else {
                1.0
            }
        }
    };
    let n = maximum(n, f64::from(least));
    if n > f64::from(MAX_VERTICES) {
        return Some(Err(format!(
            "Bu sıklıkta eğri {MAX_VERTICES} köşeden çok olur; daha az bölüm, daha uzun aralık ya da daha büyük sapma verin."
        )));
    }
    let places = crate::ops::path::division_places_on(
        e,
        &path,
        &crate::ops::path::Division::Parts(n),
        false,
        None,
        crate::ops::path::DivisionEnds::Both,
    );
    // A circle's, an arc's and an ellipse's vertices are in its plane (docs/adr/9407 decision 18), a spline's and a
    // NURBS curve's at its Z there (decision 21): the path's column, a place without a Z missing its own.
    let mut pts = Coords::begin(&path.rise.column(), places.len());
    for p in places {
        pts.push(p.at, p.z);
    }
    Some(Ok(Shape::Polyline {
        pts,
        bulges: None,
        holes: None,
        parts: None,
        closed,
        widths: None,
    }))
}

/// Patlat as the core's `explodeEntity` call gives it: a circle and an ellipse refused, an arc a basic object. The
/// desktop's command takes [`explode_with`] (docs/adr/0308).
pub fn explode_entity(e: &Shape, value_text: &str, font: Font) -> Cut {
    match e {
        Shape::Circle { .. } => {
            Cut::Error("Daire patlatılamaz; parçalamak için Kır (B) kullanın.".into())
        }
        Shape::Ellipse { .. } => {
            Cut::Error("Elips patlatılamaz; parçalamak için Kır (B) kullanın.".into())
        }
        Shape::Arc { .. } => {
            Cut::Error("Bu nesne zaten temel bir nesne; patlatılacak bir şey yok.".into())
        }
        _ => explode_with(e, value_text, font, None),
    }
}

/// [`explode_entity`] with the density of an exploded curve (docs/adr/0308): absent, a circle, an arc and an
/// ellipse within [`DEVIATION`], a spline and a NURBS curve along their fine chords. The pieces of an object in a
/// level plane lie in it (docs/adr/9407 decision 18), a dimension's in [`dimension_plane`] (decision 26).
pub fn explode_with(e: &Shape, value_text: &str, font: Font, density: Option<Density>) -> Cut {
    explode_pieces(e, value_text, font, density).in_plane(e.plane_z().or(dimension_plane(e)))
}

/// The level plane a dimension lies in (docs/adr/9407 decision 26): the Z its two points share, a level mark's one Z
/// (its other point is its own drawing's, the shoulder's end). None when its points' Zs differ or one has none: its
/// Zs are its values then (a slope's two elevations), not a plane, and its pieces are drawn in plan. None for any other
/// kind and for a dimension without Zs.
pub fn dimension_plane(e: &Shape) -> Option<f64> {
    let Shape::Dimension { za, zb, style, .. } = e else {
        return None;
    };
    match (*za, *zb) {
        (Some(z), _) if style.as_deref() == Some("elevation") => Some(z),
        (Some(a), Some(b)) if a == b => Some(a),
        _ => None,
    }
}

fn explode_pieces(e: &Shape, value_text: &str, font: Font, density: Option<Density>) -> Cut {
    let curve = match e {
        Shape::Circle { .. } | Shape::Arc { .. } | Shape::Ellipse { .. } => {
            Some(density.unwrap_or(Density::Deviation(DEVIATION)))
        }
        Shape::Spline { .. } | Shape::Nurbs { .. } => density,
        _ => None,
    };
    if let Some(d) = curve
        && let Some(made) = curve_polyline(e, d)
    {
        return match made {
            Ok(shape) => Cut::Pieces(vec![Entity::new(shape)]),
            Err(why) => Cut::Error(why),
        };
    }
    match e {
        // Its lines, and each cell's words a text on its baseline in the table's face; a
        // heading row's bold in its typeface (bold needs one, docs/adr/0183 §2).
        Shape::Table {
            height,
            rotation,
            cells,
            face,
            ..
        } => {
            let Some(t) = crate::geom::table::table_geom(e) else {
                return Cut::Error("Tablo geçersiz.".into());
            };
            let laid = t.layout(font);
            let mut pieces: Vec<Entity> = laid.lines.iter().map(|[a, b]| line(*a, *b)).collect();
            // Its frame's band, solid hatches as a dimension's arrowheads (docs/adr/0184 §2).
            for strip in &laid.frame {
                pieces.push(Entity::new(Shape::Hatch {
                    ring: strip.to_vec(),
                    holes: None,
                    pattern: Box::new(HatchPattern::user("solid", 0.0, *height)),
                    assoc: None,
                    boundary: None,
                    z: None,
                }));
            }
            for c in &laid.cells {
                let words = cells[c.row][c.col].clone();
                let mut f = face.clone();
                if c.bold && !f.is_bold() {
                    f.font = Some(f.font_or(font));
                    f.bold = true;
                }
                pieces.push(Entity::new(Shape::Text {
                    flow: None,
                    p: c.at,
                    text: words,
                    height: *height,
                    rotation: *rotation,
                    align: None,
                    width_factor: None,
                    mask: None,
                    box_width: None,
                    line_spacing: None,
                    runs: None,
                    face: *f,
                    path: None,
                    z: None,
                }));
            }
            if pieces.is_empty() {
                Cut::Error("Tablonun çizgisi ve yazısı yok.".into())
            } else {
                Cut::Pieces(pieces)
            }
        }
        // A multi-point object comes apart into its points (docs/adr/0174).
        Shape::Point { .. } if crate::entity::is_multi_part(e) => Cut::Pieces(
            crate::entity::area_parts(e)
                .iter()
                .map(|s| Entity::new(s.clone()))
                .collect(),
        ),
        Shape::Polyline {
            pts,
            bulges,
            parts,
            closed,
            ..
        } => {
            // Every part's edges (docs/adr/0174); a closed one's closing edge too (docs/adr/0258 §1).
            let mut pieces = segment_pieces(pts, bulges.as_deref(), *closed);
            for part in parts.iter().flatten() {
                pieces.extend(segment_pieces(&part.pts, part.bulges.as_deref(), false));
            }
            if pieces.is_empty() {
                Cut::Error("Patlatılacak bir kenar yok.".into())
            } else {
                Cut::Pieces(pieces)
            }
        }
        Shape::Polygon {
            pts,
            bulges,
            holes,
            parts,
        } => {
            // A polygon's holes come apart too, and every part's (docs/adr/0143).
            let mut pieces = segment_pieces(pts, bulges.as_deref(), true);
            for h in holes.iter().flatten() {
                pieces.extend(segment_pieces(&h.pts, h.bulges.as_deref(), true));
            }
            for part in parts.iter().flatten() {
                pieces.extend(segment_pieces(&part.pts, part.bulges.as_deref(), true));
                for h in part.holes.iter().flatten() {
                    pieces.extend(segment_pieces(&h.pts, h.bulges.as_deref(), true));
                }
            }
            if pieces.is_empty() {
                Cut::Error("Patlatılacak bir kenar yok.".into())
            } else {
                Cut::Pieces(pieces)
            }
        }
        Shape::Spline { closed, .. } => {
            // Its chords ([`curve_chords`]), each vertex at the curve's Z there; a closed ring does not repeat its
            // first point.
            let (out, _) = curve_chords(e).unwrap_or_default();
            // A closed curve's chords stay an area (a closed line is the drawing's other form, docs/adr/0258 §5).
            Cut::Pieces(vec![Entity::new(if *closed {
                Shape::Polygon {
                    pts: out,
                    bulges: None,
                    holes: None,
                    parts: None,
                }
            } else {
                Shape::Polyline {
                    pts: out,
                    bulges: None,
                    holes: None,
                    parts: None,
                    closed: false,
                    widths: None,
                }
            })])
        }
        // Its chords within 0.1 mm (docs/adr/0259 §2), as a spline's: a polyline, closed when the curve is.
        Shape::Nurbs { .. } => {
            let (out, ring) = curve_chords(e).unwrap_or_default();
            Cut::Pieces(vec![Entity::new(Shape::Polyline {
                pts: out,
                bulges: None,
                holes: None,
                parts: None,
                closed: ring,
                widths: None,
            })])
        }
        Shape::Dimension {
            text, height, look, ..
        } => {
            let Some(l) = dimension_geom(e).and_then(|d| layout_dimension(&d)) else {
                return Cut::Error("Ölçü geometrisi geçersiz.".into());
            };
            let arc = match l.pick.first() {
                Some(&Edge::Arc { c, r, a0, sweep }) => Some((c, r, a0, sweep)),
                _ => None,
            };
            // An angular dimension's arc comes out as one arc, not as the chords it is drawn with.
            let on_arc = |p: Vec2| match arc {
                Some((c, r, ..)) => {
                    (hypot(p.x - c.x, p.y - c.y) - r).abs() < 1e-9 * maximum(1.0, r)
                }
                None => false,
            };
            let mut pieces: Vec<Entity> = l
                .lines
                .iter()
                .filter(|[a, b]| !(on_arc(*a) && on_arc(*b)))
                .map(|&[a, b]| line(a, b))
                .collect();
            if let Some((c, r, a0, sweep)) = arc {
                pieces.push(Entity::new(Shape::Arc {
                    c,
                    r,
                    a0: norm_angle(a0),
                    a1: norm_angle(a0 + sweep),
                    z: None,
                }));
            }
            // Its filled arrowheads and dots, solid hatches as a leader's (docs/adr/0183 §3).
            for ring in l.fills.iter().flatten() {
                pieces.push(Entity::new(Shape::Hatch {
                    ring: ring.clone(),
                    holes: None,
                    pattern: Box::new(HatchPattern::user("solid", 0.0, *height)),
                    assoc: None,
                    boundary: None,
                    z: None,
                }));
            }
            let text = match text {
                Some(t) if !t.is_empty() => t.clone(),
                _ => value_text.to_string(),
            };
            // textAt is the text's centre; single-line text is anchored at its start (measured in the drawing's face).
            let r = (l.rotation * PI) / 180.0;
            let half = width_em(&text, look.font.unwrap_or(font)) * height * 0.5;
            pieces.push(Entity::new(Shape::Text {
                flow: None,
                p: Vec2::new(l.text_at.x - cos(r) * half, l.text_at.y - sin(r) * half),
                text,
                height: *height,
                rotation: l.rotation,
                align: None,
                width_factor: None,
                mask: None,
                box_width: None,
                line_spacing: None,
                runs: None,
                // The value's typeface, when the dimension has its own (docs/adr/0183 §3).
                face: crate::text::face::Face {
                    font: look.font,
                    ..Default::default()
                },
                path: None,
                z: None,
            }));
            Cut::Pieces(pieces)
        }
        Shape::Hatch {
            ring,
            holes,
            pattern,
            ..
        } => {
            if pattern.kind == "solid" {
                return Cut::Error(
                    "Dolu tarama patlatılamaz; sınır olarak taranan şekli kullanın.".into(),
                );
            }
            // A gradient explodes as a solid fill does (docs/adr/0186 §8).
            if pattern.kind == "gradient" {
                return Cut::Error(
                    "Degrade tarama patlatılamaz; sınır olarak taranan şekli kullanın.".into(),
                );
            }
            let holes = holes.as_deref().unwrap_or(&[]);
            if pattern.kind == "pattern" {
                // Its lines and dashes as lines, its dots as points (docs/adr/0186 §8).
                let cut = pattern_pieces(ring, holes, pattern, EXPLODE_PIECES);
                if cut.capped {
                    return Cut::Error(format!(
                        "Desen bu alan için çok sık: {EXPLODE_PIECES} parçadan çok olur; deseni büyütüp yeniden deneyin."
                    ));
                }
                let mut pieces: Vec<Entity> =
                    cut.segments.into_iter().map(|[a, b]| line(a, b)).collect();
                pieces.extend(cut.dots.into_iter().map(|p| {
                    Entity::new(Shape::Point {
                        p,
                        z: None,
                        parts: None,
                    })
                }));
                return Cut::Pieces(pieces);
            }
            let mut segs = hatch_lines(ring, pattern.angle, pattern.spacing, holes).segments;
            if pattern.kind == "cross" {
                segs.extend(
                    hatch_lines(ring, pattern.angle + 90.0, pattern.spacing, holes).segments,
                );
            }
            Cut::Pieces(segs.into_iter().map(|[a, b]| line(a, b)).collect())
        }
        // Its line on to its landing's end a polyline, its note a text, its arrowhead's areas
        // solid hatches and its lines polylines, a closed one as an area's outline (docs/adr/0146
        // §4, 0205 §7).
        Shape::Leader {
            pts,
            text,
            height,
            rotation,
            mask,
            ..
        } => {
            let Some(l) = leader::layout_of(e) else {
                return Cut::Error("Kılavuzun köşesi yok.".into());
            };
            // Built in plan; `explode_with` puts them in the leader's plane (docs/adr/9407 decision 18).
            let path = |pts: Vec<Vec2>| {
                Entity::new(Shape::Polyline {
                    pts: Coords::plane(pts),
                    bulges: None,
                    holes: None,
                    parts: None,
                    closed: false,
                    widths: None,
                })
            };
            let mut pieces = vec![path(leader::drawn_path(pts, &l))];
            for line in &l.head.lines {
                let mut pts = line.pts.clone();
                if line.closed
                    && let Some(&first) = pts.first()
                {
                    pts.push(first);
                }
                pieces.push(path(pts));
            }
            for ring in &l.head.fills {
                pieces.push(Entity::new(Shape::Hatch {
                    ring: ring.clone(),
                    holes: None,
                    pattern: Box::new(HatchPattern::user("solid", 0.0, *height)),
                    assoc: None,
                    boundary: None,
                    z: None,
                }));
            }
            if let (Some(text), Some(p)) = (text, l.note_point) {
                pieces.push(Entity::new(Shape::Text {
                    flow: None,
                    p,
                    text: text.clone(),
                    height: *height,
                    rotation: *rotation,
                    align: l.note_align,
                    width_factor: None,
                    mask: *mask,
                    box_width: None,
                    line_spacing: None,
                    runs: None,
                    face: Default::default(),
                    path: None,
                    z: None,
                }));
            }
            Cut::Pieces(pieces)
        }
        Shape::Image { .. } => Cut::Error(
            "Resim patlatılmaz; bir kısmını göstermek için Resmi kırp'ı kullanın.".into(),
        ),
        Shape::Raster { .. } => Cut::Error(
            "Raster patlatılmaz; görünüşü için Raster stili'ni, yeri için Raster oturt'u kullanın."
                .into(),
        ),
        Shape::PointCloud { .. } => Cut::Error(
            "Nokta bulutu patlatılmaz; görünüşü için Nokta bulutu stili'ni kullanın.".into(),
        ),
        _ => Cut::Error("Bu nesne zaten temel bir nesne; patlatılacak bir şey yok.".into()),
    }
}

/// Lines and counter-clockwise arcs, one per segment of a bulged path. A
/// line keeps its two vertices' Zs (docs/adr/9407 §3); an arc lies in a level
/// plane, so it takes its two vertices' Z when they have the same one, and
/// none otherwise (decision 18).
fn segment_pieces(pts: &Coords, bulges: Option<&[f64]>, closed: bool) -> Vec<Entity> {
    let n = pts.len();
    let count = if closed { n } else { n.saturating_sub(1) };
    let mut pieces = Vec::new();
    for i in 0..count {
        let j = (i + 1) % n;
        let (a, b) = (pts[i], pts[j]);
        if hypot(b.x - a.x, b.y - a.y) < 1e-12 {
            continue;
        }
        match bulge_arc(a, b, bulge_at(bulges, i)) {
            None => pieces.push(Entity::new(Shape::Line {
                a,
                b,
                za: pts.z_at(i),
                zb: pts.z_at(j),
            })),
            Some(arc) => {
                // Arc entities are counter-clockwise; a clockwise segment swaps its ends.
                let end = arc.a0 + arc.sweep;
                let (a0, a1) = if arc.sweep > 0.0 {
                    (arc.a0, end)
                } else {
                    (end, arc.a0)
                };
                pieces.push(Entity::new(Shape::Arc {
                    c: arc.c,
                    r: arc.r,
                    a0: norm_angle(a0),
                    a1: norm_angle(a1),
                    z: match (pts.z_at(i), pts.z_at(j)) {
                        (Some(za), Some(zb)) if za == zb => Some(za),
                        _ => None,
                    },
                }));
            }
        }
    }
    pieces
}

pub(crate) static OPS: &[Op] = &[op!(
    "explodeEntity",
    |e: Entity, value_text: String, font: Option<String>| {
        explode_entity(
            &e.shape,
            &value_text,
            font.as_deref().map_or(Font::DEFAULT, Font::from_id),
        )
    }
)];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coords::Coords;

    fn count(e: &Shape, d: Density) -> (usize, bool) {
        match curve_polyline(e, d) {
            Some(Ok(Shape::Polyline { pts, closed, .. })) => (pts.len(), closed),
            other => panic!("a polyline: {other:?}"),
        }
    }

    #[test]
    fn curves_explode_as_dense_as_asked() {
        let circle = Shape::Circle {
            c: Vec2::new(0.0, 0.0),
            r: 10.0,
            z: None,
        };
        assert_eq!(count(&circle, Density::Count(24)), (24, true));
        assert_eq!(count(&circle, Density::Count(1)), (3, true));
        assert_eq!(count(&circle, Density::Deviation(DEVIATION)), (71, true));
        let spline = Shape::Spline {
            pts: Coords::plane(vec![
                Vec2::new(0.0, 60.0),
                Vec2::new(5.0, 64.0),
                Vec2::new(10.0, 60.0),
                Vec2::new(15.0, 64.0),
            ]),
            closed: false,
        };
        assert_eq!(count(&spline, Density::Count(10)), (11, false));
        // Every chord within the tolerance of the curve's fine chords.
        let (n, _) = count(&spline, Density::Deviation(0.01));
        let (m, _) = count(&spline, Density::Deviation(0.1));
        assert!(n > m && m > 2, "{n} {m}");
        assert!(matches!(
            curve_polyline(&circle, Density::Step(0.0001)),
            Some(Err(_))
        ));
        assert!(
            curve_polyline(
                &Shape::Line {
                    a: Vec2::new(0.0, 0.0),
                    b: Vec2::new(1.0, 0.0),
                    za: None,
                    zb: None
                },
                Density::Count(4)
            )
            .is_none()
        );
    }
}
