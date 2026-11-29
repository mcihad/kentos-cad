//! The last rule the geometry core was ported from TypeScript with (docs/adr/9403 §1), under its own name (plan/bakim.md
//! BK-88): a length of many parts by a scaled sum ([`hypot_n`]); its behaviour is the port's, a new use is not written
//! (`make guard` counts it). The comparison that called a NaN equal and the sort that bore it are gone: every sort
//! orders by `f64::total_cmp` (the owner's decision, 29 November 2026).

/// The length of a vector of any number of parts: every part divided by the largest, the squares summed with
/// Kahan compensation, then scaled back (the port's form; two parts go to [`crate::hypot`], which is correctly rounded).
pub fn hypot_n(xs: &[f64]) -> f64 {
    let mut max = 0.0_f64;
    let mut nan = false;
    for &x in xs {
        let a = x.abs();
        if a.is_nan() {
            nan = true;
        } else if a > max {
            max = a;
        }
    }
    if max == f64::INFINITY {
        return f64::INFINITY;
    }
    if nan {
        return f64::NAN;
    }
    if max == 0.0 {
        return 0.0;
    }
    let mut sum = 0.0_f64;
    let mut compensation = 0.0_f64;
    for &x in xs {
        let n = x.abs() / max;
        let summand = n * n - compensation;
        let preliminary = sum + summand;
        compensation = (preliminary - sum) - summand;
        sum = preliminary;
    }
    sum.sqrt() * max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sum_of_many_squares_is_scaled_and_compensated() {
        assert_eq!(hypot_n(&[3.0, 4.0]), 5.0);
        assert_eq!(hypot_n(&[2.0, 3.0, 6.0]), 7.0);
        assert_eq!(hypot_n(&[0.0, -0.0]), 0.0);
        assert_eq!(hypot_n(&[f64::NAN, f64::INFINITY]), f64::INFINITY);
        assert!(hypot_n(&[f64::NAN, 1.0]).is_nan());
        // Large coordinates do not overflow.
        assert_eq!(hypot_n(&[1e300, 1e300]), 1e300 * 2f64.sqrt());
    }
}
