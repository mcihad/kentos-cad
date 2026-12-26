//! The grammar of typed point input: the value field beside the cursor and the
//! command line send the same text to a tool.
//!
//! ```text
//! 486512.34,4420118.9   X, then Y (also ; or a space): absolute, or from the last point where the caller says
//!                       so (input beside the cursor, docs/adr/9505 §1)
//! #12.5,-3              absolute whatever the caller says; #25<45 from the origin
//! *12.5,-3              absolute in the world, whatever the user coordinate system (tools/ucs.rs); @*12.5,-3 too
//! @12.5,-3              relative to the last point: east, then north
//! @                     the last point itself
//! @25<45                distance<angle (the @ may be left out), from east counter-clockwise, in the
//!                       project's angle unit (docs/adr/0165 §4)
//! 18.4                  a distance along the tracking line, else towards the cursor
//! 2.5m  250cm  0.4km    a length with its metric unit, in any project (docs/adr/0266 §1)
//! (12.5+3*2)            a sum in brackets wherever a number goes (docs/adr/0266 §2)
//! ```
//!
//! The shared cases in `fixtures/point-input/v1/cases.json` hold this reader
//! to its answers (docs/adr/0021). The grammar
//! is kept to the character:
//!
//! - `trim()` and `\s` are ECMAScript's white space and line terminators, not
//!   Rust's `char::is_whitespace`: U+FEFF is one, U+0085 is not;
//! - `\d` is an ASCII digit; a number is `[-+]?(\d+(\.\d*)?|\.\d+)`, nothing else
//!   (no exponent; the whole part or the fraction may be left out, `.5` and `5.`);
//! - a number reads as JavaScript's `Number()` reads it: both round to the
//!   nearest double.

use crate::tools::point_input::{Angles, polar_point_in, relative_point, toward_point};
use crate::vec2::Vec2;
pub use kentos_num::text::{is_white, trim_white};

/// A typed length: a number in the drawing's unit, feet and inches with
/// their marks (docs/adr/0262 §3), held in inches, or a number with its
/// metric unit (`mm`, `cm`, `m`, `km`; docs/adr/0266 §1), held in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Len {
    Unit(f64),
    Inches(f64),
    Metres(f64),
}

impl Len {
    /// Metres: the unit's through `metres`, inches exactly (× 254 ÷ 10000), metres as they are.
    pub fn metres(self, metres: impl Fn(f64) -> f64) -> f64 {
        match self {
            Len::Unit(v) => metres(v),
            Len::Inches(v) => v * 254.0 / 10_000.0,
            Len::Metres(v) => v,
        }
    }
}

/// What typed point text says, before it is placed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointText {
    /// `X,Y` with no mark, east then north: absolute, or the differences from the last point ([`Pairs`]).
    Pair(Len, Len),
    /// `#X,Y`: an absolute point whatever [`Pairs`] says.
    Absolute(Len, Len),
    /// `@dX,dY`: the last point moved by the differences.
    Relative { dx: Len, dy: Len },
    /// `@`: the last point.
    Last,
    /// `#distance<angle`: from the origin.
    AbsolutePolar { distance: Len, angle: f64 },
    /// `@distance<angle`: from the last point, the angle as typed (its way
    /// and unit are the project's, [`Angles`]).
    Polar { distance: Len, angle: f64 },
    /// A bare number: that far along the tracking line, else towards the cursor.
    Distance(Len),
}

/// What a pair typed with no mark is once there is a last point (docs/adr/9505 §1). Without a last point it is
/// absolute either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pairs {
    #[default]
    Absolute,
    /// The differences from the last point, as input beside the cursor reads them.
    Relative,
}

