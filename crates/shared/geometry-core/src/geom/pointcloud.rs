//! The plan of a point cloud an older file holds: KentOS keeps the object and draws its plan, the rectangle of its
//! bounds, not its points. It is picked by its edge, snapped at its corners and edges' middles, never moved.

use crate::entity::Shape;
use crate::vec2::Vec2;

/// A cloud's bounds (`[x₁, y₁, z₁, x₂, y₂, z₂]`); none for any other shape or bounds not finite.
pub fn bounds(shape: &Shape) -> Option<[f64; 6]> {
    match shape {
        Shape::PointCloud { bounds, .. } if bounds.iter().all(|v| v.is_finite()) => Some(*bounds),
        _ => None,
    }
}

/// The plan's corners, counter-clockwise from the lower left.
pub fn corners(shape: &Shape) -> Option<[Vec2; 4]> {
    let [x1, y1, _, x2, y2, _] = bounds(shape)?;
    Some([
        Vec2::new(x1, y1),
        Vec2::new(x2, y1),
        Vec2::new(x2, y2),
        Vec2::new(x1, y2),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clouds_plan() {
        let s = Shape::PointCloud {
            bounds: [1.0, 2.0, 3.0, 4.0, 6.0, 8.0],
            count: 5.0,
            sources: crate::api::json::Json::Null,
            srid: 0.0,
            style: crate::api::json::Json::Null,
            opacity: None,
        };
        let c = corners(&s).unwrap();
        assert_eq!(c[0], Vec2::new(1.0, 2.0));
        assert_eq!(c[2], Vec2::new(4.0, 6.0));
    }
}
