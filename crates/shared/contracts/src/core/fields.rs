//! A layer's fields: the schema a layer may give its
//! objects' attributes. Values stay text; a field says which text it takes
//! and in what one form (its canonical text), which the product commands
//! write, the attribute table sorts by and the forms edit.
//!
//! The rules are written once here. They pass the independent
//! reference's cases (`scripts/fixtures/layer_field_cases.py`,
//! `fixtures/layer-fields/v1/cases.json`) word for word.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

// Parts of this file in their own files, at their old paths.
#[path = "fields/values.rs"]
mod values;
pub use values::*;

/// The largest whole number a field takes, in magnitude: 2⁵³ − 1, the
/// largest a JavaScript number keeps exactly.
pub const MAX_INTEGER: u64 = 9_007_199_254_740_991;
/// The most digits a decimal value has, whole and fraction together.
pub const MAX_DIGITS: usize = 30;
/// The most characters of a field's name and of its alias.
pub const MAX_NAME: usize = 64;
/// A text field's longest length.
pub const MAX_LENGTH: u32 = 10_000;
/// A decimal field's most fraction digits.
pub const MAX_SCALE: u32 = 15;
/// A unit's most characters.
pub const MAX_UNIT: usize = 16;
/// A JSON value's most characters.
pub const MAX_JSON: usize = 1_000_000;
/// A JSON value's deepest nesting.
pub const MAX_JSON_DEPTH: usize = 64;
/// A binary value's most bytes: 1 MiB.
pub const MAX_BINARY: usize = 1 << 20;
/// A listed value's description's most characters.
pub const MAX_DESCRIPTION: usize = 500;

/// What a field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "lowercase")]
pub enum LayerFieldKind {
    Text,
    Integer,
    Decimal,
    Date,
    Boolean,
    /// A date and a time of day, local: `YYYY-AA-GGTSS:DD:SS`.
    #[serde(rename = "datetime")]
    DateTime,
    /// A time of day: `SS:DD:SS`.
    Time,
    /// A 64-bit whole number, past 2⁵³ as well.
    #[serde(rename = "bigint")]
    BigInt,
    /// An instant: a date and time with its offset from UTC, `…TSS:DD:SS[.k]Z|±SS:DD`.
    Instant,
    /// A UUID, lowercase with hyphens.
    Uuid,
    /// A JSON value without its insignificant white space.
    Json,
    /// Bytes as base64 with padding, at most 1 MiB.
    Binary,
}

impl LayerFieldKind {
    /// Every kind, in the order the Alanlar window lists them.
    pub const ALL: [LayerFieldKind; 12] = [
        LayerFieldKind::Text,
        LayerFieldKind::Integer,
        LayerFieldKind::BigInt,
        LayerFieldKind::Decimal,
        LayerFieldKind::Date,
        LayerFieldKind::DateTime,
        LayerFieldKind::Instant,
        LayerFieldKind::Time,
        LayerFieldKind::Boolean,
        LayerFieldKind::Uuid,
        LayerFieldKind::Json,
        LayerFieldKind::Binary,
    ];

    /// Its name in the contract.
    pub fn name(self) -> &'static str {
        match self {
            LayerFieldKind::Text => "text",
            LayerFieldKind::Integer => "integer",
            LayerFieldKind::Decimal => "decimal",
            LayerFieldKind::Date => "date",
            LayerFieldKind::Boolean => "boolean",
            LayerFieldKind::DateTime => "datetime",
            LayerFieldKind::Time => "time",
            LayerFieldKind::BigInt => "bigint",
            LayerFieldKind::Instant => "instant",
            LayerFieldKind::Uuid => "uuid",
            LayerFieldKind::Json => "json",
            LayerFieldKind::Binary => "binary",
        }
    }

    /// The kind named `name`, if one is.
    pub fn from_name(name: &str) -> Option<LayerFieldKind> {
        LayerFieldKind::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Its name in the interface.
    pub fn label(self) -> &'static str {
        match self {
            LayerFieldKind::Text => "Metin",
            LayerFieldKind::Integer => "Tam sayı",
            LayerFieldKind::Decimal => "Ondalık sayı",
            LayerFieldKind::Date => "Tarih",
            LayerFieldKind::Boolean => "Evet/hayır",
            LayerFieldKind::DateTime => "Tarih ve saat",
            LayerFieldKind::Time => "Saat",
            LayerFieldKind::BigInt => "Büyük tam sayı",
            LayerFieldKind::Instant => "Zaman damgası",
            LayerFieldKind::Uuid => "UUID",
            LayerFieldKind::Json => "JSON",
            LayerFieldKind::Binary => "İkili",
        }
    }

    /// Whether it is one of the kinds, a file's of schema 104.
    pub fn is_wide(self) -> bool {
        matches!(
            self,
            LayerFieldKind::BigInt
                | LayerFieldKind::Instant
                | LayerFieldKind::Uuid
                | LayerFieldKind::Json
                | LayerFieldKind::Binary
        )
    }

    /// Whether its values are numbers (a range and a value list take them).
    pub fn is_number(self) -> bool {
        matches!(
            self,
            LayerFieldKind::Integer | LayerFieldKind::Decimal | LayerFieldKind::BigInt
        )
    }

    /// Whether its values are a date, a date and a time or a time of day.
    pub fn is_temporal(self) -> bool {
        matches!(
            self,
            LayerFieldKind::Date
                | LayerFieldKind::DateTime
                | LayerFieldKind::Time
                | LayerFieldKind::Instant
        )
    }
}

