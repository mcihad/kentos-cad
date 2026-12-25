//! The functions a formula calls, each by its Turkish and its English name (case and the letters' marks ignored).

use kentos_num::{round_half_away, sign};

use crate::Value;
use crate::text::{fold_turkish, lower_tr, pad_start, trim, upper_tr};

pub(crate) struct Function {
    pub names: &'static [&'static str],
    pub signature: &'static str,
    /// The fewest and the most arguments.
    pub arity: (usize, usize),
    pub run: fn(&[Value]) -> Value,
}

impl std::fmt::Debug for Function {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.names[0])
    }
}

const ANY: usize = usize::MAX;

/// A function of one number.
fn of_number(a: &[Value], f: fn(f64) -> f64) -> Value {
    a.first()
        .and_then(Value::to_number)
        .map_or(Value::Null, |x| Value::finite(f(x)))
}

/// The first argument's text through `f`; empty stays empty.
fn of_text(a: &[Value], f: fn(&str) -> String) -> Value {
    match a.first() {
        Some(v) if !v.is_empty() => Value::Text(f(&v.to_text())),
        _ => Value::Null,
    }
}

/// The nearest at `digits` decimals (0 to 12), a half away from zero (docs/adr/9403 §1); the epsilon nudges 1.005 to
/// 1.01.
fn round(a: &[Value]) -> Value {
    let digits = match a.get(1) {
        Some(d) => d.to_number(),
        None => Some(0.0),
    };
    let (Some(x), Some(d)) = (a.first().and_then(Value::to_number), digits) else {
        return Value::Null;
    };
    let scale = (0..round_half_away(d).clamp(0.0, 12.0) as u32).fold(1.0, |s, _| s * 10.0);
    Value::finite(round_half_away((x + sign(x) * f64::EPSILON * x.abs()) * scale) / scale)
}

fn chosen(a: &[Value], better: fn(f64, f64) -> bool) -> Value {
    a.iter()
        .filter_map(Value::to_number)
        .reduce(|best, x| if better(x, best) { x } else { best })
        .map_or(Value::Null, Value::Num)
}

static FUNCTIONS: &[Function] = &[
    Function {
        names: &["yuvarla", "round"],
        signature: "yuvarla(sayı, basamak)",
        arity: (1, 2),
        run: round,
    },
    Function {
        names: &["mutlak", "abs"],
        signature: "mutlak(sayı)",
        arity: (1, 1),
        run: |a| of_number(a, f64::abs),
    },
    Function {
        names: &["tamsayı", "int", "tam"],
        signature: "tamsayı(sayı)",
        arity: (1, 1),
        run: |a| of_number(a, f64::trunc),
    },
    Function {
        names: &["taban", "floor"],
        signature: "taban(sayı)",
        arity: (1, 1),
        run: |a| of_number(a, f64::floor),
    },
    Function {
        names: &["tavan", "ceil"],
        signature: "tavan(sayı)",
        arity: (1, 1),
        run: |a| of_number(a, f64::ceil),
    },
    Function {
        names: &["kök", "sqrt"],
        signature: "kök(sayı)",
        arity: (1, 1),
        run: |a| of_number(a, f64::sqrt),
    },
    Function {
        names: &["min", "en_az"],
        signature: "min(a, b, …)",
        arity: (1, ANY),
        run: |a| chosen(a, |x, best| x < best),
    },
    Function {
        names: &["max", "en_çok"],
        signature: "max(a, b, …)",
        arity: (1, ANY),
        run: |a| chosen(a, |x, best| x > best),
    },
    Function {
        names: &["eğer", "if"],
        signature: "eğer(koşul, doğruysa, yanlışsa)",
        arity: (3, 3),
        run: |a| match a {
            [c, yes, no] => if c.is_true() { yes } else { no }.clone(),
            _ => Value::Null,
        },
    },
    Function {
        names: &["boş", "is_empty", "is_null"],
        signature: "boş(değer)",
        arity: (1, 1),
        run: |a| Value::Bool(a.first().is_none_or(Value::is_empty)),
    },
    Function {
        names: &["varsayılan", "coalesce"],
        signature: "varsayılan(a, b, …)",
        arity: (2, ANY),
        // The last one as it is: `varsayılan([Ad], '')` is an empty text.
        run: |a| {
            a.iter()
                .find(|v| !v.is_empty())
                .or(a.last())
                .cloned()
                .unwrap_or_default()
        },
    },
    Function {
        names: &["sayı", "number", "to_number", "to_real"],
        signature: "sayı(metin)",
        arity: (1, 1),
        run: |a| of_number(a, |x| x),
    },
    Function {
        names: &["değiştir", "replace"],
        signature: "değiştir(metin, aranan, yeni)",
        arity: (3, 3),
        run: |a| match a {
            [t, from, to] if !from.is_empty() => {
                Value::Text(t.to_text().replace(&from.to_text(), &to.to_text()))
            }
            [t, ..] => t.clone(),
            [] => Value::Null,
        },
    },
    Function {
        names: &["içerir", "contains"],
        signature: "içerir(metin, aranan)",
        arity: (2, 2),
        run: |a| match a {
            [t, part] => {
                Value::Bool(fold_turkish(&t.to_text()).contains(&fold_turkish(&part.to_text())))
            }
            _ => Value::Null,
        },
    },
    Function {
        names: &["doldur", "lpad"],
        signature: "doldur(değer, uzunluk, karakter)",
        arity: (2, 3),
        run: |a| {
            let Some(length) = a.get(1).and_then(Value::to_number) else {
                return Value::Null;
            };
            let fill = a
                .get(2)
                .and_then(|f| f.to_text().encode_utf16().next())
                .unwrap_or(u16::from(b'0'));
            // Longer than any name or number is a mistake, not a text.
            let length = length.clamp(0.0, 1_000.0) as usize;
            pad_start(&a[0].to_text(), length, fill).map_or(Value::Null, Value::Text)
        },
    },
    Function {
        names: &["metin", "text"],
        signature: "metin(değer)",
        arity: (1, 1),
        run: |a| of_text(a, str::to_owned),
    },
    Function {
        names: &["büyük", "upper"],
        signature: "büyük(metin)",
        arity: (1, 1),
        run: |a| of_text(a, upper_tr),
    },
    Function {
        names: &["küçük", "lower"],
        signature: "küçük(metin)",
        arity: (1, 1),
        run: |a| of_text(a, lower_tr),
    },
    Function {
        names: &["kırp", "trim"],
        signature: "kırp(metin)",
        arity: (1, 1),
        run: |a| of_text(a, |s| trim(s).to_owned()),
    },
];

/// The function called `name`.
pub(crate) fn find(name: &str) -> Option<&'static Function> {
    let name = fold_turkish(name);
    FUNCTIONS
        .iter()
        .find(|f| f.names.iter().any(|n| fold_turkish(n) == name))
}

/// Every function's Turkish name, for a message.
pub(crate) fn names() -> String {
    FUNCTIONS
        .iter()
        .map(|f| f.names[0])
        .collect::<Vec<_>>()
        .join(", ")
}
