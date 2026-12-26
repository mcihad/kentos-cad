//! Which record of a DXF each object read came from, by the records' handles: a save that keeps the file as it was
//! writes only the changed objects' records again (`keep`). An object's place in the lists is its place in what the
//! reader gave.
use std::collections::HashMap;

use kentos_contracts::Entity;

/// A block's or a sheet's objects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    /// Each object's record; 0 for one whose record has no handle.
    pub objects: Vec<u64>,
    /// A block's attribute definitions'.
    pub attributes: Vec<u64>,
    /// A sheet's view windows'.
    pub viewports: Vec<u64>,
}

/// The records behind what was read.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Trace {
    pub model: Vec<u64>,
    pub blocks: Vec<Part>,
    pub layouts: Vec<Part>,
    /// Records read into one object with another's: a leader and its note, an area's holes.
    pub joined: Vec<(u64, u64)>,
}

/// The trace while the objects are read: until it is taken an object's id is its record's place in `records`, from 1.
#[derive(Debug, Default)]
pub struct Marks {
    records: Vec<u64>,
    depth: u32,
    current: u64,
    joined: Vec<(u32, u32)>,
    now: Vec<(u64, u32)>,
    attributes: Vec<u64>,
    defined: HashMap<String, Vec<u64>>,
    blocks: Vec<Part>,
}

impl Marks {
    pub fn begin(&mut self, handle: Option<u64>) {
        if self.depth == 0 {
            self.current = handle.unwrap_or(0);
        }
        self.depth += 1;
    }

    /// The record just read gave `made`, and the block's attribute definitions are `attributes` now.
    pub fn end(&mut self, made: &mut [Entity], attributes: usize) {
        self.depth = self.depth.saturating_sub(1);
        if self.depth > 0 {
            return;
        }
        if !made.is_empty() {
            self.records.push(self.current);
            let id = u32::try_from(self.records.len()).unwrap_or(0);
            for e in made {
                e.base_mut().id = id;
            }
        }
        self.attributes.resize(attributes, self.current);
    }

    /// The objects of the ids `a` and `b` are one now.
    pub fn join(&mut self, a: u32, b: u32) {
        self.joined.push((a, b));
    }

    /// The record being read goes into the object of the id `with`.
    pub fn join_current(&mut self, with: u32) {
        self.now.push((self.current, with));
    }

    pub fn attributes(&mut self, block: &str) {
        self.defined
            .insert(block.to_owned(), std::mem::take(&mut self.attributes));
    }

    pub fn block(&mut self, name: &str, objects: &[Entity]) {
        let objects = self.of(objects);
        self.blocks.push(Part {
            name: name.to_owned(),
            objects,
            attributes: self.defined.remove(name).unwrap_or_default(),
            viewports: Vec::new(),
        });
    }

    fn record(&self, id: u32) -> u64 {
        (id as usize)
            .checked_sub(1)
            .and_then(|i| self.records.get(i))
            .copied()
            .unwrap_or(0)
    }

    pub fn of(&self, objects: &[Entity]) -> Vec<u64> {
        objects.iter().map(|e| self.record(e.base().id)).collect()
    }

    /// The records joined, by their handles.
    pub fn joined(&self) -> Vec<(u64, u64)> {
        let ids = self
            .joined
            .iter()
            .map(|(a, b)| (self.record(*a), self.record(*b)));
        let now = self.now.iter().map(|(h, b)| (*h, self.record(*b)));
        ids.chain(now)
            .filter(|(a, b)| a != b && *a != 0 && *b != 0)
            .collect()
    }

    /// The drawing's trace, the objects' ids as the reader gives them again.
    pub fn finish(
        self,
        model: &mut [Entity],
        blocks: &[kentos_contracts::BlockDefinition],
    ) -> Trace {
        let trace = Trace {
            model: self.of(model),
            joined: self.joined(),
            blocks: blocks
                .iter()
                .map(|b| {
                    self.blocks
                        .iter()
                        .find(|p| p.name == b.name)
                        .cloned()
                        .unwrap_or_default()
                })
                .collect(),
            layouts: Vec::new(),
        };
        for e in model {
            e.base_mut().id = 0;
        }
        trace
    }
}
