//! A field's typed values read: numbers, dates, times, instants, UUIDs, JSON and bytes (fields.rs re-exports it).

use super::*;

/// JavaScript's white space (`String.prototype.trim`).
pub fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000d}'
            | ' '
            | '\u{00a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// `text.trim()`.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(is_js_space)
}

/// A letter folded the Turkish way (docs/adr/0178 §2): I is ı's, İ is i's,
/// any other its lowercase when that is one character.
pub(super) fn fold_char(c: char) -> char {
    match c {
        'I' => 'ı',
        'İ' => 'i',
        _ => {
            let mut low = c.to_lowercase();
            match (low.next(), low.next()) {
                (Some(l), None) => l,
                _ => c,
            }
        }
    }
}

/// `text` folded the Turkish way, letter by letter.
pub fn fold(text: &str) -> String {
    text.chars().map(fold_char).collect()
}

// ── Kinds ──────────────────────────────────────────────────────────────

/// An optional sign and what follows it: whether it was a minus.
pub(super) fn signed(s: &str) -> (bool, &str) {
    match s.as_bytes().first() {
        Some(b'+') => (false, &s[1..]),
        Some(b'-') => (true, &s[1..]),
        _ => (false, s),
    }
}

pub(super) fn digits(s: &str) -> bool {
    s.bytes().all(|b| b.is_ascii_digit())
}

/// A whole number's canonical text, or `Err` when it is past [`MAX_INTEGER`];
/// none when `s` is no whole number.
pub(super) fn integer(s: &str) -> Option<Result<String, ()>> {
    let (minus, rest) = signed(s);
    if rest.is_empty() || !digits(rest) {
        return None;
    }
    let rest = rest.trim_start_matches('0');
    if rest.is_empty() {
        return Some(Ok("0".to_owned()));
    }
    if rest.len() > 16 || rest.parse::<u64>().map_or(true, |n| n > MAX_INTEGER) {
        return Some(Err(()));
    }
    Some(Ok(if minus {
        format!("-{rest}")
    } else {
        rest.to_owned()
    }))
}

/// A decimal number as read: its canonical text, how many digits it was
/// written with and how many of them after the separator.
pub(super) struct Decimal {
    pub(super) text: String,
    pub(super) digits: usize,
    pub(super) fraction: usize,
}

pub(super) fn decimal(s: &str) -> Option<Decimal> {
    let (minus, rest) = signed(s);
    let (whole, fraction) = match rest.find(['.', ',']) {
        Some(i) => (&rest[..i], &rest[i + 1..]),
        None => (rest, ""),
    };
    if !digits(whole) || !digits(fraction) || (whole.is_empty() && fraction.is_empty()) {
        return None;
    }
    let count = whole.len() + fraction.len();
    let whole = match whole.trim_start_matches('0') {
        "" => "0",
        w => w,
    };
    let zero = whole == "0" && fraction.bytes().all(|b| b == b'0');
    let mut text = String::with_capacity(count + 2);
    if minus && !zero {
        text.push('-');
    }
    text.push_str(whole);
    if !fraction.is_empty() {
        text.push('.');
        text.push_str(fraction);
    }
    Some(Decimal {
        text,
        digits: count,
        fraction: fraction.len(),
    })
}

pub(super) fn leap(y: u32) -> bool {
    y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400))
}

