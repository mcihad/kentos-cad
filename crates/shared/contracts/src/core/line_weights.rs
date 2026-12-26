//! Line weights (usage review G30-27, docs/adr/9369): the 24 weights a DXF file can hold, the ISO 128 pen series the
//! lists offer first, the DXF weight nearest any other, and the project's named pens (Kalem kalınlıkları, the `.kcad`
//! extension `kentos.pens`). A weight is paper millimetres; an object or a layer may hold any from 0 to 100 mm
//! (`invalid_line_weight`), a DXF file only these.

use serde::{Deserialize, Serialize};

/// DXF's line weights in hundredths of a millimetre (group code 370); no other value is valid there.
pub const DXF_HUNDREDTHS: [u16; 24] = [
    0, 5, 9, 13, 15, 18, 20, 25, 30, 35, 40, 50, 53, 60, 70, 80, 90, 100, 106, 120, 140, 158, 200,
    211,
];

/// The drawing's default weight, mm: what an object or a layer of “Varsayılan” weight is drawn with.
pub const DEFAULT_LINE_WEIGHT: f64 = 0.25;

/// The ISO 128 series of line widths (each about √2 times the one before): the lists' first weights.
pub const ISO_SERIES: [f64; 9] = [0.13, 0.18, 0.25, 0.35, 0.5, 0.7, 1.0, 1.4, 2.0];

/// The widest weight an object, a layer or a pen holds, in millimetres.
pub const MAX_LINE_WEIGHT: f64 = 100.0;

/// The most pens a project names.
pub const MAX_PENS: usize = 64;

/// The longest pen name, in characters.
pub const MAX_PEN_NAME: usize = 64;

/// DXF's weights in millimetres, thinnest first.
pub fn dxf_weights() -> impl Iterator<Item = f64> {
    DXF_HUNDREDTHS.iter().map(|h| f64::from(*h) / 100.0)
}

/// Whether `mm` is a weight a DXF file holds as it is.
pub fn is_dxf_weight(mm: f64) -> bool {
    dxf_weights().any(|w| w == mm)
}

/// Whether `mm` is a weight an object, a layer or a pen may hold: a number from 0 to 100.
pub fn valid_line_weight(mm: f64) -> bool {
    mm.is_finite() && (0.0..=MAX_LINE_WEIGHT).contains(&mm)
}

/// The DXF weight nearest `mm` in hundredths, and whether it differs from `mm`; none for a weight that is not a
/// number of 0 or more.
pub fn dxf_nearest(mm: f64) -> Option<(u16, bool)> {
    if !mm.is_finite() || mm < 0.0 {
        return None;
    }
    let x = mm * 100.0;
    let best = DXF_HUNDREDTHS.iter().copied().min_by(|a, b| {
        (f64::from(*a) - x)
            .abs()
            .total_cmp(&(f64::from(*b) - x).abs())
    })?;
    Some((best, (f64::from(best) - x).abs() > 1e-6))
}

/// A pen of the project (Kalem kalınlıkları): a name the lists show beside its weight. A pen is its weight with a
/// name: an object or a layer holds the weight, and changing a pen's weight in `cad.settings.set` gives the objects and
/// layers at its old weight the new one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pen {
    /// Its name, unique in the project whatever the letters' case, 1 to 64 characters without white space around.
    pub name: String,
    /// Its weight on paper in millimetres, 0 to 100, no other pen's.
    #[cfg_attr(
        feature = "schema",
        schemars(range(min = 0.0, max = 100.0), extend("x-unit" = "paper-mm"))
    )]
    pub weight: f64,
}

/// What is wrong with a project's pens, if anything: too many, a name empty, too long or with white space around, a
/// name twice (whatever the case), a weight not from 0 to 100 mm, a weight twice.
pub fn pens_problem(pens: &[Pen]) -> Option<String> {
    if pens.len() > MAX_PENS {
        return Some(format!(
            "{} kalem var; bir proje en çok {MAX_PENS} kalem tanımlar",
            pens.len()
        ));
    }
    for (i, pen) in pens.iter().enumerate() {
        let n = i + 1;
        if pen.name.trim().is_empty() {
            return Some(format!("{n}. kalemin adı boş"));
        }
        if pen.name.trim() != pen.name {
            return Some(format!(
                "{n}. kalemin adının başında ya da sonunda boşluk var"
            ));
        }
        if pen.name.chars().count() > MAX_PEN_NAME {
            return Some(format!("{n}. kalemin adı {MAX_PEN_NAME} karakterden uzun"));
        }
        if !valid_line_weight(pen.weight) {
            return Some(format!(
                "“{}” kaleminin kalınlığı 0 ile 100 mm arasında değil",
                pen.name
            ));
        }
        let key = crate::blocks::name_key(&pen.name);
        if let Some(other) = pens[..i]
            .iter()
            .find(|o| crate::blocks::name_key(&o.name) == key)
        {
            return Some(format!("“{}” adı iki kalemde var", other.name));
        }
        if let Some(other) = pens[..i].iter().find(|o| o.weight == pen.weight) {
            return Some(format!(
                "“{}” ve “{}” aynı kalınlıkta; her kalınlığın bir adı olur",
                other.name, pen.name
            ));
        }
    }
    None
}

/// Whether two pen names are the same pen (letters' case aside, Turkish I as Turkish).
pub fn same_pen_name(a: &str, b: &str) -> bool {
    crate::blocks::name_key(a) == crate::blocks::name_key(b)
}

/// The pen whose weight `mm` is, if any.
pub fn pen_of(pens: &[Pen], mm: f64) -> Option<&Pen> {
    pens.iter().find(|p| p.weight == mm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dxf_nearest_rounds_to_the_24_weights() {
        assert_eq!(dxf_nearest(1.0), Some((100, false)));
        assert_eq!(dxf_nearest(1.4), Some((140, false)));
        assert_eq!(dxf_nearest(2.0), Some((200, false)));
        assert_eq!(dxf_nearest(1.25), Some((120, true)));
        assert_eq!(dxf_nearest(5.0), Some((211, true)));
        assert_eq!(dxf_nearest(0.06), Some((5, true)));
        assert_eq!(dxf_nearest(-0.1), None);
        assert_eq!(dxf_nearest(f64::NAN), None);
        assert_eq!(dxf_weights().count(), 24);
        assert!(ISO_SERIES.iter().all(|w| is_dxf_weight(*w)));
    }

    #[test]
    fn pens_are_named_once_and_weigh_apart() {
        let pen = |name: &str, weight| Pen {
            name: name.into(),
            weight,
        };
        assert_eq!(pens_problem(&[pen("İnce", 0.18), pen("Kalın", 0.7)]), None);
        assert!(pens_problem(&[pen(" ", 0.18)]).is_some());
        assert!(pens_problem(&[pen(" İnce", 0.18)]).is_some());
        assert!(pens_problem(&[pen("İnce", 0.18), pen("ince", 0.25)]).is_some());
        assert!(pens_problem(&[pen("A", 0.18), pen("B", 0.18)]).is_some());
        assert!(pens_problem(&[pen("A", 100.5)]).is_some());
        assert!(pens_problem(&[pen(&"x".repeat(65), 0.5)]).is_some());
        assert_eq!(
            pen_of(&[pen("Kalın", 0.7)], 0.7).map(|p| p.name.as_str()),
            Some("Kalın")
        );
    }
}
