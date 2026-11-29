//! Every edit is a pure operation (design §4): `apply(book, op)` gives the
//! new book and the operations that take it back, exactly. Ids come with the
//! operation (the host makes them), so a replay is deterministic. The
//! interface, a script and an agent use the same operations.
//!
//! The input is brought to its normal form first (`validate::normalize`);
//! the inverse returns that form. Every result is validated: an operation
//! that would break a rule of the book is refused whole.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::error::{Result, SheetError};
use crate::kinds::*;
use crate::layout;
use crate::model::*;
use crate::template::{InstanceIds, InstanceOptions, Template, instantiate};
use crate::units::*;
use crate::validate::{ITEM_MIN, normalize, validate_book, validate_page};

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod applying;
pub use applying::*;

// ── The operations ───────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddSheet"))]
pub struct AddSheet {
    pub sheet: Sheet,
    /// Where among the sheets; none: last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperIdRef"))]
pub struct IdRef {
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperRename"))]
pub struct Rename {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperMoveSheet"))]
pub struct MoveSheet {
    pub id: SheetId,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub to: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperDuplicateSheet"))]
pub struct DuplicateSheet {
    pub id: SheetId,
    pub new_id: SheetId,
    pub name: String,
    /// One per item of the sheet, in order.
    pub item_ids: Vec<ItemId>,
    /// Where; none: right after the original.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperReplaceSheet"))]
pub struct ReplaceSheet {
    pub sheet: Sheet,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperReplaceMaster"))]
pub struct ReplaceMaster {
    pub master: Master,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetPage"))]
pub struct SetPage {
    pub owner: Owner,
    pub page: Page,
    /// The items follow their constraints (false: they stay where they are).
    #[serde(default = "yes")]
    pub relayout: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddMaster"))]
pub struct AddMaster {
    pub master: Master,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetSheetMaster"))]
pub struct SetSheetMaster {
    pub sheet: SheetId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master: Option<MasterId>,
}

/// “Ana sayfadan ayır”: the master's items copied onto the sheet (under its own), the master let go.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperDetachMaster"))]
pub struct DetachMaster {
    pub sheet: SheetId,
    /// One per item of the master, in order.
    pub item_ids: Vec<ItemId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddItems"))]
pub struct AddItems {
    pub to: Owner,
    pub items: Vec<Item>,
    /// Where in the drawing order; none: on top.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperIndexedItem"))]
pub struct IndexedItem {
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: u32,
    pub item: Item,
}

/// Items put back where they were (in rising `index` order).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperInsertItems"))]
pub struct InsertItems {
    pub to: Owner,
    pub entries: Vec<IndexedItem>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperItemIds"))]
pub struct ItemIds {
    pub ids: Vec<ItemId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperMoveItems"))]
pub struct MoveItems {
    pub ids: Vec<ItemId>,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-um")))]
    pub delta: PointUm,
}

/// A resize handle: a corner or the middle of an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperHandle"))]
pub enum Handle {
    N,
    Ne,
    E,
    Se,
    S,
    Sw,
    W,
    Nw,
}

impl Handle {
    /// −1 west/north, 0, +1 east/south.
    pub fn dirs(self) -> (i32, i32) {
        match self {
            Handle::N => (0, -1),
            Handle::Ne => (1, -1),
            Handle::E => (1, 0),
            Handle::Se => (1, 1),
            Handle::S => (0, 1),
            Handle::Sw => (-1, 1),
            Handle::W => (-1, 0),
            Handle::Nw => (-1, -1),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperResizeItem"))]
pub struct ResizeItem {
    pub id: ItemId,
    pub handle: Handle,
    /// Where the handle is dragged to, on the paper.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-um")))]
    pub to: PointUm,
    #[serde(default)]
    pub keep_aspect: bool,
    #[serde(default)]
    pub from_center: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperRotateItems"))]
pub struct RotateItems {
    pub ids: Vec<ItemId>,
    /// Added to each item's rotation, clockwise.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "mdeg")))]
    pub angle: Mdeg,
    /// Around this point; none: one item around its own centre, several around their box's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-um")))]
    pub around: Option<PointUm>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperItemFrame"))]
pub struct ItemFrame {
    pub id: ItemId,
    pub frame: RectUm,
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "mdeg")))]
    pub rotation: Mdeg,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetFrames"))]
pub struct SetFrames {
    pub frames: Vec<ItemFrame>,
}

/// A partial change of an item: a JSON merge (objects merge, everything else replaces; `null` clears an optional field).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetItemProps"))]
pub struct SetItemProps {
    pub id: ItemId,
    pub patch: serde_json::Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperReorderTo"))]
pub enum ReorderTo {
    Front,
    Back,
    Forward,
    Backward,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperReorder"))]
pub struct Reorder {
    pub ids: Vec<ItemId>,
    pub to: ReorderTo,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetOrder"))]
pub struct SetOrder {
    pub owner: Owner,
    /// Every item id of the owner, in the new drawing order.
    pub order: Vec<ItemId>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperGroupItems"))]
pub struct GroupItems {
    pub ids: Vec<ItemId>,
    /// The new group item (its kind `group`); its frame is made its children's.
    pub group: Item,
    /// Where the group item goes; none: above its topmost child.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetItems"))]
pub struct SetItems {
    pub owner: Owner,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetFlag"))]
pub struct SetFlag {
    pub ids: Vec<ItemId>,
    pub value: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAlignEdge"))]
pub enum AlignEdge {
    Left,
    /// Centres across.
    Center,
    Right,
    Top,
    /// Centres down.
    Middle,
    Bottom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAlignTo"))]
pub enum AlignTo {
    Selection,
    Page,
    Margins,
    /// The `key` item.
    KeyItem,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAlign"))]
pub struct Align {
    pub ids: Vec<ItemId>,
    pub edge: AlignEdge,
    pub to: AlignTo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<ItemId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperDistributeMode"))]
pub enum DistributeMode {
    Centers,
    Gaps,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperDistribute"))]
pub struct Distribute {
    pub ids: Vec<ItemId>,
    /// `x`: across, `y`: down.
    pub axis: Axis,
    pub mode: DistributeMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSizeDimension"))]
pub enum SizeDimension {
    Width,
    Height,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperMatchSize"))]
pub struct MatchSize {
    pub ids: Vec<ItemId>,
    pub dimension: SizeDimension,
    /// Whose size; none: the first id's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<ItemId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddGuide"))]
pub struct AddGuide {
    pub owner: Owner,
    pub guide: Guide,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperMoveGuide"))]
pub struct MoveGuide {
    pub owner: Owner,
    pub id: String,
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "paper-um")))]
    pub at: Um,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperRemoveGuide"))]
pub struct RemoveGuide {
    pub owner: Owner,
    pub id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetSnapGrid"))]
pub struct SetSnapGrid {
    pub sheet: SheetId,
    pub grid: SnapGrid,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetAtlas"))]
pub struct SetAtlas {
    pub sheet: SheetId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atlas: Option<Atlas>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetExport"))]
pub struct SetExport {
    pub sheet: SheetId,
    pub export: ExportDefaults,
}

/// A template laid onto an existing sheet: its page, items, guides and questions replace the sheet's; its master and pictures join the book.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperApplyTemplate"))]
pub struct ApplyTemplate {
    pub sheet: SheetId,
    pub template: Template,
    /// `ids.sheet` is ignored: the sheet keeps its id.
    pub ids: InstanceIds,
    #[serde(default)]
    pub options: InstanceOptions,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSaveVariables"))]
pub struct SaveVariables {
    /// A sheet's variables; none: the project's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sheet: Option<SheetId>,
    pub variables: Vec<Variable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddAssets"))]
pub struct AddAssets {
    /// Metadata only; one already in the book is skipped.
    pub assets: Vec<AssetMeta>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperRemoveAssets"))]
pub struct RemoveAssets {
    pub sha256: Vec<String>,
}

/// A new layout variant from the current arrangement (design §3.2a); in force at once if the paper calls for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperAddVariant"))]
pub struct AddVariant {
    pub owner: Owner,
    pub id: String,
    pub name: String,
    pub when: VariantCondition,
    /// Its place in the list, where the first match wins; none: first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

/// A layout variant removed; if it was in force, the layout the paper now calls for takes its place.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperRemoveVariant"))]
pub struct RemoveVariant {
    pub owner: Owner,
    pub id: String,
}

/// A layout variant's name, condition or place in the list; the layout in force stays until the paper changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperSetVariant"))]
pub struct SetVariant {
    pub owner: Owner,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<VariantCondition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "index")))]
    pub index: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "op", rename_all = "camelCase")]
#[cfg_attr(feature = "schema", schemars(rename = "PaperOp"))]
pub enum Op {
    SetDrawingInfo(crate::drawing_set::SetDrawingInfo),
    SetDrawingSet(crate::drawing_set::SetDrawingSet),
    SavePlotProfiles(crate::plot_profile::SavePlotProfiles),
    SavePageSetups(crate::print_setup::SavePageSetups),
    ApplyPageSetup(crate::print_setup::ApplyPageSetup),
    SetSheetPlot(crate::print_setup::SetSheetPlot),
    AddSheet(AddSheet),
    RemoveSheet(IdRef),
    RenameSheet(Rename),
    MoveSheet(MoveSheet),
    DuplicateSheet(DuplicateSheet),
    ReplaceSheet(ReplaceSheet),
    SetPage(SetPage),
    AddMaster(AddMaster),
    RemoveMaster(IdRef),
    ReplaceMaster(ReplaceMaster),
    SetSheetMaster(SetSheetMaster),
    DetachMaster(DetachMaster),
    AddItems(AddItems),
    InsertItems(InsertItems),
    RemoveItems(ItemIds),
    MoveItems(MoveItems),
    ResizeItem(ResizeItem),
    RotateItems(RotateItems),
    SetFrames(SetFrames),
    SetItemProps(SetItemProps),
    SetViewport(crate::viewport::SetViewport),
    NavigateViewport(crate::model_scope::NavigateViewport),
    RenameItem(Rename),
    Reorder(Reorder),
    SetOrder(SetOrder),
    Group(Box<GroupItems>),
    Ungroup(IdRef),
    SetItems(SetItems),
    Lock(SetFlag),
    Hide(SetFlag),
    Align(Align),
    Distribute(Distribute),
    MatchSize(MatchSize),
    AddGuide(AddGuide),
    MoveGuide(MoveGuide),
    RemoveGuide(RemoveGuide),
    SetSnapGrid(SetSnapGrid),
    SetAtlas(SetAtlas),
    SetExport(SetExport),
    ApplyTemplate(Box<ApplyTemplate>),
    SaveVariables(SaveVariables),
    AddAssets(AddAssets),
    RemoveAssets(RemoveAssets),
    AddVariant(AddVariant),
    RemoveVariant(RemoveVariant),
    SetVariant(SetVariant),
}

/// The new book, the operations that take it back, and the undo step's name.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(rename = "PaperApplied"))]
pub struct Applied {
    pub book: SheetBook,
    pub inverse: Vec<Op>,
    /// “Taşı: Harita”.
    pub label: String,
}

// ── Helpers ──────────────────────────────────────────────────────────────

fn unknown_item(id: &str) -> SheetError {
    SheetError::new("unknown_item", format!("“{id}” öğesi kitapta yok."))
}

fn unknown_sheet(id: &str) -> SheetError {
    SheetError::new("unknown_sheet", format!("“{id}” paftası kitapta yok."))
}

fn unknown_master(id: &str) -> SheetError {
    SheetError::new("unknown_master", format!("“{id}” ana sayfası kitapta yok."))
}

fn sheet_mut<'a>(b: &'a mut SheetBook, id: &str) -> Result<&'a mut Sheet> {
    b.sheets
        .iter_mut()
        .find(|s| s.id == id)
        .ok_or_else(|| unknown_sheet(id))
}

fn items_mut<'a>(b: &'a mut SheetBook, owner: &Owner) -> Result<&'a mut Vec<Item>> {
    match owner.kind {
        OwnerKind::Sheet => {
            if b.sheet(&owner.id).is_none() {
                return Err(unknown_sheet(&owner.id));
            }
        }
        OwnerKind::Master => {
            if b.master(&owner.id).is_none() {
                return Err(unknown_master(&owner.id));
            }
        }
    }
    b.items_of_mut(owner)
        .ok_or_else(|| unknown_sheet(&owner.id))
}

/// The owner of `ids` (all must share one) and their indexes, in the order given.
fn locate(b: &SheetBook, ids: &[ItemId]) -> Result<(Owner, Vec<usize>)> {
    if ids.is_empty() {
        return Err(SheetError::new(
            "no_items",
            "İşlem için en az bir öğe seçilmeli.",
        ));
    }
    let mut owner: Option<Owner> = None;
    let mut idx = Vec::with_capacity(ids.len());
    let mut seen = BTreeSet::new();
    for id in ids {
        if !seen.insert(id.as_str()) {
            return Err(SheetError::new(
                "duplicate_id",
                format!("“{id}” öğesi işlemde iki kez geçiyor."),
            ));
        }
        let (o, i) = b.find_item(id).ok_or_else(|| unknown_item(id))?;
        match &owner {
            None => owner = Some(o),
            Some(prev) if *prev != o => {
                return Err(SheetError::new(
                    "mixed_owners",
                    "Bir işlemin öğeleri aynı paftada (ya da aynı ana sayfada) olmalı.",
                ));
            }
            _ => {}
        }
        idx.push(i);
    }
    owner
        .map(|o| (o, idx))
        .ok_or_else(|| SheetError::new("no_items", "İşlem için en az bir öğe seçilmeli."))
}

/// Indexes of every item below `id` in its groups.
fn descendants(items: &[Item], id: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut frontier = vec![id.to_owned()];
    while let Some(g) = frontier.pop() {
        for (i, it) in items.iter().enumerate() {
            if it.group.as_deref() == Some(g.as_str()) && !out.contains(&i) {
                out.push(i);
                if it.is_group() {
                    frontier.push(it.id.clone());
                }
            }
        }
        if out.len() > items.len() {
            break;
        }
    }
    out.sort_unstable();
    out
}

/// The selected items and everything in the selected groups, each once, in list order.
fn with_descendants(items: &[Item], idx: &[usize]) -> Vec<usize> {
    let mut set = BTreeSet::new();
    for &i in idx {
        set.insert(i);
        if let Some(it) = items.get(i)
            && it.is_group()
        {
            set.extend(descendants(items, &it.id));
        }
    }
    set.into_iter().collect()
}

/// Whether `ancestor` is above item `i` in its groups.
fn is_below(items: &[Item], i: usize, ancestor: &str) -> bool {
    let mut up = items.get(i).and_then(|it| it.group.clone());
    let mut n = 0;
    while let Some(g) = up {
        if g == ancestor {
            return true;
        }
        n += 1;
        if n > items.len() {
            return false;
        }
        up = items
            .iter()
            .find(|x| x.id == g)
            .and_then(|x| x.group.clone());
    }
    false
}

/// The selected items that are not inside another selected one: what moves as a whole.
fn units(items: &[Item], idx: &[usize]) -> Vec<usize> {
    idx.iter()
        .copied()
        .filter(|&i| {
            !idx.iter().any(|&j| {
                j != i
                    && items
                        .get(j)
                        .is_some_and(|g| g.is_group() && is_below(items, i, &g.id))
            })
        })
        .collect()
}

fn unlocked(items: &[Item], idx: &[usize]) -> Result<()> {
    for &i in idx {
        if let Some(it) = items.get(i)
            && it.locked
        {
            return Err(SheetError::new(
                "item_locked",
                format!("“{}” kilitli; önce kilidini açın.", it.name),
            ));
        }
    }
    Ok(())
}

fn frames_of(items: &[Item], idx: &[usize]) -> Vec<ItemFrame> {
    idx.iter()
        .filter_map(|&i| items.get(i))
        .filter(|it| !it.is_group())
        .map(|it| ItemFrame {
            id: it.id.clone(),
            frame: it.frame,
            rotation: it.rotation,
        })
        .collect()
}

fn bounds(it: &Item) -> RectUm {
    rotated_bounds(&it.frame, it.rotation)
}

fn clamp_index(index: Option<u32>, len: usize) -> usize {
    index.map_or(len, |i| (i as usize).min(len))
}

fn translate(items: &mut [Item], idx: &[usize], dx: i64, dy: i64) {
    for &i in idx {
        if let Some(it) = items.get_mut(i) {
            it.frame = it.frame.translate(dx, dy);
        }
    }
}
