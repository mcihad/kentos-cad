//! A number given or not (docs/adr/9403, plan/bakim.md BK-88): the rule the geometry core was ported with for an
//! optional number written as a plain double. A width, a scale or a count of `0`, `−0` or NaN is not given and its
//! default stands; any other value is given. The rule had JavaScript's name (`x || fallback`); it is the numeric
//! base's own now, the same in behaviour.

/// Whether `x` is given: neither `0`, `−0` nor NaN.
pub fn given(x: f64) -> bool {
    !(x == 0.0 || x.is_nan())
}

/// `x` when it is given ([`given`]), else `fallback`.
pub fn given_or(x: f64, fallback: f64) -> f64 {
    if given(x) { x } else { fallback }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_minus_zero_and_nan_are_not_given() {
        for x in [0.0, -0.0, f64::NAN] {
            assert!(!given(x), "{x}");
            assert_eq!(given_or(x, 2.5), 2.5);
        }
        for x in [1e-300, -1.0, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(given(x), "{x}");
            assert_eq!(given_or(x, 2.5), x);
        }
    }
}
