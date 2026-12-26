//! A drawing KentOS wrote (`writer::write_saved`), its records under the objects they are: what a save compares with
//! the drawing as it was opened, to know which records of the file changed (`merge`).
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::Range;

use super::super::writer::Places;
use super::parts::{File, Group, Item, Rec, points};

/// An object and its records among the items of their container.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub key: String,
    pub items: Range<usize>,
}

/// What a sheet's objects are, in the order the writer took them.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub id: String,
    /// Its layout's name.
    pub name: String,
    pub objects: Vec<String>,
    pub views: Vec<String>,
}

/// A drawing written, and what its objects are.
pub struct Written<'a> {
    pub dxf: &'a [u8],
    pub places: &'a Places,
    /// The drawing's objects' lasting ids by the ids `places` has.
    pub model: HashMap<u32, String>,
    pub sheets: Vec<Sheet>,
}

pub struct BlockIn {
    /// Its place among the file's blocks.
    pub at: usize,
    /// Its objects' items; its attribute definitions' come after them.
    pub parts: Vec<Range<usize>>,
}

pub struct SheetIn<'a> {
    pub id: String,
    pub name: String,
    /// Its block record.
    pub record: u64,
    pub layout: Rec<'a>,
    pub items: Vec<&'a Item<'a>>,
    pub held: Vec<Held>,
}

/// What a handle stands for.
#[derive(Clone, Debug)]
pub enum Stands<'a> {
    Record(&'a str, String),
    Entity(String),
    Object(Rec<'a>),
}

pub struct Side<'a> {
    pub file: &'a File<'a>,
    pub model_items: Vec<&'a Item<'a>>,
    pub model: Vec<Held>,
    pub sheets: Vec<SheetIn<'a>>,
    /// By upper-case name.
    pub blocks: HashMap<String, BlockIn>,
    stands: HashMap<u64, Stands<'a>>,
}

pub fn upper(name: &[u8]) -> String {
    String::from_utf8_lossy(name).trim().to_uppercase()
}

/// The first `lengths` as ranges of `items`: how many whole items each length covers.
fn split(items: &[&Item<'_>], lengths: &[usize]) -> Vec<Range<usize>> {
    let mut at = 0;
    lengths
        .iter()
        .map(|n| {
            let from = at;
            let mut left = *n;
            while left > 0
                && let Some(i) = items.get(at)
            {
                left = left.saturating_sub(i.records().map(|r| r.text.len()).sum());
                at += 1;
            }
            from..at
        })
        .collect()
}

impl<'a> Side<'a> {
    pub fn new(file: &'a File<'a>, w: &Written<'_>) -> Self {
        let mut stands = HashMap::new();
        for t in file.tables() {
            for r in &t.records {
                stands.insert(r.handle, Stands::Record(t.name, upper(r.name())));
            }
        }
        for o in file.objects() {
            stands.insert(o.handle, Stands::Object(*o));
        }
        let mut entity = |key: &str, items: &[&'a Item<'a>]| {
            for (i, item) in items.iter().enumerate() {
                for (j, r) in item.records().enumerate() {
                    stands.insert(r.handle, Stands::Entity(format!("{key}/{i}/{j}")));
                }
            }
        };
        let model_items: Vec<&Item> = file.entities().iter().filter(|i| !i.paper()).collect();
        let lengths: Vec<usize> = w.places.model.iter().map(|(_, n)| *n).collect();
        let model: Vec<Held> = split(&model_items, &lengths)
            .into_iter()
            .zip(&w.places.model)
            .map(|(items, (id, _))| Held {
                key: w.model.get(id).cloned().unwrap_or_else(|| format!("#{id}")),
                items,
            })
            .collect();
        let mut model = together(model);
        // An object the writer takes apart in two places is two here.
        let mut seen: HashMap<String, usize> = HashMap::new();
        for h in &mut model {
            let n = seen.entry(h.key.clone()).or_default();
            *n += 1;
            if *n > 1 {
                h.key = format!("{}#{n}", h.key);
            }
        }
        for h in &model {
            entity(&h.key, &model_items[h.items.clone()]);
        }
        let mut blocks = HashMap::new();
        for (at, b) in file.blocks().iter().enumerate() {
            let name = upper(b.name());
            let items: Vec<&Item> = b.items.iter().collect();
            entity(&format!("b:{name}"), &items);
            let parts = w
                .places
                .blocks
                .iter()
                .find(|(n, _)| upper(n.as_bytes()) == name)
                .map(|(_, lengths)| split(&items, lengths))
                .unwrap_or_default();
            blocks.insert(name, BlockIn { at, parts });
        }
        let by_handle = file.objects_by_handle();
        let sheets = w
            .sheets
            .iter()
            .zip(&w.places.layouts)
            .filter_map(|(sheet, (name, lengths))| {
                let layout = file.objects().iter().find(|o| {
                    o.kind == "LAYOUT"
                        && layout_name(o).is_some_and(|n| upper(n) == upper(name.as_bytes()))
                })?;
                let record = layout_record(by_handle.get(&layout.handle)?);
                let items: Vec<&Item> = file
                    .entities()
                    .iter()
                    .filter(|i| i.paper() && i.head.owner == record)
                    .collect();
                let mut held: Vec<Held> = split(&items, lengths)
                    .into_iter()
                    .zip(&sheet.objects)
                    .map(|(items, key)| Held {
                        key: key.clone(),
                        items,
                    })
                    .collect();
                // The view windows after them: the sheet's own editor first, then each window with its boundary.
                let mut from = held.last().map_or(0, |h| h.items.end);
                let mut views = std::iter::once("").chain(sheet.views.iter().map(String::as_str));
                for (at, item) in items.iter().enumerate().skip(from) {
                    if item.head.kind != "VIEWPORT" {
                        continue;
                    }
                    if let Some(key) = views.next().filter(|k| !k.is_empty()) {
                        held.push(Held {
                            key: key.to_owned(),
                            items: from..at + 1,
                        });
                    }
                    from = at + 1;
                }
                let held = together(held);
                for h in &held {
                    entity(&h.key, &items[h.items.clone()]);
                }
                Some(SheetIn {
                    id: sheet.id.clone(),
                    name: name.clone(),
                    record,
                    layout: *layout,
                    items,
                    held,
                })
            })
            .collect();
        Side {
            file,
            model_items,
            model,
            sheets,
            blocks,
            stands,
        }
    }

    pub fn stands(&self, handle: u64) -> Option<&Stands<'a>> {
        self.stands.get(&handle)
    }

    /// A table's record by its upper-case name.
    pub fn record(&self, table: &str, name: &str) -> Option<&'a Rec<'a>> {
        self.file
            .table(table)?
            .records
            .iter()
            .find(|r| upper(r.name()) == name)
    }
}

