//! Dates and times as text (docs/adr/0210 §3): a text read as a moment and a moment written.
//!
//! A moment is a whole number of milliseconds since 1970-01-01 00:00 (the
//! proleptic Gregorian calendar backwards), held in an `f64`: every moment of
//! the years 1–9999 is an integer far below 2^53, so it is exact and compares
//! exactly. The calendar is worked in integers (`i64`), never in floats.

/// Milliseconds in a second, a minute, an hour and a day.
const SECOND: i64 = 1000;
const MINUTE: i64 = 60 * SECOND;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;

/// An attribute's text read as a moment (§3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Read {
    /// No text (blanks only).
    Empty,
    /// A moment in milliseconds.
    Moment(f64),
    /// Text that is not a moment.
    Unreadable,
}

impl Read {
    pub fn moment(self) -> Option<f64> {
        match self {
            Read::Moment(t) => Some(t),
            _ => None,
        }
    }
}

fn leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

/// The days of month `m` (1–12) of year `y`.
pub fn days_in(y: i64, m: i64) -> i64 {
    match m {
        2 if leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days from 1970-01-01 to the civil date (any year; month 1–12, day 1–31).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date of a day counted from 1970-01-01.
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// A moment's parts: year, month, day and the milliseconds into the day.
fn parts(t: i64) -> (i64, i64, i64, i64) {
    let (y, m, d) = civil_from_days(t.div_euclid(DAY));
    (y, m, d, t.rem_euclid(DAY))
}

/// A whole number of 1–2 or exactly `n` ASCII digits.
fn number(s: &str, lo: usize, hi: usize) -> Option<i64> {
    ((lo..=hi).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))
        .then(|| s.parse::<i64>().ok())
        .flatten()
}

/// `YYYY-AA-GG` or `GG.AA.YYYY` (day and month one or two digits): a day of the calendar, years 1–9999.
fn date(s: &str) -> Option<(i64, i64, i64)> {
    let b = s.as_bytes();
    let (y, m, d) = if s.len() == 10 && b[4] == b'-' && b[7] == b'-' {
        (
            number(&s[0..4], 4, 4)?,
            number(&s[5..7], 2, 2)?,
            number(&s[8..10], 2, 2)?,
        )
    } else {
        let mut it = s.split('.');
        let (d, m, y) = (it.next()?, it.next()?, it.next()?);
        if it.next().is_some() {
            return None;
        }
        (number(y, 4, 4)?, number(m, 1, 2)?, number(d, 1, 2)?)
    };
    ((1..=9999).contains(&y) && (1..=12).contains(&m) && (1..=days_in(y, m)).contains(&d))
        .then_some((y, m, d))
}

/// A zone's offset in milliseconds: `Z`, `+SS:DD`, `-SS:DD`, `+SSDD`, `-SSDD`, `+SS`, `-SS`.
fn zone(s: &str) -> Option<i64> {
    if s == "Z" {
        return Some(0);
    }
    let sign = match s.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let rest = &s[1..];
    let (h, m) = match rest.len() {
        2 => (number(rest, 2, 2)?, 0),
        4 => (number(&rest[0..2], 2, 2)?, number(&rest[2..4], 2, 2)?),
        5 if rest.as_bytes()[2] == b':' => (number(&rest[0..2], 2, 2)?, number(&rest[3..5], 2, 2)?),
        _ => return None,
    };
    (h <= 23 && m <= 59).then_some(sign * (h * HOUR + m * MINUTE))
}

/// `SS:DD`, `SS:DD:ss` or `SS:DD:ss.f…` (1–9 digits; below a millisecond dropped) and a zone, in milliseconds into the day and the zone's offset.
fn clock(s: &str) -> Option<(i64, i64)> {
    // The zone starts at a `Z`, or at a sign after the minutes.
    let cut = s
        .char_indices()
        .skip(5)
        .find(|&(_, c)| c == 'Z' || c == '+' || c == '-')
        .map_or(s.len(), |(i, _)| i);
    let (time, offset) = s.split_at(cut);
    let offset = if offset.is_empty() { 0 } else { zone(offset)? };
    let (hm, rest) = time.split_at(time.len().min(5));
    let b = hm.as_bytes();
    if hm.len() != 5 || b[2] != b':' {
        return None;
    }
    let (h, mi) = (number(&hm[0..2], 2, 2)?, number(&hm[3..5], 2, 2)?);
    let (sec, ms) = if rest.is_empty() {
        (0, 0)
    } else {
        let rest = rest.strip_prefix(':')?;
        let (whole, fraction) = match rest.split_once('.') {
            Some((w, f)) => (w, Some(f)),
            None => (rest, None),
        };
        let sec = number(whole, 2, 2)?;
        let ms = match fraction {
            None => 0,
            Some(f) => {
                if !(1..=9).contains(&f.len()) || !f.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                let three: String = f.chars().chain("000".chars()).take(3).collect();
                three.parse::<i64>().ok()?
            }
        };
        (sec, ms)
    };
    (h <= 23 && mi <= 59 && sec <= 59)
        .then_some((h * HOUR + mi * MINUTE + sec * SECOND + ms, offset))
}

/// An attribute's text as a moment (§3): blanks trimmed; a date, or a date
/// and a time (after `T` or one space) with an optional zone.
pub fn read(text: &str) -> Read {
    let s = text.trim_matches(|c: char| c == ' ' || c == '\t');
    if s.is_empty() {
        return Read::Empty;
    }
    // Every form is ASCII; the slicing below needs it (a Turkish letter must not split a character).
    if !s.is_ascii() {
        return Read::Unreadable;
    }
    let (day, time) = match s.find(['T', ' ']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    let Some((y, m, d)) = date(day) else {
        return Read::Unreadable;
    };
    let (into, offset) = match time {
        None => (0, 0),
        Some(t) => match clock(t) {
            Some(c) => c,
            None => return Read::Unreadable,
        },
    };
    Read::Moment((days_from_civil(y, m, d) * DAY + into - offset) as f64)
}

/// A moment written into an attribute (§3): `YYYY-AA-GG` at midnight (or
/// always when `date_only`), else `YYYY-AA-GGTSS:DD:ss` (and `.mmm` when it has milliseconds).
pub fn write(t: f64, date_only: bool) -> String {
    let (y, m, d, into) = parts(t as i64);
    let day = format!("{y:04}-{m:02}-{d:02}");
    if date_only || into == 0 {
        return day;
    }
    let (h, mi, s, ms) = (
        into / HOUR,
        into % HOUR / MINUTE,
        into % MINUTE / SECOND,
        into % SECOND,
    );
    if ms == 0 {
        format!("{day}T{h:02}:{mi:02}:{s:02}")
    } else {
        format!("{day}T{h:02}:{mi:02}:{s:02}.{ms:03}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(s: &str) -> f64 {
        read(s).moment().unwrap()
    }

    #[test]
    fn dates_and_times_read_as_the_calendar_says() {
        assert_eq!(ms("1970-01-01"), 0.0);
        assert_eq!(ms("02.01.1970"), DAY as f64);
        assert_eq!(ms("1969-12-31T23:59:59.999"), -1.0);
        assert_eq!(
            ms("2024-02-29 12:30"),
            ms("2024-02-29") + (12 * HOUR + 30 * MINUTE) as f64
        );
        assert_eq!(ms("2024-02-29T12:30:00+03:00"), ms("2024-02-29T09:30"));
        assert_eq!(ms("2024-02-29T12:30Z"), ms("2024-02-29T12:30"));
        assert_eq!(ms("0001-01-01"), -62_135_596_800_000.0);
        assert_eq!(read("2023-02-29"), Read::Unreadable);
        assert_eq!(read("  "), Read::Empty);
        assert_eq!(read("2024-01-01T24:00"), Read::Unreadable);
        assert_eq!(read("2024-01-01+03:00"), Read::Unreadable);
    }

    #[test]
    fn written_moments_read_back() {
        for s in [
            "2024-02-29",
            "1999-12-31T23:59:59",
            "0001-01-01T00:00:00.007",
        ] {
            assert_eq!(write(ms(s), false), s);
        }
        assert_eq!(write(ms("2024-02-29T08:00"), true), "2024-02-29");
    }
}
