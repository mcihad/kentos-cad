//! An object's look beyond its colour and line weight (docs/adr/0260): its
//! own line type and the scale of its pattern, its transparency, its place in
//! its layer's drawing order and, on a block's object, the parts of its look
//! that follow its own layer rather than the insert's (by layer in a
//! block). Absent, each part is its source's: the layer's in the drawing, the
//! insert's in a block (docs/adr/0139, 0144).

use serde::{Deserialize, Serialize};
#[cfg(feature = "ts")]
use ts_rs::TS;

use crate::layer::LineType;

/// The most transparent an object may be: 90 %.
pub const MAX_TRANSPARENCY: f64 = 0.9;
/// The largest line type scale.
pub const MAX_LINE_TYPE_SCALE: f64 = 1000.0;

/// A part of an object's look whose source can be its layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum LookPart {
    Color,
    LineType,
    LineWeight,
    Transparency,
}

impl LookPart {
    /// Every part, in the contract's order.
    pub const ALL: [LookPart; 4] = [
        LookPart::Color,
        LookPart::LineType,
        LookPart::LineWeight,
        LookPart::Transparency,
    ];

    /// Its name in the contract and the file (`lineType`).
    pub fn name(self) -> &'static str {
        match self {
            LookPart::Color => "color",
            LookPart::LineType => "lineType",
            LookPart::LineWeight => "lineWeight",
            LookPart::Transparency => "transparency",
        }
    }

    /// The part of `name`; none for another word.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// An object's line type, its scale, transparency, drawing order and, on a
/// block's object, the parts that follow its own layer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ObjectLook {
    /// Its own line type; absent: its source's (the layer's, or the insert's in a block).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub line_type: Option<LineType>,
    /// Its own project line type by its name (docs/adr/0313 §1), its nearest built-in in `line_type`; absent:
    /// `line_type`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub line_pattern: Option<String>,
    /// Its pattern's own factor, above 0, at most 1000; absent: 1. Always the object's own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub line_type_scale: Option<f64>,
    /// How transparent it is, 0 to 0.9; absent: its source's (none for a layer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(range(min = 0.0, max = 0.9)))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "1")))]
    pub transparency: Option<f64>,
    /// Its place in its layer's drawing order: lower first, equals in the
    /// document's order; absent: 0; a 32-bit integer. Only a drawing's object has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub order: Option<i32>,
    /// On a block's object, the parts without a value of their own that
    /// follow the object's layer instead of the insert; in order, once each,
    /// never one with a value of its own.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "ts", ts(as = "Option<Vec<LookPart>>", optional))]
    pub by_layer: Vec<LookPart>,
    /// An area's mask: it fills with the drawing's background and covers
    /// what is drawn before it; only an area has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub wipeout: Option<Wipeout>,
    /// Its own symbol's size and turn (Sembol yerleştir, docs/adr/9377): a point's library marker drawn at `size`
    /// turned by `angle`, each placement on its own; only a point with its own symbol has it. Absent: the symbol's
    /// own size, unturned, as every other object of it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub symbol_place: Option<SymbolPlace>,
    /// The object whose attributes its own symbol reads (İmar sembolü, docs/adr/9378): a decision area's persistent
    /// id; the symbol's variable texts show that object's values as they are now, the point holds none of its own.
    /// Only a drawing's point with its own symbol has it. Absent: the symbol reads the point's own attributes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub symbol_of: Option<crate::identity::EntityId>,
    /// A hatch's background (Arka plan, usage review G30-36, docs/adr/9382): `#RRGGBB`, filled over the hatch's region
    /// under its pattern, as the regulation's legends fill an area and hatch it. Only a hatch has it. Absent: the pattern
    /// alone over what lies under it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub background: Option<String>,
    /// What the object is in the drawing's zoning plan (İmar planı, docs/adr/9255): its boundary, a road's centre line,
    /// a dividing line, a block worked out from them … Only a drawing's object has it. Absent: none of the plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "ts", ts(optional))]
    pub plan_part: Option<PlanPart>,
}

