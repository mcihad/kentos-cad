//! A curve's Zs carried exactly (docs/adr/9407 decision 24, ADR 9403 §7). A NURBS curve whose control points are at one
//! Z is at that Z everywhere, bit for bit: its places, its cut pieces' control points and a bounded copy's vertices. A
//! cut keeps the Zs of the control points it leaves as they were, bit for bit. The rounding of the weights' sums must
//! not show in a Z's last digit.

use super::curve_z::{at, cubic, nurbs};
use kentos_geometry_core::coords::Coords;
use kentos_geometry_core::entity::{Entity, Shape};
use kentos_geometry_core::geom::nurbs::{of, outline_z};
use kentos_geometry_core::ops::curve_cuts::Cut;
use kentos_geometry_core::ops::nurbs_cuts::break_at;
use kentos_geometry_core::ops::offset_bounded::offset;

/// A Z with a decimal fraction no binary one is: a rounding shows in its last bit.
const ONE_Z: f64 = 1043.37;

/// The rational cubic (weights 1, 2, 0,5, 1, 1,5) with its control points' Zs, as a file gives them: a Z per point.
fn cubic_at(zs: [f64; 5]) -> Shape {
    let (ctrl, knots, weights) = cubic();
    nurbs(
        Coords::each(ctrl, zs.to_vec()).unwrap(),
        knots,
        weights,
        false,
    )
}

fn zs(c: &Coords) -> Vec<Option<f64>> {
    c.with_z().map(|(_, z)| z).collect()
}

fn ctrl(s: &Shape) -> &Coords {
    match s {
        Shape::Nurbs { ctrl, .. } => ctrl,
        other => panic!("{other:?}"),
    }
}

/// Kır's two pieces at `u`.
fn cut(shape: &Shape, u: f64) -> Vec<Shape> {
    let p = of(shape).unwrap().point(u);
    let Cut::Pieces(pieces) = break_at(&Entity::new(shape.clone()), p, p) else {
        panic!("no pieces at {u}");
    };
    pieces.into_iter().map(|e| e.shape).collect()
}

#[test]
fn a_curve_at_one_z_is_at_it_everywhere_exactly() {
    let whole = cubic_at([ONE_Z; 5]);
    let c = of(&whole).unwrap();
    let own = vec![Some(ONE_Z); 5];
    for k in 0..=1000 {
        let u = f64::from(k) / 1000.0;
        assert_eq!(c.point_z(u, &own).1, Some(ONE_Z), "{u}");
    }
    let outline = outline_z(&whole);
    assert!(outline.len() > 10);
    assert!(
        zs(&outline).iter().all(|z| *z == Some(ONE_Z)),
        "{outline:?}"
    );
}

#[test]
fn kir_s_pieces_of_a_curve_at_one_z_are_at_it_exactly() {
    let whole = cubic_at([ONE_Z; 5]);
    for u in [0.123, 0.3, 0.5, 0.71, 0.876] {
        for piece in cut(&whole, u) {
            let got = zs(ctrl(&piece));
            assert!(got.iter().all(|z| *z == Some(ONE_Z)), "{u}: {got:?}");
        }
    }
}

#[test]
fn a_bounded_copy_of_a_curve_at_one_z_is_at_it_exactly() {
    let whole = cubic_at([ONE_Z; 5]);
    // The weights' spread (4) needs a tolerance above the numbers' safety margin at TM coordinates.
    let copy = offset(&whole, 2.0, at(25.0, 40.0), 1e-3).expect("a copy");
    let Shape::Polyline { pts, .. } = &copy.shape else {
        panic!("{:?}", copy.shape);
    };
    assert!(pts.len() > 10);
    let got = zs(pts);
    assert!(got.iter().all(|z| *z == Some(ONE_Z)), "{got:?}");
}

/// A number weighted by 1,5 and unweighted again can lose its last bit: Z 900,01 m does, and so does Y 486 560,1 m. The
/// control points a cut leaves as they were keep their places and Zs as given.
#[test]
fn a_cut_keeps_the_control_points_it_leaves_bit_for_bit() {
    let (mut places, knots, weights) = cubic();
    places[4].x += 0.1;
    let given = [900.03, 906.53, 897.78, 904.03, 900.01];
    let whole = nurbs(
        Coords::each(places.clone(), given.to_vec()).unwrap(),
        knots,
        weights,
        false,
    );
    // At 0,3, inside the first span: the first control point stays the first piece's first, the last two (the last
    // with weight 1,5) the second piece's last two.
    let pieces = cut(&whole, 0.3);
    let (first, second) = (ctrl(&pieces[0]), ctrl(&pieces[1]));
    assert_eq!(first.with_z().next(), Some((places[0], Some(given[0]))));
    let last: Vec<_> = second.with_z().skip(second.len() - 2).collect();
    assert_eq!(
        last,
        [(places[3], Some(given[3])), (places[4], Some(given[4]))]
    );
}
