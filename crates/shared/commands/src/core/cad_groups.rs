//! Grupla, Grubu çöz and Grubu düzenle (docs/adr/9508 §5): the drawing's object groups made, changed, dissolved and
//! listed by one command, each a GROUP object of the DWG or DXF file.

use serde::{Deserialize, Serialize};

use crate::ObjectGroup;
#[cfg(feature = "schema")]
use crate::cad::{REVISION_TEXT, UID_TEXT};

pub const CAD_GROUPS_EDIT: &str = "cad.groups.edit";
pub const CAD_GROUPS_EDIT_VERSION: u32 = 1;

/// Input of `cad.groups.edit` v1: what is done to the drawing's groups, as one undo step.
///
/// Refusals, checked in this order: `no_entities`, `invalid_uid`, `invalid_group` (a name or description that cannot
/// be one), `invalid_revision`, `revision_conflict`, `entity_not_found`, `group_not_found`, `group_exists`,
/// `not_grouped` (Grubu çöz with objects none of which is in a group).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupsEdit {
    pub action: GroupsAction,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub expected_revision: Option<String>,
}

/// What is done.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum GroupsAction {
    /// The objects become a group (Grupla). An object may be in several groups.
    #[serde(rename_all = "camelCase")]
    Create {
        /// The objects' persistent ids, at least one; a repeated one counts once.
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        uids: Vec<String>,
        /// Its name; absent: the drawing's next unnamed one (`*A1`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
    },
    /// A group's name, description, selecting or objects change (Grubu düzenle). What is not given stays. One left
    /// without objects is dissolved.
    #[serde(rename_all = "camelCase")]
    Change {
        /// The group's name, whatever the letters' case.
        group: String,
        /// Its new name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// Its new description; empty: none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        description: Option<String>,
        /// Whether picking one of its objects picks the group.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        selectable: Option<bool>,
        /// The objects that join it; one already in it stays where it is.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        add: Vec<String>,
        /// The objects that leave it; one not in it is passed over.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        remove: Vec<String>,
    },
    /// The groups are dissolved, their objects staying (Grubu çöz): the ones named, or every group `uids` are in.
    #[serde(rename_all = "camelCase")]
    Dissolve {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        groups: Vec<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "schema", schemars(inner(regex(pattern = UID_TEXT))))]
        uids: Vec<String>,
    },
    /// Nothing changes: the answer lists the groups.
    Query,
}

/// Output of `cad.groups.edit` v1 (its plan's too: what the drawing would have).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct GroupsEdited {
    /// The groups made or changed, by the name they have now; for a dissolved one the name it had.
    pub changed: Vec<String>,
    /// The drawing's groups now, in their order, each with the objects the drawing has.
    pub groups: Vec<ObjectGroup>,
    #[cfg_attr(feature = "schema", schemars(regex(pattern = REVISION_TEXT)))]
    pub revision: String,
}
