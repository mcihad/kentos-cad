//! Point names (docs/adr/9314): a text linked to a point without a scale
//! (`labelOf`) writes the point's name and keeps following it. Before a step
//! is recorded (`commit`), its changes are read:
//!
//! - it moves as far as its point moves, unless the step moved it too, and
//!   its text is the point's name; a point without a name takes it away;
//! - a point the step removed takes its name with it;
//! - moved, turned or resized by hand it keeps its link; its text retyped by
//!   hand, it loses it.
//!
//! A text linked with a scale (`labelScale`) wrote an object's label in an
//! older file. No label is drawn now (docs/adr/9500): it goes with its
//! object, and once the object or the text itself changes it is a text of its
//! own, where it stands.
//!
//! The changes join the step: one undo takes them back with the rest, and
//! undo and redo replay what was recorded; `fixtures/document-ops/v1/linked-texts.json`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use kentos_contracts::{DrawingFont, Entity, TextEntity, Vec2};
use kentos_geometry_core::text::Font;

use crate::document::Document;
use crate::history::Op;
use crate::identity::{Slot, Uuid};
use crate::store::Stored;

/// Whether `after` is the same linked text as `before` written elsewhere or
/// otherwise: its place, text, height, turn or alignment changed.
fn edited(before: &TextEntity, after: &TextEntity) -> bool {
    before.p != after.p
        || before.text != after.text
        || before.height != after.height
        || before.rotation != after.rotation
        || before.align != after.align
}

/// The drawing's typeface as the geometry core names it (the contract's own spelling).
pub(crate) fn font_of(font: Option<DrawingFont>) -> Font {
    font.and_then(|f| serde_json::to_value(f).ok())
        .and_then(|v| v.as_str().map(Font::from_id))
        .unwrap_or(Font::DEFAULT)
}

/// Whether a text is a point's name: linked without a scale (docs/adr/9314).
fn names(text: &TextEntity) -> bool {
    text.label_of.is_some() && text.label_scale.is_none()
}

/// Where a point is; none for another object.
fn point_at(object: &Entity) -> Option<Vec2> {
    match object {
        Entity::Point(p) => Some(p.p),
        _ => None,
    }
}

/// A point's name `text` after a step that changed its point from `before` (none: the step made it) to `object`:
/// moved as far as the point, unless the step `moved` the text itself; its text the point's name. None when the
/// point has no name now: the text goes with it.
fn named(
    text: &TextEntity,
    before: Option<&Entity>,
    object: &Entity,
    moved: bool,
) -> Option<TextEntity> {
    let name = object.base().label.as_deref().filter(|l| !l.is_empty())?;
    let shift = match (before.and_then(point_at), point_at(object)) {
        (Some(a), Some(b)) if !moved => Vec2 {
            x: b.x - a.x,
            y: b.y - a.y,
        },
        _ => Vec2 { x: 0.0, y: 0.0 },
    };
    Some(TextEntity {
        p: Vec2 {
            x: text.p.x + shift.x,
            y: text.p.y + shift.y,
        },
        text: name.to_owned(),
        ..text.clone()
    })
}

/// A text without its link: it stays as it is and follows nothing.
fn unlinked(text: &TextEntity) -> TextEntity {
    TextEntity {
        label_of: None,
        label_scale: None,
        ..text.clone()
    }
}

impl Document {
    /// The texts that write the label of the object in `slot`, in slot order.
    pub fn linked_texts(&self, slot: Slot) -> Vec<Slot> {
        self.uid(slot)
            .map(|uid| self.store.linked_to(uid).collect())
            .unwrap_or_default()
    }

    /// Whether a text writes the name of the point in `slot` (linked without a scale, docs/adr/9314).
    pub fn has_name_text(&self, slot: Slot) -> bool {
        self.linked_texts(slot)
            .into_iter()
            .any(|t| matches!(self.get(t), Some(Entity::Text(text)) if names(text)))
    }