/// One value of a field's value list: the code written to the attribute
/// and the label shown for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct FieldChoice {
    pub code: String,
    pub label: String,
    /// Kullanımdan kalktı: a record that holds it keeps it and shows it, a new
    /// choice does not offer it, a form does not write it anew. Written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub retired: bool,
    /// What the value means, said beside it in a list: 1–500 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl FieldChoice {
    /// A value offered for new choices.
    pub fn new(code: impl Into<String>, label: impl Into<String>) -> FieldChoice {
        FieldChoice {
            code: code.into(),
            label: label.into(),
            retired: false,
            description: None,
        }
    }
}

impl LayerField {
    /// The list's values a choice offers to a record holding `value`: every value
    /// that is not retired, and a retired one the record holds, its label saying so.
    pub fn offered_values(&self, value: &str) -> Vec<FieldChoice> {
        let held = self.retired_in(value);
        self.values
            .iter()
            .flatten()
            .filter(|c| !c.retired || held.contains(&c.code))
            .map(|c| FieldChoice {
                label: if c.retired {
                    format!("{} (kullanımdan kalktı)", c.label)
                } else {
                    c.label.clone()
                },
                ..c.clone()
            })
            .collect()
    }

    /// The codes of a value (each of a multiple field's) that are retired.
    pub fn retired_in(&self, value: &str) -> Vec<String> {
        let retired = |code: &str| {
            self.values
                .iter()
                .flatten()
                .any(|c| c.retired && c.code == code)
        };
        let parts: Vec<&str> = if self.multiple {
            value.split(';').map(trim_white).collect()
        } else {
            vec![value]
        };
        parts
            .into_iter()
            .filter(|p| retired(p))
            .map(str::to_owned)
            .collect()
    }

    /// A value as shown with the field's unit: `12,5 m²`; a value without a unit as
    /// [`display_value`] shows it.
    pub fn shown_with_unit(&self, value: &str) -> String {
        let shown = display_value(self, value);
        match &self.unit {
            Some(u) if !shown.is_empty() => format!("{shown} {u}"),
            _ => shown,
        }
    }
}

/// A field of a layer: its name is the attribute's key.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LayerField {
    /// The field's stable id. None: its name is its id; a rename writes the old name here so that what names
    /// the field still finds it. Unique among the layer's fields' keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    /// The name the table and the form show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    pub kind: LayerFieldKind,
    /// A text's most characters (1–10 000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub length: Option<u32>,
    /// A decimal's most fraction digits (0–15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub scale: Option<u32>,
    /// A number's least value, in its canonical text; included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<String>,
    /// A number's greatest value, in its canonical text; included.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<String>,
    /// The values a text or a number takes, when only some.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<FieldChoice>>,
    /// An object may not leave it empty; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub required: bool,
    /// The value a new object takes, in its canonical text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// A text field holds several values: a listed one its codes in the
    /// list's order, an unlisted one its values in their order (objects' persistent ids for a
    /// many-to-many reference), joined with `; `; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub multiple: bool,
    /// `min` is not itself in the range; only with `min`; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub min_exclusive: bool,
    /// `max` is not itself in the range; only with `max`; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub max_exclusive: bool,
    /// The unit a number is in, shown after it (`m²`, `kg`; 1–16 characters); the value
    /// stays the number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    /// Dışarı verilmez: the values stay in the drawing: a program run for an agent does not read them; written only as `true`.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub withheld: bool,
}

/// What joins a multiple field's codes.
pub const MULTIPLE_JOIN: &str = "; ";

impl LayerField {
    /// A field of `kind` named `name`, with no other rule.
    pub fn new(name: impl Into<String>, kind: LayerFieldKind) -> LayerField {
        LayerField {
            withheld: false,
            id: None,
            name: name.into(),
            alias: None,
            kind,
            length: None,
            scale: None,
            min: None,
            max: None,
            values: None,
            required: false,
            default: None,
            multiple: false,
            min_exclusive: false,
            max_exclusive: false,
            unit: None,
        }
    }

