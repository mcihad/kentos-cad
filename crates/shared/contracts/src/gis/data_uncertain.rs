//! A write to a data layer's source whose commit's answer was lost (docs/adr/9126): what each layer sent and the
//! receipt that went in with the rows. The drawing keeps it until the source says whether the write committed; the
//! next save of those layers asks the source by the receipt first, in every client (the desktop's Kaynağa yaz,
//! `cad.layers.session`'s `save` for Python and MCP). The desktop also keeps it in the project's journal on the device,
//! so a project opened again still asks before it writes.

use serde::{Deserialize, Serialize};

use crate::Entity;

/// A write whose commit's answer was lost.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UncertainWrite {
    /// The receipt that went in with the rows; none when the source keeps no receipts and cannot be asked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<String>,
    /// Why its answer is not known, in the source's words.
    pub words: String,
    /// What each layer of the write sent.
    pub sent: Vec<SentRows>,
}

/// What one layer of an uncertain write sent: its new rows by object id, its changed rows, its deleted keys.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SentRows {
    pub layer: String,
    pub table: String,
    #[serde(default)]
    pub added: Vec<(String, Entity)>,
    #[serde(default)]
    pub changed: Vec<(String, Entity)>,
    #[serde(default)]
    pub deleted: Vec<i64>,
}

impl UncertainWrite {
    /// The layers the write wrote, in its order.
    pub fn layers(&self) -> Vec<String> {
        self.sent.iter().map(|s| s.layer.clone()).collect()
    }
}