pub(super) fn days_in(y: u32, m: u32) -> u32 {
    match m {
        2 if leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// A date's canonical text (YYYY-AA-GG) from YYYY-AA-GG or GG.AA.YYYY (day
/// and month one or two digits): a day of the calendar, year 1–9999.
pub(super) fn date(s: &str) -> Option<String> {
    let number = |t: &str, lo: usize, hi: usize| {
        (lo..=hi)
            .contains(&t.len())
            .then_some(t)
            .filter(|t| digits(t))
            .and_then(|t| t.parse::<u32>().ok())
    };
    let (y, m, d) = if s.len() == 10 && s.as_bytes()[4] == b'-' && s.as_bytes()[7] == b'-' {
        (
            number(&s[0..4], 4, 4)?,
            number(&s[5..7], 2, 2)?,
            number(&s[8..10], 2, 2)?,
        )
    } else {
        let mut parts = s.split('.');
        let (d, m, y) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        (number(y, 4, 4)?, number(m, 1, 2)?, number(d, 1, 2)?)
    };
    ((1..=9999).contains(&y) && (1..=12).contains(&m) && (1..=days_in(y, m)).contains(&d))
        .then(|| format!("{y:04}-{m:02}-{d:02}"))
}

/// A time of day's canonical text (SS:DD:SS) from SS:DD or SS:DD:SS (the hour one or two digits,
/// 0–23; minutes and seconds two, 0–59).
pub(super) fn time_of_day(s: &str) -> Option<String> {
    let mut parts = s.split(':');
    let (h, m) = (parts.next()?, parts.next()?);
    let sec = parts.next();
    if parts.next().is_some() {
        return None;
    }
    let number = |t: &str, lo: usize, hi: usize, most: u32| {
        (lo..=hi)
            .contains(&t.len())
            .then_some(t)
            .filter(|t| digits(t))
            .and_then(|t| t.parse::<u32>().ok())
            .filter(|v| *v <= most)
    };
    let (h, m) = (number(h, 1, 2, 23)?, number(m, 2, 2, 59)?);
    let sec = match sec {
        Some(t) => number(t, 2, 2, 59)?,
        None => 0,
    };
    Some(format!("{h:02}:{m:02}:{sec:02}"))
}

/// A date and time's canonical text (YYYY-AA-GGTSS:DD:SS): a date as `date` reads it, then a `T`
/// or a space and a time of day as `time_of_day` reads it; a date alone is its midnight.
pub(super) fn date_time(s: &str) -> Option<String> {
    let (day, clock) = match s.find(['T', ' ']) {
        Some(i) => (&s[..i], Some(js_trim(&s[i + 1..]))),
        None => (s, None),
    };
    let day = date(day)?;
    let clock = match clock {
        Some(c) => time_of_day(c)?,
        None => "00:00:00".to_owned(),
    };
    Some(format!("{day}T{clock}"))
}

/// A 64-bit whole number's canonical text (docs/adr/0629 §2), or `Err` past the 64-bit range; none when `s` is no
/// whole number.
pub(super) fn big_integer(s: &str) -> Option<Result<String, ()>> {
    let (minus, rest) = signed(s);
    if rest.is_empty() || !digits(rest) {
        return None;
    }
    let rest = rest.trim_start_matches('0');
    if rest.is_empty() {
        return Some(Ok("0".to_owned()));
    }
    let text = if minus {
        format!("-{rest}")
    } else {
        rest.to_owned()
    };
    Some(if rest.len() <= 19 && text.parse::<i64>().is_ok() {
        Ok(text)
    } else {
        Err(())
    })
}

/// An instant's canonical text (docs/adr/0629 §2): a date as `date` reads it, a `T` or a space, a time of day
/// `S:DD`, `SS:DD` or `SS:DD:SS` with at most nine fraction digits, and its offset from UTC: `Z`, `±SS:DD`, `±SSDD` or
/// `±SS`, at most 18 hours. The fraction's trailing zeros are dropped; a zero offset is `Z`.
pub(super) fn instant(s: &str) -> Option<String> {
    let i = s.find(['T', 't', ' '])?;
    let day = date(&s[..i])?;
    let rest = js_trim(&s[i + 1..]);
    let (clock, minutes) = if let Some(c) = rest.strip_suffix(['Z', 'z']) {
        (js_trim(c), 0i32)
    } else {
        let at = rest.rfind(['+', '-'])?;
        let (clock, zone) = (js_trim(&rest[..at]), &rest[at..]);
        let sign = if zone.starts_with('-') { -1 } else { 1 };
        let zone = &zone[1..];
        let (h, m) = match zone.len() {
            2 => (zone, "00"),
            4 => (&zone[..2], &zone[2..]),
            5 if zone.as_bytes()[2] == b':' => (&zone[..2], &zone[3..]),
            _ => return None,
        };
        if !digits(h) || !digits(m) {
            return None;
        }
        let (h, m): (i32, i32) = (h.parse().ok()?, m.parse().ok()?);
        if m > 59 || h * 60 + m > 18 * 60 {
            return None;
        }
        (clock, sign * (h * 60 + m))
    };
    let (base, fraction) = match clock.split_once('.') {
        // A fraction follows the seconds only.
        Some((b, f)) if b.matches(':').count() == 2 => (b, Some(f)),
        Some(_) => return None,
        None => (clock, None),
    };
    let base = time_of_day(base)?;
    let fraction = match fraction {
        Some(f) if (1..=9).contains(&f.len()) && digits(f) => f.trim_end_matches('0'),
        Some(_) => return None,
        None => "",
    };
    let mut out = format!("{day}T{base}");
    if !fraction.is_empty() {
        out.push('.');
        out.push_str(fraction);
    }
    if minutes == 0 {
        out.push('Z');
    } else {
        let m = minutes.abs();
        out.push_str(&format!(
            "{}{:02}:{:02}",
            if minutes < 0 { '-' } else { '+' },
            m / 60,
            m % 60
        ));
    }
    Some(out)
}

/// Days since 1970-01-01 of a day of the proleptic Gregorian calendar (Howard Hinnant's `days_from_civil`).
pub(super) fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// A canonical instant's moment: its seconds since 1970-01-01T00:00:00Z and its nanoseconds; none for a text that is
/// not one.
pub fn instant_moment(v: &str) -> Option<(i64, u32)> {
    let canonical = instant(v)?;
    let b = canonical.as_bytes();
    let n = |a: usize, z: usize| canonical[a..z].parse::<i64>().ok();
    let (y, mo, d) = (n(0, 4)?, n(5, 7)?, n(8, 10)?);
    let (h, mi, sec) = (n(11, 13)?, n(14, 16)?, n(17, 19)?);
    let mut at = 19;
    let mut nanos = 0u32;
    if b.get(19) == Some(&b'.') {
        let end = canonical[20..]
            .find(|c: char| !c.is_ascii_digit())
            .map_or(canonical.len(), |e| 20 + e);
        let digits = &canonical[20..end];
        nanos = format!("{digits:0<9}").parse().ok()?;
        at = end;
    }
    let offset = match &canonical[at..] {
        "Z" => 0,
        z => {
            let sign = if z.starts_with('-') { -1 } else { 1 };
            sign * (z[1..3].parse::<i64>().ok()? * 60 + z[4..6].parse::<i64>().ok()?)
        }
    };
    let seconds = days_from_civil(y, mo, d) * 86_400 + h * 3600 + mi * 60 + sec - offset * 60;
    Some((seconds, nanos))
}

/// The day of the proleptic Gregorian calendar `days` after 1970-01-01 (Howard Hinnant's `civil_from_days`).
pub(super) fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// An instant written in UTC (docs/adr/0629 §4: what a file holds): `YYYY-AA-GGTSS:DD:SS[.k]Z`, the same moment; none
/// for a text that is no instant, or one whose UTC day is outside the years 1–9999.
pub fn instant_utc(v: &str) -> Option<String> {
    let (seconds, nanos) = instant_moment(v)?;
    let (y, m, d) = civil_from_days(seconds.div_euclid(86_400));
    if !(1..=9999).contains(&y) {
        return None;
    }
    let s = seconds.rem_euclid(86_400);
    let mut out = format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}",
        s / 3600,
        s % 3600 / 60,
        s % 60
    );
    if nanos > 0 {
        let f = format!("{nanos:09}");
        out.push('.');
        out.push_str(f.trim_end_matches('0'));
    }
    out.push('Z');
    Some(out)
}

