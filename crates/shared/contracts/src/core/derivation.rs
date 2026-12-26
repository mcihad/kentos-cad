//! What a layer a tool made was derived from: the tool, its values, the layers it read and their content digests, the
//! engine, when. The rules here are the readers' and the commands'.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most inputs a derivation names.
pub const MAX_DERIVATION_INPUTS: usize = 200;

/// A layer a derivation read: the layer then (its id and name), its content digest when read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DerivationInput {
    pub layer: String,
    pub name: String,
    /// SHA-256, 64 lowercase hex digits.
    pub digest: String,
}

/// What a layer a processing tool made was derived from: written by the run, in its undo step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LayerDerivation {
    /// The tool's id and its name.
    pub tool: String,
    pub label: String,
    /// The tool's version (what it computes from the same values).
    #[cfg_attr(feature = "schema", schemars(extend("x-unit" = "version")))]
    pub tool_version: u32,
    /// The values it took, but its features inputs (they are `inputs`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "BTreeMap<String, serde_json::Value>")
    )]
    pub parameters: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inputs: Vec<DerivationInput>,
    /// The drawing's revision when it ran.
    pub document_revision: String,
    /// `KentOS <version>`.
    pub engine: String,
    /// When it ran, UTC (`2026-10-25T09:30:00Z`).
    pub at: String,
}

fn hex64(t: &str) -> bool {
    t.len() == 64
        && t.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// What is wrong with a derivation record; none when it holds.
pub fn derivation_problem(d: &LayerDerivation) -> Option<String> {
    if d.tool.is_empty() || d.label.is_empty() || d.engine.is_empty() || d.at.is_empty() {
        return Some("Türetim kaydının aracı, adı, motoru ve zamanı yazılmalı.".into());
    }
    if d.document_revision.is_empty() || !d.document_revision.bytes().all(|b| b.is_ascii_digit()) {
        return Some("Türetim kaydının çizim sürümü bir sayı olur.".into());
    }
    if d.inputs.len() > MAX_DERIVATION_INPUTS {
        return Some(format!(
            "Türetim kaydı en çok {MAX_DERIVATION_INPUTS} girdi anar."
        ));
    }
    for (i, input) in d.inputs.iter().enumerate() {
        if input.layer.is_empty() || !hex64(&input.digest) {
            return Some(
                "Türetim kaydının bir girdisinin katmanı ya da özeti (64 haneli SHA-256) geçersiz."
                    .into(),
            );
        }
        if d.inputs[..i].iter().any(|x| x.layer == input.layer) {
            return Some(format!(
                "Türetim kaydı “{}” katmanını iki kez anıyor.",
                input.layer
            ));
        }
    }
    None
}