/// What an object is in the drawing's zoning plan (docs/adr/9255 §2). The plan is worked out from these roles, never
/// from the layer an object lies on: the layer is the user's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PlanPart {
    /// The plan's boundary (plan sınırı): an area or a closed line.
    Boundary,
    /// A road's centre line (yol aksı); its width is its attribute `Genislik`.
    Road,
    /// A line that divides the blocks it crosses (bölme çizgisi).
    Divider,
    /// A block the roads leave (ada): worked out, it follows them; its attributes are the plan's decision there.
    Block,
    /// An area drawn by hand, or a block changed by hand: the blocks go round it.
    Area,
    /// The roads' outer edge where the plan has no boundary: worked out, it follows them.
    Edge,
}

impl PlanPart {
    /// Every part, in the contract's order.
    pub const ALL: [PlanPart; 6] = [
        PlanPart::Boundary,
        PlanPart::Road,
        PlanPart::Divider,
        PlanPart::Block,
        PlanPart::Area,
        PlanPart::Edge,
    ];

    /// Its name in the contract and the file (`road`).
    pub fn name(self) -> &'static str {
        match self {
            PlanPart::Boundary => "boundary",
            PlanPart::Road => "road",
            PlanPart::Divider => "divider",
            PlanPart::Block => "block",
            PlanPart::Area => "area",
            PlanPart::Edge => "edge",
        }
    }

    /// The part of `name`; none for another word.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }

    /// Whether the program works it out from the others.
    pub fn is_derived(self) -> bool {
        matches!(self, PlanPart::Block | PlanPart::Edge)
    }

    /// The kinds that can be it, by their names in the contract.
    pub fn kinds(self) -> &'static [&'static str] {
        match self {
            PlanPart::Boundary => &["polygon", "polyline", "circle"],
            PlanPart::Road => &["line", "polyline", "arc", "circle"],
            PlanPart::Divider => &["line", "polyline", "arc"],
            PlanPart::Block | PlanPart::Area | PlanPart::Edge => &["polygon"],
        }
    }
}

/// What is wrong with an object's part in the plan (`look.planPart`, docs/adr/9255), said so a reader can fix it; none:
/// it is right. `kind`: the object's name in the contract; `in_block`: whether it is a block definition's object.
pub fn plan_part_problem(look: &ObjectLook, kind: &str, in_block: bool) -> Option<String> {
    let part = look.plan_part?;
    if in_block {
        return Some("Blok tanımının nesnesi imar planının bir parçası olamaz.".into());
    }
    (!part.kinds().contains(&kind)).then(|| {
        format!(
            "İmar planında “{}” yalnız şu türlerde olur: {}; bu nesne bir {kind}.",
            part.name(),
            part.kinds().join(", ")
        )
    })
}

/// What a placed symbol's size is measured in (docs/adr/9377).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum SymbolSizeUnit {
    /// Millimetres on paper: the drawing scale makes them ground (1:1000, 3 mm → 3 m); a symbol of the paper, as
    /// the symbol sizes' Çizim ölçeğinde draws every symbol.
    #[default]
    Paper,
    /// Metres on the ground (gerçek boy): the same at every drawing scale.
    World,
}

impl SymbolSizeUnit {
    /// Its name in the contract and the file.
    pub fn name(self) -> &'static str {
        match self {
            SymbolSizeUnit::Paper => "paper",
            SymbolSizeUnit::World => "world",
        }
    }

    /// The unit of `name`; none for another word.
    pub fn from_name(name: &str) -> Option<Self> {
        [SymbolSizeUnit::Paper, SymbolSizeUnit::World]
            .into_iter()
            .find(|u| u.name() == name)
    }
}

/// A placed symbol's size and turn (docs/adr/9377).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SymbolPlace {
    /// The symbol's size: its largest part's, as the library's own size measures it; above 0, at most
    /// [`MAX_SYMBOL_PAPER_MM`] paper mm or [`MAX_SYMBOL_WORLD_M`] metres.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "symbol-size")))]
    pub size: f64,
    /// What `size` is in.
    #[serde(default)]
    pub unit: SymbolSizeUnit,
    /// Its turn, degrees counter-clockwise from east (the drawing's angles), added to the symbol's own; absent: 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub angle: f64,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// What is wrong with an object's bound symbol (`look.symbolOf`, docs/adr/9378), said so a reader can fix it; none: it
