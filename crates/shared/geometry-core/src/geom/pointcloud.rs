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

    /// Kind 21 and a raster's address (docs/adr/0207 §1, §3): packed as the web
    /// packs them and read back as they were.
    #[test]
    fn a_cloud_and_a_rasters_address_are_packed_and_read_back() {
        use crate::api::json::Json;
        use crate::store::{Packer, Store};
        let cloud = Shape::PointCloud {
            bounds: [0.0, 0.0, -0.5, 2.0, 2.0, 1.0],
            count: 15.0,
            sources: Json::parse(
                r#"[{"url":"https://ornek.test/a.copc.laz","format":"copc","count":10,"bounds":[0,0,0,1,1,1]}]"#,
            )
            .unwrap(),
            srid: 5254.0,
            style: Json::parse(r#"{"render":"classification","hidden":[7],"size":2}"#).unwrap(),
            opacity: Some(0.8),
        };
        let raster = Shape::Raster {
            affine: [0.5, 0.0, 0.0, -0.5, 486_500.0, 4_420_300.0],
            width: 400.0,
            height: 300.0,
            bands: 1.0,
            sample: "f32".into(),
            asset: None,
            file: None,
            url: Some("https://ornek.test/dem.tif".into()),
            srid: 5254.0,
            style: Box::new(Json::parse(r#"{"render":"ramp","bands":[1]}"#).unwrap()),
            opacity: None,
            dataset: None,
            tiles: None,
        };
        let mut out = Packer::default();
        out.object(1.0, "a", false, &cloud);
        assert_eq!(out.nums[3], 21.0);
        out.object(2.0, "a", false, &raster);
        let mut back = Store::new();
        back.put_packed(&out.nums, &out.strings).expect("reads");
        assert_eq!(back.get(1.0).map(|it| &it.shape), Some(&cloud));
        assert_eq!(back.get(2.0).map(|it| &it.shape), Some(&raster));
        // An unassigned kind. 35 is now the architectural Tag, so it no
        // longer exercises the unknown-kind boundary.
        let mut bad = Packer::default();
        bad.object(3.0, "a", false, &cloud);
        bad.nums[3] = 65535.0;
        assert!(
            Store::new()
                .put_packed(&bad.nums, &bad.strings)
                .is_err_and(|e| e.contains("bilinmeyen bir nesne türü (65535)"))
        );
    }
}