/// Reads point text; `None` when it is none of the forms. The forms are tried
/// in this order: marked absolute, relative, polar, pair, distance.
pub fn parse_point_text(text: &str) -> Option<PointText> {
    let t = trim_white(text);
    // A semicolon separates the two coordinates, or '<' separates distance and angle:
    // commas can then unambiguously be decimal marks. Ordinary '10,20' remains X,Y.
    let localized;
    let t = if t.contains(';') || t.contains('<') {
        localized = decimal_commas(t, usize::MAX);
        localized.as_str()
    } else {
        t
    };
    if let Some(rest) = t.strip_prefix('#') {
        return pair(rest)
            .map(|(x, y)| PointText::Absolute(x, y))
            .or_else(|| {
                polar(rest).map(|(distance, angle)| PointText::AbsolutePolar { distance, angle })
            });
    }
    if t == "@" {
        return Some(PointText::Last);
    }
    if let Some(rest) = t.strip_prefix('@')
        && let Some((dx, dy)) = pair(rest)
    {
        return Some(PointText::Relative { dx, dy });
    }
    if let Some((distance, angle)) = polar(t.strip_prefix('@').unwrap_or(t)) {
        return Some(PointText::Polar { distance, angle });
    }
    if let Some((x, y)) = pair(t) {
        return Some(PointText::Pair(x, y));
    }
    whole_len(t).map(PointText::Distance)
}

/// [`point_from_text`] in a project's way: the typed lengths and
/// coordinates turned into metres by `metres` (a local project's drawing
/// unit, docs/adr/0165 §2), a polar angle in its type's way and its angle
/// unit (`angles`, §4), an unmarked pair as `pairs` says.
pub fn point_from_text_in(
    text: &str,
    pairs: Pairs,
    last: Option<Vec2>,
    cursor: Option<Vec2>,
    along: impl FnOnce(f64) -> Option<Vec2>,
    metres: impl Fn(f64) -> f64,
    angles: Angles,
) -> Option<Vec2> {
    let m = |l: Len| l.metres(&metres);
    match parse_point_text(text)? {
        PointText::Relative { dx, dy } => last.map(|last| relative_point(last, m(dx), m(dy))),
        PointText::Polar { distance, angle } => {
            last.map(|last| polar_point_in(last, m(distance), angle, angles))
        }
        PointText::Pair(dx, dy) if pairs == Pairs::Relative && last.is_some() => {
            last.map(|last| relative_point(last, m(dx), m(dy)))
        }
        PointText::Pair(x, y) | PointText::Absolute(x, y) => Some(Vec2::new(m(x), m(y))),
        PointText::Last => last,
        PointText::AbsolutePolar { distance, angle } => Some(polar_point_in(
            Vec2::new(0.0, 0.0),
            m(distance),
            angle,
            angles,
        )),
        PointText::Distance(d) => {
            let d = m(d);
            along(d).or_else(|| toward_point(last?, cursor?, d))
        }
    }
}

/// The first `most` commas of the text taken for decimal points. A decimal comma stands between two digits (`2,5`);
/// any other stays a comma, so `10,;20` and `5,` are still slips although `5.` is a number.
fn decimal_commas(t: &str, most: usize) -> String {
    let bytes = t.as_bytes();
    let digit = |i: Option<usize>| i.and_then(|i| bytes.get(i)).is_some_and(u8::is_ascii_digit);
    let mut left = most;
    t.char_indices()
        .map(|(i, c)| {
            if c == ',' && left > 0 && digit(i.checked_sub(1)) && digit(Some(i + 1)) {
                left -= 1;
                '.'
            } else {
                c
            }
        })
        .collect()
}

/// A single typed number (a length, a radius, an angle): a decimal comma is
/// taken for the point, once.
pub fn parse_number(text: &str) -> Option<f64> {
    whole(&decimal_commas(trim_white(text), 1))
}

/// A single typed length (docs/adr/0262 §3): a number in the drawing's
/// unit (a decimal comma taken for the point, once, as [`parse_number`]),
/// or feet and inches with their marks. A single field also accepts the
/// displayed unit separated by whitespace and decimal `in`/`ft` suffixes.
/// This does not extend the legacy coordinate/pair grammar (`whole_len`).
pub fn parse_length(text: &str) -> Option<Len> {
    let t = trim_white(text);
    if let Some((inches, "")) = crate::tools::imperial::feet_inches(t) {
        return Some(Len::Inches(inches));
    }
    let normalized = decimal_commas(t, 1);
    if let Some(value) = whole_len(&normalized) {
        return Some(value);
    }
    let (value, rest) = number(&normalized)?;
    let unit = rest.trim_start_matches(is_white);
    match unit {
        "in" => Some(Len::Inches(value)),
        "ft" => Some(Len::Inches(value * crate::tools::imperial::INCHES_PER_FOOT)),
        _ => METRIC
            .iter()
            .find_map(|(mark, metres)| (unit == *mark).then(|| Len::Metres(metres(value)))),
    }
}

