//! `cad.symbols.place` (Sembol yerleştir, docs/adr/9377): a library's point symbol placed at points, each a placement
//! of its own size and turn: as the library's symbol (a point that keeps the symbol's id and draws it as the library
//! does, so a changed library item changes it), as drawing objects (the symbol's lines, filled areas and texts, each
//! editable on its own) or as one block of those objects inserted at each point.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};
use crate::{BlockDefinition, BlockId, Entity, SymbolSizeUnit, Vec2};

/// The command's name.
pub const CAD_SYMBOLS_PLACE: &str = "cad.symbols.place";
/// Its version.
pub const CAD_SYMBOLS_PLACE_VERSION: u32 = 1;
/// The most places one call takes.
pub const MAX_SYMBOL_PLACES: usize = 10_000;

/// How a placed symbol is written (docs/adr/9377).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum SymbolPlaceAs {
    /// A point with the symbol's id and its own size and turn (`look.symbolPlace`): it stays the library's.
    #[default]
    Symbol,
    /// The symbol's lines, filled areas (solid hatches) and texts, at the size and turn, each an object of its own.
    Drawing,
    /// Those objects as one block, named after the symbol and its size, inserted at each point turned.
    Block,
}

/// Input of `cad.symbols.place` v1: a library point symbol placed at `at`, written as one undo step.
///
/// Refusals (`CommandError.code`), in order: `invalid_input` (no place, or more than 10 000), `not_finite` (a place,
/// the size, the angle), `invalid_symbol_size` (not above 0, more than 1000 paper mm or 100 000 m), `invalid_revision`,
/// `revision_conflict` (status `conflict`), `layer_not_found`, `not_a_layer`, `layer_locked`; `unknown_symbol` (as a
/// drawing or a block, a symbol neither the project's library nor KentOS's has), `not_a_point_symbol` (a line or area
/// symbol, or one sized by an expression). Warnings: `layer_hidden`; `symbol_not_found` (as the library's symbol, an id
/// neither library has: written all the same, as an object template's is); `symbol_part_left_out` (as a drawing or a
/// block, a picture layer, which has no drawing object).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SymbolsPlace {
    /// The layer the objects go on: a layer's id, not a group's.
    pub layer_id: String,
    /// The library item's id (`genel.nokta.doga.agac`): the project's library first, then KentOS's.
    pub symbol: String,
    /// Where each goes: x east (Y), y north (X), the project's units; 1 to 10 000.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "length")))]
    pub at: Vec<Vec2>,
    /// The symbol's size, its largest part's: paper mm (the drawing scale makes it ground, 1:1000 3 mm → 3 m) or metres.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "symbol-size")))]
    pub size: f64,
    /// What `size` is in; absent: paper.
    #[serde(default)]
    pub unit: SymbolSizeUnit,
    /// Its turn, degrees counter-clockwise from east, added to the symbol's own; absent: 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "deg")))]
    pub angle: f64,
    /// How it is written; absent: as the library's symbol.
    #[serde(default, rename = "as")]
    pub place_as: SymbolPlaceAs,
    /// Colour override of every object written (`EntityBase.color`); absent: the symbol's own colours, a colour the
    /// palette names the layer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// The values the symbol's variable texts read: written on each point as its attributes (as the library's symbol,
    /// they keep reading them), or read once and written as fixed texts (as a drawing or a block).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attrs: Option<BTreeMap<String, String>>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

fn is_zero(v: &f64) -> bool {
    *v == 0.0
}

/// Output of `cad.symbols.place` v1.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SymbolsPlaced {
    /// The objects written, by persistent id, in their order: a point or an insert per place, or each place's drawing
    /// objects one place after another.
    #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
    pub uids: Vec<String>,
    /// Their slots in the open document.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "id")))]
    pub ids: Vec<u32>,
    /// As a block: the block inserted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<BlockId>,
    /// As a block: its definition was added in this step (the drawing had no block of its name).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub added: bool,
    /// What of the symbol has no drawing object and was left out (“resim katmanı” …), each once.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
    pub revision: String,
}

/// Plan of `cad.symbols.place` v1: what execute would write.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SymbolsPlacePlan {
    /// The objects, `id` 0, in the order execute writes them.
    pub entities: Vec<Entity>,
    /// As a block: the definition execute would add (absent: the drawing's own of the name is inserted).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub block: Option<BlockDefinition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<String>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
