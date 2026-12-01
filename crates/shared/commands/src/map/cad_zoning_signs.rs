//! `cad.zoning.symbols.place` (İmar sembolü, docs/adr/9378): the zoning plan's building order and density signs placed
//! in decision areas as bound symbols. Each is a point with the MPYY sign of its kind, bound to its decision area
//! (`look.symbolOf`): it holds no value of its own and says the area's typed values (Nizam, KatAdedi, OnCekme,
//! YanCekme, TAKS, KAKS, Hmax) as they are now; a decision changed changes its signs in the same step, a decision
//! deleted takes them with it. TAKS and KAKS are one sign, a split circle with TAKS over KAKS (docs/adr/9399).

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{Entity, Vec2};

/// The command's name.
pub const CAD_ZONING_SYMBOLS_PLACE: &str = "cad.zoning.symbols.place";
/// Its version.
pub const CAD_ZONING_SYMBOLS_PLACE_VERSION: u32 = 1;

/// Which zoning sign (docs/adr/9378): the MPYY implementation plan's legend (EK-1d, “Yapı düzeni ve yoğunlukları”).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum ZoningSymbolKind {
    /// Yerleşim: the building order and storeys over the front and side gardens (`Nizam-KatAdedi`, `OnCekme`,
    /// `YanCekme`).
    Settlement,
    /// TAKS/KAKS (docs/adr/9399): taban alanı kat sayısı over kat alanı kat sayısı in one split circle, as a plan
    /// writes them (the owner's word, 1 December 2026). An input's `taks` or `kaks` of before is this sign.
    #[serde(alias = "taks", alias = "kaks")]
    TaksKaks,
    /// Emsal: `E = KAKS`.
    Emsal,
    /// Bina yüksekliği (Yençok = Hmax).
    Height,
    /// Yol genişliği (docs/adr/9383): a road axis's width (`Genislik`), on the road along it.
    RoadWidth,
    /// Plan notu (docs/adr/9383): the plan notes a decision area is under (`PlanNotlari`).
    PlanNote,
    /// Fonksiyon adı (docs/adr/9383): a decision area's use by its name (`Kullanim`).
    FunctionName,
}

impl ZoningSymbolKind {
    /// Every kind, in the contract's order.
    pub const ALL: [ZoningSymbolKind; 7] = [
        ZoningSymbolKind::Settlement,
        ZoningSymbolKind::TaksKaks,
        ZoningSymbolKind::Emsal,
        ZoningSymbolKind::Height,
        ZoningSymbolKind::RoadWidth,
        ZoningSymbolKind::PlanNote,
        ZoningSymbolKind::FunctionName,
    ];

