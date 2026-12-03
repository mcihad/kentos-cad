//! The drawing's fixed marks, drawn after its text (labels.rs) as the web's overlay draws them (`drawNorthArrow`,
//! `drawScaleBar`):
//!
//! - grid north at the top right: an arrow half filled, half outlined, in
//!   the drawing's ink, “K” (Kuzey) above it with a halo;
//! - the scale bar at the bottom right: 1, 2 or 5 times a power of ten,
//!   whichever is nearest 120 px on screen, in four alternating parts, “0”
//!   and its length above its ends.
//!
//! A CAD project has neither: its scene shows the coordinate axes' icon
//! instead (docs/adr/0165 §5), X to the right and
//! Y up from a small square, always at the bottom left (the owner's wish of
//! 12 Oct: it stood on the origin when 0,0 was on screen, in the middle of a
//! local drawing). Being fixed, it was read as the origin (usage review
//! UR-005): the real 0,0 has a mark of its own when it is in the view, a
//! ringed cross with “0,0” beside it, never the corner icon's arrows.
//!
//! With the coordinate axes drawn as ghost lines through 0,0 (Eksenler, docs/adr/9396; the lines are the GPU's, under
//! the drawing) their names stand where their positive sides leave the view, in the project's axes: X and Y in a Mimari
//! or Yol project, the surveyor's Y (east) and X (north) in a CBS and a Harita one (docs/adr/9397); 0,0's mark goes
//! with them in a CBS project too.
//!
//! They depend only on the view, so they are kept with the text's cached
//! picture.

use iced::alignment::Vertical;
use iced::widget::canvas::{Path, Stroke, Text};
use iced::widget::text;
use iced::{Color, Font, Pixels, Point, Size, Vector};
use kentos_interaction::Axes;
use kentos_render_wgpu::Camera;
use kentos_ui::theme::typography;

use crate::labels::Colors;
use kentos_geometry_core::coords::Coords;

/// How far on screen the scale bar aims to reach, pixels.
const TARGET: f64 = 120.0;
/// The halo's width each side, as the text's (labels.rs).
const HALO: f32 = 1.5;

/// The coordinate axes' icon: how far from the drawing area's left and
/// bottom edges it stands, and its arms' length, pixels.
const UCS_MARGIN: f32 = 30.0;
const UCS_ARM: f32 = 38.0;
/// The room kept between the turned icon and the drawing area's edge.
const UCS_PAD: f32 = 6.0;
/// Half a name's box (an 11 px letter with its halo).
const UCS_NAME: f32 = 7.0;

/// What the drawing area's marks are drawn for (docs/adr/0165 §5, 9396, 9397).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marks {
    /// A CBS project's map (grid north and the scale bar), else a CAD project's coordinate axes' icon; a project not
    /// asked its type is a map.
    pub map: bool,
    /// The axes' names: the surveyor's (Y east, X north) in a CBS and a Harita project, else the CAD ones.
    pub axes: Axes,
    /// The user coordinate system's origin's x and y and its angle (docs/adr/0261 §4); none, the world's.
    pub ucs: Option<[f64; 3]>,
    /// The axes are drawn as ghost lines (docs/adr/9396): their names and 0,0's mark go with them.
    pub ghost: bool,
    /// How far the scale bar is lifted over the map services' credits (docs/adr/0208 §3).
    pub lift: f32,
    /// Metres a unit: a geographic project's degree on its ellipsoid (GIS-040), else 1.
    pub per_unit: f64,
}

/// Draws a CBS project's grid north and scale bar over the drawing, or a CAD project's coordinate axes (docs/adr/0165
/// §5); the scale bar `lift` pixels higher, over the map services' credits (docs/adr/0208 §3). A user coordinate system
/// (docs/adr/0261 §4) turns the icon with its axes: the CAD project's always, a CBS project's shows it beside its marks
/// when it is not the world's. With the ghost axes their names and 0,0's mark go with them (docs/adr/9396), named in
/// the project's axes: a Harita project's are the surveyor's, its scene a CAD one's (docs/adr/9397).
pub fn paint(
    frame: &mut impl crate::gpu_frame::Paint,
    camera: &Camera,
    colors: &Colors,
    marks: &Marks,
) {
    let size = frame.size();
    // A twisted view (docs/adr/0285 §2): grid north and the axes turn with the drawing.
    let twist = camera.twist;
    let names = match marks.axes {
        Axes::Cad => ["X", "Y"],
        Axes::Survey => ["Y", "X"],
    };
    let ucs = marks.ucs;
    // Places on the drawing: they move with it while the view moves (docs/adr/9214).
    if marks.ghost || !marks.map {
        let ghost = marks.ghost;
        frame.on_map_of(camera, |frame| {
            origin_marks(frame, camera, colors, ucs, ghost.then_some(names));
        });
    }
    let angle = ucs.map(|u| u[2]);
    if marks.map {
        north_arrow(frame, size, colors, twist);
        // Pixels per metre: a geographic project's degree is metres on its ellipsoid (GIS-040).
        scale_bar(
            frame,
            camera.scale / marks.per_unit,
            Size::new(size.width, size.height - marks.lift),
            colors,
        );
        if let Some(a) = angle {
            ucs_icon(
                frame,
                ucs_origin(size, a - twist),
                colors,
                a - twist,
                names,
                false,
            );
        }
    } else {
        ucs_icon(
            frame,
            ucs_origin(size, angle.unwrap_or(0.0) - twist),
            colors,
            angle.unwrap_or(0.0) - twist,
            names,
            angle.is_none(),
        );
    }
}