/// Two instants' order by their moments (docs/adr/0629 §2: the same moment with another offset is equal); none when
/// either is not one.
pub fn compare_instants(a: &str, b: &str) -> Option<Ordering> {
    Some(instant_moment(a)?.cmp(&instant_moment(b)?))
}

/// A UUID's canonical text (docs/adr/0629 §2): 32 hexadecimal digits with or without the hyphens of 8-4-4-4-12, in
/// braces or after `urn:uuid:`, written lowercase with the hyphens.
pub(super) fn uuid(s: &str) -> Option<String> {
    let s = match s.get(..9) {
        Some(head) if s.len() > 9 && head.eq_ignore_ascii_case("urn:uuid:") => &s[9..],
        _ => s,
    };
    let s = s
        .strip_prefix('{')
        .and_then(|t| t.strip_suffix('}'))
        .unwrap_or(s);
    let hex: String = match s.len() {
        32 => s.to_owned(),
        36 => {
            let b = s.as_bytes();
            if [8, 13, 18, 23].iter().any(|&i| b[i] != b'-') {
                return None;
            }
            s.replace('-', "")
        }
        _ => return None,
    };
    if hex.len() != 32 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let h = hex.to_ascii_lowercase();
    Some(format!(
        "{}-{}-{}-{}-{}",
        &h[0..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..32]
    ))
}

