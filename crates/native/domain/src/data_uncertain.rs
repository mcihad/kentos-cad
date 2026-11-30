//! The drawing's writes whose commit's answer was lost (docs/adr/9126), by each layer they wrote: kept until the source
//! says whether they committed. Like the edit sessions (data_edits.rs) they belong to the open drawing, not to its file:
//! no undo step, nothing saved with it. Letting a layer's changes go or stopping its session forgets its write.

use std::collections::BTreeMap;
use std::sync::Arc;

use kentos_contracts::UncertainWrite;

use crate::data_edits::DataWritten;
use crate::document::Document;
use crate::identity::Uuid;

/// The uncertain writes, by layer id; a write of several layers under each of them.
pub(crate) type Uncertain = BTreeMap<String, Arc<UncertainWrite>>;

impl Document {
    /// The write of `layer` whose answer was lost, while it waits.
    pub fn uncertain_write(&self, layer: &str) -> Option<&UncertainWrite> {
        self.data_uncertain.get(layer).map(AsRef::as_ref)
    }

    /// Every uncertain write, once each, in the order of their first layer.
    pub fn uncertain_writes(&self) -> Vec<UncertainWrite> {
        let mut out: Vec<UncertainWrite> = Vec::new();
        for u in self.data_uncertain.values() {
            if !out.contains(u) {
                out.push(u.as_ref().clone());
            }
        }
        out
    }

    /// Keeps `write` under each layer it wrote (one of a layer before it is replaced).
    pub fn keep_uncertain(&mut self, write: UncertainWrite) {
        let write = Arc::new(write);
        let kept = Arc::make_mut(&mut self.data_uncertain);
        for layer in write.layers() {
            kept.insert(layer, write.clone());
        }
    }

    /// Forgets the uncertain writes kept under `layers` (a write of other layers too stays under those).
    pub fn forget_uncertain(&mut self, layers: &[String]) {
        if layers.iter().any(|l| self.data_uncertain.contains_key(l)) {
            let kept = Arc::make_mut(&mut self.data_uncertain);
            for l in layers {
                kept.remove(l);
            }
        }
    }
}

/// What `write` wrote, by layer, once its receipt said the keys its new rows got (`keys`: each table's new rows' keys
/// by object id): each layer's part, for [`Document::data_saved`] to take out of the drawing.
pub fn uncertain_written(
    write: &UncertainWrite,
    keys: &BTreeMap<String, Vec<(Uuid, i64)>>,
) -> Vec<(String, DataWritten)> {
    let uid = |u: &str| Uuid::parse_str(u).ok();
    write
        .sent
        .iter()
        .map(|s| {
            let given = keys.get(&s.table).cloned().unwrap_or_default();
            let added = s
                .added
                .iter()
                .filter_map(|(u, e)| {
                    let u = uid(u)?;
                    let key = given.iter().find(|(g, _)| *g == u)?.1;
                    Some((u, Arc::new(e.clone()), key))
                })
                .collect();
            let changed = s
                .changed
                .iter()
                .filter_map(|(u, e)| Some((uid(u)?, Arc::new(e.clone()))))
                .collect();
            (
                s.layer.clone(),
                DataWritten {
                    added,
                    changed,
                    deleted: s.deleted.clone(),
                },
            )
        })
        .collect()
}
