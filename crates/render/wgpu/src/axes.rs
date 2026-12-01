//! The coordinate axes as ghost lines through the origin (docs/adr/9396): each axis whole on its positive side and
//! dotted on its negative side, so the line itself says which way it counts up; clipped to a box around the view and
//! built again, as the grid is, when the view leaves the box or the zoom leaves its band.

use kentos_geometry_core::Vec2;
use kentos_geometry_core::geometry::Bounds;

use crate::color::Rgba8;
use crate::scene::{ScenePart, build_lines};

/// The dots' period on screen, pixels, at the bottom of a zoom band. A band is [`BAND`] times the scale of the one
/// below: built once a band, the period on screen stays between this and [`BAND`] times it.
pub const DOT_PX: f64 = 6.0;
const BAND: f64 = 1.25;
/// A dot's length, as a share of its period: about two pixels.
const DOT_SHARE: f64 = 0.34;
/// More dots than this on an axis are not drawn: a box far wider than the numbers' precision at the view's zoom.
const MOST_DOTS: f64 = 20_000.0;

/// The zoom band of `scale` (pixels per unit) and the dots' period there, in units; none for a scale that is not a
/// positive number.
pub fn dot_band(scale: f64) -> Option<(i32, f64)> {
    if !(scale > 0.0 && scale.is_finite()) {
        return None;
    }
    let band = (scale.ln() / BAND.ln()).floor();
    Some((band as i32, DOT_PX / BAND.powf(band)))
}

/// The axes through `at` turned by `angle` (a user coordinate system's origin and its x axis's angle from east,
/// radians; the world's 0,0 and 0 without one) across `area`: the east axis in `colors[0]`, the north axis in
/// `colors[1]`, their negative sides dotted every `dot` units. The dots are counted from the origin, so they stand still
/// while the box moves. Nothing when a number is not finite.
pub fn build_axes(
    area: &Bounds,
    origin: Vec2,
    at: Vec2,
    angle: f64,
    dot: f64,
    colors: [Rgba8; 2],
) -> ScenePart {
    let finite = [
        area.min_x, area.min_y, area.max_x, area.max_y, at.x, at.y, angle, dot,
    ]
    .iter()
    .all(|v| v.is_finite());
    if !finite || dot <= 0.0 {
        return build_lines(origin, &[]);
    }
    let (c, s) = (angle.cos(), angle.sin());
    let east = axis(area, at, (c, s), dot);
    let north = axis(area, at, (-s, c), dot);
    build_lines(origin, &[(&east, colors[0]), (&north, colors[1])])
}

/// One axis's lines across `area`: its positive side whole, its negative side in dots.
fn axis(area: &Bounds, at: Vec2, dir: (f64, f64), dot: f64) -> Vec<[Vec2; 2]> {
    let Some((t0, t1)) = clip(area, at, dir) else {
        return Vec::new();
    };
    let point = |t: f64| Vec2::new(at.x + t * dir.0, at.y + t * dir.1);
    let mut lines = Vec::new();
    if t1 > 0.0 {
        lines.push([point(t0.max(0.0)), point(t1)]);
    }
    if t0 < 0.0 {
        // The k-th dot stands k periods from the origin; the first one period off it, clear of the origin's mark.
        let near = (-t1.min(0.0) / dot).ceil().max(1.0);
        let far = (-t0 / dot).floor();
        if far - near <= MOST_DOTS {
            let half = dot * DOT_SHARE / 2.0;
            let mut k = near;
            while k <= far {
                let t = -k * dot;
                lines.push([point(t + half), point(t - half)]);
                k += 1.0;
            }
        }
    }
    lines
}