    /// What keeps the linked texts with their objects after `ops` (a step
    /// about to be recorded), applied: the step takes them in.
    pub(crate) fn follow_links(&mut self, ops: &[Op]) -> Vec<Op> {
        if !self.store.has_links() {
            return Vec::new();
        }
        // The objects the step changed or removed, by persistent id, each as it was before the step; the linked texts
        // it edited itself, by slot, in the order they came; and, of those, the names it moved and the texts it
        // retyped (docs/adr/9314).
        let mut objects: Vec<Uuid> = Vec::new();
        let mut seen: HashSet<Uuid> = HashSet::new();
        let mut befores: HashMap<Uuid, Arc<Entity>> = HashMap::new();
        let mut texts: BTreeMap<Slot, ()> = BTreeMap::new();
        let mut moved: HashSet<Slot> = HashSet::new();
        let mut retyped: HashSet<Slot> = HashSet::new();
        for op in ops {
            let (stored, before) = match op {
                Op::Add(s) | Op::Remove(s) => (s, None),
                Op::Update { before, after } => (after, Some(before)),
                _ => continue,
            };
            if seen.insert(stored.uid) {
                objects.push(stored.uid);
            }
            if let Some(before) = before {
                befores
                    .entry(stored.uid)
                    .or_insert_with(|| before.entity.clone());
            }
            if let (Some(before), Entity::Text(after)) = (before, &*stored.entity)
                && let Entity::Text(was) = &*before.entity
                && after.label_of.is_some()
                && edited(was, after)
            {
                texts.insert(stored.slot(), ());
                if was.p != after.p {
                    moved.insert(stored.slot());
                }
                if was.text != after.text {
                    retyped.insert(stored.slot());
                }
            }
        }
        let mut out = Vec::new();
        let mut done: HashSet<Slot> = HashSet::new();
        for uid in objects {
            let linked: Vec<Slot> = self.store.linked_to(uid).collect();
            for slot in linked {
                if !done.insert(slot) {
                    continue;
                }
                let Some(current) = self.store.get(slot).cloned() else {
                    continue;
                };
                let Entity::Text(text) = &*current.entity else {
                    continue;
                };
                let next = match self.store.slot_of(uid).and_then(|s| self.store.get(s)) {
                    // Its object is gone: so is the text.
                    None => {
                        out.push(Op::Remove(current.clone()));
                        continue;
                    }
                    // A point's name retyped by hand in the step: a text of its own now (docs/adr/9314).
                    Some(_) if names(text) && retyped.contains(&slot) => unlinked(text),
                    Some(object) if names(text) => {
                        let before = befores.get(&uid).map(|b| &**b);
                        match named(text, before, &object.entity, moved.contains(&slot)) {
                            Some(next) => next,
                            // The point has no name now: its text goes.
                            None => {
                                out.push(Op::Remove(current.clone()));
                                continue;
                            }
                        }
                    }
                    // An older file's label: the text stays where it stands.
                    Some(_) => unlinked(text),
                };
                if next != *text {
                    out.push(Op::Update {
                        after: Stored {
                            uid: current.uid,
                            entity: Arc::new(Entity::Text(next)),
                        },
                        before: current,
                    });
                }
            }
        }
        // A linked text edited by itself, its object unchanged: it follows nothing now.
        for slot in texts.into_keys() {
            if done.contains(&slot) {
                continue;
            }
            let Some(current) = self.store.get(slot).cloned() else {
                continue;
            };
            // A point's name moved, turned or resized by hand keeps following its point (docs/adr/9314).
            if let Entity::Text(text) = &*current.entity
                && text.label_of.is_some()
                && (!names(text) || retyped.contains(&slot))
            {
                out.push(Op::Update {
                    after: Stored {
                        uid: current.uid,
                        entity: Arc::new(Entity::Text(unlinked(text))),
                    },
                    before: current,
                });
            }
        }
        for op in &out {
            self.apply_op(op);
        }
        out
    }
}
