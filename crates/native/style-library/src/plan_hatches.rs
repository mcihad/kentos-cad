//! The spatial plans regulation's legend hatches as hatch patterns (usage review G30-36, docs/adr/9382): every MPYY
//! area symbol of the system library that hatches with lines (`hatchFill`) and lays no marker tiles becomes a pattern of
//! line families in paper millimetres, with the line colour the symbol gives (a colour of its own; the ink none) and its
//! background (the symbol's solid fill). Tarama's Desen lists them under Mekânsal plan; `cad.entities.hatch` finds them
//! by their name, so the command, the file and the DXF name each the same.

use std::sync::OnceLock;

use kentos_contracts::{MAX_PATTERN_NAME, PatternLine};
use serde_json::Value;

/// One legend hatch.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanHatch {
    /// The pattern's name: `MPYY_` and the plan's and the symbol's words (`MPYY_UIP_PARK_ALANI`), at most 64 letters.
    pub name: String,
    /// The library symbol it is read from.
    pub symbol: String,
    /// The symbol's name (`Park alanı`).
    pub title: String,
    /// The plan it belongs to: UİP, NİP, ÇDP or MSP.
    pub plan: &'static str,
    /// Its families, in paper millimetres.
    pub lines: Vec<PatternLine>,
    /// Its lines' own colour, `#RRGGBB`; none: the drawing's (the legend's ink).
    pub color: Option<String>,
    /// Its background, `#RRGGBB`; none: no fill.
    pub background: Option<String>,
    /// The regulation's place for it (`EK-1d s.4`), when the library says it.
    pub reference: Option<String>,
}

impl PlanHatch {
    /// What Desen's menu says for it: its name and its plan.
    pub fn label(&self) -> String {
        format!("{} ({})", self.title, self.plan)
    }
}

/// The plan of a symbol's second category.
fn plan_of(category: &str) -> Option<&'static str> {
    match category {
        "Uygulama imar planı" => Some("UİP"),
        "Nazım imar planı" => Some("NİP"),
        "Çevre düzeni planı" => Some("ÇDP"),
        "Mekânsal strateji planı" => Some("MSP"),
        _ => None,
    }
}

/// A colour of its own as written: `#RRGGBB` in capitals; none for the ink, a name or an expression.
fn own_colour(v: Option<&Value>) -> Option<String> {
    let text = v?.as_str()?;
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6)?;
    u32::from_str_radix(hex, 16)
        .ok()
        .map(|_| format!("#{}", hex.to_ascii_uppercase()))
}

fn number(v: Option<&Value>) -> f64 {
    v.and_then(Value::as_f64).unwrap_or(0.0)
}

/// A hatch fill layer as a family: lines at `angle` through the point `offset` across them and `dashOffset` back along
/// them, `spacing` apart, drawn as `dash` says (on, off …). The style draws a family so (`paints`, read backwards).
fn family(layer: &Value) -> Option<PatternLine> {
    let angle = layer.get("angle")?.as_f64()?;
    let spacing = layer.get("spacing")?.as_f64()?;
    if !(spacing > 0.0 && spacing.is_finite() && angle.is_finite()) {
        return None;
    }
    let across = number(layer.get("offset"));
    let back = number(layer.get("dashOffset"));
    let origin = if across == 0.0 && back == 0.0 {
        [0.0, 0.0]
    } else {
        let (s, c) = kentos_num::sin_cos(angle * std::f64::consts::PI / 180.0);
        // Exact zeros where the turn is a right angle's: no 6e-17 in a written PAT.
        let tidy = |x: f64| if x.abs() < 1e-12 { 0.0 } else { x };
        [tidy(-s * across - c * back), tidy(c * across - s * back)]
    };
    let dashes = layer
        .get("dash")
        .and_then(Value::as_array)
        .map(|d| {
            d.iter()
                .filter_map(Value::as_f64)
                .enumerate()
                .map(|(i, x)| if i % 2 == 0 { x } else { -x })
                .collect()
        })
        .unwrap_or_default();
    Some(PatternLine {
        angle,
        origin,
        offset: [0.0, spacing],
        dashes,
    })
}

