//! The length of a vector in space, correctly rounded (docs/adr/9406 §2, by the rule of docs/adr/9403 §2). It is the
//! plane's [`hypot`] with a third square, built the same way: a quick path in doubles that answers only what it has
//! proved, and an exact one in integers for the rest.

use crate::hypot::{
    APART, USUAL_HIGH, USUAL_LOW, Wide, biased_exponent, hypot, normalised, power_of_two, scaled,
    two_product, two_sum,
};

/// √(x² + y² + z²), correctly rounded: the double nearest to the exact value, a tie to the even one (IEEE 754
/// `roundTiesToEven`). An infinity wins over a NaN, as IEEE 754 says of `hypot`. With a side zero it is [`hypot`] of
/// the other two, bit for bit; the order and the signs of the sides do not change it.
pub fn hypot3(x: f64, y: f64, z: f64) -> f64 {
    let (x, y, z) = (x.abs(), y.abs(), z.abs());
    let (ex, ey, ez) = (biased_exponent(x), biased_exponent(y), biased_exponent(z));
    if ex.min(ey).min(ez) > USUAL_LOW && ex.max(ey).max(ez) < USUAL_HIGH {
        // The usual case, a drawing's and a map's sizes: nothing is scaled, and the quick path needs no order (its
        // sums are error-free whichever square comes first), so no branch waits on which side is the longest.
        return quick(x, y, z).unwrap_or_else(|| {
            let (a, b, c) = sorted(x, y, z);
            exact(a, b, c)
        });
    }
    if x.is_infinite() || y.is_infinite() || z.is_infinite() {
        return f64::INFINITY;
    }
    if x.is_nan() || y.is_nan() || z.is_nan() {
        return f64::NAN;
    }
    let (a, b, c) = sorted(x, y, z);
    if c == 0.0 {
        return hypot(a, b);
    }
    let (ea, eb) = (biased_exponent(a), biased_exponent(b));
    if ea - eb > APART {
        // b < 2⁻²⁸·a and c ≤ b: the root exceeds a by less than (b² + c²)/2a < 2⁻⁵⁶·a, under a quarter of a's last
        // place, and a is a double.
        return a;
    }
    if ea == 0 {
        // All three subnormal: the integers take them.
        return exact(a, b, c);
    }
    // All three scaled by the power of two that brings a into [1, 2): exact for a and b (b stays above 2⁻⁷⁹, a
    // subnormal b included). A c too small for the quick path is left out of it: its square is under 2⁻⁹⁵⁸ of the
    // sum, far inside the bound. Scaled back, the answer is exact too, or past the largest double and so infinite, as
    // the exact value's rounding is.
    let up = power_of_two(1023 - ea);
    let c_up = c * up;
    let c_up = if biased_exponent(c_up) > USUAL_LOW {
        c_up
    } else {
        0.0
    };
    match quick(a * up, b * up, c_up) {
        Some(root) => root * power_of_two(ea - 1023),
        None => exact(a, b, c),
    }
}

/// x, y and z, none a NaN, from the largest down.
fn sorted(x: f64, y: f64, z: f64) -> (f64, f64, f64) {
    let (a, b) = if x >= y { (x, y) } else { (y, x) };
    if z <= b {
        (a, b, z)
    } else if z <= a {
        (a, z, b)
    } else {
        (z, a, b)
    }
}

/// The root for sides in 2⁻⁴⁷⁹ ≤ v < 2⁵⁰⁰, in any order (one may also be zero), when the doubles suffice to prove
/// it; `None` when they do not.
///
/// As the plane's quick path with a third square. s = a² + b² + c² is held as `sh + sl`: the three high parts summed
/// by two error-free sums, the five low parts in doubles. With r the rounded root of `sh`, the root of s is r + δ,
/// δ = (s − r²)/(√s + r); what is computed is (s − r²)/2r. Taking the longest side in [1, 2), so that r ≥ 1 (every
/// term scales with its power of two; the shorter sides only make the low parts smaller):
///
/// - the low parts are under 2⁻⁴⁸ each, so their four roundings put `sl` within 2⁻¹⁰⁰ of the exact low part;
/// - `sh − rh` is exact (the two are within a factor of two of each other), and the two sums after it round values
///   under 2⁻⁴⁷, at most 2⁻¹⁰¹ each;
/// - the division by 2r ≥ 2 halves those; the quotient's own rounding is at most 2⁻¹⁰¹;
/// - 2r in place of √s + r changes it by δ²/2r, under 2⁻¹⁰¹, δ being under 2⁻⁵⁰.
///
/// Under 2⁻⁹⁹ in all. The bound asked for is sixteen times that, 2⁻⁹⁵·r: when r plus the correction rounds to the
/// same double at both ends of the bound, that double is the nearest to the exact root.
fn quick(a: f64, b: f64, c: f64) -> Option<f64> {
    let (xh, xl) = two_product(a, a);
    let (yh, yl) = two_product(b, b);
    let (zh, zl) = two_product(c, c);
    let (s1, t1) = two_sum(xh, yh);
    let (sh, t2) = two_sum(s1, zh);
    let sl = (t1 + t2) + ((xl + yl) + zl);
    let r = sh.sqrt();
    let (rh, rl) = two_product(r, r);
    let correction = (((sh - rh) - rl) + sl) / (2.0 * r);
    /// 2⁻⁹⁵.
    const BOUND: f64 = 1.0 / ((1u128 << 95) as f64);
    let bound = r * BOUND;
    let (low, high) = (r + (correction - bound), r + (correction + bound));
    (low == high).then_some(low)
}