/// The origin's mark: its ring's radius, and how far its short cross reaches when no ghost axes cross it, pixels.
const ORIGIN_RING: f32 = 3.5;
const ORIGIN_ARM: f32 = 8.0;
/// How far inside the view's edge an axis's name stands, pixels.
const NAME_INSET: f32 = 16.0;

/// Where `at` (the drawing's 0,0, or a user coordinate system's origin) stands on screen, when it is in the view and
/// clear of the corner icon (the icon says the axes' directions there; the mark would only be crowded under it).
pub fn origin_at(camera: &Camera, size: Size, at: kentos_render_wgpu::Vec2) -> Option<Point> {
    let [x, y] = camera.world_to_screen(at);
    let at = Point::new(x as f32, y as f32);
    let corner = ucs_at(size);
    let inside = (0.0..=size.width).contains(&at.x) && (0.0..=size.height).contains(&at.y);
    let clear = (at.x - corner.x).abs() > UCS_ARM + 12.0 || (corner.y - at.y) > UCS_ARM + 12.0;
    (x.is_finite() && y.is_finite() && inside && clear).then_some(at)
}

/// 0,0's mark and, with the ghost axes, their names (docs/adr/9396; UR-005 before it). The mark is a small ring in the
/// ink with a halo, “0,0” quiet beside it; without the ghost lines a short cross goes through the ring, so it still
/// reads as a crossing. Each axis's name stands just inside the view where its positive side leaves it.
fn origin_marks(
    frame: &mut impl crate::gpu_frame::Paint,
    camera: &Camera,
    colors: &Colors,
    ucs: Option<[f64; 3]>,
    names: Option<[&str; 2]>,
) {
    let size = frame.size();
    let [ox, oy, angle] = ucs.unwrap_or([0.0, 0.0, 0.0]);
    let at = kentos_render_wgpu::Vec2::new(ox, oy);
    if let Some(o) = origin_at(camera, size, at) {
        origin_mark(frame, o, colors, names.is_none());
    }
    let Some(names) = names else {
        return;
    };
    let (c, s) = (kentos_num::cos(angle), kentos_num::sin(angle));
    for (k, (name, (dx, dy))) in names.into_iter().zip([(c, s), (-s, c)]).enumerate() {
        if let Some(place) = name_place(camera, size, at, (dx, dy), k == 0) {
            haloed(
                frame,
                Mark {
                    text: name,
                    at: place,
                    size: 11.0,
                    font: typography::ui_strong(),
                    align: text::Alignment::Center,
                    color: Color {
                        a: 0.75,
                        ..colors.fg
                    },
                },
                colors.halo,
            );
        }
    }
}

/// Where an axis's name stands (its text's bottom middle): where the axis's positive side, from `at` along `dir` (a
/// unit vector on the ground), leaves the view less [`NAME_INSET`], beside the line: above the east axis, right of the
/// north axis as they run on an unturned screen. None when that side is not in the view.
pub fn name_place(
    camera: &Camera,
    size: Size,
    at: kentos_render_wgpu::Vec2,
    dir: (f64, f64),
    east: bool,
) -> Option<Point> {
    let [x0, y0] = camera.world_to_screen(at);
    // A step on the ground that is about a hundred pixels on screen gives the axis's way on screen.
    let step = 100.0 / camera.map_px();
    let [x1, y1] = camera.world_to_screen(kentos_render_wgpu::Vec2::new(
        at.x + dir.0 * step,
        at.y + dir.1 * step,
    ));
    let (dx, dy) = (x1 - x0, y1 - y0);
    let length = kentos_num::hypot(dx, dy);
    if !(length > 0.0 && x0.is_finite() && y0.is_finite()) {
        return None;
    }
    let d = (dx / length, dy / length);
    let inset = f64::from(NAME_INSET);
    let area = kentos_render_wgpu::Bounds {
        min_x: inset,
        min_y: inset,
        max_x: f64::from(size.width) - inset,
        max_y: f64::from(size.height) - inset,
    };
    let (t0, t1) = kentos_render_wgpu::axes::clip(&area, kentos_render_wgpu::Vec2::new(x0, y0), d)?;
    if t1 <= t0.max(0.0) {
        return None;
    }
    let (ex, ey) = (x0 + d.0 * t1, y0 + d.1 * t1);
    // Beside the line: the east axis's name on its left (above it running right), the north axis's on its right.
    let side = if east { (d.1, -d.0) } else { (-d.1, d.0) };
    let gap = 5.0;
    Some(Point::new(
        (ex + side.0 * gap) as f32,
        (ey + side.1 * gap + if east { 0.0 } else { 6.0 }) as f32,
    ))
}