    /// Whether it holds several values: a multiple text field.
    pub fn holds_many(&self) -> bool {
        self.multiple && self.kind == LayerFieldKind::Text
    }

    /// A multiple field's codes in `value`, in its order (empty parts left out).
    pub fn codes_of<'a>(&self, value: &'a str) -> Vec<&'a str> {
        value
            .split(';')
            .map(trim_white)
            .filter(|c| !c.is_empty())
            .collect()
    }

    /// The field's key: its stable id, else its name.
    pub fn key(&self) -> &str {
        self.id.as_deref().unwrap_or(&self.name)
    }

    /// The name a message, the table and the form give it: its alias when
    /// it has one.
    pub fn label(&self) -> &str {
        self.alias
            .as_deref()
            .filter(|a| !a.is_empty())
            .unwrap_or(&self.name)
    }

    /// Its value list, when it has one with values.
    fn choices(&self) -> Option<&[FieldChoice]> {
        self.values.as_deref().filter(|v| !v.is_empty())
    }
}

/// Why a value does not go into a field: a short code (`type`, `magnitude`,
/// `scale`, `length`, `required`, `choice`, `range`) and the sentence that
/// says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub code: &'static str,
    pub message: String,
}

fn refusal(code: &'static str, message: String) -> Refusal {
    Refusal { code, message }
}

/// The kind's canonical text of trimmed `s` (`text` as given, for the
/// messages).
fn kind_value(field: &LayerField, s: &str, text: &str) -> Result<String, Refusal> {
    let label = field.label();
    match field.kind {
        LayerFieldKind::Integer => match integer(s) {
            None => Err(refusal(
                "type",
                format!("“{label}” alanı tam sayı ister; “{text}” verildi. Rakamlarla, ondalıksız yazın."),
            )),
            Some(Err(())) => Err(refusal(
                "magnitude",
                format!(
                    "“{label}” alanının sayısı çok büyük; “{text}” verildi. Mutlak değeri en çok {MAX_INTEGER} olabilir."
                ),
            )),
            Some(Ok(v)) => Ok(v),
        },
        LayerFieldKind::Decimal => {
            let Some(d) = decimal(s) else {
                return Err(refusal(
                    "type",
                    format!(
                        "“{label}” alanı ondalık sayı ister; “{text}” verildi. Rakamlarla, ondalığı nokta ya da virgülle yazın."
                    ),
                ));
            };
            if d.digits > MAX_DIGITS {
                return Err(refusal(
                    "magnitude",
                    format!(
                        "“{label}” alanının sayısı çok uzun; “{text}” verildi. En çok {MAX_DIGITS} rakam olabilir."
                    ),
                ));
            }
            let mut value = d.text;
            if let Some(scale) = field.scale
                && d.fraction > scale as usize
            {
                let cut = d.fraction - scale as usize;
                if value[value.len() - cut..].bytes().any(|b| b != b'0') {
                    return Err(refusal(
                        "scale",
                        format!(
                            "“{label}” alanı en çok {scale} ondalık basamak alır; “{text}” verildi. Değer yuvarlanmaz; basamakları azaltarak yazın."
                        ),
                    ));
                }
                // Zeros past the scale say nothing (a DBF's N(24,15), `12.500`): the value is cut to the scale, not
                // rounded.
                value.truncate(value.len() - cut);
                if value.ends_with('.') {
                    value.pop();
                }
            }
            Ok(value)
        }
        LayerFieldKind::Date => date(s).ok_or_else(|| {
            refusal(
                "type",
                format!("“{label}” alanı tarih ister; “{text}” verildi. GG.AA.YYYY ya da YYYY-AA-GG yazın."),
            )
        }),
        LayerFieldKind::DateTime => date_time(s).ok_or_else(|| {
            refusal(
                "type",
                format!(
                    "“{label}” alanı tarih ve saat ister; “{text}” verildi. GG.AA.YYYY SS:DD ya da YYYY-AA-GG SS:DD yazın."
                ),
            )
        }),
        LayerFieldKind::Time => time_of_day(s).ok_or_else(|| {
            refusal(
                "type",
                format!("“{label}” alanı saat ister; “{text}” verildi. SS:DD ya da SS:DD:SS yazın (00:00–23:59)."),
            )
        }),
        LayerFieldKind::Boolean => boolean(s).map(str::to_owned).ok_or_else(|| {
            refusal(
                "type",
                format!("“{label}” alanı evet ya da hayır ister; “{text}” verildi."),
            )
        }),
        LayerFieldKind::Text => Ok(text.to_owned()),
        LayerFieldKind::BigInt => match big_integer(s) {
            None => Err(refusal(
                "type",
                format!("“{label}” alanı tam sayı ister; “{text}” verildi. Rakamlarla, ondalıksız yazın."),
            )),
            Some(Err(())) => Err(refusal(
                "magnitude",
                format!(
                    "“{label}” alanının sayısı çok büyük; “{text}” verildi. {} ile {} arasında olabilir.",
                    i64::MIN,
                    i64::MAX
                ),
            )),
            Some(Ok(v)) => Ok(v),
        },
        LayerFieldKind::Instant => instant(s).ok_or_else(|| {
            refusal(
                "type",
                format!(
                    "“{label}” alanı saat dilimli tarih ve saat ister; “{text}” verildi. YYYY-AA-GG SS:DD:SS+03:00 ya da …Z yazın."
                ),
            )
        }),
        LayerFieldKind::Uuid => uuid(s).ok_or_else(|| {
            refusal(
                "type",
                format!(
                    "“{label}” alanı UUID ister; “{text}” verildi. 32 onaltılık rakamı 8-4-4-4-12 düzeninde yazın."
                ),
            )
        }),
        LayerFieldKind::Json => {
            if s.chars().count() > MAX_JSON {
                return Err(refusal(
                    "magnitude",
                    format!("“{label}” alanının JSON değeri çok uzun; en çok {MAX_JSON} karakter olabilir."),
                ));
            }
            json(s).map_err(|fault| match fault {
                JsonFault::Syntax => refusal(
                    "type",
                    format!("“{label}” alanı geçerli bir JSON değeri ister; “{text}” JSON değil."),
                ),
                JsonFault::Deep => refusal(
                    "magnitude",
                    format!("“{label}” alanının JSON değeri çok derin; en çok {MAX_JSON_DEPTH} düzey iç içe olabilir."),
                ),
            })
        }
        LayerFieldKind::Binary => {
            let Some(bytes) = binary_bytes(s) else {
                return Err(refusal(
                    "type",
                    format!("“{label}” alanı ikili değeri base64 olarak ister; “{text}” base64 değil."),
                ));
            };
            if bytes.len() > MAX_BINARY {
                return Err(refusal(
                    "magnitude",
                    format!(
                        "“{label}” alanının ikili değeri çok büyük: {} bayt. En çok {MAX_BINARY} bayt (1 MiB) olabilir.",
                        bytes.len()
                    ),
                ));
            }
            Ok(crate::encoding::base64_encode(&bytes))
        }
    }
}

