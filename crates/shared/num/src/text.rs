//! Numbers as Turkish text writes them (plan/bakim.md BK-50): a count with its thousands parted by points
//! (`1.234.567`). One writing for every count the interface and its messages say.

/// `n` with its thousands parted by points: `12400` → `12.400`.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    out
}

/// A whole number, rounded half away from zero, with its thousands parted by points and its sign: `-500000.4` →
/// `-500.000`.
pub fn thousands_signed(v: f64) -> String {
    let n = v.round() as i64;
    let text = thousands(n.unsigned_abs());
    if n < 0 { format!("-{text}") } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_in_threes() {
        for (n, text) in [
            (0, "0"),
            (7, "7"),
            (999, "999"),
            (1000, "1.000"),
            (12_400, "12.400"),
            (2_199_464, "2.199.464"),
        ] {
            assert_eq!(thousands(n), text);
        }
        assert_eq!(thousands(u64::MAX), "18.446.744.073.709.551.615");
        assert_eq!(thousands_signed(-500_000.4), "-500.000");
        assert_eq!(thousands_signed(0.4), "0");
        assert_eq!(thousands_signed(-0.4), "0");
    }
}