/// The origin's ring with its halo, “0,0” beside it; a short cross through the ring when no axes cross it.
fn origin_mark(frame: &mut impl crate::gpu_frame::Paint, o: Point, colors: &Colors, cross: bool) {
    let halo = Stroke::default().with_color(colors.halo).with_width(3.0);
    let ink = Stroke::default().with_color(colors.fg).with_width(1.25);
    let ring = Path::circle(o, ORIGIN_RING);
    let arms = Path::new(|p| {
        p.move_to(Point::new(o.x - ORIGIN_ARM, o.y));
        p.line_to(Point::new(o.x - ORIGIN_RING, o.y));
        p.move_to(Point::new(o.x + ORIGIN_RING, o.y));
        p.line_to(Point::new(o.x + ORIGIN_ARM, o.y));
        p.move_to(Point::new(o.x, o.y - ORIGIN_ARM));
        p.line_to(Point::new(o.x, o.y - ORIGIN_RING));
        p.move_to(Point::new(o.x, o.y + ORIGIN_RING));
        p.line_to(Point::new(o.x, o.y + ORIGIN_ARM));
    });
    for stroke in [halo, ink] {
        frame.stroke(&ring, stroke);
        if cross {
            frame.stroke(&arms, stroke);
        }
    }
    haloed(
        frame,
        Mark {
            text: "0,0",
            at: Point::new(o.x + 7.0, o.y - 5.0),
            size: 10.5,
            font: typography::ui(),
            align: text::Alignment::Left,
            color: Color {
                a: 0.8,
                ..colors.fg
            },
        },
        colors.halo,
    );
}

/// Where the coordinate axes' icon stands: the bottom left of the drawing
/// area, wherever the origin is.
pub fn ucs_at(size: Size) -> Point {
    Point::new(UCS_MARGIN, size.height - UCS_MARGIN)
}

/// Where the icon turned by `angle` stands: the bottom left corner as [`ucs_at`] says, moved in as far as its turned
/// arms, arrows and names need to stay inside the drawing area (an arm turned toward the left or the bottom edge was
/// cut there).
pub fn ucs_origin(size: Size, angle: f64) -> Point {
    let (left, bottom) = ucs_reach(angle);
    let at = ucs_at(size);
    Point::new(
        at.x.max(UCS_PAD + left),
        at.y.min(size.height - UCS_PAD - bottom),
    )
}

/// How far the icon turned by `angle` reaches left of and below its origin, in pixels: its arms' tips with their
/// names and a name's half width round them.
fn ucs_reach(angle: f64) -> (f32, f32) {
    let (c, s) = (kentos_num::cos(angle) as f32, kentos_num::sin(angle) as f32);
    let turn = |dx: f32, dy: f32| (dx * c + dy * s, -dx * s + dy * c);
    // The ends: the origin, each tip with its arrow, each name with room for its letter round it.
    let mut points = vec![
        (0.0, 0.0),
        turn(UCS_ARM + 2.0, 0.0),
        turn(0.0, -UCS_ARM - 2.0),
    ];
    for (cx, cy) in [turn(UCS_ARM + 9.0, 4.0), turn(0.0, -UCS_ARM - 5.0)] {
        for (ox, oy) in [
            (-UCS_NAME, -UCS_NAME),
            (UCS_NAME, UCS_NAME),
            (-UCS_NAME, UCS_NAME),
            (UCS_NAME, -UCS_NAME),
        ] {
            points.push((cx + ox, cy + oy));
        }
    }
    let left = points.iter().map(|p| -p.0).fold(0.0f32, f32::max);
    let bottom = points.iter().map(|p| p.1).fold(0.0f32, f32::max);
    (left, bottom)
}

