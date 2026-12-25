//! The frame of a raster an older file holds: KentOS keeps the object and draws its frame, not its pixels. The frame is
//! the parallelogram its affine gives them: column i and row j (pixel corners, 0, 0 the upper left) lie at
//! x = x₀ + a·i + b·j, y = y₀ + c·i + d·j (origin first). It is picked by its edge, snapped at its corners and edges'
//! middles, moved, turned, scaled and mirrored by composing the affine.

use crate::entity::Shape;
use crate::geom::affine::{self, Affine};
use crate::vec2::Vec2;

/// A raster's affine and size; none for any other shape.
pub fn of(shape: &Shape) -> Option<([f64; 6], f64, f64)> {
    match shape {
        Shape::Raster {
            affine,
            width,
            height,
            ..
        } => Some((*affine, *width, *height)),
        _ => None,
    }
}

/// Where pixel corner (i, j) lies.
pub fn at([x0, a, b, y0, c, d]: [f64; 6], i: f64, j: f64) -> Vec2 {
    Vec2::new(x0 + a * i + b * j, y0 + c * i + d * j)
}

/// The frame's corners counter-clockwise from the lower left of a north-up
/// raster: pixel corners (0, h), (w, h), (w, 0), (0, 0), reversed when the
/// affine turns the frame over (a mirrored raster).
pub fn corners(shape: &Shape) -> Option<[Vec2; 4]> {
    let (affine, w, h) = of(shape)?;
    let mut out = [
        at(affine, 0.0, h),
        at(affine, w, h),
        at(affine, w, 0.0),
        at(affine, 0.0, 0.0),
    ];
    let [_, a, b, _, c, d] = affine;
    // The rows go down: a north-up raster's a·d − b·c is negative, and its frame turns counter-clockwise.
    if a * d - b * c > 0.0 {
        out.reverse();
    }
    Some(out)
}

/// The affine after `t` moves the drawing: x' = t(x) for every pixel's corner. In the drawing's order the raster's map
/// is composed with `t` (its origin moved, its columns' and rows' steps turned), then written back in the raster's.
pub fn transformed(g: [f64; 6], t: &Affine) -> [f64; 6] {
    affine::to_raster(&affine::compose(t, &affine::from_raster(g)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn north_up() -> Shape {
        Shape::Raster {
            affine: [100.0, 0.5, 0.0, 200.0, 0.0, -0.5],
            width: 40.0,
            height: 20.0,
            bands: 3.0,
            sample: "u8".into(),
            asset: None,
            file: Some("a.tif".into()),
            url: None,
            srid: 5256.0,
            style: Box::new(crate::api::json::Json::Null),
            opacity: None,
            dataset: None,
            tiles: None,
        }
    }

    #[test]
    fn a_north_up_frame_turns_counter_clockwise() {
        let c = corners(&north_up()).expect("a frame");
        assert_eq!(
            c,
            [
                Vec2::new(100.0, 190.0),
                Vec2::new(120.0, 190.0),
                Vec2::new(120.0, 200.0),
                Vec2::new(100.0, 200.0)
            ]
        );
        let area: f64 = (0..4)
            .map(|k| c[k].x * c[(k + 1) % 4].y - c[(k + 1) % 4].x * c[k].y)
            .sum();
        assert!(area > 0.0);
    }

    #[test]
    fn a_move_and_a_turn_compose_with_the_affine() {
        let a = [100.0, 0.5, 0.0, 200.0, 0.0, -0.5];
        let moved = transformed(a, &affine::translation(10.0, -5.0));
        assert_eq!(moved, [110.0, 0.5, 0.0, 195.0, 0.0, -0.5]);
        let turned = transformed(
            a,
            &affine::rotation(std::f64::consts::FRAC_PI_2, Vec2::new(100.0, 200.0)),
        );
        let p = at(turned, 2.0, 0.0);
        assert!(
            (p.x - 100.0).abs() < 1e-12 && (p.y - 201.0).abs() < 1e-12,
            "{p:?}"
        );
    }
}
