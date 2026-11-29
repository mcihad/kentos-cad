//! The language's functions on one object's values (docs/adr/0100): what
//! `yuvarla`, `metin`, `doldur` … compute, by the rules of `scalar`. The
//! names, arities and help are `library`'s table. Text a function makes is
//! written at the end of the caller's buffer.

use kentos_num::{
    PI, acos, asin, atan, atan2, cos, exp, ln, log2, log10, maximum, maximum_of, minimum,
    minimum_of, round_half_away, round_half_up, sign, sin, tan,
};

use crate::compound::shown;
use crate::js::number;
use crate::js::text::{self, MAX_STRING_UNITS, utf16_len};
use crate::library::{Family, Func};
use crate::read::push_number_text;
use crate::scalar::{R, Scratch, V, as_text, is_empty, push_text, to_number, truthy};
use crate::{arrays, dates, patterns};

const POW10: [f64; 13] = [
    1.0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12,
];

/// `Math.max(0, Math.min(12, Math.round(d)))` as an index (d from `to_number`: never NaN).
fn digits(d: f64) -> usize {
    maximum(0.0, minimum(12.0, round_half_up(d))) as usize
}

/// The power of ten `yuvarla` scales by for `d` digits (0 to 12).
pub fn scale(d: f64) -> f64 {
    POW10[digits(d)]
}

/// `yuvarla`: the nearest at a power of ten, a half away from zero, the value's rule (docs/adr/9403 §1: −2,5 → −3,
/// as 2,5 → 3); the epsilon nudges 1.005 to 1.01 and −1.005 to −1.01.
#[inline]
pub fn round(v: f64, k: f64) -> f64 {
    round_half_away((v + sign(v) * f64::EPSILON * v.abs()) * k) / k
}

/// A number function of finite numbers (`xs`, as many as it takes), directly:
/// the value the rules give. None where `f` is not one of them.
#[inline]
pub fn number_function(f: Func, xs: &[f64]) -> Option<V<'static>> {
    let finite = |r: f64| if r.is_finite() { V::Num(r) } else { V::Null };
    let first = *xs.first()?;
    Some(match f {
        Func::Round => V::Num(round(first, scale(xs.get(1).copied().unwrap_or(0.0)))),
        Func::Number => V::Num(first),
        Func::Int => finite(first.trunc()),
        Func::Abs => finite(first.abs()),
        Func::Min => finite(minimum_of(xs.iter().copied())),
        Func::Max => finite(maximum_of(xs.iter().copied())),
        Func::Sqrt => finite(first.sqrt()),
        Func::Ceil => finite(first.ceil()),
        Func::Floor => finite(first.floor()),
        f => finite(math(f, first, xs.get(1).copied().unwrap_or(f64::NAN))?),
    })
}

/// `ln(base, x)`: base 10 and 2 by their own functions, else ln x / ln base.
#[inline]
pub fn log_base(base: f64, x: f64) -> f64 {
    if base == 10.0 {
        log10(x)
    } else if base == 2.0 {
        log2(x)
    } else {
        ln(x) / ln(base)
    }
}

/// A map algebra function of finite numbers (docs/adr/0233 §3).
#[inline]
fn math(f: Func, x: f64, y: f64) -> Option<f64> {
    Some(match f {
        Func::Ln => ln(x),
        Func::Log10 => log10(x),
        Func::Log => log_base(x, y),
        Func::Exp => exp(x),
        Func::Sin => sin(x),
        Func::Cos => cos(x),
        Func::Tan => tan(x),
        Func::Asin => asin(x),
        Func::Acos => acos(x),
        Func::Atan => atan(x),
        Func::Atan2 => atan2(x, y),
        Func::Degrees => x * 180.0 / PI,
        Func::Radians => x * PI / 180.0,
        _ => return None,
    })
}

/// A position or length for `slice` and `padStart`: ∞ and anything past the text clamp.
fn units(x: f64, cap: usize) -> usize {
    if x >= cap as f64 { cap } else { x as usize }
}

/// Numeric function: empty in, empty out; a non-finite result is empty.
fn numeric_of(args: &[V], f: impl Fn(&mut dyn Iterator<Item = f64>) -> f64) -> V<'static> {
    if args.iter().any(|&a| to_number(a).is_none()) {
        return V::Null;
    }
    let r = f(&mut args.iter().filter_map(|&a| to_number(a)));
    if r.is_finite() { V::Num(r) } else { V::Null }
}

/// The value's text folded (`fold_turkish`) into `dst`; `tmp` holds a number's text.
fn fold_into(dst: &mut String, v: V, tmp: &mut String) {
    dst.clear();
    text::push_fold_turkish(dst, as_text(v, tmp));
}

