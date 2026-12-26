//! The drawing's object groups (docs/adr/9508 §5): its list of them, kept beside the objects and changed as an undo
//! step.

use kentos_contracts::{EntityId, ObjectGroup};

use crate::history::Op;
use crate::{Document, Slot, Uuid};

impl Document {
    /// The drawing's groups, in their order. A member may be an object deleted since ([`Document::object_of`]).
    pub fn groups(&self) -> &[ObjectGroup] {
        &self.settings.groups
    }

    /// The object of a persistent id as text, while the drawing has it.
    pub fn object_of(&self, uid: &str) -> Option<Slot> {
        let id = EntityId::parse(uid)?;
        self.slot_of(Uuid::from_bytes(id.0))
            .filter(|slot| self.get(*slot).is_some())
    }

    /// The groups written as a change of the open step or group; outside one, an undo step of its own named `label`.
    /// Unchanged groups record nothing.
    pub fn set_groups_in_step(&mut self, groups: Vec<ObjectGroup>, label: &str) -> bool {
        let before = self.settings.groups.clone();
        if before == groups {
            return false;
        }
        self.record(
            vec![Op::Groups {
                before,
                after: groups,
            }],
            label,
        );
        true
    }
}