/// is right. `kind`: the object's name in the contract; `has_symbol`: whether it has its own symbol; `in_block`:
/// whether it is a block's object (which names no object of the drawing).
pub fn symbol_of_problem(
    look: &ObjectLook,
    kind: &str,
    has_symbol: bool,
    in_block: bool,
) -> Option<String> {
    let of = look.symbol_of?;
    if kind != "point" {
        return Some(format!(
            "Sembolün bağlı nesnesi yalnız noktada olur; bu nesne bir {kind}."
        ));
    }
    if !has_symbol {
        return Some(
            "Noktanın bağlı nesnesi var ama kendi sembolü yok: önce sembolünü verin.".into(),
        );
    }
    if in_block {
        return Some("Blok tanımının noktası çizimin bir nesnesine bağlanamaz.".into());
    }
    if of.is_nil() {
        return Some("Sembolün bağlı nesnesinin kimliği boş olamaz.".into());
    }
    None
}

/// Whether `text` is a colour as a hatch's background is written: `#RRGGBB`, its digits in capitals.
pub fn is_background_colour(text: &str) -> bool {
    text.len() == 7
        && text.starts_with('#')
        && text[1..]
            .chars()
            .all(|c| c.is_ascii_digit() || ('A'..='F').contains(&c))
}

/// What is wrong with an object's background (`look.background`, docs/adr/9382), said so a reader can fix it; none: it
/// is right. `kind`: the object's name in the contract.
pub fn background_problem(look: &ObjectLook, kind: &str) -> Option<String> {
    let colour = look.background.as_deref()?;
    if kind != "hatch" {
        return Some(format!(
            "Arka plan rengi yalnız taramada olur; bu nesne bir {kind}."
        ));
    }
    if !is_background_colour(colour) {
        return Some(format!(
            "Taramanın arka planı #RRGGBB biçiminde, büyük harfli bir renk olmalı; “{colour}” verildi."
        ));
    }
    None
}

/// The largest placed symbol on paper, mm: an A0 sheet's short side is 841.
pub const MAX_SYMBOL_PAPER_MM: f64 = 1000.0;
/// The largest placed symbol on the ground, m.
pub const MAX_SYMBOL_WORLD_M: f64 = 100_000.0;

/// What is wrong with an object's placed symbol (`look.symbolPlace`), said so a reader can fix it; none: it is right
/// (docs/adr/9377). `kind`: the object's name in the contract; `has_symbol`: whether it has its own symbol.
pub fn symbol_place_problem(look: &ObjectLook, kind: &str, has_symbol: bool) -> Option<String> {
    let place = look.symbol_place?;
    if kind != "point" {
        return Some(format!(
            "Sembolün kendi boyu ve dönüşü yalnız noktada olur; bu nesne bir {kind}."
        ));
    }
    if !has_symbol {
        return Some(
            "Sembolün boyu ve dönüşü var ama noktanın kendi sembolü yok: önce sembolünü verin."
                .into(),
        );
    }
    let (most, unit) = match place.unit {
        SymbolSizeUnit::Paper => (MAX_SYMBOL_PAPER_MM, "mm (kâğıtta)"),
        SymbolSizeUnit::World => (MAX_SYMBOL_WORLD_M, "m"),
    };
    if !(place.size.is_finite() && place.size > 0.0 && place.size <= most) {
        return Some(format!(
            "Sembolün boyu 0'dan büyük ve en çok {most} {unit} olmalı; {} verildi.",
            place.size
        ));
    }
    if !place.angle.is_finite() {
        return Some("Sembolün dönüşü bir sayı olmalı (derece).".into());
    }
    None
}

/// An area's mask (docs/adr/0310 §1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Wipeout {
    /// Whether its boundary is drawn.
    pub frame: bool,
}

impl ObjectLook {
    /// Whether it says nothing (an object as before docs/adr/0260).
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Whether it says nothing of the parts a `.kcad` schema brought (48 and on): its symbol size and turn, its bound
    /// object, a hatch's background and an object's part in the zoning plan come with the named extensions
    /// `kentos.symbol-places`, `kentos.symbol-of`, `kentos.hatch-backgrounds` and `kentos.plan-parts` (docs/adr/9377,
    /// 9378, 9382, 9255, 9404), so a drawing holding only them keeps its schema.
    pub fn is_empty_in_schema(&self) -> bool {
        Self {
            symbol_place: None,
            symbol_of: None,
            background: None,
            plan_part: None,
            ..self.clone()
        } == Self::default()
    }
}