/// X to the right and Y up from a small square, each arm with its arrow and
/// name, in the drawing's ink; turned by `angle` (the UCS's, counter-clockwise
/// on the ground, so the screen's way round), the square only for the world's
/// axes (a UCS's icon has none).
fn ucs_icon(
    frame: &mut impl crate::gpu_frame::Paint,
    o: Point,
    colors: &Colors,
    angle: f64,
    names: [&str; 2],
    world: bool,
) {
    let ink = Stroke::default().with_color(colors.fg).with_width(1.5);
    // Screen y grows downward: a turn counter-clockwise on the ground is clockwise here.
    let (c, s) = (kentos_num::cos(angle) as f32, kentos_num::sin(angle) as f32);
    let turn = |dx: f32, dy: f32| Point::new(o.x + dx * c + dy * s, o.y - dx * s + dy * c);
    let x_tip = turn(UCS_ARM, 0.0);
    let y_tip = turn(0.0, -UCS_ARM);
    frame.stroke(&Path::line(o, x_tip), ink);
    frame.stroke(&Path::line(o, y_tip), ink);
    let head = |a: Point, b: Point, c: Point| {
        Path::new(|p| {
            p.move_to(a);
            p.line_to(b);
            p.line_to(c);
            p.close();
        })
    };
    frame.fill(
        &head(
            turn(UCS_ARM + 2.0, 0.0),
            turn(UCS_ARM - 6.0, -3.5),
            turn(UCS_ARM - 6.0, 3.5),
        ),
        colors.fg,
    );
    frame.fill(
        &head(
            turn(0.0, -UCS_ARM - 2.0),
            turn(-3.5, -UCS_ARM + 6.0),
            turn(3.5, -UCS_ARM + 6.0),
        ),
        colors.fg,
    );
    if world {
        frame.stroke(
            &Path::rectangle(Point::new(o.x - 3.0, o.y - 3.0), Size::new(6.0, 6.0)),
            Stroke::default().with_color(colors.fg).with_width(1.0),
        );
    }
    let (x_at, x_align) = if world {
        (turn(UCS_ARM + 6.0, 6.0), text::Alignment::Left)
    } else {
        (turn(UCS_ARM + 9.0, 4.0), text::Alignment::Center)
    };
    for (name, at, align) in [
        (names[0], x_at, x_align),
        (names[1], turn(0.0, -UCS_ARM - 5.0), text::Alignment::Center),
    ] {
        haloed(
            frame,
            Mark {
                text: name,
                at,
                size: 11.0,
                font: typography::ui_strong(),
                align,
                color: colors.fg,
            },
            colors.halo,
        );
    }
}

/// The scale bar's length in metres and what its right end says, for a view
/// of `scale` pixels a metre: 1, 2, 5 or 10 times the power of ten below
/// 120 px, the nearest to 120 px (the first among equals); “2 km”, “50 m”,
/// “5.0 cm”, and below a centimetre in millimetres and micrometres
/// (docs/adr/9327: the deepest zoom said “0.0010 cm”), “5.0 mm”, “10 µm”.
pub fn scale_length(scale: f64) -> (f64, String) {
    let raw = TARGET / scale;
    let p = kentos_num::pow(10f64, kentos_num::log10(raw).floor());
    let mut best = p;
    for m in [2.0, 5.0, 10.0] {
        let v = m * p;
        if (v * scale - TARGET).abs() < (best * scale - TARGET).abs() {
            best = v;
        }
    }
    // The series' steps, a power of ten times 1, 2 or 5, in the unit they read whole in; the float's last bits off.
    let at = |per_metre: f64| (best * per_metre * 1e6).round() / 1e6;
    let unit = if best >= 1000.0 {
        format!("{} km", at(1e-3))
    } else if best >= 1.0 {
        format!("{} m", at(1.0))
    } else if best >= 0.01 {
        format!("{} cm", two_digits(at(100.0)))
    } else if best >= 0.001 {
        format!("{} mm", two_digits(at(1000.0)))
    } else {
        format!("{} µm", two_digits(at(1e6)))
    };
    (best, unit)
}

/// Metres a drawing unit is along the screen's width at the view's middle (GIS-040): 1 but in a geographic project
/// drawn in its own degrees, where it is the geodesic along the middle latitude across the scale bar's reach, over the
/// degrees it spans (WGS 84 at 36° N: about 90.2 km a degree of longitude, at 60° N about 55.8 km).
pub fn metres_per_unit(settings: &kentos_commands::ProjectSettings, camera: &Camera) -> f64 {
    if camera.map.is_some() || !(camera.scale.is_finite() && camera.scale > 0.0) {
        return 1.0;
    }
    let Some(system) = kentos_interaction::ground::geographic_system(settings) else {
        return 1.0;
    };
    let half = TARGET / 2.0 / camera.scale;
    let c = camera.center;
    let ring = kentos_geometry_core::crs::measure::Ring {
        pts: Coords::plane(vec![
            kentos_geometry_core::Vec2::new(c.x - half, c.y),
            kentos_geometry_core::Vec2::new(c.x + half, c.y),
        ]),
        bulges: None,
    };
    match kentos_geometry_core::crs::ground::ground_measures(&system, &[ring], false, None) {
        Ok(m) if m.ellipsoid_length > 0.0 => m.ellipsoid_length / (2.0 * half),
        _ => 1.0,
    }
}