/// A value written to `field`: its canonical text, or why
/// it does not go in. Empty (blank) is `""` unless the field is required; a
/// value list's label (folded, trimmed) gives its code; a range is exact,
/// its ends included.
pub fn check_value(field: &LayerField, text: &str) -> Result<String, Refusal> {
    let label = field.label();
    let s = trim_white(text);
    if s.is_empty() {
        if field.required {
            return Err(refusal(
                "required",
                format!("“{label}” alanı zorunlu; boş bırakılamaz."),
            ));
        }
        return Ok(String::new());
    }
    if field.kind == LayerFieldKind::Text
        && let Some(length) = field.length
    {
        let n = text.chars().count();
        if n > length as usize {
            return Err(refusal(
                "length",
                format!("“{label}” alanı en çok {length} karakter alır; {n} karakter verildi."),
            ));
        }
    }
    let choices = field.choices();
    // A multiple field without a list: its values in their order once each.
    if field.holds_many() && choices.is_none() {
        let mut seen: Vec<&str> = Vec::new();
        for part in field.codes_of(s) {
            if !seen.contains(&part) {
                seen.push(part);
            }
        }
        if seen.is_empty() && field.required {
            return Err(refusal(
                "required",
                format!("“{label}” alanı zorunlu; boş bırakılamaz."),
            ));
        }
        return Ok(seen.join(MULTIPLE_JOIN));
    }
    // A multiple field: each part a code or a label, written in the list's order once each.
    if field.holds_many()
        && let Some(choices) = choices
    {
        let mut picked = vec![false; choices.len()];
        for part in field.codes_of(s) {
            let wanted = fold(part);
            let at = choices
                .iter()
                .position(|c| fold(trim_white(&c.label)) == wanted)
                .or_else(|| choices.iter().position(|c| c.code == part));
            match at {
                Some(i) => picked[i] = true,
                None => {
                    return Err(refusal(
                        "choice",
                        format!("“{label}” alanı listedeki değerleri ister; “{part}” listede yok."),
                    ));
                }
            }
        }
        let codes: Vec<&str> = choices
            .iter()
            .zip(&picked)
            .filter(|(_, p)| **p)
            .map(|(c, _)| c.code.as_str())
            .collect();
        if codes.is_empty() && field.required {
            return Err(refusal(
                "required",
                format!("“{label}” alanı zorunlu; boş bırakılamaz."),
            ));
        }
        return Ok(codes.join(MULTIPLE_JOIN));
    }
    if let Some(choices) = choices {
        let wanted = fold(s);
        if let Some(c) = choices
            .iter()
            .find(|c| fold(trim_white(&c.label)) == wanted)
        {
            return Ok(c.code.clone());
        }
    }
    let canonical = kind_value(field, s, text)?;
    // A text field's code is matched as trimmed; without a list the text stays as given.
    let value = if field.kind == LayerFieldKind::Text && choices.is_some() {
        s.to_owned()
    } else {
        canonical
    };
    if let Some(choices) = choices
        && !choices.iter().any(|c| c.code == value)
    {
        return Err(refusal(
            "choice",
            format!("“{label}” alanı listedeki değerlerden birini ister; “{text}” listede yok."),
        ));
    }
    if field.kind.is_number() || field.kind.is_temporal() {
        // An excluded end is outside too.
        let below =
            field
                .min
                .as_deref()
                .is_some_and(|lo| match range_order(field.kind, &value, lo) {
                    Some(Ordering::Less) => true,
                    Some(Ordering::Equal) => field.min_exclusive,
                    _ => false,
                });
        let above =
            field
                .max
                .as_deref()
                .is_some_and(|hi| match range_order(field.kind, &value, hi) {
                    Some(Ordering::Greater) => true,
                    Some(Ordering::Equal) => field.max_exclusive,
                    _ => false,
                });
        if below || above {
            // A date said as the interface shows it (07.10.2026), a number as it is,
            // with its unit.
            let shown = |v: &str| field.shown_with_unit(v);
            let value = shown(&value);
            let message = match (&field.min, &field.max) {
                (Some(lo), Some(hi)) => {
                    let left_out = match (field.min_exclusive, field.max_exclusive) {
                        (true, true) => " (iki uç da hariç)".to_owned(),
                        (true, false) => format!(" ({} hariç)", shown(lo)),
                        (false, true) => format!(" ({} hariç)", shown(hi)),
                        (false, false) => String::new(),
                    };
                    format!(
                        "“{label}” alanı {} ile {} arasında olmalı{left_out}; {value} verildi.",
                        shown(lo),
                        shown(hi)
                    )
                }
                (Some(lo), None) if field.min_exclusive => format!(
                    "“{label}” alanı {} değerinden büyük olmalı; {value} verildi.",
                    shown(lo)
                ),
                (Some(lo), None) => format!(
                    "“{label}” alanı en az {} olmalı; {value} verildi.",
                    shown(lo)
                ),
                (_, hi) if field.max_exclusive => format!(
                    "“{label}” alanı {} değerinden küçük olmalı; {value} verildi.",
                    shown(hi.as_deref().unwrap_or_default())
                ),
                (_, hi) => format!(
                    "“{label}” alanı en çok {} olmalı; {value} verildi.",
                    shown(hi.as_deref().unwrap_or_default())
                ),
            };
            return Err(refusal("range", message));
        }
    }
    Ok(value)
}

