//! How a dimension's value is written (docs/adr/0321 §2, §3, 9517): the one place the drawing's labels, the queries,
//! the plot and the file readers take it from, so a reader can tell whether KentOS writes what the file shows. The
//! cases of fixtures/text/v1/dimension-values.json.

use kentos_contracts::{
    DecimalMark, DimensionLook, DimensionOptions, DimensionZeros, DrawingUnit, LengthStyle,
    ToleranceKind,
};
use kentos_geometry_core::display::fixed;
use kentos_geometry_core::geom::dimension::LEVEL_DECIMALS;
use kentos_geometry_core::tools::imperial::{Style, format_inches};

/// An angle's decimals unless its look says its own.
pub const ANGLE_DECIMALS: usize = 4;

/// The project's units a look falls back to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Units {
    pub unit: DrawingUnit,
    /// How the project writes lengths: decimal, or feet and inches.
    pub style: Style,
    pub length_decimals: usize,
    /// Angles in grads, not degrees.
    pub grads: bool,
}

/// A measured value (`metres`, radians, per cent) of the layout's `unit` and `prefix`, as written in `look`; a text
/// written over it is shown with `<>` as the value, one without `<>` alone.
pub fn dimension_value(
    units: &Units,
    prefix: &str,
    unit: &str,
    value: f64,
    look: &DimensionLook,
    text: Option<&str>,
) -> String {
    // The layout names a coordinate's axis in the surveyor's order; it is read as the drawing's (UR-009).
    let prefix = match prefix {
        "Y=" if unit == "coordinate" => "X=",
        "X=" if unit == "coordinate" => "Y=",
        _ => prefix,
    };
    let written = measured(units, prefix, unit, value, look);
    match text {
        Some(t) => t.replace("<>", &written),
        None => written,
    }
}

/// The value alone, with the look's prefix, the kind's and the look's suffix around it.
fn measured(units: &Units, prefix: &str, unit: &str, value: f64, look: &DimensionLook) -> String {
    let options = look.options.as_deref().cloned().unwrap_or_default();
    let mark = |s: String| match options.decimal_mark {
        Some(DecimalMark::Comma) => s.replace('.', ","),
        None => s,
    };
    let mut after = String::new();
    let number = match unit {
        "none" => return String::new(),
        "level" => mark(level(value, look)),
        "angle" => mark(angle(units, value, &options)),
        "percent" => mark(fixed(value, look.decimals.map_or(2, |d| d as usize))),
        _ => {
            if let Some(alt) = options.alt {
                let decimals = alt.decimals.map_or(units.length_decimals, |d| d as usize);
                after = mark(format!(
                    " [{}]",
                    fixed(value * alt.unit.per_metre(), decimals)
                ));
            }
            mark(length(units, value, look, &options))
        }
    };
    format!(
        "{}{prefix}{number}{}{after}",
        look.prefix.as_deref().unwrap_or_default(),
        look.suffix.as_deref().unwrap_or_default()
    )
}

/// A length rounded to its increment, with its tolerance.
fn length(units: &Units, value: f64, look: &DimensionLook, options: &DimensionOptions) -> String {
    let rounded = match options.round {
        Some(r) => (value / r).round() * r,
        None => value,
    };
    let number = |v: f64, decimals: Option<u32>| length_number(units, v, look, options, decimals);
    match options.tolerance {
        Some(t) if t.kind == ToleranceKind::Limits => format!(
            "{}/{}",
            number(rounded + t.upper, t.decimals),
            number(rounded - t.lower.unwrap_or(0.0), t.decimals)
        ),
        Some(t) if t.kind == ToleranceKind::Symmetric => {
            format!("{} ±{}", number(rounded, None), number(t.upper, t.decimals))
        }
        Some(t) => format!(
            "{} +{} -{}",
            number(rounded, None),
            number(t.upper, t.decimals),
            number(t.lower.unwrap_or(0.0), t.decimals)
        ),
        None => number(rounded, None),
    }
}

/// A length in its unit and style: feet and inches with their marks, else decimal with its zeros.
fn length_number(
    units: &Units,
    metres: f64,
    look: &DimensionLook,
    options: &DimensionOptions,
    decimals: Option<u32>,
) -> String {
    let unit = look.unit.unwrap_or(units.unit);
    let style = match (options.length_style, look.unit) {
        (Some(LengthStyle::Architectural), _) => Style::Architectural,
        (Some(LengthStyle::Engineering), _) => Style::Engineering,
        (Some(LengthStyle::Fractional), _) => Style::Fractional,
        (Some(LengthStyle::Decimal), _) | (None, Some(_)) => Style::Decimal,
        (None, None) => units.style,
    };
    let d = decimals
        .or(look.decimals)
        .map_or(units.length_decimals, |d| d as usize);
    if matches!(unit, DrawingUnit::In | DrawingUnit::Ft) && style != Style::Decimal {
        return format_inches(metres * 10_000.0 / 254.0, style, d as u32);
    }
    without_zeros(fixed(metres * unit.per_metre(), d), options.zeros)
}

/// An angle in the project's unit; with decimals of its own the options' zeros go for it too.
fn angle(units: &Units, radians: f64, options: &DimensionOptions) -> String {
    let grads = (radians * 200.0) / std::f64::consts::PI;
    let (value, unit) = if units.grads {
        (grads, " g")
    } else {
        (grads / (400.0 / 360.0), "°")
    };
    let number = match options.angle_decimals {
        Some(d) => without_zeros(fixed(value, d as usize), options.zeros),
        None => fixed(value, ANGLE_DECIMALS),
    };
    format!("{number}{unit}")
}

/// `text` without the zeros `zeros` leaves out.
fn without_zeros(mut text: String, zeros: Option<DimensionZeros>) -> String {
    if matches!(zeros, Some(DimensionZeros::Trailing | DimensionZeros::Both)) && text.contains('.')
    {
        text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
    }
    if matches!(zeros, Some(DimensionZeros::Leading | DimensionZeros::Both)) {
        if let Some(rest) = text.strip_prefix("0.") {
            text = format!(".{rest}");
        } else if let Some(rest) = text.strip_prefix("-0.") {
            text = format!("-.{rest}");
        }
    }
    text
}

/// A level's elevation (docs/adr/0322): metres rounded to its look's increment, its decimals (absent: 2), signed:
/// `+3.20`, `-1.50`, `±0.00` when the digits shown are all zero.
fn level(metres: f64, look: &DimensionLook) -> String {
    let rounded = match look.options.as_deref().and_then(|o| o.round) {
        Some(r) => (metres / r).round() * r,
        None => metres,
    };
    let decimals = look.decimals.unwrap_or(LEVEL_DECIMALS) as usize;
    let digits = fixed(rounded.abs(), decimals);
    let sign = if digits.chars().all(|c| c == '0' || c == '.') {
        "±"
    } else if rounded < 0.0 {
        "-"
    } else {
        "+"
    };
    format!("{sign}{digits}")
}