/// A number with two significant digits, as JavaScript's `toPrecision(2)`
/// writes one below 100: “50”, “5.0”, “0.50”.
fn two_digits(v: f64) -> String {
    if v == 0.0 || !v.is_finite() {
        return format!("{v:.1}");
    }
    let exponent = kentos_num::log10(v.abs()).floor() as i32;
    let decimals = (1 - exponent).max(0) as usize;
    format!("{v:.decimals$}")
}

fn north_arrow(frame: &mut impl crate::gpu_frame::Paint, size: Size, colors: &Colors, twist: f64) {
    if twist != 0.0 {
        // Turned about its middle as the view turns the north (clockwise on the screen).
        let middle = Vector::new(size.width - 30.0, 22.0 + 17.0);
        frame.with_save(|f| {
            f.translate(middle);
            f.rotate(twist as f32);
            f.translate(Vector::new(-middle.x, -middle.y));
            north_arrow(f, size, colors, 0.0);
        });
        return;
    }
    let (x, y) = (size.width - 30.0, 22.0);
    let filled = Path::new(|b| {
        b.move_to(Point::new(x, y + 6.0));
        b.line_to(Point::new(x + 6.0, y + 28.0));
        b.line_to(Point::new(x, y + 23.0));
        b.close();
    });
    frame.fill(&filled, colors.fg);
    let outlined = Path::new(|b| {
        b.move_to(Point::new(x, y + 6.0));
        b.line_to(Point::new(x - 6.0, y + 28.0));
        b.line_to(Point::new(x, y + 23.0));
        b.close();
    });
    frame.stroke(
        &outlined,
        Stroke::default().with_color(colors.fg).with_width(1.0),
    );
    haloed(
        frame,
        Mark {
            text: "K",
            at: Point::new(x, y + 3.0),
            size: 11.0,
            font: typography::ui_strong(),
            align: text::Alignment::Center,
            color: colors.fg,
        },
        colors.halo,
    );
}

fn scale_bar(frame: &mut impl crate::gpu_frame::Paint, scale: f64, size: Size, colors: &Colors) {
    if !(scale.is_finite() && scale > 0.0) {
        return;
    }
    let (length, unit) = scale_length(scale);
    let px = (length * scale) as f32;
    let (x0, y0) = (size.width - 20.0 - px, size.height - 22.0);
    for i in 0..4 {
        let color = if i % 2 == 1 { colors.halo } else { colors.fg };
        frame.fill_rectangle(
            Point::new(x0 + px / 4.0 * i as f32, y0),
            Size::new(px / 4.0, 4.0),
            color,
        );
    }
    frame.stroke(
        &Path::rectangle(Point::new(x0 + 0.5, y0 + 0.5), Size::new(px, 4.0)),
        Stroke::default().with_color(colors.fg).with_width(1.0),
    );
    for (label, x, align) in [
        ("0", x0, text::Alignment::Left),
        (unit.as_str(), x0 + px, text::Alignment::Right),
    ] {
        haloed(
            frame,
            Mark {
                text: label,
                at: Point::new(x, y0 - 3.0),
                size: 10.5,
                font: typography::ui(),
                align,
                color: colors.label,
            },
            colors.halo,
        );
    }
}

/// A mark's text: its bottom on `at`, aligned there as `align` says.
struct Mark<'t> {
    text: &'t str,
    at: Point,
    size: f32,
    font: Font,
    align: text::Alignment,
    color: Color,
}