/// The runs of one object (a sheet's item written as several entities) as one.
fn together(held: Vec<Held>) -> Vec<Held> {
    let mut out: Vec<Held> = Vec::with_capacity(held.len());
    for h in held {
        match out.last_mut() {
            Some(last) if last.key == h.key && last.items.end == h.items.start => {
                last.items.end = h.items.end;
            }
            _ => out.push(h),
        }
    }
    out
}

/// A LAYOUT's name: the 1 of its own part.
pub fn layout_name<'a>(layout: &Rec<'a>) -> Option<&'a [u8]> {
    layout
        .groups()
        .skip_while(|g| !g.is(100, "AcDbLayout"))
        .find(|g| g.code == 1)
        .map(|g| g.value)
}

/// A LAYOUT's block record.
pub fn layout_record(layout: &Rec<'_>) -> u64 {
    layout
        .groups()
        .skip_while(|g| !g.is(100, "AcDbLayout"))
        .find(|g| g.code == 330)
        .map_or(0, |g| g.handle())
}

/// A block another program or KentOS names by itself (`*D12`, `*U3`): its name says nothing, its objects do.
pub fn anonymous(name: &[u8]) -> bool {
    name.len() > 2
        && name[0] == b'*'
        && name[1].is_ascii_alphabetic()
        && name[2..].iter().all(u8::is_ascii_digit)
}

/// The symbol table a group of a record names a record of.
pub fn names(kind: &str, code: i32) -> Option<&'static str> {
    match (kind, code) {
        (_, 8) => Some("LAYER"),
        ("STYLE" | "LAYER" | "LTYPE" | "DICTIONARY" | "XRECORD" | "LAYOUT", _) => {
            (kind == "LAYER" && code == 6).then_some("LTYPE")
        }
        (_, 6) => Some("LTYPE"),
        ("TEXT" | "MTEXT" | "ATTRIB" | "ATTDEF" | "TABLESTYLE" | "SHAPE" | "TOLERANCE", 7) => {
            Some("STYLE")
        }
        ("DIMENSION" | "LEADER" | "TOLERANCE" | "ARC_DIMENSION" | "LARGE_RADIAL_DIMENSION", 3) => {
            Some("DIMSTYLE")
        }
        ("INSERT" | "DIMENSION" | "ARC_DIMENSION" | "LARGE_RADIAL_DIMENSION" | "ACAD_TABLE", 2) => {
            Some("BLOCK_RECORD")
        }
        _ => None,
    }
}

/// A record's groups but the ones that only say where it is: its kind, its handle, its owner, its reactors.
pub fn content<'a>(rec: &Rec<'a>) -> Vec<Group<'a>> {
    let own = if rec.kind == "DIMSTYLE" { 105 } else { 5 };
    let (mut head, mut reactors, mut brace) = (true, false, false);
    let mut out = Vec::new();
    for g in rec.groups().skip(1) {
        match g.code {
            102 => {
                let open = g.value.trim_ascii().starts_with(b"{");
                if open {
                    reactors = g.is(102, "{ACAD_REACTORS");
                }
                brace = open;
                if reactors {
                    if !open {
                        reactors = false;
                    }
                    continue;
                }
            }
            100 => head = false,
            c if head && c == own => continue,
            330 if head && !brace => continue,
            _ => {}
        }
        if !reactors {
            out.push(g);
        }
    }
    out
}