/// The correctly rounded root by integers alone, for finite a ≥ b ≥ c > 0 with b closer to a than [`APART`] by their
/// exponent fields.
///
/// The squares are summed as one integer n at the power 2^(2·base): exact when c's square fits, else c's square
/// shortened to whole units (less than one unit lost; then the sum is said to be more than n). The root r = ⌊√n⌋ has
/// at least 53 bits, and the answer is r's leading bits rounded by comparing n with the square of the middle between
/// the two candidates: n is an integer and the middle's square too (a quarter of an odd number when no bit is dropped,
/// which happens only when nothing was shortened), so a lost part under one unit cannot cross it.
fn exact(a: f64, b: f64, c: f64) -> f64 {
    let ((ma, ea), (mb, eb), (mc, ec)) = (normalised(a), normalised(b), normalised(c));
    if ea - eb > APART {
        // A subnormal b, nearer by its field than by its value: the reason of `hypot3`'s own test.
        return a;
    }
    // a² at most 2¹⁰⁶ · 2¹⁴⁶: the sum stays under 2²⁵⁴, its root under 2¹²⁷.
    let base = ec.max(ea - 73);
    let square = |m: u64| u128::from(m) * u128::from(m);
    let mut n = shifted(square(ma), 2 * (ea - base)).plus(shifted(square(mb), 2 * (eb - base)));
    let short = 2 * (base - ec);
    let cc = square(mc);
    let lost = if short == 0 {
        n = n.plus(shifted(cc, 0));
        false
    } else if short < 128 {
        n = n.plus(shifted(cc >> short, 0));
        cc & ((1u128 << short) - 1) != 0
    } else {
        true
    };
    let mut root: u128 = 0;
    for bit in (0..127).rev() {
        let with = root | (1u128 << bit);
        if Wide::square(with) <= n {
            root = with;
        }
    }
    // The root's bits past the 53rd, or past the smallest double's place, are rounded away.
    let length = 128 - root.leading_zeros() as i32;
    let drop = (length - 53).max(-1074 - base).max(0);
    let mut kept = (root >> drop) as u64;
    let up = if drop == 0 {
        // √n ≥ kept + ½ exactly when 4n ≥ (2·kept + 1)²: an odd square is never 4n, so no tie. Nothing was shortened
        // here: a root of 53 bits leaves base at c's power.
        let four = Wide {
            high: (n.high << 2) | (n.low >> 126),
            low: n.low << 2,
        };
        four >= Wide::square(2 * u128::from(kept) + 1)
    } else {
        let middle = Wide::square((2 * u128::from(kept) + 1) << (drop - 1));
        n > middle || (n == middle && (lost || kept & 1 == 1))
    };
    if up {
        kept += 1;
    }
    scaled(kept, base + drop)
}

