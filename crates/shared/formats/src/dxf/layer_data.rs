//! What a LAYER record keeps in extended data of the format's own applications (docs/adr/9507 §7): the transparency
//! (`AcCmTransparency`, a 1071 as an entity's 440) and the description (`AcAecLayerStandard`, the second 1000).

use super::lexer::Pair;
use super::strings::Decoder;
use super::writer::Out;
use crate::num::parse_int;

/// The application of a layer's transparency.
pub(super) const TRANSPARENCY: &str = "AcCmTransparency";
/// The application of a layer's description.
pub(super) const DESCRIPTION: &str = "AcAecLayerStandard";

/// A transparency as the format writes one: 0x02000000 with the alpha.
pub(super) fn alpha_of(transparency: f64) -> i64 {
    let alpha = ((1.0 - transparency) * 255.0).round().clamp(0.0, 255.0) as i64;
    0x0200_0000 | alpha
}

/// The transparency of such a number, in whole percents, at most 0.9; none when it is opaque or follows another's.
pub(super) fn of_alpha(value: i64) -> Option<f64> {
    if value & 0x0200_0000 == 0 {
        return None;
    }
    let alpha = (value & 0xFF) as f64;
    let percent = ((255.0 - alpha) / 255.0 * 100.0).round();
    Some((percent / 100.0).min(kentos_contracts::MAX_TRANSPARENCY)).filter(|t| *t > 0.0)
}

/// The transparency and the description of a LAYER record's groups.
pub(super) fn read(groups: &[Pair<'_>], dec: Decoder) -> (Option<f64>, Option<String>) {
    let (mut transparency, mut texts) = (None, Vec::new());
    let mut app = String::new();
    for p in groups {
        match p.code {
            1001 => app = p.text().trim().to_owned(),
            1071 if app.eq_ignore_ascii_case(TRANSPARENCY) => {
                transparency = parse_int(p.text()).and_then(of_alpha).or(transparency);
            }
            1000 if app.eq_ignore_ascii_case(DESCRIPTION) => texts.push(dec.string(p.value)),
            _ => {}
        }
    }
    // One line of at most 255 letters, as the drawing keeps one.
    let words = texts
        .get(1)
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .map(|t| {
            t.chars()
                .take(kentos_contracts::MAX_LAYER_DESCRIPTION)
                .collect::<String>()
        })
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty());
    (transparency, words)
}

/// Writes them, after the record's other groups.
pub(super) fn write(out: &mut Out, transparency: Option<f64>, description: Option<&str>) {
    if let Some(t) = transparency {
        out.str(1001, TRANSPARENCY);
        out.int(1071, alpha_of(t));
    }
    if let Some(text) = description {
        out.str(1001, DESCRIPTION);
        out.str(1000, "");
        out.str(1000, text);
    }
}