/// The drawing as it was opened and as it is now, record by record.
pub struct Compare<'a, 'b> {
    pub base: &'b Side<'a>,
    pub now: &'b Side<'a>,
    /// Table and upper-case old name → the new one.
    pub renamed: HashMap<(&'static str, String), String>,
    seen: RefCell<HashSet<(u64, u64)>>,
    blocks: RefCell<HashMap<(String, String), bool>>,
}

impl<'a, 'b> Compare<'a, 'b> {
    pub fn new(
        base: &'b Side<'a>,
        now: &'b Side<'a>,
        renamed: HashMap<(&'static str, String), String>,
    ) -> Self {
        Compare {
            base,
            now,
            renamed,
            seen: RefCell::default(),
            blocks: RefCell::default(),
        }
    }

    /// The name a table's record of the opened drawing has now.
    pub fn now_name(&self, table: &'static str, name: &[u8]) -> String {
        let name = upper(name);
        match self.renamed.get(&(table, name.clone())) {
            Some(new) => new.to_uppercase(),
            None => name,
        }
    }

    pub fn same_items(&self, base: &[&Item<'_>], now: &[&Item<'_>]) -> bool {
        base.len() == now.len() && base.iter().zip(now).all(|(b, n)| self.same_item(b, n))
    }

    pub fn same_item(&self, base: &Item<'_>, now: &Item<'_>) -> bool {
        base.parts.len() == now.parts.len()
            && base
                .records()
                .zip(now.records())
                .all(|(b, n)| self.same(b, n))
    }

    pub fn same(&self, base: &Rec<'_>, now: &Rec<'_>) -> bool {
        if base.kind != now.kind {
            return false;
        }
        let (b, n) = (content(base), content(now));
        b.len() == n.len()
            && b.iter()
                .zip(&n)
                .all(|(b, n)| self.same_group(base.kind, b, n))
    }

    pub fn same_group(&self, kind: &str, base: &Group<'_>, now: &Group<'_>) -> bool {
        if base.code != now.code {
            return false;
        }
        if points(base.code) {
            return self.same_reference(base.handle(), now.handle());
        }
        // A view window's number is its place among the sheet's.
        if kind == "VIEWPORT" && base.code == 69 {
            return true;
        }
        match names(kind, base.code) {
            Some(_) if anonymous(base.value) && anonymous(now.value) => {
                self.same_block(&upper(base.value), &upper(now.value))
            }
            Some(table) => self.now_name(table, base.value) == upper(now.value),
            None => base.value == now.value,
        }
    }

    pub fn same_reference(&self, base: u64, now: u64) -> bool {
        match (self.base.stands(base), self.now.stands(now)) {
            (None, None) => true,
            (Some(Stands::Record(t, b)), Some(Stands::Record(u, n))) => {
                if !t.eq_ignore_ascii_case(u) {
                    return false;
                }
                if anonymous(b.as_bytes()) && anonymous(n.as_bytes()) {
                    return self.same_block(b, n);
                }
                let mapped = self
                    .renamed
                    .iter()
                    .find(|((table, old), _)| table.eq_ignore_ascii_case(t) && old == b)
                    .map(|(_, new)| new.to_uppercase());
                mapped.as_ref().unwrap_or(b) == n
            }
            (Some(Stands::Entity(b)), Some(Stands::Entity(n))) => b == n,
            (Some(Stands::Object(b)), Some(Stands::Object(n))) => {
                if !self.seen.borrow_mut().insert((base, now)) {
                    return true;
                }
                let same = self.same(b, n);
                self.seen.borrow_mut().remove(&(base, now));
                same
            }
            _ => false,
        }
    }

    pub fn same_block(&self, base: &str, now: &str) -> bool {
        let key = (base.to_owned(), now.to_owned());
        if let Some(known) = self.blocks.borrow().get(&key) {
            return *known;
        }
        self.blocks.borrow_mut().insert(key.clone(), true);
        let same = match (self.base.blocks.get(base), self.now.blocks.get(now)) {
            (Some(b), Some(n)) => {
                let (b, n) = (
                    &self.base.file.blocks()[b.at],
                    &self.now.file.blocks()[n.at],
                );
                b.items.len() == n.items.len()
                    && b.items
                        .iter()
                        .zip(&n.items)
                        .all(|(b, n)| self.same_item(b, n))
            }
            (None, None) => true,
            _ => false,
        };
        self.blocks.borrow_mut().insert(key, same);
        same
    }
}