/// Two canonical values' order in a range: numbers by their exact values, a date, a date and time or
/// a time of day by its text (`YYYY-AA-GG`, `…TSS:DD:SS`, `SS:DD:SS` sort as written).
fn range_order(kind: LayerFieldKind, a: &str, b: &str) -> Option<Ordering> {
    if kind == LayerFieldKind::Instant {
        // The same moment with another offset is the same.
        compare_instants(a, b)
    } else if kind.is_temporal() {
        Some(a.cmp(b))
    } else {
        compare_decimals(a, b)
    }
}

/// Whether `v` is already the canonical text of `field`'s kind (its scale
/// counted): a range's end, a number's code.
fn canonical_of(field: &LayerField, v: &str) -> bool {
    let s = trim_white(v);
    !s.is_empty() && kind_value(field, s, v).is_ok_and(|c| c == v)
}

// ── A field list's problems ────────────────────────────────────────────

/// What is wrong with a field, when anything is, in the
/// words the project file says it.
pub fn field_problem(field: &LayerField) -> Option<String> {
    let name = &field.name;
    if let Some(id) = &field.id {
        let bad = trim_white(id).is_empty()
            || trim_white(id) != id
            || id.chars().count() > MAX_NAME
            || id.chars().any(char::is_control);
        if bad {
            return Some(format!(
                "“{name}” alanının kimliği boş olamaz, en çok {MAX_NAME} karakterdir, boşlukla başlayıp bitmez ve denetim karakteri içermez."
            ));
        }
    }
    if trim_white(name).is_empty() {
        return Some("Alanın adı boş olamaz.".to_owned());
    }
    if trim_white(name) != name {
        return Some(format!(
            "“{name}” alanının adının başında ya da sonunda boşluk var."
        ));
    }
    if name.chars().count() > MAX_NAME {
        return Some(format!(
            "“{name}” alanının adı en çok {MAX_NAME} karakter olabilir."
        ));
    }
    if name
        .chars()
        .any(|c| (c as u32) < 32 || (127..160).contains(&(c as u32)))
    {
        return Some(format!("“{name}” alanının adında denetim karakteri var."));
    }
    if let Some(alias) = &field.alias {
        if trim_white(alias).is_empty() {
            return Some(format!("“{name}” alanının takma adı boş olamaz."));
        }
        if alias.chars().count() > MAX_NAME {
            return Some(format!(
                "“{name}” alanının takma adı en çok {MAX_NAME} karakter olabilir."
            ));
        }
    }
    let kind = field.kind;
    if let Some(length) = field.length {
        if kind != LayerFieldKind::Text {
            return Some(format!(
                "“{name}” alanında uzunluk yalnız metin alanında olur."
            ));
        }
        if !(1..=MAX_LENGTH).contains(&length) {
            return Some(format!(
                "“{name}” alanının uzunluğu 1 ile {MAX_LENGTH} arasında olmalı."
            ));
        }
    }
    if let Some(scale) = field.scale {
        if kind != LayerFieldKind::Decimal {
            return Some(format!(
                "“{name}” alanında ondalık basamak yalnız ondalık sayı alanında olur."
            ));
        }
        if scale > MAX_SCALE {
            return Some(format!(
                "“{name}” alanının ondalık basamağı 0 ile {MAX_SCALE} arasında olmalı."
            ));
        }
    }
    if field.min.is_some() || field.max.is_some() {
        if !kind.is_number() && !kind.is_temporal() {
            return Some(format!(
                "“{name}” alanında aralık yalnız sayı, tarih ve saat alanlarında olur."
            ));
        }
        for (end, word) in [(&field.min, "en azı"), (&field.max, "en çoğu")] {
            if let Some(v) = end
                && !canonical_of(field, v)
            {
                return Some(format!(
                    "“{name}” alanının {word} “{v}” alanın türüne uymuyor."
                ));
            }
        }
        if let (Some(lo), Some(hi)) = (&field.min, &field.max)
            && range_order(kind, lo, hi) == Some(Ordering::Greater)
        {
            return Some(format!(
                "“{name}” alanının en azı en çoğundan büyük olamaz."
            ));
        }
    }
    if let Some(values) = &field.values {
        if !matches!(
            kind,
            LayerFieldKind::Text
                | LayerFieldKind::Integer
                | LayerFieldKind::Decimal
                | LayerFieldKind::BigInt
        ) {
            return Some(format!(
                "“{name}” alanında değer listesi yalnız metin ve sayı alanlarında olur."
            ));
        }
        if values.is_empty() {
            return Some(format!(
                "“{name}” alanının değer listesi boş; listeyi kaldırın ya da değer ekleyin."
            ));
        }
        // The codes and the folded labels met before, so a long list (a foreign key's rows) is checked
        // in one pass.
        let mut codes = std::collections::HashSet::with_capacity(values.len());
        let mut labels = std::collections::HashSet::with_capacity(values.len());
        for v in values {
            let (code, label) = (&v.code, &v.label);
            if code.is_empty() {
                return Some(format!("“{name}” alanının değer listesinde boş kod var."));
            }
            if kind != LayerFieldKind::Text && !canonical_of(field, code) {
                return Some(format!(
                    "“{name}” alanının değer listesindeki “{code}” kodu alanın türüne uymuyor."
                ));
            }
            if trim_white(label).is_empty() {
                return Some(format!(
                    "“{name}” alanının değer listesinde “{code}” kodunun etiketi boş."
                ));
            }
            if !codes.insert(code.as_str()) {
                return Some(format!(
                    "“{name}” alanının değer listesinde “{code}” kodu iki kez var."
                ));
            }
            if !labels.insert(fold(trim_white(label))) {
                return Some(format!(
                    "“{name}” alanının değer listesinde “{label}” etiketi iki kez var."
                ));
            }
            if field.multiple && (code.contains(';') || label.contains(';')) {
                return Some(format!(
                    "“{name}” çok değerli; değer listesinin kodlarında ve etiketlerinde “;” olamaz."
                ));
            }
        }
    }
    if field.min_exclusive && field.min.is_none() {
        return Some(format!(
            "“{name}” alanının alt ucu en azı olmadan hariç tutulamaz."
        ));
    }
    if field.max_exclusive && field.max.is_none() {
        return Some(format!(
            "“{name}” alanının üst ucu en çoğu olmadan hariç tutulamaz."
        ));
    }
    if let (Some(lo), Some(hi)) = (&field.min, &field.max)
        && (field.min_exclusive || field.max_exclusive)
        && range_order(kind, lo, hi) == Some(Ordering::Equal)
    {
        return Some(format!(
            "“{name}” alanının aralığı boş: en azı en çoğuna eşitken uçlar hariç tutulamaz."
        ));
    }
    if let Some(unit) = &field.unit {
        if !kind.is_number() {
            return Some(format!(
                "“{name}” alanında birim yalnız sayı alanlarında olur."
            ));
        }
        if trim_white(unit).is_empty()
            || trim_white(unit) != unit
            || unit.chars().count() > MAX_UNIT
            || unit.chars().any(char::is_control)
        {
            return Some(format!(
                "“{name}” alanının birimi boş olamaz, en çok {MAX_UNIT} karakterdir, boşlukla başlayıp bitmez."
            ));
        }
    }
    for v in field.values.iter().flatten() {
        let code = &v.code;
        if let Some(d) = &v.description
            && (trim_white(d).is_empty() || d.chars().count() > MAX_DESCRIPTION)
        {
            return Some(format!(
                "“{name}” alanının “{code}” değerinin açıklaması boş olamaz ve en çok {MAX_DESCRIPTION} karakterdir."
            ));
        }
    }
    if field
        .values
        .as_ref()
        .is_some_and(|v| !v.is_empty() && v.iter().all(|c| c.retired))
    {
        return Some(format!(
            "“{name}” alanının bütün değerleri kullanımdan kalkmış; en az biri sunulmalı."
        ));
    }
    if field.multiple && kind != LayerFieldKind::Text {
        return Some(format!(
            "“{name}” alanı çok değerli olamaz: bu yalnız metin alanında olur."
        ));
    }
    if let Some(d) = &field.default {
        let optional = LayerField {
            required: false,
            ..field.clone()
        };
        let fits = !trim_white(d).is_empty() && check_value(&optional, d).is_ok_and(|v| v == *d);
        if !fits {
            return Some(format!(
                "“{name}” alanının varsayılanı “{d}” alanın kurallarına uymuyor."
            ));
        }
        if let Some(r) = field.retired_in(d).first() {
            return Some(format!(
                "“{name}” alanının varsayılanı “{r}” kullanımdan kalkmış bir değer."
            ));
        }
    }
    None
}