    /// The library sign it is drawn with: the MPYY implementation plan's legend for the building order and density;
    /// the general library's plan signs for the road width, the plan notes and the use's name (the regulation gives
    /// them no legend, docs/adr/9383).
    pub fn symbol(self) -> &'static str {
        match self {
            ZoningSymbolKind::Settlement => "mpyy.uip.yapi-duzeni.kat-adedi",
            ZoningSymbolKind::TaksKaks => "mpyy.uip.yapi-duzeni.taks-kaks",
            ZoningSymbolKind::Emsal => "mpyy.uip.yapi-duzeni.emsal",
            ZoningSymbolKind::Height => "mpyy.uip.yapi-duzeni.bina-yuksekligi",
            ZoningSymbolKind::RoadWidth => "genel.nokta.imar.yol-genisligi",
            ZoningSymbolKind::PlanNote => "genel.nokta.imar.plan-notu",
            ZoningSymbolKind::FunctionName => "genel.nokta.imar.fonksiyon-adi",
        }
    }

    /// Its name in the interface.
    pub fn label(self) -> &'static str {
        match self {
            ZoningSymbolKind::Settlement => "Yerleşim",
            ZoningSymbolKind::TaksKaks => "TAKS/KAKS",
            ZoningSymbolKind::Emsal => "Emsal",
            ZoningSymbolKind::Height => "Yençok",
            ZoningSymbolKind::RoadWidth => "Yol genişliği",
            ZoningSymbolKind::PlanNote => "Plan notu",
            ZoningSymbolKind::FunctionName => "Fonksiyon adı",
        }
    }

    /// Whether its sign reads a road axis (`yol-aksi`) rather than a decision area.
    pub fn on_road(self) -> bool {
        self == ZoningSymbolKind::RoadWidth
    }

    /// The fields its sign shows, the profile's names: what Sembolleri bağla writes into its object and what an empty
    /// one leaves a placeholder of (docs/adr/9383). The building order and density signs carry every one of their
    /// legend's values ([`ZONING_SIGN_FIELDS`]).
    pub fn fields(self) -> &'static [&'static str] {
        match self {
            ZoningSymbolKind::Settlement => &["Nizam", "KatAdedi", "OnCekme", "YanCekme"],
            ZoningSymbolKind::TaksKaks => &["TAKS", "KAKS"],
            ZoningSymbolKind::Emsal => &["KAKS"],
            ZoningSymbolKind::Height => &["Hmax"],
            ZoningSymbolKind::RoadWidth => &["Genislik"],
            ZoningSymbolKind::PlanNote => &["PlanNotlari"],
            ZoningSymbolKind::FunctionName => &["Kullanim"],
        }
    }

    /// The fields Sembolleri bağla takes from a sign of this kind that holds its values: the building order and
    /// density signs' every value (an NCZ plan's settlement holds its gardens too), another kind's own.
    pub fn bound_fields(self) -> &'static [&'static str] {
        match self {
            ZoningSymbolKind::RoadWidth
            | ZoningSymbolKind::PlanNote
            | ZoningSymbolKind::FunctionName => self.fields(),
            _ => &ZONING_SIGN_FIELDS,
        }
    }

    /// The kind a sign of the library is, if it is one of these; a TAKS or a KAKS sign of before is the TAKS/KAKS sign
    /// ([`LEGACY_SIGNS`]).
    pub fn of_symbol(id: &str) -> Option<ZoningSymbolKind> {
        Self::ALL
            .into_iter()
            .find(|k| k.symbol() == id)
            .or_else(|| LEGACY_SIGNS.iter().find(|(s, _)| *s == id).map(|(_, k)| *k))
    }

    /// Where a sign of this kind sits from its area's inner point, in sign sizes (east, north), when no place is
    /// given: the settlement sign above, TAKS/KAKS below it, Emsal and Yençok under that, so they never cover one
    /// another.
    /// The function's name above them and the plan notes under them; a road's width on its road (no offset).
    pub fn offset(self) -> [f64; 2] {
        match self {
            ZoningSymbolKind::Settlement => [0.0, 0.6],
            ZoningSymbolKind::TaksKaks => [0.0, -0.6],
            ZoningSymbolKind::Emsal => [0.0, -1.5],
            ZoningSymbolKind::Height => [0.0, -2.2],
            ZoningSymbolKind::FunctionName => [0.0, 1.45],
            ZoningSymbolKind::PlanNote => [0.0, -2.65],
            ZoningSymbolKind::RoadWidth => [0.0, 0.0],
        }
    }
}

/// The signs KentOS drew TAKS and KAKS with before they were one (docs/adr/9399): a drawing's signs of before are read
/// as the TAKS/KAKS sign, bound, followed and checked as it is; they keep their own look.
pub const LEGACY_SIGNS: [(&str, ZoningSymbolKind); 2] = [
    (
        "mpyy.uip.yapi-duzeni.taban-alani-kat-sayisi-taks",
        ZoningSymbolKind::TaksKaks,
    ),
    (
        "mpyy.uip.yapi-duzeni.kat-alani-kat-sayisi-kaks-emsal",
        ZoningSymbolKind::TaksKaks,
    ),
];