/// What is wrong with a mask on an object of `kind` (its name in the contract, `polygon` …), said so a reader can
/// fix it; none: it is right (docs/adr/0310 §1). Only an area masks.
pub fn wipeout_problem(look: &ObjectLook, kind: &str) -> Option<String> {
    (look.wipeout.is_some() && kind != "polygon").then(|| {
        format!("Maske yalnız alanda olur; bu nesne bir {kind}. Kapalı alanı maske yapın ya da Maske aracıyla çizin.")
    })
}

/// What is wrong with an object's look, said so a reader can fix it; none:
/// it is right. `color`, `line_weight`: whether the object has its own;
/// `in_block`: whether it is a block's object.
pub fn look_problem(
    look: &ObjectLook,
    has_color: bool,
    has_line_weight: bool,
    in_block: bool,
) -> Option<String> {
    if let Some(s) = look.line_type_scale
        && !(s.is_finite() && s > 0.0 && s <= MAX_LINE_TYPE_SCALE)
    {
        return Some(format!(
            "Çizgi tipi ölçeği 0'dan büyük ve en çok {MAX_LINE_TYPE_SCALE} olmalı; {s} verildi."
        ));
    }
    if let Some(t) = look.transparency
        && !(t.is_finite() && (0.0..=MAX_TRANSPARENCY).contains(&t))
    {
        return Some(format!(
            "Saydamlık 0 ile {MAX_TRANSPARENCY} arasında olmalı (%0–90); {t} verildi."
        ));
    }
    if in_block && look.order.is_some() {
        return Some("Bloğun nesnesinin çizim sırası olmaz: tanımın sırasıyla çizilir.".into());
    }
    if !in_block && !look.by_layer.is_empty() {
        return Some(
            "Katmana göre parçalar yalnız bloğun nesnesinde olur; çizimdeki nesne zaten katmanına göredir.".into(),
        );
    }
    if look.by_layer.windows(2).any(|w| w[1] <= w[0]) {
        return Some("Katmana göre parçalar sırayla ve birer kez yazılır (renk, çizgi tipi, kalınlık, saydamlık).".into());
    }
    for part in &look.by_layer {
        let own = match part {
            LookPart::Color => has_color,
            LookPart::LineType => look.line_type.is_some(),
            LookPart::LineWeight => has_line_weight,
            LookPart::Transparency => look.transparency.is_some(),
        };
        if own {
            return Some(format!(
                "{} nesnenin kendi değeri; katmana göre olamaz.",
                match part {
                    LookPart::Color => "Renk",
                    LookPart::LineType => "Çizgi tipi",
                    LookPart::LineWeight => "Çizgi kalınlığı",
                    LookPart::Transparency => "Saydamlık",
                }
            ));
        }
    }
    None
}

// ── Where a part of the look comes from (docs/adr/0312 §4) ──────────────────

/// Where a part of a drawn object's look comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LookSource {
    /// The object's own value.
    Own,
    /// Its layer's (in a block: a `byLayer` part, its own layer's).
    Layer,
    /// In a block: the insert's, as the insert draws it (BYBLOCK).
    Block,
}

/// The look an object is drawn with, each part with its source.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedLook {
    pub color: String,
    pub line_type: LineType,
    pub line_type_scale: f64,
    pub line_weight: f64,
    pub transparency: f64,
    /// Colour, line type, scale, weight and transparency's sources, in that order.
    pub from: [LookSource; 5],
}

/// An object's own parts: its colour and line weight (on its base) and its look.
#[derive(Clone, Copy, Debug)]
pub struct OwnLook<'a> {
    pub color: Option<&'a str>,
    pub line_weight: Option<f64>,
    pub look: &'a ObjectLook,
}