/// The first problem of a layer's fields: one field's, or a name used
/// twice (folded the Turkish way).
pub fn fields_problem(fields: &[LayerField]) -> Option<String> {
    let mut seen = std::collections::HashSet::new();
    let mut keys = std::collections::HashSet::new();
    for f in fields {
        if let Some(p) = field_problem(f) {
            return Some(p);
        }
        if !keys.insert(f.key()) {
            return Some(format!(
                "“{}” kimliği iki alanda var; bir alanın kimliği ya da adı başka alanın kimliği olamaz.",
                f.key()
            ));
        }
        if !seen.insert(fold(&f.name)) {
            return Some(format!(
                "“{}” adlı iki alan var; alan adları bir kez kullanılır.",
                f.name
            ));
        }
    }
    None
}

/// The problem of a layer's stored fields: [`fields_problem`]'s, or an
/// empty list (a layer without fields does not write one).
pub fn layer_fields_problem(fields: &[LayerField]) -> Option<String> {
    if fields.is_empty() {
        return Some("katmanın alan listesi boş olamaz; alanı yoksa yazılmaz".to_owned());
    }
    fields_problem(fields)
}

// ── Inferred fields and display ────────────────────────────────────────

/// The field Verilerden al gives a key whose values are `values`:
/// the first kind every value that is not blank takes, whole numbers,
/// decimals (with as many fraction digits as the longest has, at most
/// [`MAX_SCALE`]), dates and yes or no words in that order, else text.
pub fn infer_field<'a>(name: &str, values: impl IntoIterator<Item = &'a str>) -> LayerField {
    let values: Vec<&str> = values
        .into_iter()
        .map(trim_white)
        .filter(|v| !v.is_empty())
        .collect();
    let field = |kind| LayerField::new(name, kind);
    if values.is_empty() {
        return field(LayerFieldKind::Text);
    }
    if values.iter().all(|v| matches!(integer(v), Some(Ok(_)))) {
        return field(LayerFieldKind::Integer);
    }
    // Whole numbers past 2⁵³, within 64 bits.
    if values.iter().all(|v| matches!(big_integer(v), Some(Ok(_)))) {
        return field(LayerFieldKind::BigInt);
    }
    let decimals: Option<Vec<Decimal>> = values
        .iter()
        .map(|v| decimal(v).filter(|d| d.digits <= MAX_DIGITS))
        .collect();
    if let Some(decimals) = decimals {
        let scale = decimals.iter().map(|d| d.fraction).max().unwrap_or(0);
        if scale > MAX_SCALE as usize {
            return field(LayerFieldKind::Text);
        }
        return LayerField {
            scale: Some(scale as u32),
            ..field(LayerFieldKind::Decimal)
        };
    }
    if values.iter().all(|v| date(v).is_some()) {
        return field(LayerFieldKind::Date);
    }
    // A date with a time of day, and a time of day alone.
    if values
        .iter()
        .all(|v| v.contains(':') && date_time(v).is_some())
    {
        return field(LayerFieldKind::DateTime);
    }
    if values.iter().all(|v| instant(v).is_some()) {
        return field(LayerFieldKind::Instant);
    }
    if values.iter().all(|v| time_of_day(v).is_some()) {
        return field(LayerFieldKind::Time);
    }
    if values
        .iter()
        .all(|v| matches!(fold(v).as_str(), "evet" | "hayır" | "true" | "false"))
    {
        return field(LayerFieldKind::Boolean);
    }
    // Hyphenated UUIDs only: 32 bare hexadecimal digits may be a hash.
    if values.iter().all(|v| {
        let b = v.as_bytes();
        b.len() == 36
            && b.iter().enumerate().all(|(i, c)| {
                if [8, 13, 18, 23].contains(&i) {
                    *c == b'-'
                } else {
                    c.is_ascii_hexdigit()
                }
            })
    }) {
        return field(LayerFieldKind::Uuid);
    }
    field(LayerFieldKind::Text)
}

