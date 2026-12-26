//! The numbers a diagram works with. A value is read as a decimal number (sign,
//! digits, at most one `.` or `,`, no exponent, at most 30 digits; the
//! spaces round it dropped); one that is not is skipped and counted. Sum,
//! least and greatest are exact (a 128-bit mantissa at the inputs' largest
//! scale; a sum too large for it is said, never rounded). The mean is the sum
//! over the count at the inputs' largest scale plus two (or the scale asked),
//! rounded half to even; the sample standard deviation (n − 1) is in double
//! precision, two passes in the values' order, written at the mean's scale
//! (Rust's formatting: the exact binary value, half to even).

use kentos_num::text::is_white;
use std::cmp::Ordering;

/// Most digits a value may have.
const MAX_DIGITS: usize = 30;
/// An exact decimal: `m` × 10^−`scale`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dec {
    pub m: i128,
    pub scale: u32,
}

fn pow10(k: u32) -> Option<i128> {
    POW10.get(k as usize).copied()
}

/// 10^k for every k an i128 holds.
const POW10: [i128; 39] = {
    let mut t = [1i128; 39];
    let mut k = 1;
    while k < 39 {
        t[k] = t[k - 1] * 10;
        k += 1;
    }
    t
};

/// 10^k as doubles, each exact (10^22 is the last one a double holds).
const POW10_F64: [f64; 23] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22,
];

impl Dec {
    /// At a larger scale (none when it does not fit).
    pub fn at(self, scale: u32) -> Option<Dec> {
        if scale == self.scale {
            return Some(self);
        }
        if scale < self.scale {
            return None;
        }
        Some(Dec {
            m: self.m.checked_mul(pow10(scale - self.scale)?)?,
            scale,
        })
    }

    /// The canonical text: `-` for a negative, the integer part without
    /// leading zeros (`0` at least), `.` and every fraction digit of its scale.
    pub fn text(self) -> String {
        let neg = self.m < 0;
        let digits = self.m.unsigned_abs().to_string();
        let s = self.scale as usize;
        let (int, frac) = if digits.len() > s {
            (
                digits[..digits.len() - s].to_owned(),
                digits[digits.len() - s..].to_owned(),
            )
        } else {
            (
                "0".to_owned(),
                format!("{}{digits}", "0".repeat(s - digits.len())),
            )
        };
        let body = if s == 0 { int } else { format!("{int}.{frac}") };
        if neg { format!("-{body}") } else { body }
    }

    /// The nearest double (the text read, correctly rounded). An integer
    /// part below 2^53 over a power of ten a double holds divides correctly
    /// rounded, to the same double (Clinger's fast path); the rest is read
    /// from the text.
    pub fn to_f64(self) -> f64 {
        if self.m.unsigned_abs() < 1u128 << 53
            && let Some(p) = POW10_F64.get(self.scale as usize)
        {
            return self.m as f64 / p;
        }
        self.text().parse().unwrap_or(f64::NAN)
    }
}

/// Exact order of two decimals.
pub fn compare(a: Dec, b: Dec) -> Ordering {
    if a.scale == b.scale {
        return a.m.cmp(&b.m);
    }
    let s = a.scale.max(b.scale);
    match (a.at(s), b.at(s)) {
        (Some(x), Some(y)) => x.m.cmp(&y.m),
        // One does not fit at the other's scale: it is the larger in size.
        _ => a.to_f64().total_cmp(&b.to_f64()),
    }
}

/// A value read as a decimal number, or none.
pub fn read_number(text: &str) -> Option<Dec> {
    let t = text.trim_matches(is_white);
    let (neg, body) = match t.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let mut seps = body.match_indices(['.', ',']);
    let (int, frac) = match (seps.next(), seps.next()) {
        (None, _) => (body, ""),
        (Some((i, _)), None) => (&body[..i], &body[i + 1..]),
        _ => return None,
    };
    if int.is_empty() && frac.is_empty() {
        return None;
    }
    if !int.bytes().chain(frac.bytes()).all(|c| c.is_ascii_digit()) {
        return None;
    }
    let int = int.trim_start_matches('0');
    if int.len() + frac.len() > MAX_DIGITS {
        return None;
    }
    // At most 30 digits: the mantissa fits an i128 (a column of numbers reads one a row).
    let m = int
        .bytes()
        .chain(frac.bytes())
        .fold(0i128, |m, c| m * 10 + i128::from(c - b'0'));
    Some(Dec {
        m: if neg { -m } else { m },
        scale: frac.len() as u32,
    })
}

