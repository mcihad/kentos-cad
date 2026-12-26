//! Layer previous (docs/adr/9507 §11): the last change of the layers' look and flags taken back on its own, whatever was
//! drawn since; as a new undo step, read from the undo history itself.

use std::sync::Arc;

use super::Op;
use crate::document::Document;
use crate::edit::labels;

impl Document {
    /// What takes the last layer change back: the inverse of the newest step that changed layers and whose change is
    /// still there. A step this made before stands for the one it took back, so the next goes one further. Names stay:
    /// a rename is not a change of the layers' state, nor is a layer added, moved or deleted.
    fn previous_layer_ops(&self) -> Vec<Op> {
        let mut taken = 0_usize;
        for step in self.history.undo.iter().rev() {
            let inverse: Vec<Op> = step
                .ops
                .iter()
                .rev()
                .filter_map(|op| match op {
                    Op::LayerFlags { before, after } => Some(Op::LayerFlags {
                        before: after.clone(),
                        after: Arc::new(before.as_ref().clone().named_as(after)),
                    }),
                    Op::LayerStyle { .. } => Some(op.inverse()),
                    _ => None,
                })
                .collect();
            if inverse.is_empty() {
                continue;
            }
            if step.label == labels::LAYERS_PREVIOUS {
                taken += 1;
                continue;
            }
            if taken > 0 {
                taken -= 1;
                continue;
            }
            // A change undone by hand since leaves nothing to take back: the one before it is the last.
            let mut tree = self.layers.clone();
            for op in &inverse {
                match op {
                    Op::LayerFlags { before, after } => tree.apply_flags(before, after),
                    Op::LayerStyle { layer, after, .. } => tree.replace_style(layer, after),
                    _ => {}
                }
            }
            if tree.nodes() != self.layers.nodes() {
                return inverse;
            }
        }
        Vec::new()
    }

    /// Whether [`Document::previous_layers`] would change something.
    pub fn has_previous_layers(&self) -> bool {
        !self.previous_layer_ops().is_empty()
    }

    /// Takes the last layer change back as one undo step (Önceki katman durumu). Whether there was one.
    pub fn previous_layers(&mut self) -> bool {
        let ops = self.previous_layer_ops();
        if ops.is_empty() {
            return false;
        }
        self.record(ops, labels::LAYERS_PREVIOUS);
        true
    }
}