/// Calls a function on its arguments (`args.len()` is within its arity).
/// A result that is one of the arguments, or a part of one, borrows it.
pub fn call<'a>(f: Func, args: &[V<'a>], out: &mut String, s: &mut Scratch) -> R<'a> {
    match f.family() {
        Family::Base => {}
        Family::Dates => return dates::call(f, args, out, s),
        Family::Patterns => return patterns::call(f, args, out, s),
        Family::Arrays => return arrays::call(f, args, out, s),
        Family::More => return crate::more::call(f, args, out, s),
        // `şimdi()` and `bugün()` are the caller's moment, read when the
        // expression compiles; the others look at other objects (`world`).
        Family::Clock | Family::World | Family::Lambda => return R::V(V::Null),
    }
    let arg = |i: usize| args.get(i).copied().unwrap_or(V::Null);
    let num = |i: usize| args.get(i).and_then(|&a| to_number(a));
    let first = arg(0);
    R::V(match f {
        Func::Round => {
            let d = if args.len() > 1 { num(1) } else { Some(0.0) };
            let (Some(v), Some(d)) = (num(0), d) else {
                return R::V(V::Null);
            };
            V::Num(round(v, scale(d)))
        }
        Func::Text => {
            if args.len() < 2 {
                return match first {
                    V::Num(x) => {
                        push_number_text(out, x);
                        R::Made
                    }
                    V::Text(t) => R::V(V::Text(shown(t))),
                    V::Bool(b) => R::V(V::Text(if b { "doğru" } else { "yanlış" })),
                    V::Null => R::V(V::Text("")),
                };
            }
            let (Some(v), Some(d)) = (num(0), num(1)) else {
                return R::V(V::Null);
            };
            number::push_fixed(out, v, digits(d) as u32);
            return R::Made;
        }
        Func::Number => num(0).map_or(V::Null, V::Num),
        Func::Int => numeric_of(args, |n| n.next().unwrap_or(f64::NAN).trunc()),
        Func::Abs => numeric_of(args, |n| n.next().unwrap_or(f64::NAN).abs()),
        Func::Min => numeric_of(args, |n| minimum_of(n)),
        Func::Max => numeric_of(args, |n| maximum_of(n)),
        Func::Sqrt => numeric_of(args, |n| n.next().unwrap_or(f64::NAN).sqrt()),
        Func::Ceil => numeric_of(args, |n| n.next().unwrap_or(f64::NAN).ceil()),
        Func::Floor => numeric_of(args, |n| n.next().unwrap_or(f64::NAN).floor()),
        Func::Pi => V::Num(PI),
        Func::Ln
        | Func::Log10
        | Func::Log
        | Func::Exp
        | Func::Sin
        | Func::Cos
        | Func::Tan
        | Func::Asin
        | Func::Acos
        | Func::Atan
        | Func::Atan2
        | Func::Degrees
        | Func::Radians => numeric_of(args, |n| {
            let x = n.next().unwrap_or(f64::NAN);
            let y = n.next().unwrap_or(f64::NAN);
            math(f, x, y).unwrap_or(f64::NAN)
        }),
        Func::Left | Func::Right => {
            // The first or the last n characters (UTF-16 units, as `parça` counts).
            let Some(n) = num(1) else {
                return R::V(V::Null);
            };
            if first == V::Null {
                return R::V(V::Null);
            }
            let t = as_text(first, &mut s.a);
            let total = utf16_len(t);
            let count = if n > 0.0 { units(n.trunc(), total) } else { 0 };
            if f == Func::Left {
                text::push_slice(out, t, 0, Some(count));
            } else {
                text::push_slice(out, t, total - count, None);
            }
            return R::Made;
        }
        Func::Find => {
            // Where the text is found, from 1 (UTF-16 units); 0 when it is not.
            if first == V::Null || arg(1) == V::Null {
                return R::V(V::Null);
            }
            let Scratch { a, b, .. } = s;
            let (t, needle) = (as_text(first, a), as_text(arg(1), b));
            V::Num(
                t.find(needle)
                    .map_or(0.0, |at| (utf16_len(&t[..at]) + 1) as f64),
            )
        }
        Func::Concat => {
            // Each value's text in turn; an empty value adds nothing.
            let mark = out.len();
            for &a in args {
                push_text(out, a);
            }
            if out.len() - mark > MAX_STRING_UNITS && utf16_len(&out[mark..]) > MAX_STRING_UNITS {
                return R::Thrown;
            }
            return R::Made;
        }
        Func::PadEnd => {
            // As `doldur`, the fill after the text (a space when none is given).
            let Some(len) = num(1) else {
                return R::V(V::Null);
            };
            if first == V::Null {
                return R::V(V::Null);
            }
            let fill = match args.get(2) {
                None => u16::from(b' '),
                Some(&c) => text::first_unit(as_text(c, &mut s.b)).unwrap_or(u16::from(b' ')),
            };
            let target = maximum(0.0, round_half_up(len));
            let mark = out.len();
            push_text(out, first);
            let n = utf16_len(&out[mark..]);
            if target <= n as f64 {
                return R::Made;
            }
            if target > MAX_STRING_UNITS as f64 {
                return R::Thrown;
            }
            let c = char::from_u32(u32::from(fill)).unwrap_or('\u{fffd}');
            out.extend(std::iter::repeat_n(c, target as usize - n));
            return R::Made;
        }
        Func::Upper | Func::Lower | Func::Trim | Func::Length | Func::Replace
            if first == V::Null =>
        {
            V::Null
        }
        Func::Upper => {
            text::push_upper_tr(out, as_text(first, &mut s.a));
            return R::Made;
        }
        Func::Lower => {
            text::push_lower_tr(out, as_text(first, &mut s.a));
            return R::Made;
        }
        Func::Trim => match first {
            V::Text(t) => V::Text(text::trim(shown(t))),
            v => {
                out.push_str(text::trim(as_text(v, &mut s.a)));
                return R::Made;
            }
        },
        Func::Length => V::Num(utf16_len(as_text(first, &mut s.a)) as f64),
        Func::Substr => {
            let len = if args.len() > 2 {
                num(2)
            } else {
                Some(f64::INFINITY)
            };
            let (Some(from), Some(len)) = (num(1), len) else {
                return R::V(V::Null);
            };
            if first == V::Null {
                return R::V(V::Null);
            }
            let t = as_text(first, &mut s.a);
            let total = utf16_len(t);
            let start = maximum(0.0, round_half_up(from) - 1.0);
            let end = if len == f64::INFINITY {
                None
            } else {
                Some(units(start + maximum(0.0, round_half_up(len)), total))
            };
            text::push_slice(out, t, units(start, total), end);
            return R::Made;
        }
        Func::Pad => {
            let Some(len) = num(1) else {
                return R::V(V::Null);
            };
            if first == V::Null {
                return R::V(V::Null);
            }
            let fill = match args.get(2) {
                None => u16::from(b'0'),
                Some(&c) => text::first_unit(as_text(c, &mut s.b)).unwrap_or(u16::from(b'0')),
            };
            let target = maximum(0.0, round_half_up(len));
            let V::Text(t) = first.shown() else {
                // A number's (or true/false's) text is written, then filled in front of.
                let mark = out.len();
                push_text(out, first);
                let n = utf16_len(&out[mark..]);
                if target <= n as f64 {
                    return R::Made;
                }
                if target > MAX_STRING_UNITS as f64 {
                    return R::Thrown;
                }
                let c = char::from_u32(u32::from(fill)).unwrap_or('\u{fffd}');
                s.a.clear();
                s.a.extend(std::iter::repeat_n(c, target as usize - n));
                out.insert_str(mark, &s.a);
                return R::Made;
            };
            if target <= utf16_len(t) as f64 {
                return R::V(V::Text(t));
            }
            if target > MAX_STRING_UNITS as f64
                || !text::push_pad_start(out, t, target as usize, fill)
            {
                return R::Thrown;
            }
            return R::Made;
        }
        Func::Replace => {
            let Scratch {
                a: sa,
                b: sb,
                c: sc,
                ..
            } = s;
            let (t, from, to) = (as_text(first, sa), as_text(arg(1), sb), as_text(arg(2), sc));
            return if text::push_split_join(out, t, from, to) {
                R::Made
            } else {
                R::Thrown
            };
        }
        Func::Contains | Func::Starts | Func::Ends if first == V::Null => V::Bool(false),
        Func::Contains | Func::Starts | Func::Ends => {
            let Scratch {
                a: sa,
                b: sb,
                c: sc,
                ..
            } = s;
            fold_into(sa, first, sc);
            fold_into(sb, arg(1), sc);
            V::Bool(match f {
                Func::Contains => sa.contains(sb.as_str()),
                Func::Starts => sa.starts_with(sb.as_str()),
                _ => sa.ends_with(sb.as_str()),
            })
        }
        Func::If => {
            if truthy(first) {
                arg(1)
            } else {
                arg(2)
            }
        }
        Func::Empty => V::Bool(is_empty(first)),
        Func::Coalesce => args
            .iter()
            .copied()
            .find(|&a| !is_empty(a))
            .unwrap_or(V::Null),
        // The other families are answered above.
        _ => V::Null,
    })
}
