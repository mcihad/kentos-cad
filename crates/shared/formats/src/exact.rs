//! Exact fractions (CLAUDE.md §23): a value as its file wrote it, kept as a numerator and a denominator until it is
//! rounded once to the nearest float64. A photo's EXIF rationals are read with it (docs/adr/0225 §3).

use std::cmp::Ordering;

/// An exact value: a numerator over a positive denominator.
#[derive(Clone, Copy, Debug)]
pub struct Exact {
    num: i128,
    den: i128,
}

impl Exact {
    /// A fraction's exact value; none for a zero denominator (a photo's
    /// EXIF rationals, docs/adr/0225 §3).
    pub fn ratio(num: i128, den: i128) -> Option<Self> {
        match den.cmp(&0) {
            Ordering::Equal => None,
            Ordering::Greater => Some(Self { num, den }),
            Ordering::Less => Some(Self {
                num: num.checked_neg()?,
                den: den.checked_neg()?,
            }),
        }
    }

    /// The whole number at or below it.
    pub fn floor(self) -> i128 {
        self.num.div_euclid(self.den)
    }

    /// Its size against a whole number.
    pub fn size_cmp(self, n: i128) -> Ordering {
        self.num.abs().cmp(&(n * self.den))
    }

    /// Over a whole number (not zero).
    pub fn over(self, n: i128) -> Self {
        Self {
            num: self.num,
            den: self.den * n,
        }
    }

    /// Its negative.
    pub fn negated(self) -> Self {
        Self {
            num: -self.num,
            den: self.den,
        }
    }

    /// The sum of two values; none when it does not fit (values of more than
    /// thirty digits each, far apart in scale).
    pub fn sum(self, other: Self) -> Option<Self> {
        let den = self.den.checked_mul(other.den)?;
        let num = self
            .num
            .checked_mul(other.den)?
            .checked_add(other.num.checked_mul(self.den)?)?;
        Some(Self { num, den })
    }

    /// The value's nearest float64: its decimal expansion, exact or to 120
    /// digits (far closer than any halfway point between two float64s the
    /// fraction could be near), read once (a negative zero is zero).
    pub fn value(self) -> f64 {
        let (num, den) = (self.num.unsigned_abs(), self.den.unsigned_abs());
        let mut text = String::with_capacity(160);
        if self.num < 0 {
            text.push('-');
        }
        text.push_str(&(num / den).to_string());
        let mut rest = num % den;
        if rest != 0 {
            text.push('.');
            for _ in 0..120 {
                rest *= 10;
                text.push(char::from(b'0' + (rest / den) as u8));
                rest %= den;
                if rest == 0 {
                    break;
                }
            }
        }
        text.parse::<f64>().unwrap_or(f64::NAN) + 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_rounded_once() {
        let value = |n, d| Exact::ratio(n, d).map(Exact::value);
        assert_eq!(value(1, 10), Some(0.1));
        assert_eq!(value(0, -3), Some(0.0));
        assert_eq!(value(5, -10), Some(-0.5));
        assert_eq!(value(352_626, 3600), Some(352_626.0 / 3600.0));
        assert_eq!(value(1, 0), None);
    }
}