/// v · 2^by as a wide integer, for v < 2¹⁰⁸ and by ≤ 146.
fn shifted(v: u128, by: i32) -> Wide {
    match by {
        0 => Wide { high: 0, low: v },
        1..=127 => Wide {
            high: v >> (128 - by),
            low: v << by,
        },
        _ => Wide {
            high: v << (by - 128),
            low: 0,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value in [0, 1) from the sequence.
    fn unit(next: &mut impl FnMut() -> u64) -> f64 {
        (next() >> 11) as f64 / (1u64 << 53) as f64
    }

    #[test]
    fn whole_boxes_are_exact_and_special_values_are_ieee_s() {
        assert_eq!(hypot3(1.0, 2.0, 2.0), 3.0);
        assert_eq!(hypot3(2.0, -3.0, 6.0), 7.0);
        assert_eq!(hypot3(1.0, 4.0, 8.0), 9.0);
        assert_eq!(hypot3(-2.0, 6.0, -9.0), 11.0);
        assert_eq!(hypot3(0.0, -0.0, 0.0), 0.0);
        assert_eq!(hypot3(0.0, 3.0, -4.0), 5.0);
        assert_eq!(hypot3(f64::NAN, 1.0, f64::INFINITY), f64::INFINITY);
        assert_eq!(hypot3(f64::NEG_INFINITY, f64::NAN, 0.0), f64::INFINITY);
        assert!(hypot3(f64::NAN, 1.0, 2.0).is_nan());
        assert_eq!(hypot3(f64::MAX, f64::MAX, 1.0), f64::INFINITY);
        // The smallest doubles: √3 of 2⁻¹⁰⁷⁴ rounds to 2·2⁻¹⁰⁷⁴.
        assert_eq!(hypot3(5e-324, 5e-324, 5e-324), 1e-323);
    }

    /// With a side zero, the plane's length of the other two, whatever the order.
    #[test]
    fn a_zero_side_gives_the_plane_s_length() {
        let (x, y) = (896.809_549_769_400_7, -294.254_883_547_293_4);
        let plane = hypot(x, y);
        assert_eq!(hypot3(x, y, 0.0), plane);
        assert_eq!(hypot3(0.0, x, y), plane);
        assert_eq!(hypot3(y, -0.0, x), plane);
    }

    /// The two paths agree on a fixed sequence of a million triples: at drawing size, at map size with millimetre
    /// coordinates and elevations, over the whole range of exponents, with the third side near where it stops
    /// mattering, and among the subnormals. Which double is the right one is the independent reference's to say
    /// (`tests/all/hypot3.rs`); here the quick path is held to the exact one.
    #[test]
    fn the_two_paths_give_the_same_double() {
        let mut seed: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut next = move || {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            seed
        };
        let mut checked = 0;
        for i in 0..1_000_000u32 {
            let (x, y, z) = match i % 5 {
                0 => (
                    unit(&mut next) * 2000.0 - 1000.0,
                    unit(&mut next) * 2000.0 - 1000.0,
                    unit(&mut next) * 200.0 - 100.0,
                ),
                1 => (
                    ((unit(&mut next) - 0.5) * 2e6).floor() / 1000.0,
                    ((unit(&mut next) - 0.5) * 2e6).floor() / 1000.0,
                    ((unit(&mut next) - 0.5) * 2e5).floor() / 1000.0,
                ),
                2 => {
                    // Any exponent, any fraction; the sides a few bits apart or far apart.
                    let a = f64::from_bits(next() & 0x7fef_ffff_ffff_ffff);
                    let b = a
                        * power_of_two(-((next() % 31) as i32 - 1).clamp(0, 29))
                        * (0.5 + unit(&mut next));
                    let c = b * power_of_two(-((next() % 70) as i32)) * (0.5 + unit(&mut next));
                    (a, b, c)
                }
                3 => {
                    // The third side 50 to 58 binades under the second: where it stops mattering.
                    let a = (1.0 + unit(&mut next)) * power_of_two((next() % 400) as i32 - 200);
                    let b = a * (0.5 + unit(&mut next));
                    let c = b * power_of_two(-50 - (next() % 9) as i32) * (1.0 + unit(&mut next));
                    (a, b, c)
                }
                _ => (
                    f64::from_bits(next() >> 12),
                    f64::from_bits(next() >> 12),
                    f64::from_bits(next() >> (12 + next() % 20)),
                ), // subnormals
            };
            if !(x.is_finite() && y.is_finite() && z.is_finite())
                || x == 0.0
                || y == 0.0
                || z == 0.0
            {
                continue;
            }
            let (a, b, c) = sorted(x.abs(), y.abs(), z.abs());
            let want = if biased_exponent(a) - biased_exponent(b) > APART {
                a
            } else {
                exact(a, b, c)
            };
            assert_eq!(
                hypot3(x, y, z).to_bits(),
                want.to_bits(),
                "hypot3({x:e}, {y:e}, {z:e})"
            );
            checked += 1;
        }
        assert!(checked > 990_000, "{checked}");
    }
}