/// Input of `cad.zoning.symbols.place` v1: signs of one kind placed in decision areas of the profile `imar-plani` (a
/// road width's on its road axes), one undo step “İmar sembolü”.
///
/// Refusals, in order: `invalid_input` (an area twice, `at` not one per area, no area to place in), `invalid_uid`,
/// `entity_not_found`, `not_a_decision` (an object that is not a decision area of the profile; for `roadWidth` a road
/// axis of the profile's `Yollar`), `not_finite`,
/// `invalid_symbol_size`, `invalid_revision`, `revision_conflict`, the layer's (`layer_not_found`, `not_a_layer`,
/// `layer_locked`). Warnings: `layer_hidden`; `symbol_outside_area` (a given place outside its area: placed all the
/// same, İmar planı denetimi says it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningSymbolsPlace {
    /// The layer the signs go on.
    pub layer_id: String,
    pub kind: ZoningSymbolKind,
    /// The decision areas, by persistent id, each once (for `roadWidth`, road axes). Absent: every decision area (road
    /// axis) of the drawing that has no sign of this kind bound to it yet (toplu). A road's sign stands at its middle,
    /// turned along it so its text reads upright, unless `at` and `angle` say otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub areas: Option<Vec<String>>,
    /// Where each sign goes, one per area in `areas`' order. Absent: each area's inner point (the point of its largest
    /// part farthest inside it) and the kind's offset (`ZoningSymbolKind::offset`), in sign sizes: the given size,
    /// else the signs' 18 mm circle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Option<Vec<Vec2>>,
    /// The sign's size on paper, mm (the drawing scale makes it ground); absent: the library's own (MPYY's 18 mm
    /// circle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-mm")))]
    pub size: Option<f64>,
    /// Its turn, degrees counter-clockwise; absent: 0.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub angle: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.symbols.place` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningSymbolsPlaced {
    /// The signs written, by persistent id, one per area in order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub ids: Vec<u32>,
    /// The areas each is bound to, in the same order.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub areas: Vec<String>,
    /// Toplu: the decision areas left out because a sign of this kind is bound to them already.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub skipped: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Plan of `cad.zoning.symbols.place` v1: the signs execute would write (`id` 0) and the areas they are bound to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningSymbolsPlacePlan {
    pub entities: Vec<Entity>,
    pub areas: Vec<String>,
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub skipped: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// The command's name.
pub const CAD_ZONING_SYMBOLS_BIND: &str = "cad.zoning.symbols.bind";
/// Its version.
pub const CAD_ZONING_SYMBOLS_BIND_VERSION: u32 = 1;

/// The decision area fields a zoning sign says (the profile `imar-plani`'s names, docs/adr/9376); the least TAKS and KAKS
/// an NCZ plan's construction says come with its signs (docs/adr/9384).
pub const ZONING_SIGN_FIELDS: [&str; 10] = [
    "Nizam",
    "KatAdedi",
    "OnCekme",
    "YanCekme",
    "ArkaCekme",
    "TAKS",
    "KAKS",
    "Hmax",
    "EnAzTAKS",
    "EnAzKAKS",
];

/// Input of `cad.zoning.symbols.bind` v1 (docs/adr/9378): zoning signs that hold their values themselves (an NCZ plan's,
/// or placed before) bound to the decision area each stands in, one undo step “Sembolleri bağla”. The sign's values are
/// written into the area's empty fields (`replace`: over its own too); then the sign reads the area's.
///
/// With `build` (docs/adr/9384): a function name's sign in no decision area makes one first: the smallest closed area
/// (an area, or a closed polyline of straight edges) of another layer around it, copied to the decision layer with the
/// sign's use as its `Kullanim` (a name of the profile's list as its code); then every sign in it binds to it. A
/// function name in no closed area stays unbound.
///
/// Refusals, in order: `invalid_input` (a sign twice, no sign to bind), `invalid_uid`, `entity_not_found`,
/// `not_a_zoning_sign` (an object that is not a point with a zoning sign), the decision layer's `layer_not_found`,
/// `invalid_revision`, `revision_conflict`; a locked area's or sign's layer (`layer_locked`). Warnings:
/// `sign_unbound` (a sign in no decision area: left as it is), `sign_value_kept` (a value the area has otherwise: the
/// area's kept).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ZoningSymbolsBind {
    /// The signs, by persistent id, each once; absent: every zoning sign of the drawing bound to nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Option<Vec<String>>,
    /// The signs' values written over the area's own; absent: only into its empty fields.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub replace: bool,
    /// A function name's sign in no decision area makes one of the closed area around it (docs/adr/9384); absent: no
    /// area is made.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub build: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// Output of `cad.zoning.symbols.bind` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ZoningSymbolsBound {
    /// How many signs were read.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub taken: u32,
    /// How many were bound.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub bound: u32,
    /// The signs left unbound (in no decision area), by persistent id.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub unbound: Vec<String>,
    /// How many of the areas' fields took a sign's value.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub filled: u32,
    /// `build`: how many decision areas were made of the function areas.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "count")))]
    pub built: u32,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