/// Why a JSON text is refused.
pub(super) enum JsonFault {
    Syntax,
    Deep,
}

/// A JSON value's canonical text (docs/adr/0629 §2, RFC 8259): its insignificant white space dropped, its numbers and
/// strings as written.
pub(super) fn json(s: &str) -> Result<String, JsonFault> {
    struct Scan<'a> {
        b: &'a [u8],
        at: usize,
        out: String,
    }
    impl Scan<'_> {
        fn space(&mut self) {
            while matches!(self.b.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
                self.at += 1;
            }
        }
        fn value(&mut self, depth: usize) -> Result<(), JsonFault> {
            self.space();
            match self.b.get(self.at) {
                Some(b'{') | Some(b'[') if depth >= MAX_JSON_DEPTH => Err(JsonFault::Deep),
                Some(b'{') => {
                    self.at += 1;
                    self.out.push('{');
                    self.space();
                    if self.b.get(self.at) == Some(&b'}') {
                        self.at += 1;
                        self.out.push('}');
                        return Ok(());
                    }
                    loop {
                        self.space();
                        self.string()?;
                        self.space();
                        if self.b.get(self.at) != Some(&b':') {
                            return Err(JsonFault::Syntax);
                        }
                        self.at += 1;
                        self.out.push(':');
                        self.value(depth + 1)?;
                        self.space();
                        match self.b.get(self.at) {
                            Some(b',') => {
                                self.at += 1;
                                self.out.push(',');
                            }
                            Some(b'}') => {
                                self.at += 1;
                                self.out.push('}');
                                return Ok(());
                            }
                            _ => return Err(JsonFault::Syntax),
                        }
                    }
                }
                Some(b'[') => {
                    self.at += 1;
                    self.out.push('[');
                    self.space();
                    if self.b.get(self.at) == Some(&b']') {
                        self.at += 1;
                        self.out.push(']');
                        return Ok(());
                    }
                    loop {
                        self.value(depth + 1)?;
                        self.space();
                        match self.b.get(self.at) {
                            Some(b',') => {
                                self.at += 1;
                                self.out.push(',');
                            }
                            Some(b']') => {
                                self.at += 1;
                                self.out.push(']');
                                return Ok(());
                            }
                            _ => return Err(JsonFault::Syntax),
                        }
                    }
                }
                Some(b'"') => self.string(),
                Some(b't') => self.word("true"),
                Some(b'f') => self.word("false"),
                Some(b'n') => self.word("null"),
                Some(b'-' | b'0'..=b'9') => self.number(),
                _ => Err(JsonFault::Syntax),
            }
        }
        fn word(&mut self, w: &str) -> Result<(), JsonFault> {
            if self.b[self.at..].starts_with(w.as_bytes()) {
                self.at += w.len();
                self.out.push_str(w);
                Ok(())
            } else {
                Err(JsonFault::Syntax)
            }
        }
        fn number(&mut self) -> Result<(), JsonFault> {
            let start = self.at;
            let digits = |s: &mut Self| {
                let from = s.at;
                while s.b.get(s.at).is_some_and(u8::is_ascii_digit) {
                    s.at += 1;
                }
                s.at > from
            };
            if self.b.get(self.at) == Some(&b'-') {
                self.at += 1;
            }
            match self.b.get(self.at) {
                Some(b'0') => self.at += 1,
                Some(b'1'..=b'9') => {
                    digits(self);
                }
                _ => return Err(JsonFault::Syntax),
            }
            if self.b.get(self.at) == Some(&b'.') {
                self.at += 1;
                if !digits(self) {
                    return Err(JsonFault::Syntax);
                }
            }
            if matches!(self.b.get(self.at), Some(b'e' | b'E')) {
                self.at += 1;
                if matches!(self.b.get(self.at), Some(b'+' | b'-')) {
                    self.at += 1;
                }
                if !digits(self) {
                    return Err(JsonFault::Syntax);
                }
            }
            self.out.push_str(
                std::str::from_utf8(&self.b[start..self.at]).map_err(|_| JsonFault::Syntax)?,
            );
            Ok(())
        }
        fn string(&mut self) -> Result<(), JsonFault> {
            if self.b.get(self.at) != Some(&b'"') {
                return Err(JsonFault::Syntax);
            }
            let start = self.at;
            self.at += 1;
            loop {
                match self.b.get(self.at) {
                    None => return Err(JsonFault::Syntax),
                    Some(b'"') => {
                        self.at += 1;
                        break;
                    }
                    Some(b'\\') => {
                        self.at += 1;
                        match self.b.get(self.at) {
                            Some(b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't') => {
                                self.at += 1
                            }
                            Some(b'u') => {
                                let hex = self
                                    .b
                                    .get(self.at + 1..self.at + 5)
                                    .ok_or(JsonFault::Syntax)?;
                                if !hex.iter().all(u8::is_ascii_hexdigit) {
                                    return Err(JsonFault::Syntax);
                                }
                                self.at += 5;
                            }
                            _ => return Err(JsonFault::Syntax),
                        }
                    }
                    Some(c) if *c < 0x20 => return Err(JsonFault::Syntax),
                    Some(_) => self.at += 1,
                }
            }
            self.out.push_str(
                std::str::from_utf8(&self.b[start..self.at]).map_err(|_| JsonFault::Syntax)?,
            );
            Ok(())
        }
    }
    let mut scan = Scan {
        b: s.as_bytes(),
        at: 0,
        out: String::with_capacity(s.len()),
    };
    scan.value(0)?;
    scan.space();
    if scan.at != scan.b.len() {
        return Err(JsonFault::Syntax);
    }
    Ok(scan.out)
}