/// The text over eight copies of it in the halo's colour.
fn haloed(frame: &mut impl crate::gpu_frame::Paint, mark: Mark<'_>, halo: Color) {
    let text = |position: Point, color: Color| Text {
        content: mark.text.to_owned(),
        position,
        max_width: f32::INFINITY,
        color,
        size: Pixels(mark.size),
        line_height: text::LineHeight::Relative(1.2),
        font: mark.font,
        align_x: mark.align,
        align_y: Vertical::Bottom,
        shaping: text::Shaping::Advanced,
    };
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::FRAC_PI_4;
        frame.fill_text(text(
            mark.at + Vector::new(a.cos() * HALO, a.sin() * HALO),
            halo,
        ));
    }
    frame.fill_text(text(mark.at, mark.color));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// UR-084: the icon turned to any angle (206.5651° among them) keeps both arms, arrows and names inside the
    /// drawing area; unturned it stands where it always did.
    #[test]
    fn a_turned_ucs_icon_stays_inside_the_drawing_area() {
        let size = Size::new(800.0, 600.0);
        assert_eq!(ucs_origin(size, 0.0), ucs_at(size));
        for deg in [
            0.0, 45.0, 90.0, 135.0, 180.0, 206.5651, 225.0, 270.0, 315.0, 359.0,
        ] {
            let a: f64 = f64::to_radians(deg);
            let o = ucs_origin(size, a);
            let (left, bottom) = ucs_reach(a);
            assert!(o.x - left >= UCS_PAD - 1e-3, "{deg}°: left {}", o.x - left);
            assert!(
                o.y + bottom <= size.height - UCS_PAD + 1e-3,
                "{deg}°: bottom {}",
                o.y + bottom
            );
            // The tips themselves, as the icon draws them.
            let (c, s) = (kentos_num::cos(a) as f32, kentos_num::sin(a) as f32);
            for (dx, dy) in [(UCS_ARM + 2.0, 0.0), (0.0, -UCS_ARM - 2.0)] {
                let (x, y) = (o.x + dx * c + dy * s, o.y - dx * s + dy * c);
                assert!(x >= 0.0 && y <= size.height, "{deg}°: tip at {x}, {y}");
            }
        }
    }

    #[test]
    fn the_scale_bar_takes_the_webs_length_and_words() {
        // 8 px a metre: 10 m is 80 px and 20 m 160 px, as near; the first stays.
        assert_eq!(scale_length(8.0), (10.0, "10 m".to_owned()));
        // 1 px a metre: 100 m is nearest 120 px.
        assert_eq!(scale_length(1.0), (100.0, "100 m".to_owned()));
        // 0.05 px a metre: 2 km is 100 px.
        assert_eq!(scale_length(0.05), (2000.0, "2 km".to_owned()));
        // 2000 px a metre: 5 cm is 100 px, written with two digits as the web's.
        let (length, unit) = scale_length(2000.0);
        assert!((length - 0.05).abs() < 1e-12, "{length}");
        assert_eq!(unit, "5.0 cm");
        // 400 px a metre: 20 cm is 80 px, 50 cm 200 px.
        assert_eq!(scale_length(400.0).1, "20 cm");
    }

    /// docs/adr/9327: below a centimetre the bar says millimetres, then micrometres, never “0.0010 cm”; at the camera's
    /// deepest zoom 10 µm.
    #[test]
    fn the_scale_bar_says_small_lengths_in_their_unit() {
        // 20 000 px a metre: 5 mm is 100 px.
        assert_eq!(scale_length(20_000.0).1, "5.0 mm");
        // 120 000 px a metre: 1 mm is 120 px.
        assert_eq!(scale_length(120_000.0).1, "1.0 mm");
        // 400 000 px a metre: 200 µm is 80 px, 500 µm 200 px.
        assert_eq!(scale_length(400_000.0).1, "200 µm");
        let (length, words) = scale_length(kentos_render_wgpu::camera::MAX_SCALE);
        assert!((length - 1e-5).abs() < 1e-15, "{length}");
        assert_eq!(words, "10 µm");
        // A kilometre's steps read whole too.
        assert_eq!(scale_length(0.024).1, "5 km");
    }

    /// The ghost axes' names (docs/adr/9396): each where its positive side leaves the view, just inside it and beside
    /// the line (the east axis's above it, the north axis's right of it); none when that side is out of the view.
    #[test]
    fn an_axis_s_name_stands_where_its_positive_side_leaves_the_view() {
        let size = Size::new(800.0, 600.0);
        let mut camera = Camera {
            center: kentos_render_wgpu::Vec2::new(0.0, 0.0),
            scale: 10.0,
            width: 800.0,
            height: 600.0,
            ..Camera::default()
        };
        let zero = kentos_render_wgpu::Vec2::new(0.0, 0.0);
        let east = name_place(&camera, size, zero, (1.0, 0.0), true).expect("the east axis's name");
        assert!(
            (east.x - (800.0 - NAME_INSET)).abs() < 0.5 && east.y < 300.0,
            "{east:?}"
        );
        let north =
            name_place(&camera, size, zero, (0.0, 1.0), false).expect("the north axis's name");
        assert!(
            north.x > 400.0 && (north.y - (NAME_INSET + 6.0)).abs() < 0.5,
            "{north:?}"
        );
        // 0,0 right of the view: the east axis's positive side never enters it; its north axis is out of it too.
        camera.center = kentos_render_wgpu::Vec2::new(-100.0, 0.0);
        assert_eq!(name_place(&camera, size, zero, (1.0, 0.0), true), None);
        assert_eq!(name_place(&camera, size, zero, (0.0, 1.0), false), None);
        // 0,0 left of the view: the east axis crosses it whole, its name at the right edge all the same.
        camera.center = kentos_render_wgpu::Vec2::new(100.0, 0.0);
        let east = name_place(&camera, size, zero, (1.0, 0.0), true).expect("crossing the view");
        assert!((east.x - (800.0 - NAME_INSET)).abs() < 0.5);
    }

    /// UR-005: 0,0 has its own mark where it is on screen, none when it is out of the view or under the corner
    /// icon; panned and zoomed, it follows the drawing, the icon stays.
    #[test]
    fn the_origins_mark_stands_on_zero_zero_and_only_there() {
        let size = Size::new(800.0, 600.0);
        let mut camera = Camera {
            center: kentos_render_wgpu::Vec2::new(0.0, 0.0),
            scale: 10.0,
            width: 800.0,
            height: 600.0,
            ..Camera::default()
        };
        let zero = kentos_render_wgpu::Vec2::new(0.0, 0.0);
        assert_eq!(
            origin_at(&camera, size, zero),
            Some(Point::new(400.0, 300.0))
        );
        // 30 m to the left and 20 m down: 0,0 is 300 px right and 200 px up of the middle.
        camera.center = kentos_render_wgpu::Vec2::new(-30.0, -20.0);
        assert_eq!(
            origin_at(&camera, size, zero),
            Some(Point::new(700.0, 100.0))
        );
        // Negative coordinates on screen only: 0,0 is out of the view.
        camera.center = kentos_render_wgpu::Vec2::new(-100.0, -100.0);
        assert_eq!(origin_at(&camera, size, zero), None);
        // A projected drawing's coordinates, far from 0,0: no mark.
        camera.center = kentos_render_wgpu::Vec2::new(486_512.0, 4_420_118.0);
        assert_eq!(origin_at(&camera, size, zero), None);
        // Under the corner icon (30 px from the left and bottom edges): left to the icon.
        camera.center = kentos_render_wgpu::Vec2::new(37.0, 27.0);
        let corner = ucs_at(size);
        let [x, y] = camera.world_to_screen(kentos_render_wgpu::Vec2::new(0.0, 0.0));
        assert!((x as f32 - corner.x).abs() < 1.0 && (y as f32 - corner.y).abs() < 1.0);
        assert_eq!(origin_at(&camera, size, zero), None);
    }

    /// UR-005's pictures (`.run/gui-evidence/kullanim-UR-005/`): a local CAD drawing, a line from 0,0 to 10,0 and
    /// a rectangle in the negative quarter, Tümünü göster, in both themes:
    ///
    /// ```text
    /// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib map_marks::tests::origin_screens -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn origin_screens() {
        use crate::app::{App, Message};
        use crate::tools_scenes::{E, N, Objects, open};
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-UR-005");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
            let (mut app, _) = App::boot(None);
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let mut o = Objects::new();
            o.line("cizim", [-E, -N], [10.0 - E, -N]);
            o.path(
                "parsel",
                &[
                    [-8.0 - E, -6.0 - N],
                    [-2.0 - E, -6.0 - N],
                    [-2.0 - E, -2.0 - N],
                    [-8.0 - E, -2.0 - N],
                ],
                true,
            );
            open(&mut app, o);
            crate::files_testing::make_cad(&mut app);
            let doc = app.document.as_mut().expect("a drawing");
            let mut settings = doc.settings().clone();
            settings.srid = 0;
            settings.second_srid = None;
            doc.model.set_settings(settings);
            let _ = app.update(Message::Run("view.zoomExtents"));
            let size = Size::new(1280.0, 800.0);
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(size).expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("orijin-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
            // The same drawing as a Harita project (docs/adr/9397): the surveyor's axes, Y right and X up, in a CAD
            // scene; the status bar reads Y first.
            let doc = app.document.as_mut().expect("a drawing");
            let mut settings = doc.settings().clone();
            settings.cad_work = Some(kentos_commands::CadWork::Map);
            doc.model.set_settings(settings);
            snapshot.input(
                &mut app,
                App::view,
                &mut update,
                kentos_ui::snapshot::Input::Move(iced::Point::new(700.0, 300.0)),
            );
            snapshot.settle(&mut app, App::view, &mut update);
            let harita = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../.run/gui-evidence/kullanim-9397");
            std::fs::create_dir_all(&harita).expect("a folder");
            let file = harita.join(format!("harita-eksenler-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
        }
    }

    #[test]
    fn two_digits_are_javascripts_to_precision() {
        assert_eq!(two_digits(50.0), "50");
        assert_eq!(two_digits(5.0), "5.0");
        assert_eq!(two_digits(0.5), "0.50");
    }
}