/// The fields Verilerden al gives objects' attributes (each object its
/// key–value pairs): one per key, in the order `order` puts the keys (the
/// natural order, which the geometry core has).
pub fn infer_fields<'a>(
    rows: impl IntoIterator<Item = &'a [(String, String)]>,
    order: impl Fn(&str, &str) -> Ordering,
) -> Vec<LayerField> {
    let mut keys: Vec<(&str, Vec<&str>)> = Vec::new();
    for row in rows {
        for (k, v) in row {
            match keys.iter_mut().find(|(name, _)| *name == k.as_str()) {
                Some((_, values)) => values.push(v),
                None => keys.push((k, vec![v])),
            }
        }
    }
    keys.sort_by(|a, b| order(a.0, b.0));
    keys.into_iter()
        .map(|(name, values)| infer_field(name, values))
        .collect()
}

/// How a value of `field` is shown: a code its label, a
/// yes or no Evet or Hayır, a date GG.AA.YYYY, anything else as it is.
pub fn display_value(field: &LayerField, value: &str) -> String {
    if field.holds_many() {
        let labels: Vec<String> = field
            .codes_of(value)
            .into_iter()
            .map(|code| {
                field
                    .values
                    .as_deref()
                    .and_then(|v| v.iter().find(|c| c.code == code))
                    .map_or_else(|| code.to_owned(), |c| c.label.clone())
            })
            .collect();
        return labels.join(MULTIPLE_JOIN);
    }
    if let Some(c) = field
        .values
        .as_deref()
        .and_then(|v| v.iter().find(|c| c.code == value))
    {
        return c.label.clone();
    }
    match field.kind {
        LayerFieldKind::Boolean => match value {
            "true" => "Evet".to_owned(),
            "false" => "Hayır".to_owned(),
            _ => value.to_owned(),
        },
        LayerFieldKind::Date
            if value.len() == 10
                && value.as_bytes()[4] == b'-'
                && value.as_bytes()[7] == b'-'
                && digits(&value[0..4])
                && digits(&value[5..7])
                && digits(&value[8..10]) =>
        {
            format!("{}.{}.{}", &value[8..10], &value[5..7], &value[0..4])
        }
        // GG.AA.YYYY SS:DD, the seconds when there are some.
        LayerFieldKind::DateTime if date_time(value).as_deref() == Some(value) => {
            let clock = &value[11..];
            let clock = clock.strip_suffix(":00").unwrap_or(clock);
            format!(
                "{}.{}.{} {clock}",
                &value[8..10],
                &value[5..7],
                &value[0..4]
            )
        }
        LayerFieldKind::Time if time_of_day(value).as_deref() == Some(value) => {
            value.strip_suffix(":00").unwrap_or(value).to_owned()
        }
        // GG.AA.YYYY SS:DD:SS[.k] and its offset, UTC said.
        LayerFieldKind::Instant if instant(value).as_deref() == Some(value) => {
            let rest = &value[11..];
            let at = rest.find(['Z', '+', '-']).unwrap_or(rest.len());
            let zone = match &rest[at..] {
                "Z" => "UTC",
                z => z,
            };
            format!(
                "{}.{}.{} {} {zone}",
                &value[8..10],
                &value[5..7],
                &value[0..4],
                &rest[..at]
            )
        }
        // The bytes' count, not the base64.
        LayerFieldKind::Binary => match binary_bytes(value) {
            Some(b) => format!("ikili, {} bayt", b.len()),
            None => value.to_owned(),
        },
        _ => value.to_owned(),
    }
}

// A place that names a layer's field (`cad.fields.usage`): `kentos_forms::field_refs` finds them.