/// The look an object is drawn with: each part its own, else in a block (`insert`: the insert it is drawn through,
/// resolved) its own layer's for a `byLayer` part and the insert's for the rest, else its layer's. A layer has no
/// transparency and no pattern scale.
pub fn resolve_look(
    own: OwnLook<'_>,
    layer: &crate::LayerStyle,
    insert: Option<&ResolvedLook>,
) -> ResolvedLook {
    let follows = |p: LookPart| own.look.by_layer.contains(&p);
    let source = |has: bool, part: Option<LookPart>| match (has, insert) {
        (true, _) => LookSource::Own,
        (false, Some(_)) if part.is_none_or(|p| !follows(p)) => LookSource::Block,
        _ => LookSource::Layer,
    };
    let from = [
        source(own.color.is_some(), Some(LookPart::Color)),
        // A named pattern owns the rendered type even when its built-in
        // fallback is absent. The caller displays the pattern's name.
        source(
            own.look.line_type.is_some() || own.look.line_pattern.is_some(),
            Some(LookPart::LineType),
        ),
        source(own.look.line_type_scale.is_some(), None),
        source(own.line_weight.is_some(), Some(LookPart::LineWeight)),
        source(
            own.look.transparency.is_some(),
            Some(LookPart::Transparency),
        ),
    ];
    let pick = |i: usize| from[i];
    ResolvedLook {
        color: match pick(0) {
            LookSource::Own => own.color.unwrap_or_default().to_owned(),
            LookSource::Block => insert.map_or_else(|| layer.color.clone(), |r| r.color.clone()),
            LookSource::Layer => layer.color.clone(),
        },
        line_type: match pick(1) {
            LookSource::Own => own.look.line_type.unwrap_or(layer.line_type),
            LookSource::Block => insert.map_or(layer.line_type, |r| r.line_type),
            LookSource::Layer => layer.line_type,
        },
        line_type_scale: match pick(2) {
            LookSource::Own => own.look.line_type_scale.unwrap_or(1.0),
            LookSource::Block => insert.map_or(1.0, |r| r.line_type_scale),
            LookSource::Layer => 1.0,
        },
        line_weight: match pick(3) {
            LookSource::Own => own.line_weight.unwrap_or(layer.line_weight),
            LookSource::Block => insert.map_or(layer.line_weight, |r| r.line_weight),
            LookSource::Layer => layer.line_weight,
        },
        transparency: match pick(4) {
            LookSource::Own => own.look.transparency.unwrap_or(0.0),
            LookSource::Block => insert.map_or(0.0, |r| r.transparency),
            LookSource::Layer => 0.0,
        },
        from,
    }
}

// ── The colours on paper (docs/adr/0312 §5) ─────────────────────────────────

/// The paper's colours (DESIGN.md §9a): what a theme colour is on a sheet, in its PDF and its legend, whatever the
/// interface's theme. A true colour is drawn as it is.
pub mod paper {
    pub const PAPER: &str = "#ffffff";
    pub const INK: &str = "#000000";
    pub const FG: &str = "#111111";
    pub const FG_DIM: &str = "#555555";
    /// The drawing's text.
    pub const LABEL: &str = FG;
    /// The halo round the drawing's text.
    pub const LABEL_HALO: &str = PAPER;
}

