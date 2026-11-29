//! `cad.sheets.permit` v1 (“Ruhsat takımı”, docs/adr/8037): a phase's architectural set of sheets made from the
//! project in one undo step: the künye written into the drawing's variables, the calculation tables the set shows found
//! or made beside the drawing, then the sheets from the MO sheet in the Mimarlar Odası's order.

use serde::{Deserialize, Serialize};

#[cfg(feature = "schema")]
use crate::cad::REVISION_TEXT;

/// The command's name.
pub const CAD_SHEETS_PERMIT: &str = "cad.sheets.permit";
/// Its version.
pub const CAD_SHEETS_PERMIT_VERSION: u32 = 1;

/// The project phase a set is made for (Mimarlık Hizmetleri Şartnamesi 7 and 9).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum PermitPhase {
    /// Ön proje: sheets ÖP-01 …, the plans at 1/100.
    Preliminary,
    /// Ruhsat: the application project the permit is given on, sheets UP-01 …, the plans at 1/100.
    #[default]
    Permit,
    /// Uygulama: sheets UP-01 …, the plans at 1/50.
    Application,
}

/// A particular of the künye written into the drawing's variables before the set is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PermitValue {
    /// The variable's name: a particular of the künye (`proje_adi`, `ada`, `parsel` …), one of the dated scope
    /// decision's, or one of the drawing's own variables.
    pub name: String,
    /// Its text; empty clears it.
    pub text: String,
}

/// Input of `cad.sheets.permit` v1 (“Ruhsat takımı”, docs/adr/8037): the set of `phase` made of the project as it is.
///
/// - **The künye:** `values` written over the drawing's variables first, the particulars it lacks added with their
///   defaults (the work's name the drawing's); the title blocks read them.
/// - **The calculation tables** (docs/adr/8037 §3, 8038): the drawing's own live table of each found, one it lacks made
///   beside the drawing, under the others, at the plot scale's height: Mahal listesi and Metrekare cetveli when the
///   drawing has rooms, Doğrama listesi when it has doors or windows, Emsal ve TAKS with a zoning, Kat irtifakı,
///   Otopark and Sığınak hesabı with independent units; the model quality control form (EK-9) written again from the
///   model when the drawing has it, never made.
/// - **The sheets:** Proje bilgileri, Vaziyet planı, each storey's plan from the lowest up (a tadilat set's three each:
///   mevcut durum, tadilat projesi, yeni durum), Çatı planı when a roof is seen from no storey's plan, the sections and
///   elevations, the lists that are sheets of their own, Mimari hesap raporu. Numbered on the phase's code from the
///   first number no sheet has (UP-01 …), each id `ruhsat-<number>`; all on the smallest landscape A paper (A3 to A0)
///   the plans at the phase's scale and the site plan at 1/500 (else 1/1000) fit with a tenth to spare, together with
///   the calculation tables; a list on the smallest it fits.
/// - With `building`, the program building's set: the storeys it counts, their EK-2 codes from its own ±0.00, each
///   sheet its building code and block.
///
/// One undo step “Ruhsat takımı”; the project's settings (the künye, a tadilat set's views) are no undo step, as a
/// project setting never is.
///
/// Refusals, in this order: `invalid_revision`, `revision_conflict` (status `conflict`), `invalid_input` (a value
/// whose name is not the künye's nor the drawing's, a tadilat set of a drawing without a tadilat), `building_not_found`,
/// `level_not_found` (the project has no storey), `permit_set_empty` (no storey has a drawing),
/// `permit_set_too_large` (the plans do not fit A0), `permit_tables_failed` (a calculation table could not be written).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SheetsPermit {
    /// The phase; absent: Ruhsat.
    #[serde(default)]
    pub phase: PermitPhase,
    /// The künye's particulars written first, in order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<PermitValue>,
    /// A tadilat set (docs/adr/8039 §6): each storey's plan as it stands, as it is changed and as it will stand.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renovation: bool,
    /// One of the program's buildings by its id (docs/adr/8072 §4); absent: the project's storeys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub building: Option<String>,
    /// The document revision the input was prepared against, as decimal text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// A sheet of the set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PermitSheet {
    /// The sheet's id in the project's book.
    pub id: String,
    /// Its number (UP-01 …).
    pub number: String,
    /// Its title (Zemin kat planı …).
    pub title: String,
}

/// A calculation table the set shows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct PermitTable {
    /// Its name (Metrekare cetveli …).
    pub name: String,
    /// Whether the set makes it (the drawing had none); else the drawing's own is shown.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub made: bool,
}

/// Plan of `cad.sheets.permit` v1: the set the write makes; nothing is written.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SheetsPermitPlan {
    /// The paper the set is put on, as the sheet model names it (a3 … a0), landscape.
    pub paper: String,
    /// The plans' scale, 1/N.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub scale: u32,
    /// The site plan's scale, 1/N.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub site_scale: u32,
    /// The sheets, in the set's order.
    pub sheets: Vec<PermitSheet>,
    /// The calculation tables, in the order they are found or made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<PermitTable>,
    /// What was left out or wants seeing to (a list no paper holds, a stale section).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The künye's particulars left without a value, by their labels: the title blocks write them “‹ad?›” and a
    /// publication is held until they are given.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// The document's revision now, as decimal text.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}

/// Output of `cad.sheets.permit` v1: the set made.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SheetsPermitDone {
    /// The paper the set is put on, as the sheet model names it (a3 … a0), landscape.
    pub paper: String,
    /// The plans' scale, 1/N.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub scale: u32,
    /// The site plan's scale, 1/N.
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "scale")))]
    pub site_scale: u32,
    /// The sheets made, in the set's order.
    pub sheets: Vec<PermitSheet>,
    /// The calculation tables, in the order they were found or made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tables: Vec<PermitTable>,
    /// The objects made for the tables, persistent ids in the drawing's order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub created: Vec<String>,
    /// What was left out or wants seeing to.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    /// The künye's particulars left without a value, by their labels.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub missing: Vec<String>,
    /// The document's revision after the write, as decimal text.
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
