//! The drawing's marker shapes against the shader's list of shapes (`SHAPE_IDS`): every one has an outline and
//! polylines (docs/adr/0252).

use kentos_style_library::shapes::{shape_outline, shape_path};

#[test]
fn every_shape_has_polylines_for_a_pdf() {
    for s in crate::batches::SHAPE_IDS {
        let parts = shape_outline(s, 5.0, 5.0, [0.0, 12.0, std::f64::consts::PI, 0.2]);
        assert!(!parts.is_empty(), "{s}");
    }
    // A circle: one closed ring of 64 chords (four quarter turns of 16), on its radius.
    let circle = shape_outline("circle", 5.0, 5.0, [0.0; 4]);
    assert_eq!(circle.len(), 1);
    assert!(
        circle[0].1 && circle[0].0.len() == 64,
        "{}",
        circle[0].0.len()
    );
    assert!(
        circle[0]
            .0
            .iter()
            .all(|p| ((p[0] * p[0] + p[1] * p[1]).sqrt() - 5.0).abs() < 0.01)
    );
    // A cross: two open lines.
    let cross = shape_outline("cross", 5.0, 5.0, [0.0; 4]);
    assert_eq!(
        cross.iter().map(|p| (p.0.len(), p.1)).collect::<Vec<_>>(),
        [(2, false), (2, false)]
    );
    // A triangle points up (y up), closed.
    let t = shape_outline("triangle", 5.0, 5.0, [0.0; 4]);
    assert!(t[0].1 && t[0].0.len() == 3 && t[0].0[0][1] > 0.0);
}

#[test]
fn every_shape_has_an_outline() {
    for s in crate::batches::SHAPE_IDS {
        assert!(
            shape_path(s, 5.0, 5.0, [0.0, 12.0, std::f32::consts::PI, 0.2]).is_some(),
            "{s}"
        );
    }
}
