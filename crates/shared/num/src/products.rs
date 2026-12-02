//! The difference of two products, a·b − c·d, correctly rounded (docs/adr/9406 §5.1, by the rule of docs/adr/9403
//! §2): a determinant of two rows, a symmetric 2×2's ps − q², without rounding the two products before they meet.
//! Like the lengths it is the base's own code: a quick path in doubles that answers only what it has proved, and
//! integers for the rest.

use crate::hypot::{
    USUAL_HIGH, USUAL_LOW, biased_exponent, normalised, power_of_two, scaled, two_product, two_sum,
};
use crate::wide::Wide;

/// a·b − c·d, correctly rounded: the double nearest to the exact value, a tie to the even one (IEEE 754
/// `roundTiesToEven`). An exact zero difference is +0.
///
/// Two near products keep the digits of their difference: rounded first, each would lose up to half a unit of its own
/// last place, which is most of a small difference. The small eigenvalue of a flat ellipse is such a difference.
///
/// - With an infinity or a NaN among the factors the answer is IEEE 754's `a·b − c·d`.
/// - With a zero factor one product is an exact zero, and the other is rounded once.
/// - When every factor lies between 2⁻⁴⁷⁹ and 2⁵⁰⁰ in size, the quick path in doubles ([`quick`]) answers unless the
///   exact difference lies within 2⁻¹⁰² of the products' sizes of a middle between two doubles: a tie or a near one,
///   and most differences under 2⁻⁵⁰ of the products.
/// - The rest is answered by integers ([`by_integers`]). The quick path answers only what it has proved, so the
///   result does not depend on which path gave it.
pub fn diff_of_products(a: f64, b: f64, c: f64, d: f64) -> f64 {
    if !(a.is_finite() && b.is_finite() && c.is_finite() && d.is_finite()) {
        return a * b - c * d;
    }
    let (first_zero, second_zero) = (a == 0.0 || b == 0.0, c == 0.0 || d == 0.0);
    match (first_zero, second_zero) {
        // The other product rounded once keeps its sign when it underflows.
        (false, true) => return a * b,
        (true, false) => return -(c * d),
        // Two exact zeros: IEEE 754's sign of their difference.
        (true, true) => return a * b - c * d,
        (false, false) => {}
    }
    let usual = |v: f64| (USUAL_LOW + 1..USUAL_HIGH).contains(&biased_exponent(v));
    if usual(a)
        && usual(b)
        && usual(c)
        && usual(d)
        && let Some(r) = quick(a, b, c, d)
    {
        return r;
    }
    by_integers(a, b, c, d)
}

/// a·b − c·d from the products' rounded values and the errors of their rounding, when that proves the nearest
/// double; `None` when it does not. For factors between 2⁻⁴⁷⁹ and 2⁵⁰⁰ in size, where those errors are exact.
///
/// With x + x′ = a·b and y + y′ = c·d exactly (|x′| ≤ u|x|, |y′| ≤ u|y|, u = 2⁻⁵³) and h + h′ = x − y exactly
/// (|h′| ≤ u|h|), the value is h + h′ + x′ − y′. The two roundings of t = h′ + (x′ − y′) err by less than
/// u²(3 + 2u)(|x| + |y|), and t is under 2.01·u·(|x| + |y|). The bound is 16u²(|x| + |y|): t less and plus the bound,
/// each rounded, still lie below and above t less and plus the error, so the exact value lies between h plus each.
/// When both round to one double, it is the nearest to the exact value, a tie included.
///
/// A step whose result is subnormal errs by up to 2⁻¹⁰⁷⁵ instead of by u of it. The products are at least 2⁻⁹⁵⁸ here,
/// so the bound is at least 2⁻¹⁰⁶⁰, and the margin over the error (11u² of the products) is 2¹³ times those six steps.
fn quick(a: f64, b: f64, c: f64, d: f64) -> Option<f64> {
    let (x, x_error) = two_product(a, b);
    let (y, y_error) = two_product(c, d);
    let (h, h_error) = two_sum(x, -y);
    let t = h_error + (x_error - y_error);
    // 16u² = 2⁻¹⁰².
    let bound = (x.abs() + y.abs()) * power_of_two(-102);
    let (low, high) = (h + (t - bound), h + (t + bound));
    (low == high).then_some(low)
}

/// One product as an integer of 105 or 106 bits at a power of two, with its sign.
#[derive(Clone, Copy)]
struct Product {
    negative: bool,
    m: u128,
    e: i32,
}

impl Product {
    /// x·y, or −x·y when `negated`, for finite non-zero x and y.
    fn of(x: f64, y: f64, negated: bool) -> Product {
        let ((mx, ex), (my, ey)) = (normalised(x.abs()), normalised(y.abs()));
        Product {
            negative: ((x < 0.0) != (y < 0.0)) != negated,
            m: u128::from(mx) * u128::from(my),
            e: ex + ey,
        }
    }
}