/// Two typed lengths as a pair of numbers is written (`a,b`, `a;b` or `a b`), each in the drawing's unit, with its
/// own unit or a sum in brackets (docs/adr/0266): what a tool's two-length field (spacings, a size, two distances)
/// reads.
pub fn parse_length_pair(text: &str) -> Option<(Len, Len)> {
    pair(trim_white(text))
}

/// A single number as the point grammar writes it (no decimal comma), white space round it; the angle of lock text `<45`
/// (docs/adr/0166 §6) is read with it.
pub fn parse_plain_number(text: &str) -> Option<f64> {
    whole(trim_white(text))
}

/// `#ad`: a point's name typed for its place (docs/adr/0152 §4), the name
/// after the `#` without the spaces round it; none for any other text, an
/// empty name, or a marked coordinate (`#12,5`, docs/adr/9505 §1). The application finds the point.
pub fn point_name(text: &str) -> Option<&str> {
    let name = trim_white(trim_white(text).strip_prefix('#')?);
    (!name.is_empty() && parse_point_text(text).is_none()).then_some(name)
}

/// `[-+]?(?:\d+(?:\.\d*)?|\.\d+)` at the start of `s`, or a sum in brackets
/// (docs/adr/0266 §2): the number and what follows it. Greedy is exact here:
/// what may follow a number in every form is never a digit or a point, so a
/// shorter number could not match either.
fn number(s: &str) -> Option<(f64, &str)> {
    let sign = usize::from(matches!(s.as_bytes().first(), Some(b'+' | b'-')));
    if s[sign..].starts_with('(') {
        let (value, rest) = bracket(&s[sign..])?;
        let value = if s.starts_with('-') { -value } else { value };
        return value.is_finite().then_some((value, rest));
    }
    decimal(s)
}

/// The plain decimal number of [`number`].
fn decimal(s: &str) -> Option<(f64, &str)> {
    let bytes = s.as_bytes();
    let mut end = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let digits = |from: usize| {
        bytes[from..]
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .count()
    };
    let whole = digits(end);
    end += whole;
    if bytes.get(end) == Some(&b'.') {
        let fraction = digits(end + 1);
        if whole == 0 && fraction == 0 {
            return None;
        }
        end += 1 + fraction;
    } else if whole == 0 {
        return None;
    }
    // ASCII up to `end`, so the split is on a character boundary. Rust reads
    // the sign, the digits and the point as Number() does, correctly rounded.
    let value = s[..end].parse::<f64>().ok()?;
    Some((value, &s[end..]))
}

/// The deepest brackets a sum may nest: deeper text is no number.
const MAX_DEPTH: usize = 16;

/// `( SUM )` at the start of `s` (docs/adr/0266 §2): `+`, `-`, `*`, `/`,
/// a sign before a term, brackets inside, white space between; the value
/// and what follows the closing bracket. Division by zero, a value that is
/// not finite, and anything else in the brackets give none.
fn bracket(s: &str) -> Option<(f64, &str)> {
    let mut p = Sum { s, at: 0, depth: 0 };
    let v = p.factor()?;
    Some((v, &s[p.at..]))
}

struct Sum<'a> {
    s: &'a str,
    at: usize,
    depth: usize,
}

impl Sum<'_> {
    fn blank(&mut self) {
        let rest = &self.s[self.at..];
        self.at += rest.len() - rest.trim_start_matches(is_white).len();
    }

    fn peek(&mut self) -> Option<u8> {
        self.blank();
        self.s.as_bytes().get(self.at).copied()
    }

    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        while let Some(op @ (b'+' | b'-')) = self.peek() {
            self.at += 1;
            let w = self.product()?;
            v = if op == b'+' { v + w } else { v - w };
        }
        v.is_finite().then_some(v)
    }

    fn product(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        while let Some(op @ (b'*' | b'/')) = self.peek() {
            self.at += 1;
            let w = self.factor()?;
            if op == b'/' && w == 0.0 {
                return None;
            }
            v = if op == b'*' { v * w } else { v / w };
        }
        v.is_finite().then_some(v)
    }

    fn factor(&mut self) -> Option<f64> {
        match self.peek()? {
            b'-' | b'+' => {
                let minus = self.s.as_bytes()[self.at] == b'-';
                self.at += 1;
                let v = self.factor()?;
                Some(if minus { -v } else { v })
            }
            b'(' => {
                self.depth += 1;
                if self.depth > MAX_DEPTH {
                    return None;
                }
                self.at += 1;
                let v = self.sum()?;
                if self.peek()? != b')' {
                    return None;
                }
                self.at += 1;
                self.depth -= 1;
                Some(v)
            }
            _ => {
                let (v, rest) = decimal(&self.s[self.at..])?;
                self.at = self.s.len() - rest.len();
                Some(v)
            }
        }
    }
}