/// A colour as paper takes it: a theme colour (`fg`, `fg-dim`, `ink`, `paper`, `label`) the paper's, any other as
/// it is.
pub fn print_color(color: &str) -> &str {
    match color {
        "paper" => paper::PAPER,
        "ink" => paper::INK,
        "fg" => paper::FG,
        "label" => paper::LABEL,
        "fg-dim" => paper::FG_DIM,
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_placed_symbol_is_a_point_s_with_a_symbol_of_its_own() {
        let placed = |size: f64, unit: SymbolSizeUnit, angle: f64| ObjectLook {
            symbol_place: Some(SymbolPlace { size, unit, angle }),
            ..ObjectLook::default()
        };
        assert_eq!(
            symbol_place_problem(&placed(3.0, SymbolSizeUnit::Paper, 30.0), "point", true),
            None
        );
        assert_eq!(
            symbol_place_problem(&placed(2.5, SymbolSizeUnit::World, 0.0), "point", true),
            None
        );
        assert!(
            symbol_place_problem(&placed(3.0, SymbolSizeUnit::Paper, 0.0), "line", true).is_some()
        );
        assert!(
            symbol_place_problem(&placed(3.0, SymbolSizeUnit::Paper, 0.0), "point", false)
                .is_some()
        );
        for bad in [0.0, -1.0, f64::NAN, MAX_SYMBOL_PAPER_MM + 1.0] {
            assert!(
                symbol_place_problem(&placed(bad, SymbolSizeUnit::Paper, 0.0), "point", true)
                    .is_some()
            );
        }
        assert_eq!(
            symbol_place_problem(&placed(5000.0, SymbolSizeUnit::World, 0.0), "point", true),
            None
        );
        assert!(
            symbol_place_problem(
                &placed(3.0, SymbolSizeUnit::Paper, f64::INFINITY),
                "point",
                true
            )
            .is_some()
        );
        assert_eq!(
            symbol_place_problem(&ObjectLook::default(), "line", false),
            None
        );
        // The file's words: the angle left out when 0.
        let json = serde_json::to_string(&placed(3.0, SymbolSizeUnit::Paper, 0.0)).unwrap();
        assert_eq!(json, r#"{"symbolPlace":{"size":3.0,"unit":"paper"}}"#);
    }

    #[test]
    fn a_bound_symbol_is_a_drawing_s_point_with_a_symbol_of_its_own() {
        let of = crate::identity::EntityId([7; 16]);
        let bound = ObjectLook {
            symbol_of: Some(of),
            ..ObjectLook::default()
        };
        assert_eq!(symbol_of_problem(&bound, "point", true, false), None);
        assert!(symbol_of_problem(&bound, "polygon", true, false).is_some());
        assert!(symbol_of_problem(&bound, "point", false, false).is_some());
        assert!(symbol_of_problem(&bound, "point", true, true).is_some());
        let nil = ObjectLook {
            symbol_of: Some(crate::identity::EntityId([0; 16])),
            ..ObjectLook::default()
        };
        assert!(symbol_of_problem(&nil, "point", true, false).is_some());
        assert!(bound.is_empty_in_schema());
    }

    #[test]
    fn a_background_is_a_hatch_s_colour_in_capitals() {
        let filled = ObjectLook {
            background: Some("#A8D08D".into()),
            ..ObjectLook::default()
        };
        assert_eq!(background_problem(&filled, "hatch"), None);
        assert!(background_problem(&filled, "polygon").is_some());
        for wrong in ["#a8d08d", "A8D08D", "#A8D08", "yeşil"] {
            let look = ObjectLook {
                background: Some(wrong.into()),
                ..ObjectLook::default()
            };
            assert!(background_problem(&look, "hatch").is_some(), "{wrong}");
        }
        assert!(filled.is_empty_in_schema());
        assert_eq!(
            serde_json::to_string(&filled).expect("writes"),
            r##"{"background":"#A8D08D"}"##
        );
    }

    #[test]
    fn a_plan_s_part_is_a_drawing_s_object_of_a_kind_that_can_be_it() {
        let part = |p| ObjectLook {
            plan_part: Some(p),
            ..ObjectLook::default()
        };
        for p in PlanPart::ALL {
            assert_eq!(PlanPart::from_name(p.name()), Some(p));
            for kind in p.kinds() {
                assert_eq!(plan_part_problem(&part(p), kind, false), None);
                assert!(plan_part_problem(&part(p), kind, true).is_some());
            }
            assert!(plan_part_problem(&part(p), "text", false).is_some());
            let json = serde_json::to_string(&part(p)).expect("json");
            assert_eq!(json, format!(r#"{{"planPart":"{}"}}"#, p.name()));
        }
        assert!(plan_part_problem(&part(PlanPart::Road), "polygon", false).is_some());
        assert!(plan_part_problem(&part(PlanPart::Block), "polyline", false).is_some());
        assert!(part(PlanPart::Road).is_empty_in_schema());
    }

    #[test]
    fn a_look_is_checked_by_its_rules() {
        let ok = ObjectLook {
            line_pattern: None,
            line_type: Some(LineType::Dashed),
            line_type_scale: Some(2.5),
            transparency: Some(0.5),
            order: Some(-3),
            by_layer: vec![],
            wipeout: None,
            symbol_place: None,
            symbol_of: None,
            background: None,
            plan_part: None,
        };
        assert_eq!(look_problem(&ok, false, false, false), None);
        // A mask is an area's only (docs/adr/0310).
        let mask = ObjectLook {
            wipeout: Some(Wipeout { frame: true }),
            ..ObjectLook::default()
        };
        assert_eq!(wipeout_problem(&mask, "polygon"), None);
        assert!(wipeout_problem(&mask, "polyline").is_some());
        assert_eq!(wipeout_problem(&ObjectLook::default(), "line"), None);
        let scale = ObjectLook {
            line_type_scale: Some(0.0),
            ..ObjectLook::default()
        };
        assert!(look_problem(&scale, false, false, false).is_some());
        let clear = ObjectLook {
            transparency: Some(0.95),
            ..ObjectLook::default()
        };
        assert!(look_problem(&clear, false, false, false).is_some());
        let layered = ObjectLook {
            by_layer: vec![LookPart::Color, LookPart::LineWeight],
            ..ObjectLook::default()
        };
        assert_eq!(look_problem(&layered, false, false, true), None);
        assert!(look_problem(&layered, false, false, false).is_some());
        assert!(look_problem(&layered, true, false, true).is_some());
        let unsorted = ObjectLook {
            by_layer: vec![LookPart::LineWeight, LookPart::Color],
            ..ObjectLook::default()
        };
        assert!(look_problem(&unsorted, false, false, true).is_some());
        let ordered = ObjectLook {
            order: Some(1),
            ..ObjectLook::default()
        };
        assert!(look_problem(&ordered, false, false, true).is_some());
    }

    #[test]
    fn an_empty_look_writes_nothing() {
        let json = serde_json::to_string(&ObjectLook::default()).unwrap();
        assert_eq!(json, "{}");
    }

    fn fixture(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../fixtures/look/v1")
            .join(name);
        serde_json::from_str(&std::fs::read_to_string(path).expect("the fixture"))
            .expect("it reads")
    }

    #[test]
    fn the_look_s_sources_follow_the_shared_cases() {
        let doc = fixture("cases.json");
        let layers = &doc["layers"];
        for case in doc["cases"].as_array().expect("cases") {
            let name = case["name"].as_str().unwrap_or_default();
            let mut resolved: Option<ResolvedLook> = None;
            // A block's object on the block's layer ("") has the layer of its insert (docs/adr/0315 §2): the
            // caller gives `resolve_look` that layer.
            let mut layer_id = "";
            for link in case["chain"].as_array().expect("a chain") {
                let own_layer = link["layerId"].as_str().expect("a layer");
                if !own_layer.is_empty() {
                    layer_id = own_layer;
                }
                let layer: crate::LayerStyle =
                    serde_json::from_value(layers[layer_id].clone()).expect("a layer style");
                let look: ObjectLook = serde_json::from_value(link.clone()).expect("a look");
                let own = OwnLook {
                    color: link["color"].as_str(),
                    line_weight: link["lineWeight"].as_f64(),
                    look: &look,
                };
                resolved = Some(resolve_look(own, &layer, resolved.as_ref()));
            }
            let r = resolved.expect("a look");
            let want = &case["expect"];
            let from = |s: LookSource| match s {
                LookSource::Own => "own",
                LookSource::Layer => "layer",
                LookSource::Block => "block",
            };
            let got = serde_json::json!({
                "color": r.color,
                "lineType": r.line_type,
                "lineWeight": r.line_weight,
                "transparency": r.transparency,
                "lineTypeScale": r.line_type_scale,
                "from": {
                    "color": from(r.from[0]),
                    "lineType": from(r.from[1]),
                    "lineTypeScale": from(r.from[2]),
                    "lineWeight": from(r.from[3]),
                    "transparency": from(r.from[4]),
                },
            });
            assert_eq!(&got, want, "{name}");
        }
    }

    #[test]
    fn a_named_object_pattern_reports_the_object_as_its_source() {
        let layer: crate::LayerStyle = serde_json::from_value(serde_json::json!({
            "color": "#123456", "lineType": "continuous", "lineWeight": 0.25
        }))
        .unwrap();
        let own = ObjectLook {
            line_pattern: Some("OFFICE-DASH".into()),
            ..ObjectLook::default()
        };
        let resolved = resolve_look(
            OwnLook {
                color: None,
                line_weight: None,
                look: &own,
            },
            &layer,
            None,
        );
        assert_eq!(resolved.from[0], LookSource::Layer);
        assert_eq!(resolved.from[1], LookSource::Own);
        assert_eq!(resolved.color, layer.color);
    }

    #[test]
    fn the_colours_on_paper_follow_the_shared_cases() {
        for case in fixture("print.json")["cases"].as_array().expect("cases") {
            let color = case["color"].as_str().expect("a colour");
            assert_eq!(
                print_color(color),
                case["paper"].as_str().expect("paper"),
                "{color}"
            );
        }
    }
}