/// Where the line through `at` along `dir` (a unit vector) runs inside `area`: the range of its parameter, none when
/// it misses the box.
pub fn clip(area: &Bounds, at: Vec2, dir: (f64, f64)) -> Option<(f64, f64)> {
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    for (p, d, lo, hi) in [
        (at.x, dir.0, area.min_x, area.max_x),
        (at.y, dir.1, area.min_y, area.max_y),
    ] {
        if d.abs() < 1e-12 {
            if p < lo || p > hi {
                return None;
            }
        } else {
            let (a, b) = ((lo - p) / d, (hi - p) / d);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    (t0 < t1).then_some((t0, t1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Bounds {
        Bounds {
            min_x,
            min_y,
            max_x,
            max_y,
        }
    }

    #[test]
    fn the_dots_period_on_screen_stays_within_its_band() {
        for scale in [0.001, 0.37, 1.0, 2.5, 13.0, 640.0, 1.0e6] {
            let (_, dot) = dot_band(scale).expect("a band");
            let on_screen = dot * scale;
            assert!(
                (DOT_PX..DOT_PX * BAND + 1e-9).contains(&on_screen),
                "{scale}: {on_screen}"
            );
        }
        assert_eq!(dot_band(0.0), None);
        assert_eq!(dot_band(f64::NAN), None);
    }

    #[test]
    fn an_axis_is_whole_ahead_of_the_origin_and_dotted_behind_it() {
        let area = bounds(-10.0, -5.0, 20.0, 5.0);
        let lines = axis(&area, Vec2::new(0.0, 0.0), (1.0, 0.0), 2.0);
        // The positive side: one line from the origin to the box's edge.
        assert_eq!(lines[0], [Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0)]);
        // The negative side: a dot every 2 units from -2 to -10, each 0.68 long round its place.
        let dots = &lines[1..];
        assert_eq!(dots.len(), 5);
        for (k, [a, b]) in dots.iter().enumerate() {
            let at = -2.0 * (k as f64 + 1.0);
            assert!(
                (a.x + b.x - 2.0 * at).abs() < 1e-12 && ((a.x - b.x).abs() - 0.68).abs() < 1e-12
            );
            assert_eq!((a.y, b.y), (0.0, 0.0));
        }
    }

    #[test]
    fn the_dots_stand_still_as_the_box_moves() {
        let at = Vec2::new(0.0, 0.0);
        let dots = |min_x: f64| {
            axis(&bounds(min_x, -1.0, -1.0, 1.0), at, (1.0, 0.0), 2.0)
                .iter()
                .map(|[a, b]| (a.x + b.x) / 2.0)
                .collect::<Vec<_>>()
        };
        // Wholly behind the origin: only dots, on the same multiples of the period whatever the box.
        assert_eq!(dots(-9.0), [-2.0, -4.0, -6.0, -8.0]);
        assert_eq!(dots(-7.3), [-2.0, -4.0, -6.0]);
    }

    #[test]
    fn a_box_the_axis_misses_has_none_of_it() {
        let area = bounds(5.0, 5.0, 9.0, 9.0);
        assert!(axis(&area, Vec2::new(0.0, 0.0), (1.0, 0.0), 1.0).is_empty());
        assert!(axis(&area, Vec2::new(0.0, 0.0), (0.0, 1.0), 1.0).is_empty());
        assert_eq!(clip(&area, Vec2::new(0.0, 0.0), (1.0, 0.0)), None);
    }

    #[test]
    fn a_turned_frame_turns_its_axes() {
        // A frame turned a quarter: its east axis runs north, its north axis west.
        let area = bounds(-4.0, -4.0, 4.0, 4.0);
        let quarter = std::f64::consts::FRAC_PI_2;
        let part = build_axes(
            &area,
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 0.0),
            quarter,
            1.0,
            [Rgba8::rgb(255, 0, 0), Rgba8::rgb(0, 255, 0)],
        );
        assert!(!part.segments.is_empty());
        let (c, s) = (quarter.cos(), quarter.sin());
        let east = axis(&area, Vec2::new(0.0, 0.0), (c, s), 1.0);
        assert!(east[0][1].x.abs() < 1e-12 && (east[0][1].y - 4.0).abs() < 1e-12);
        let north = axis(&area, Vec2::new(0.0, 0.0), (-s, c), 1.0);
        assert!((north[0][1].x + 4.0).abs() < 1e-12 && north[0][1].y.abs() < 1e-12);
    }

    #[test]
    fn numbers_that_are_not_finite_draw_nothing() {
        let area = bounds(-1.0, -1.0, 1.0, 1.0);
        let colors = [Rgba8::rgb(0, 0, 0), Rgba8::rgb(0, 0, 0)];
        let at = Vec2::new(0.0, 0.0);
        assert!(
            build_axes(&area, at, at, f64::NAN, 1.0, colors)
                .segments
                .is_empty()
        );
        assert!(
            build_axes(&area, at, at, 0.0, 0.0, colors)
                .segments
                .is_empty()
        );
        assert!(
            build_axes(&area, at, Vec2::new(f64::INFINITY, 0.0), 0.0, 1.0, colors)
                .segments
                .is_empty()
        );
    }
}