#[cfg(test)]
mod ucs_screens {
    /// UR-084's pictures: a CAD drawing with its UCS turned 206.5651°, the icon whole at the bottom left,
    /// `.run/gui-evidence/kullanim-084/`.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        crate::files_testing::usage_shots("084", "ucs-206", || {
            let mut app = crate::files_testing::app_with_drawing();
            crate::files_testing::make_cad(&mut app);
            let doc = &mut app.document.as_mut().expect("a drawing").model;
            let mut settings = doc.settings().clone();
            settings.ucs = Some(
                serde_json::from_value(serde_json::json!({
                    "origin": {"x": 16.512, "y": 28.194},
                    "angle": 206.5651_f64.to_radians()
                }))
                .expect("a UCS"),
            );
            doc.set_settings(settings);
            app
        });
    }

    /// GIS-040 (docs/adr/1097): in a geographic project a drawing unit is a degree, so the scale bar takes the metres a
    /// degree of longitude is at the view's middle latitude: across the bar's reach (0.12° at 1 000 px a degree) about
    /// 90 163.682 m at 36° N and 55 799.994 m at 60° N (pyproj's Geod, WGS 84: 90163.68212811717 and
    /// 55799.99392349242); 1 in a projected project.
    #[test]
    fn a_geographic_view_s_scale_bar_is_in_metres() {
        let settings = |srid: u32| -> kentos_commands::ProjectSettings {
            serde_json::from_value(
                serde_json::json!({ "srid": srid, "lengthDecimals": 3, "areaDecimals": 2,
                "areaUnit": "m2", "angleUnit": "deg", "plotScale": 1000 }),
            )
            .expect("settings")
        };
        let at = |lat: f64| kentos_render_wgpu::Camera {
            center: kentos_render_wgpu::Vec2::new(32.0, lat),
            scale: 1000.0,
            width: 800.0,
            height: 600.0,
            ..kentos_render_wgpu::Camera::default()
        };
        for (lat, want) in [(36.0, 90163.68212811717), (60.0, 55799.99392349242)] {
            let got = super::metres_per_unit(&settings(4326), &at(lat));
            assert!((got - want).abs() < 1e-3, "{lat}: {got}");
        }
        assert_eq!(super::metres_per_unit(&settings(5256), &at(36.0)), 1.0);
        // At 1 000 px a degree, 120 px are about 10.8 km: the bar is 10 km, not 5 cm.
        let (length, words) =
            super::scale_length(1000.0 / super::metres_per_unit(&settings(4326), &at(36.0)));
        assert_eq!((length, words.as_str()), (10000.0, "10 km"));
    }
}

