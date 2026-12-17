//! Bound symbols (İmar sembolü, docs/adr/9378): a point whose own symbol reads another object's attributes
//! (`look.symbolOf`, a decision area) shows that object's values as they are now. Before a step is recorded, its
//! changes are read:
//!
//! - an object the step added or changed has the points bound to it take its attributes, so their symbol (the MPYY
//!   building order and density signs read `[Nizam]`, `[KatAdedi]`, `[TAKS]`, `[KAKS]` …) says what the object says;
//! - an object the step removed takes the points bound to it with it, so no symbol is left saying a decision that is
//!   gone;
//! - a bound point the step changed itself (moved, turned, given another symbol) keeps its bond and takes its object's
//!   attributes again: its values are never its own.
//!
//! - a point bound to a road whose axis the step changed keeps its place along the road and turns with it
//!   (road_sign_follow.rs).
//!
//! The changes join the step: one undo takes back a decision's new KAKS and its symbols' with it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use crate::document::Document;
use crate::history::Op;
use crate::identity::{Slot, Uuid};
use crate::store::Stored;

impl Document {
    /// The points whose symbol reads the attributes of the object with persistent id `of`, in slot order.
    pub fn bound_symbols(&self, of: Uuid) -> Vec<Slot> {
        self.store.bound_to(of).collect()
    }

    /// What keeps the bound symbols with their objects after `ops` (a step about to be recorded), applied: the step
    /// takes them in.
    pub(crate) fn follow_symbols(&mut self, ops: &[Op]) -> Vec<Op> {
        if !self.store.has_bound() {
            return Vec::new();
        }
        // The objects the step touched, by persistent id, in the order they came; and the bound points it touched.
        let mut objects: VecDeque<Uuid> = VecDeque::new();
        let mut seen: HashSet<Uuid> = HashSet::new();
        let mut points: Vec<Slot> = Vec::new();
        // The roads whose axis the step changed: their axis before it.
        let mut roads: HashMap<Uuid, Vec<kentos_contracts::Vec2>> = HashMap::new();
        for op in ops {
            if let Op::Update { before, after } = op
                && let (Some(old), Some(new)) = (
                    crate::road_sign_follow::axis(&before.entity),
                    crate::road_sign_follow::axis(&after.entity),
                )
                && old != new
            {
                roads.entry(after.uid).or_insert(old);
            }
            let stored = match op {
                Op::Add(s) | Op::Remove(s) => s,
                Op::Update { after, .. } => after,
                _ => continue,
            };
            if seen.insert(stored.uid) {
                objects.push_back(stored.uid);
            }
            if stored.entity.base().look.symbol_of.is_some() {
                points.push(stored.slot());
            }
        }
        let mut out = Vec::new();
        let mut done: HashSet<Slot> = HashSet::new();
        let follow = |doc: &Document, slot: Slot, out: &mut Vec<Op>| {
            let Some(current) = doc.store.get(slot).cloned() else {
                return;
            };
            let Some(of) = current.entity.base().look.symbol_of else {
                return;
            };
            match doc
                .store
                .slot_of(Uuid::from_bytes(of.0))
                .and_then(|s| doc.store.get(s))
            {
                // Its object is gone: so is the symbol.
                None => out.push(Op::Remove(current)),
                Some(object) => {
                    let attrs = &object.entity.base().attrs;
                    // A road's sign keeps its place along the road when the road's axis moved.
                    let placed = roads.get(&object.uid).and_then(|old| {
                        let new = crate::road_sign_follow::axis(&object.entity)?;
                        crate::road_sign_follow::follow(&current.entity, old, &new)
                    });
                    if current.entity.base().attrs != *attrs || placed.is_some() {
                        let mut next = placed.unwrap_or_else(|| (*current.entity).clone());
                        next.base_mut().attrs = attrs.clone();
                        out.push(Op::Update {
                            after: Stored {
                                uid: current.uid,
                                entity: Arc::new(next),
                            },
                            before: current,
                        });
                    }
                }
            }
        };
        for uid in objects {
            for slot in self.store.bound_to(uid).collect::<Vec<_>>() {
                if done.insert(slot) {
                    follow(self, slot, &mut out);
                }
            }
        }
        for slot in points {
            if done.insert(slot) {
                follow(self, slot, &mut out);
            }
        }
        for op in &out {
            self.apply_op(op);
        }
        out
    }
}