/// The pattern name of a symbol's id: `MPYY_`, the plan's word and the symbol's last word, in capitals, `_` for `-`,
/// at most [`MAX_PATTERN_NAME`] letters.
fn name_of(id: &str) -> String {
    let parts: Vec<&str> = id.split('.').collect();
    let plan = parts.get(1).copied().unwrap_or_default();
    let last = parts.last().copied().unwrap_or_default();
    format!("MPYY_{plan}_{last}")
        .to_ascii_uppercase()
        .replace('-', "_")
        .chars()
        .take(MAX_PATTERN_NAME)
        .collect()
}

fn read() -> Vec<PlanHatch> {
    let mut out = Vec::new();
    for item in crate::system::items() {
        let path = item.path();
        let (Some(&"MPYY"), Some(plan)) = (path.first(), path.get(1).and_then(|c| plan_of(c)))
        else {
            continue;
        };
        let Some(layers) = item
            .symbol()
            .filter(|s| s.get("type").and_then(Value::as_str) == Some("fill"))
            .and_then(|s| s.get("layers"))
            .and_then(Value::as_array)
        else {
            continue;
        };
        let is = |l: &Value, k: &str| l.get("type").and_then(Value::as_str) == Some(k);
        // Marker tiles are no line families: such a legend waits for tiled patterns.
        if layers.iter().any(|l| is(l, "patternFill")) {
            continue;
        }
        let hatches: Vec<&Value> = layers.iter().filter(|l| is(l, "hatchFill")).collect();
        let lines: Vec<PatternLine> = hatches.iter().filter_map(|l| family(l)).collect();
        if lines.is_empty() || lines.len() != hatches.len() {
            continue;
        }
        let background = layers
            .iter()
            .find(|l| is(l, "simpleFill"))
            .and_then(|l| own_colour(l.get("color")));
        out.push(PlanHatch {
            name: name_of(item.id()),
            symbol: item.id().to_owned(),
            title: item.name().to_owned(),
            plan,
            lines,
            color: hatches.iter().find_map(|l| own_colour(l.get("color"))),
            background,
            reference: item.text("reference").map(str::to_owned),
        });
    }
    out
}

/// The legend hatches, in the library's order.
pub fn plan_hatches() -> &'static [PlanHatch] {
    static HATCHES: OnceLock<Vec<PlanHatch>> = OnceLock::new();
    HATCHES.get_or_init(read)
}

/// The legend hatch of a name (its case aside), or of its symbol's id.
pub fn plan_hatch(name: &str) -> Option<&'static PlanHatch> {
    let n = name.trim();
    plan_hatches()
        .iter()
        .find(|h| h.name.eq_ignore_ascii_case(n) || h.symbol == n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_legends_line_hatches_are_patterns_with_their_colours() {
        let all = plan_hatches();
        assert!(all.len() >= 150, "{}", all.len());
        let mut names: Vec<&str> = all.iter().map(|h| h.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), all.len(), "one name each");
        assert!(
            all.iter()
                .all(|h| h.name.chars().count() <= MAX_PATTERN_NAME)
        );
        assert!(all.iter().all(|h| !h.name.contains(',')));
        // A legend of the ÇDP: vertical lines 3 mm apart over its fill.
        let meskun = plan_hatch("MPYY_CDP_KENTSEL_MESKUN_ALAN").expect("kentsel meskûn alan");
        assert_eq!(meskun.plan, "ÇDP");
        assert_eq!(
            meskun.lines,
            [PatternLine {
                angle: 90.0,
                origin: [0.0, 0.0],
                offset: [0.0, 3.0],
                dashes: vec![],
            }]
        );
        assert!(meskun.background.is_some());
        assert_eq!(meskun.color, None, "the ink is the drawing's");
        assert_eq!(meskun.label(), "Kentsel meskûn (yerleşik) alan (ÇDP)");
        // Found by its symbol's id too.
        assert_eq!(
            plan_hatch("mpyy.cdp.yerlesim.kentsel-meskun-alan").map(|h| h.name.as_str()),
            Some("MPYY_CDP_KENTSEL_MESKUN_ALAN")
        );
        // A dashed family with its offsets: lines 10 on, 3 off, shifted across and back along as the style draws them.
        let dashed = all
            .iter()
            .flat_map(|h| &h.lines)
            .find(|l| !l.dashes.is_empty() && l.origin != [0.0, 0.0])
            .expect("a dashed family with an offset");
        assert_eq!(dashed.dashes, [10.0, -3.0]);
    }
}