/// GIS-040: a geographic project's view, its scale bar in kilometres; picture `gis-040-olcek-cubugu`.
#[cfg(test)]
#[test]
fn a_geographic_project_s_scale_bar_on_the_screen() {
    use crate::app::{App, Message};
    let mut drawing: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../fixtures/interaction/v1/empty.kcad"
    ))
    .expect("the drawing");
    drawing["settings"]["srid"] = serde_json::json!(4326);
    drawing["settings"]["workspace"] = serde_json::json!("gis");
    let pts: Vec<serde_json::Value> = [(32.0, 36.0), (32.2, 36.0), (32.2, 36.2), (32.0, 36.2)]
        .iter()
        .map(|(x, y)| serde_json::json!({"x": x, "y": y}))
        .collect();
    let layer = drawing["activeLayer"].clone();
    drawing["entities"] = serde_json::json!([{ "kind": "polygon", "id": 1, "layerId": layer, "attrs": {}, "pts": pts }]);
    let snapshot =
        kentos_commands::DocumentSnapshotV1::from_json(&drawing.to_string()).expect("reads");
    let doc = crate::document::Document::new(snapshot, None).expect("opens");
    let (mut app, _) = App::boot(None);
    let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
    let _ = app.update(Message::QuickAccess("view.zoomExtents".into(), true));
    let per = metres_per_unit(
        app.document.as_ref().expect("open").model.settings(),
        &app.viewport.camera,
    );
    assert!(per > 80_000.0, "{per}");
    // The status bar's 1:N is of metres too, and 1:100 000 chosen gives it back (the camera's deepest zoom, 10⁴
    // pixels a unit, is about 1:42 000 in degrees).
    assert!(app.view_scale() > 10_000.0, "{}", app.view_scale());
    let _ = app.update(Message::ScreenScale(crate::screen_scale::Event::Choose(
        100_000.0,
    )));
    assert!(
        (app.view_scale() - 100_000.0).abs() < 100.0,
        "{}",
        app.view_scale()
    );
    let mut shot = crate::files_testing::pictured(iced::Size::new(1440., 900.));
    shot.settle(&mut app, App::view, &mut |app: &mut App, m| {
        drop(app.update(m))
    });
    crate::files_testing::evidence(&mut shot, &app, "cbs-kullanim", "gis-040-olcek-cubugu");
}