/// Past this many binades between the two products' powers the lower one lies under a sixteenth of the higher one's
/// last unit: its integer is under 2¹⁰⁶ and the higher one's at least 2¹⁰⁴.
const GAP: i32 = 110;

/// a·b − c·d for finite non-zero factors by integers: the products aligned at the lower one's power, added and
/// rounded once.
///
/// A product further below the other than [`GAP`] binades stands as a quarter of the other's last unit with its sign:
/// the exact sum and that one lie strictly between the same two multiples of the unit, and every double and every
/// middle between two near the sum is such a multiple, so both round alike.
fn by_integers(a: f64, b: f64, c: f64, d: f64) -> f64 {
    let (one, two) = (Product::of(a, b, false), Product::of(c, d, true));
    let (high, low) = if one.e >= two.e {
        (one, two)
    } else {
        (two, one)
    };
    let gap = high.e - low.e;
    let (h, l, base) = if gap <= GAP {
        (Wide::shifted(high.m, gap), Wide::shifted(low.m, 0), low.e)
    } else {
        (Wide::shifted(high.m, 2), Wide::shifted(1, 0), high.e - 2)
    };
    let (negative, m) = if high.negative == low.negative {
        (high.negative, h.plus(l))
    } else if h >= l {
        (high.negative, h.minus(l))
    } else {
        (low.negative, l.minus(h))
    };
    if m == Wide::ZERO {
        return 0.0;
    }
    let r = rounded(m, base);
    if negative { -r } else { r }
}

