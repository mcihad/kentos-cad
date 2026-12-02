//! Tables keyed by slot (TODOS.md PERF-08). Slots are small numbers given in turn; the document looks them up for
//! every object a sync, a scene or a run touches, hundreds of thousands at once, by the geometry's one quick hash
//! (`kentos_geometry_core::store::quick`, plan/geometri.md GM-08).

use kentos_geometry_core::store::quick::{QuickMap, QuickSet};

use crate::Slot;

/// A table keyed by slot, with the quick hash.
pub type SlotMap<V> = QuickMap<Slot, V>;

/// A set of slots, with the quick hash.
pub type SlotSet = QuickSet<Slot>;
