//! A path with its vertices' elevations, its length in space, and the ways an edit's rules carry a value
//! along a source ([`Carry`]). The operations give the Zs of the vertices they keep and make themselves
//! (docs/adr/9407 §3); nothing carries a Z by place.

use crate::api::Op;
use crate::geom::bulge::bulge_arc;
use crate::op;
use crate::vec2::Vec2;
use kentos_num::{hypot, hypot3};

/// How near a vertex must be to lie on a source vertex or edge (m).
pub const ON: f64 = kentos_num::tol::TOUCH.metres();

/// A path of an object before the edit, with each vertex's Z: a line (two vertices), a polyline, a polygon's outer ring or one of its holes.
#[derive(Clone, Debug, PartialEq)]
pub struct Elevated {
    pub pts: Vec<Vec2>,
    pub bulges: Option<Vec<f64>>,
    pub closed: bool,
    pub zs: Vec<Option<f64>>,
}

crate::json_struct!(Elevated {
    pts,
    bulges,
    closed,
    zs
});

/// How an edit's result follows its sources: along them, or beside them (Ötele, the closest point).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Carry {
    Along,
    Offset,
}

/// A path's length in space (docs/adr/0142, 9407 §7 and decision 34), edge by edge: a straight edge's is its length
/// in space, `√(Δx² + Δy² + Δz²)` rounded once ([`hypot3`]); an arc's its length in plan along the curve with the
/// rise between its ends, `√(plan² + rise²)`. `None` unless every vertex has a Z. The plan length stays the measure of
/// record (areas, perimeters, dimensions); this one is shown beside it.
pub fn length_3d(
    pts: &[Vec2],
    bulges: Option<&[f64]>,
    closed: bool,
    zs: &[Option<f64>],
) -> Option<f64> {
    if pts.len() < 2 || zs.len() != pts.len() {
        return None;
    }
    let n = pts.len();
    let count = if closed { n } else { n - 1 };
    let mut sum = 0.0;
    for i in 0..count {
        let j = (i + 1) % n;
        let (a, b) = (pts[i], pts[j]);
        let rise = zs[j]? - zs[i]?;
        sum += match bulges
            .and_then(|v| v.get(i))
            .and_then(|&v| bulge_arc(a, b, v))
        {
            Some(arc) => hypot(arc.r * arc.sweep.abs(), rise),
            // Not the plane's length first and the rise after: that rounds twice.
            None => hypot3(b.x - a.x, b.y - a.y, rise),
        };
    }
    Some(sum)
}

pub(crate) static OPS: &[Op] = &[op!(
    "length3d",
    |pts: Vec<Vec2>, bulges: Option<Vec<f64>>, closed: bool, zs: Vec<Option<f64>>| {
        length_3d(&pts, bulges.as_deref(), closed, &zs)
    }
)];

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn the_length_in_space_adds_the_rise_to_each_edge() {
        // 30 m in plan rising 40 m is 50 m; then 10 m level: 60 m in all.
        let pts = [v(0.0, 0.0), v(30.0, 0.0), v(40.0, 0.0)];
        let zs = [Some(0.0), Some(40.0), Some(40.0)];
        assert_eq!(length_3d(&pts, None, false, &zs), Some(60.0));
        // Closed: the closing edge counts, 40 m level back.
        assert_eq!(
            length_3d(&pts, None, true, &zs),
            Some(60.0 + hypot(40.0, 40.0))
        );
        // A vertex without a Z: no length in space.
        assert_eq!(
            length_3d(&pts, None, false, &[Some(0.0), None, Some(1.0)]),
            None
        );
        // A half circle of 10 m chord is 5π long in plan; rising 5π it is 5π√2.
        let arc = length_3d(
            &[v(0.0, 0.0), v(10.0, 0.0)],
            Some(&[1.0, 0.0]),
            false,
            &[Some(0.0), Some(5.0 * kentos_num::PI)],
        )
        .unwrap();
        assert!(
            (arc - 5.0 * kentos_num::PI * std::f64::consts::SQRT_2).abs() < 1e-9,
            "{arc}"
        );
    }

    /// A straight edge's length in space is rounded once, by hand (docs/adr/9407 decision 34): the double nearest to
    /// the exact root.
    #[test]
    fn a_straight_edge_in_space_is_rounded_once() {
        let edge = |a: Vec2, b: Vec2, za: f64, zb: f64| {
            length_3d(&[a, b], None, false, &[Some(za), Some(zb)]).unwrap()
        };
        // (0,0,10)–(10,0,20): √200.
        assert_eq!(
            edge(v(0.0, 0.0), v(10.0, 0.0), 10.0, 20.0),
            14.142_135_623_730_951
        );
        // (0,0,0)–(1,1,1): √3 is 1.7320508075688772; √2 first and the rise after give 1.7320508075688774.
        assert_eq!(
            edge(v(0.0, 0.0), v(1.0, 1.0), 0.0, 1.0),
            1.732_050_807_568_877_2
        );
        // (0,0,0)–(3,4,12): 13, a whole box.
        assert_eq!(edge(v(0.0, 0.0), v(3.0, 4.0), 0.0, 12.0), 13.0);
        // At map size the differences are taken first, as the user's coordinates give them.
        assert_eq!(
            edge(
                v(487_000.0, 4_420_000.0),
                v(487_001.0, 4_420_001.0),
                1043.25,
                1044.25
            ),
            1.732_050_807_568_877_2
        );
    }
}