/// m · 2^base for m > 0, rounded to the nearest double, a tie to the even one: to 53 bits, or to the smallest
/// double's place; infinite past the largest double.
fn rounded(m: Wide, base: i32) -> f64 {
    let length = m.bits();
    let drop = (length - 53).max(-1074 - base).max(0);
    if drop == 0 {
        return scaled(m.low as u64, base);
    }
    if drop > length {
        // Under half the smallest double.
        return 0.0;
    }
    let mut kept = m.shifted_down(drop) as u64;
    if m.bit(drop - 1) && (m.any_under(drop - 1) || kept & 1 == 1) {
        kept += 1;
    }
    scaled(kept, base + drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hypot::power_of_two;

    /// A value in [0, 1) from the sequence.
    fn unit(next: &mut impl FnMut() -> u64) -> f64 {
        (next() >> 11) as f64 / (1u64 << 53) as f64
    }

    #[test]
    fn whole_numbers_are_exact_and_special_values_are_ieee_s() {
        assert_eq!(diff_of_products(3.0, 4.0, 2.0, 5.0), 2.0);
        assert_eq!(diff_of_products(-3.0, 4.0, 2.0, -5.0), -2.0);
        // An exact zero difference is +0, also of negative products.
        let zero = diff_of_products(-3.0, 4.0, 6.0, -2.0);
        assert_eq!(zero.to_bits(), 0.0f64.to_bits());
        // Zero factors: the other product rounded once, its sign kept as it underflows.
        assert_eq!(
            diff_of_products(0.0, 7.0, 1e-200, 1e-200).to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(
            diff_of_products(-1e-200, 1e-200, 0.0, 1.0).to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(
            diff_of_products(-0.0, 1.0, 0.0, 1.0).to_bits(),
            (-0.0f64).to_bits()
        );
        assert_eq!(
            diff_of_products(-0.0, 1.0, -0.0, 1.0).to_bits(),
            0.0f64.to_bits()
        );
        assert!(diff_of_products(f64::INFINITY, 1.0, f64::INFINITY, 1.0).is_nan());
        assert!(diff_of_products(f64::NAN, 1.0, 0.0, 1.0).is_nan());
        assert_eq!(
            diff_of_products(f64::INFINITY, 2.0, 1.0, 1.0),
            f64::INFINITY
        );
        // Products past the largest double whose difference is not.
        assert_eq!(diff_of_products(1e200, 1e200, 1e200, 1e200), 0.0);
        assert_eq!(diff_of_products(f64::MAX, 2.0, f64::MAX, 1.0), f64::MAX);
        assert_eq!(
            diff_of_products(f64::MAX, 2.0, -f64::MAX, 1.0),
            f64::INFINITY
        );
    }

    /// (2²⁷ + 1)² = 2⁵⁴ + 2²⁸ + 1 lies a quarter of a unit above 2⁵⁴ + 2²⁸ (units of 4 there); plus 1 it is the middle
    /// between that and the next double, and the even one is taken.
    #[test]
    fn a_tie_goes_to_the_even_double() {
        let a = 134_217_729.0; // 2²⁷ + 1
        let even = 18_014_398_777_917_440.0; // 2⁵⁴ + 2²⁸
        assert_eq!(diff_of_products(a, a, -1.0, 1.0), even);
        assert_eq!(
            diff_of_products(a, a, -1.0 - power_of_two(-40), 1.0),
            even + 4.0
        );
        assert_eq!(diff_of_products(a, a, -1.0 + power_of_two(-40), 1.0), even);
        assert_eq!(diff_of_products(a, a, -3.0, 1.0), even + 4.0);
        // The same with the factors under the quick path's range, by the integers.
        let s = power_of_two(-520);
        assert_eq!(diff_of_products(a * s, a * s, -s * s, 1.0), even * s * s);
        assert_eq!(
            diff_of_products(a * s, a * s, -s * s, 1.0 + f64::EPSILON),
            (even + 4.0) * s * s
        );
    }

    /// Two near products: their difference survives, which their rounded values lose.
    #[test]
    fn near_products_keep_their_difference() {
        // (1 + 2⁻³⁰)² − (1 + 2⁻²⁹) = 2⁻⁶⁰; the rounded square is 1 + 2⁻²⁹.
        let a = 1.0 + power_of_two(-30);
        let c = 1.0 + power_of_two(-29);
        assert_eq!(diff_of_products(a, a, c, 1.0), power_of_two(-60));
        assert_eq!(a * a - c, 0.0);
        // The cross product of two nearly parallel rows of map coordinates: x₁·(3y₁ + 2⁻²⁰) − y₁·3x₁ = x₁·2⁻²⁰.
        let (x1, y1) = (486_512.375, 4_420_187.5);
        let (x2, y2) = (3.0 * x1, 3.0 * y1 + power_of_two(-20));
        assert_eq!(diff_of_products(x1, y2, y1, x2), x1 * power_of_two(-20));
        assert_ne!(x1 * y2 - y1 * x2, x1 * power_of_two(-20));
    }

    /// The quick path and the integers agree on a fixed sequence of a million cases: at drawing and map size, with
    /// the second product near the first (where the difference cancels), ties and their neighbours, and over the
    /// quick path's whole range. Which double is right is the independent reference's to say (`tests/all/products.rs`);
    /// here the quick path is held to the exact one wherever it answers.
    #[test]
    fn the_two_paths_give_the_same_double() {
        let mut seed: u64 = 0x5851_F42D_4C95_7F2D;
        let mut next = move || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            seed
        };
        let (mut checked, mut answered) = (0, 0);
        for i in 0..1_000_000u32 {
            let signed = |v: f64, bit: u64| if bit & 1 == 1 { -v } else { v };
            let (a, b, c, d) = match i % 5 {
                0 => (
                    unit(&mut next) * 2000.0 - 1000.0,
                    unit(&mut next) * 2000.0 - 1000.0,
                    unit(&mut next) * 2000.0 - 1000.0,
                    unit(&mut next) * 2000.0 - 1000.0,
                ),
                1 => {
                    // Map coordinates to the millimetre, two rows nearly parallel.
                    let x = 486_512.34 + (unit(&mut next) * 1e6).floor() / 1000.0;
                    let y = 4_420_187.52 + (unit(&mut next) * 1e6).floor() / 1000.0;
                    let k = 1.0 + unit(&mut next) * 3.0;
                    (x, y * k + unit(&mut next) * 1e-3, y, x * k)
                }
                2 => {
                    // The second product within a few units of the first.
                    let scale = power_of_two((next() % 900) as i32 - 450);
                    let a = (1.0 + unit(&mut next)) * scale;
                    let b = signed(1.0 + unit(&mut next), next());
                    let c = a * (1.0 + (next() % 64) as f64 * f64::EPSILON);
                    let d = b * (1.0 - (next() % 64) as f64 * f64::EPSILON);
                    (a, b, c, d)
                }
                3 => {
                    // Small integers times powers of two: exact ties and their neighbours.
                    let a = ((next() >> 37) | 1) as f64 * power_of_two((next() % 400) as i32 - 200);
                    let b = ((next() >> 37) | 1) as f64 * power_of_two((next() % 400) as i32 - 200);
                    let c = signed(((next() >> 60) + 1) as f64, next()) * a * b * f64::EPSILON;
                    (a, b, c, signed(1.0, next()))
                }
                _ => {
                    // Anywhere in the quick range.
                    let mut any = || {
                        signed(
                            (1.0 + unit(&mut next)) * power_of_two((next() % 977) as i32 - 479),
                            next(),
                        )
                    };
                    (any(), any(), any(), any())
                }
            };
            let usual = |v: f64| (USUAL_LOW + 1..USUAL_HIGH).contains(&biased_exponent(v));
            if !(usual(a) && usual(b) && usual(c) && usual(d)) {
                continue;
            }
            if let Some(r) = quick(a, b, c, d) {
                assert_eq!(
                    r.to_bits(),
                    by_integers(a, b, c, d).to_bits(),
                    "diff_of_products({a:e}, {b:e}, {c:e}, {d:e})"
                );
                answered += 1;
            }
            checked += 1;
        }
        println!("the quick path answered {answered} of {checked}");
        assert!(checked > 950_000, "{checked}");
        assert!(answered > checked / 2, "{answered} of {checked}");
    }
}