/// `^NUM$`.
fn whole(s: &str) -> Option<f64> {
    number(s).and_then(|(value, rest)| rest.is_empty().then_some(value))
}

/// A length at the start of `s`: feet and inches with their marks first
/// (they start like a number), else a number in the unit, or with its metric
/// unit right after it (`mm`, `cm`, `m`, `km`; not followed by a letter).
fn length(s: &str) -> Option<(Len, &str)> {
    if let Some((inches, rest)) = crate::tools::imperial::feet_inches(s) {
        return Some((Len::Inches(inches), rest));
    }
    let (v, rest) = number(s)?;
    for (mark, metres) in METRIC {
        if let Some(after) = rest.strip_prefix(mark)
            && !after.starts_with(|c: char| c.is_alphabetic())
        {
            return Some((Len::Metres(metres(v)), after));
        }
    }
    Some((Len::Unit(v), rest))
}

/// A metric unit's mark and how a number in it becomes metres.
type Metric = (&'static str, fn(f64) -> f64);

/// The metric units a typed length may carry, longest first, and their metres (a division for the smaller
/// ones, so 1mm is 0.001 exactly as typed).
const METRIC: [Metric; 4] = [
    ("mm", |v| v / 1000.0),
    ("cm", |v| v / 100.0),
    ("km", |v| v * 1000.0),
    ("m", |v| v),
];

/// `^LEN$`.
fn whole_len(s: &str) -> Option<Len> {
    length(s).and_then(|(value, rest)| rest.is_empty().then_some(value))
}

/// `^NUM\s*[,; ]\s*NUM$`: between the numbers white space and exactly one
/// separator; a plain space can be that separator.
fn pair(s: &str) -> Option<(Len, Len)> {
    let (a, rest) = length(s)?;
    whole_len(separated(rest)?).map(|b| (a, b))
}

/// What follows the gap after a number, `\s*[,; ]\s*`: white space and exactly one separator, a plain space being one;
/// none when the gap is not that.
fn separated(rest: &str) -> Option<&str> {
    let between = rest.len()
        - rest
            .trim_start_matches(|c| is_white(c) || c == ',' || c == ';')
            .len();
    let (gap, rest) = rest.split_at(between);
    let marks = gap.chars().filter(|&c| c == ',' || c == ';').count();
    let one = match marks {
        0 => gap.contains(' '),
        1 => true,
        _ => false,
    };
    one.then_some(rest)
}

/// A displacement typed with its rise, `dX,dY,dZ` or `@dX,dY,dZ`; also a point marked `#` or `*` (Taşı's Yer değiştirme, docs/adr/9407 decision 34):
/// the text of its two plan lengths, a pair as [`parse_point_text`] reads it, and the rise. The three are separated as
/// a pair's two are; with a semicolon a comma is a decimal mark. None for any other text: a pair has no rise, and a
/// polar form's comma is its angle's decimal mark.
pub fn split_rise(text: &str) -> Option<(&str, Len)> {
    let t = trim_white(text);
    if t.contains('<') {
        return None;
    }
    // A comma and a point are one byte each: the places in the localized text are the text's.
    let localized;
    let s = if t.contains(';') {
        localized = decimal_commas(t, usize::MAX);
        localized.as_str()
    } else {
        t
    };
    let (_, rest) = length(s.strip_prefix(['@', '#', '*']).unwrap_or(s))?;
    let (_, rest) = length(separated(rest)?)?;
    let rise = whole_len(separated(rest)?)?;
    Some((&t[..t.len() - rest.len()], rise))
}

/// `^NUM\s*<\s*NUM$`.
fn polar(s: &str) -> Option<(Len, f64)> {
    let (a, rest) = length(s)?;
    let between = rest.len() - rest.trim_start_matches(|c| is_white(c) || c == '<').len();
    let (gap, rest) = rest.split_at(between);
    if gap.chars().filter(|&c| c == '<').count() != 1 {
        return None;
    }
    whole(rest).map(|b| (a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAST: Vec2 = Vec2::new(100.0, 200.0);

    fn point(text: &str, last: Option<Vec2>, cursor: Option<Vec2>) -> Option<Vec2> {
        point_from_text_in(
            text,
            Pairs::Absolute,
            last,
            cursor,
            |_| None,
            |v| v,
            Angles::default(),
        )
    }

    /// Taşı's Yer değiştirme with its rise (docs/adr/9407 decision 34): the plan pair's text and the third length.
    #[test]
    fn a_displacement_s_rise_is_its_third_length() {
        assert_eq!(
            split_rise("12.5,-7.25,1.5"),
            Some(("12.5,-7.25", Len::Unit(1.5)))
        );
        assert_eq!(
            split_rise(" @12.5,-7.25,-0.5 "),
            Some(("@12.5,-7.25", Len::Unit(-0.5)))
        );
        // With semicolons a comma is a decimal mark; spaces separate too; a length keeps its unit.
        assert_eq!(
            split_rise("12,5;-7,25;1,5"),
            Some(("12,5;-7,25", Len::Unit(1.5)))
        );
        assert_eq!(
            split_rise("12.5 -7.25 250cm"),
            Some(("12.5 -7.25", Len::Metres(2.5)))
        );
        // A pair has no rise; a polar form's comma is its angle's; four numbers, or two separators in a gap, are none.
        assert_eq!(split_rise("12.5,-7.25"), None);
        assert_eq!(split_rise("@10<45,5"), None);
        assert_eq!(split_rise("1,2,3,4"), None);
        assert_eq!(split_rise("1,,2,3"), None);
        // The pair's text reads as the pair it is.
        let (pair, _) = split_rise("12,5;-7,25;1,5").unwrap();
        assert_eq!(
            parse_point_text(pair),
            Some(PointText::Pair(Len::Unit(12.5), Len::Unit(-7.25)))
        );
    }

    /// A point typed with its Z, `Y,X,Z`: the point's text reads as the point it is, the third
    /// number is its Z; the same separators as a pair's, the Z's sign and unit kept. Two numbers have none.
    #[test]
    fn a_typed_point_s_z_is_its_third_number() {
        for (text, point, z) in [
            (
                "486512.34,4420118.9,1043.25",
                "486512.34,4420118.9",
                Len::Unit(1043.25),
            ),
            (
                "486512,34;4420118,9;-2,5",
                "486512,34;4420118,9",
                Len::Unit(-2.5),
            ),
            (
                "486512.34 4420118.9 +12",
                "486512.34 4420118.9",
                Len::Unit(12.0),
            ),
            (
                "486512.34, 4420118.9, 250cm",
                "486512.34, 4420118.9",
                Len::Metres(2.5),
            ),
        ] {
            let (pair, rise) = split_rise(text).expect(text);
            assert_eq!((pair, rise), (point, z), "{text}");
            assert!(
                matches!(parse_point_text(pair), Some(PointText::Pair(..))),
                "{text}"
            );
        }
        assert_eq!(split_rise("486512.34,4420118.9"), None);
        // The point grammar itself reads three numbers as no point: a tool that takes no Z refuses them.
        assert_eq!(parse_point_text("1,2,3"), None);
    }

    #[test]
    fn the_four_forms_in_their_order() {
        assert_eq!(
            parse_point_text("486512.34,4420118.9"),
            Some(PointText::Pair(Len::Unit(486512.34), Len::Unit(4420118.9)))
        );
        assert_eq!(
            parse_point_text("@5,-3"),
            Some(PointText::Relative {
                dx: Len::Unit(5.0),
                dy: Len::Unit(-3.0)
            })
        );
        assert_eq!(
            parse_point_text("25<45"),
            Some(PointText::Polar {
                distance: Len::Unit(25.0),
                angle: 45.0
            })
        );
        assert_eq!(
            parse_point_text(" -4 "),
            Some(PointText::Distance(Len::Unit(-4.0)))
        );
        assert_eq!(parse_point_text("abc"), None);
    }

    /// A pair with no mark is from the last point where the caller says so; the marks say it themselves (docs/adr/9505 §1).
    #[test]
    fn a_pair_is_relative_only_when_asked_and_after_a_point() {
        let read = |text: &str, last: Option<Vec2>| {
            point_from_text_in(
                text,
                Pairs::Relative,
                last,
                None,
                |_| None,
                |v| v,
                Angles::default(),
            )
        };
        assert_eq!(read("5,-3", Some(LAST)), Some(Vec2::new(105.0, 197.0)));
        assert_eq!(read("5,-3", None), Some(Vec2::new(5.0, -3.0)));
        assert_eq!(read("#5,-3", Some(LAST)), Some(Vec2::new(5.0, -3.0)));
        assert_eq!(read("#10<0", Some(LAST)), Some(Vec2::new(10.0, 0.0)));
        assert_eq!(read("@5,-3", Some(LAST)), Some(Vec2::new(105.0, 197.0)));
        assert_eq!(read("@", Some(LAST)), Some(LAST));
        assert_eq!(read("@", None), None);
        assert_eq!(point("5,-3", Some(LAST), None), Some(Vec2::new(5.0, -3.0)));
        assert_eq!(point_name("#5,-3"), None);
        assert_eq!(point_name("#5"), Some("5"));
    }

    #[test]
    fn relative_and_polar_need_a_last_point_and_do_not_fall_through() {
        assert_eq!(
            point("@5,-3", Some(LAST), None),
            Some(Vec2::new(105.0, 197.0))
        );
        assert_eq!(point("@5,-3", None, None), None);
        assert_eq!(point("10<0", None, Some(LAST)), None);
    }

    #[test]
    fn a_distance_follows_tracking_first_then_the_cursor() {
        let cursor = Some(Vec2::new(110.0, 200.0));
        assert_eq!(
            point("5", Some(LAST), cursor),
            Some(Vec2::new(105.0, 200.0))
        );
        let tracked = point_from_text_in(
            "5",
            Pairs::Absolute,
            Some(LAST),
            cursor,
            |d| Some(Vec2::new(0.0, d)),
            |v| v,
            Angles::default(),
        );
        assert_eq!(tracked, Some(Vec2::new(0.0, 5.0)));
        assert_eq!(point("5", Some(LAST), None), None);
        assert_eq!(
            point("5", Some(LAST), Some(LAST)),
            None,
            "the cursor on the last point gives no direction"
        );
    }

    #[test]
    fn separators_are_one_comma_semicolon_or_space() {
        assert_eq!(point("10;20", None, None), Some(Vec2::new(10.0, 20.0)));
        assert_eq!(point("10 20", None, None), Some(Vec2::new(10.0, 20.0)));
        assert_eq!(
            point(" 10 ,\u{a0}20 ", None, None),
            Some(Vec2::new(10.0, 20.0))
        );
        assert_eq!(
            point("10\t20", None, None),
            None,
            "a tab is white space, not a separator"
        );
        assert_eq!(point("10\t 20", None, None), Some(Vec2::new(10.0, 20.0)));
        assert_eq!(point("10,,20", None, None), None);
        assert_eq!(point("10,;20", None, None), None);
    }

    #[test]
    fn javascript_white_space_not_rust_s() {
        assert_eq!(parse_number("\u{feff}12"), Some(12.0));
        assert_eq!(parse_number("12\u{85}"), None);
    }

    #[test]
    fn numbers_are_decimal_digits_only() {
        assert_eq!(parse_number("2,5"), Some(2.5));
        assert_eq!(parse_number("1,2,3"), None);
        assert_eq!(parse_number("+7"), Some(7.0));
        assert_eq!(parse_number(".5"), Some(0.5));
        assert_eq!(parse_number("-5."), Some(-5.0));
        for bad in [
            "", ".", "-.", "1..2", "1e3", "١٢", "１２", "--1", "inf", "NaN",
        ] {
            assert_eq!(parse_number(bad), None, "{bad:?}");
        }
        // Correctly rounded, as Number() reads it.
        assert_eq!(parse_number("9007199254740993"), Some(9007199254740992.0));
    }
}