/// A binary value's bytes from base64 (RFC 4648, the standard alphabet; the padding may be left out, white space is
/// skipped); none when it is not base64.
pub fn binary_bytes(s: &str) -> Option<Vec<u8>> {
    let t: String = s.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    let padded = match t.len() % 4 {
        0 => t,
        2 => format!("{t}=="),
        3 => format!("{t}="),
        _ => return None,
    };
    crate::encoding::base64_decode(&padded)
}

pub(super) fn boolean(s: &str) -> Option<&'static str> {
    match fold(s).as_str() {
        "evet" | "true" | "1" => Some("true"),
        "hayır" | "false" | "0" => Some("false"),
        _ => None,
    }
}

/// Two decimal numbers' order by their exact values; none when either is
/// not one.
pub fn compare_decimals(a: &str, b: &str) -> Option<Ordering> {
    // (sign, whole without leading zeros, fraction without trailing zeros)
    fn parts(s: &str) -> Option<(i8, String, String)> {
        let d = decimal(s)?;
        let (minus, rest) = signed(&d.text);
        let (whole, fraction) = rest.split_once('.').unwrap_or((rest, ""));
        let fraction = fraction.trim_end_matches('0');
        let sign = if whole == "0" && fraction.is_empty() {
            0
        } else if minus {
            -1
        } else {
            1
        };
        Some((sign, whole.to_owned(), fraction.to_owned()))
    }
    let (sa, wa, fa) = parts(a)?;
    let (sb, wb, fb) = parts(b)?;
    let magnitude = wa
        .len()
        .cmp(&wb.len())
        .then_with(|| wa.cmp(&wb))
        .then_with(|| fa.cmp(&fb));
    Some(sa.cmp(&sb).then(if sa < 0 {
        magnitude.reverse()
    } else {
        magnitude
    }))
}