/// Half to even: `n / d` at `scale` more fraction digits than `n` has (d > 0).
fn divide(n: Dec, d: i128, scale: u32) -> Option<Dec> {
    let num = n.at(scale)?.m;
    let (q, r) = (num / d, num % d);
    let twice = r.unsigned_abs().checked_mul(2)?;
    let half = twice.cmp(&d.unsigned_abs());
    let away = match half {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => q % 2 != 0,
    };
    let q = if away { q + num.signum() } else { q };
    Some(Dec { m: q, scale })
}

/// What the numbers of a group give.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Figures {
    /// Values read as numbers.
    pub read: usize,
    /// Values given but not read as numbers.
    pub skipped: usize,
    pub sum: Option<Dec>,
    pub mean: Option<Dec>,
    pub min: Option<Dec>,
    pub max: Option<Dec>,
    /// The sample standard deviation's text at the mean's scale.
    pub std: Option<String>,
}

/// Why the numbers cannot be summed exactly.
pub const TOO_LARGE: &str =
    "Sayılar kesin toplanamayacak kadar büyük ya da çok basamaklı; toplam yazılmadı.";

/// The figures of numbers already read
/// (Grafikler's columns): as [`figures`] gives them, nothing skipped.
pub fn figures_of(nums: &[Dec], scale: Option<u32>) -> Result<Figures, String> {
    let mut f = Figures {
        read: nums.len(),
        ..Figures::default()
    };
    if nums.is_empty() {
        return Ok(f);
    }
    let top = nums.iter().map(|d| d.scale).max().unwrap_or(0);
    let mut sum = Dec { m: 0, scale: top };
    for d in nums {
        let d = d.at(top).ok_or(TOO_LARGE)?;
        sum.m = sum.m.checked_add(d.m).ok_or(TOO_LARGE)?;
    }
    f.sum = Some(sum);
    let out = scale.unwrap_or(top + 2);
    f.mean = Some(round_to(sum, nums.len() as i128, out).ok_or(TOO_LARGE)?);
    f.min = nums.iter().copied().min_by(|a, b| compare(*a, *b));
    f.max = nums.iter().copied().max_by(|a, b| compare(*a, *b));
    if nums.len() >= 2 {
        let xs: Vec<f64> = nums.iter().map(|d| d.to_f64()).collect();
        let n = xs.len() as f64;
        let mean = xs.iter().fold(0.0, |s, x| s + x) / n;
        let ss = xs.iter().fold(0.0, |s, x| s + (x - mean) * (x - mean));
        let std = (ss / (n - 1.0)).sqrt();
        f.std = Some(fixed(std, out));
    }
    Ok(f)
}

/// `sum / n` rounded half to even at `scale` fraction digits, whatever the sum's.
fn round_to(sum: Dec, n: i128, scale: u32) -> Option<Dec> {
    if scale >= sum.scale {
        return divide(sum, n, scale);
    }
    // Fewer digits than the sum has: divide by n · 10^(s − scale) at the target scale.
    let d = n.checked_mul(pow10(sum.scale - scale)?)?;
    divide(Dec { m: sum.m, scale }, d, scale)
}

/// A double at `scale` fraction digits, half to even on its exact value; no minus on zero.
pub fn fixed(x: f64, scale: u32) -> String {
    let s = format!("{:.*}", scale as usize, x);
    if s.starts_with('-') && s[1..].chars().all(|c| c == '0' || c == '.') {
        s[1..].to_owned()
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fast path gives the double the text reads to, bit for bit: the
    /// integer parts at its edges and spread between, every scale it takes,
    /// both signs; past its edges the text is read.
    #[test]
    fn a_decimals_double_is_its_texts() {
        let mut x: u64 = 0x2545_f491_4f6c_dd1d;
        let mut ms: Vec<i128> = vec![
            0,
            1,
            9,
            10,
            (1 << 53) - 1,
            1 << 53,
            (1 << 53) + 1,
            i128::from(u64::MAX),
        ];
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            ms.push(i128::from(x >> (x % 50)));
        }
        for m in ms {
            for scale in 0..=24 {
                for m in [m, -m] {
                    let d = Dec { m, scale };
                    let read: f64 = d.text().parse().expect("a number");
                    assert_eq!(d.to_f64().to_bits(), read.to_bits(), "{}", d.text());
                }
            }
        }
    }

    #[test]
    fn numbers_read_exactly() {
        let d = |t: &str| read_number(t).map(Dec::text);
        assert_eq!(d(" 1,50 "), Some("1.50".into()));
        assert_eq!(d("-0.0"), Some("0.0".into()));
        assert_eq!(d("+007"), Some("7".into()));
        assert_eq!(d("1e3"), None);
        assert_eq!(d("1.2.3"), None);
    }
}
