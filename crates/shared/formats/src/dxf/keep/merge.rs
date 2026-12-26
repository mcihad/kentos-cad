//! A file saved over itself: what the drawing's changes since it was opened change in it, and every other record as it
//! was, byte for byte. Two drawings written by the same writer are compared (`side`), the one opened and the one now;
//! a record of the file is touched only when what KentOS writes for it differs. An object KentOS does not know, a
//! dictionary, extended data, a header variable and the handles of the rest stay (`assemble` puts them together).
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::parts::{File, Group, Groups, Item, Rec, entries, points};
use super::patch::{Ground, near, patch, reshaped};
use super::side::{Compare, Held, Side, Stands, anonymous, names, upper};
use super::text::Style;
use super::{Counts, Links, NeedsWhole};

/// The writer's own fixed records and objects are below this handle.
pub(super) const FIXED: u64 = super::super::writer::FIRST_FREE;

/// Where a record goes that the file has not.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Home {
    Model,
    /// The sheet the file keeps in its ENTITIES section.
    Paper,
    /// A block of the file, by the handle of its BLOCK.
    Block(u64),
}

/// One container's objects: the file's, and the drawing's as opened and as now.
pub(super) struct Lot<'x, 'a> {
    pub home: Home,
    /// Who owns its objects: a block record.
    pub owner: u64,
    pub file: Vec<&'x Item<'a>>,
    pub links: &'x [(String, Vec<u64>)],
    pub base: &'x [Held],
    pub base_items: &'x [&'x Item<'a>],
    pub now: &'x [Held],
    pub now_items: &'x [&'x Item<'a>],
}

pub(super) enum Work {
    /// A record of the file is one object's one record: what changed in it.
    Change {
        file: usize,
        base: usize,
        now: usize,
    },
    /// The file's records give their place to others.
    Swap {
        file: Vec<usize>,
        now: Vec<usize>,
    },
    Add {
        key: String,
        now: Vec<usize>,
    },
}

pub(super) struct Merge<'a, 'b> {
    pub file: &'b File<'a>,
    pub base: &'b Side<'a>,
    pub now: &'b Side<'a>,
    pub compare: Compare<'a, 'b>,
    pub style: Style,
    pub next: u64,
    /// The new drawing's handles in the file.
    pub map: HashMap<u64, u64>,
    /// The file's records by table and name, as they are named now.
    pub records: HashMap<(String, String), u64>,
    pub tables: HashMap<String, u64>,
    /// The new drawing's own block names (`*D3`) and what they are in the file.
    pub anonymous: HashMap<String, String>,
    pub taken: HashSet<String>,
    pub objects: HashMap<u64, Rec<'a>>,
    /// The file's records written anew, by their handles; empty: gone. An entity's with those that follow it.
    pub changed: HashMap<u64, Vec<u8>>,
    pub gone: BTreeSet<u64>,
    pub new_records: BTreeMap<String, (usize, Vec<u8>)>,
    pub new_blocks: Vec<u8>,
    /// The objects a container gets, by their keys.
    pub new_items: BTreeMap<Home, Vec<(String, Vec<u8>)>>,
    pub new_objects: Vec<u8>,
    /// Dictionaries the file gets.
    pub new_dictionaries: BTreeMap<u64, Vec<u8>>,
    /// Entries a dictionary gets, and those that leave it (upper case).
    pub more: BTreeMap<u64, Vec<(String, u64)>>,
    pub less: BTreeMap<u64, Vec<String>>,
    pub kinds: BTreeSet<String>,
    pub links: Links,
    pub root: u64,
    pub counts: Counts,
}

struct Place<'m, 'a, 'b>(&'m mut Merge<'a, 'b>);

impl Ground for Place<'_, '_, '_> {
    fn stands(&self, kind: &str, file: &Group<'_>, base: &Group<'_>) -> bool {
        let m = &self.0;
        if points(base.code) {
            return match m.base.stands(base.handle()) {
                Some(Stands::Record(t, n)) => {
                    let table = t.to_uppercase();
                    let name = m.new_name(&table, n).unwrap_or_else(|| n.clone());
                    m.records.get(&(table, name)) == Some(&file.handle())
                }
                _ => false,
            };
        }
        if let Some(table) = names(kind, base.code) {
            let f = m.style.name(file.value);
            return f == upper(base.value) || m.compare.now_name(table, base.value) == f;
        }
        let f = m.style.read(file.value);
        near(f.trim(), String::from_utf8_lossy(base.value).trim())
    }

    fn same(&self, kind: &str, base: &Group<'_>, now: &Group<'_>) -> bool {
        self.0.compare.same_group(kind, base, now)
    }

    fn put(&mut self, kind: &str, group: &Group<'_>, out: &mut Vec<u8>) {
        self.0.put(kind, group, out);
    }
}

/// The file's anonymous blocks that are blocks of the drawing (docs/adr/9518), told by their objects' records: the
/// drawing calls each another name than the file does.
fn lent(file: &File<'_>, style: &Style, links: &Links) -> HashMap<String, String> {
    let mut at: HashMap<u64, String> = HashMap::new();
    let mut named: HashSet<String> = HashSet::new();
    for b in file.blocks() {
        let name = style.name(b.name());
        if anonymous(name.as_bytes()) {
            at.extend(b.items.iter().map(|i| (i.head.handle, name.clone())));
        } else {
            named.insert(name);
        }
    }
    links
        .blocks
        .iter()
        .map(|l| (l, l.name.to_uppercase()))
        .filter(|(_, own)| !named.contains(own))
        .filter_map(|(l, own)| {
            let mut handles = l.objects.iter().flatten().chain(&l.attributes);
            handles.find_map(|h| at.get(h)).map(|f| (f.clone(), own))
        })
        .collect()
}

/// A record's extension dictionary.
fn extension(head: &Rec<'_>) -> Option<u64> {
    let mut inside = false;
    for g in head.groups() {
        if g.code == 102 {
            inside = g.is(102, "{ACAD_XDICTIONARY");
        } else if inside && g.code == 360 {
            return Some(g.handle());
        }
    }
    None
}

/// A set's first member.
fn top(set: &mut [usize], mut i: usize) -> usize {
    while set[i] != i {
        set[i] = set[set[i]];
        i = set[i];
    }
    i
}

fn join(set: &mut [usize], a: usize, b: usize) {
    let (a, b) = (top(set, a), top(set, b));
    set[a.max(b)] = a.min(b);
}

impl<'a, 'b> Merge<'a, 'b> {
    pub fn new(
        source: &[u8],
        file: &'b File<'a>,
        base: &'b Side<'a>,
        now: &'b Side<'a>,
        renamed: HashMap<(&'static str, String), String>,
        links: &Links,
    ) -> Result<Self, NeedsWhole> {
        super::keepable(file)?;
        let mut style = Style::of(
            source,
            file.variable("$ACADVER").unwrap_or(""),
            file.variable("$DWGCODEPAGE").unwrap_or(""),
        );
        style.lent = lent(file, &style, links);
        let mut taken: HashSet<String> =
            file.blocks().iter().map(|b| style.name(b.name())).collect();
        taken.extend(style.lent.keys().cloned());
        let seed = file
            .variable("$HANDSEED")
            .and_then(|h| u64::from_str_radix(h, 16).ok())
            .unwrap_or(0);
        let highest = file.records().map(|r| r.handle).max().unwrap_or(0);
        let mut m = Merge {
            file,
            base,
            now,
            compare: Compare::new(base, now, renamed),
            next: seed.max(highest + 1),
            map: HashMap::new(),
            records: HashMap::new(),
            tables: HashMap::new(),
            anonymous: style
                .lent
                .iter()
                .map(|(file, own)| (own.clone(), file.clone()))
                .collect(),
            taken,
            objects: file.objects().iter().map(|o| (o.handle, *o)).collect(),
            changed: HashMap::new(),
            gone: BTreeSet::new(),
            new_records: BTreeMap::new(),
            new_blocks: Vec::new(),
            new_items: BTreeMap::new(),
            new_objects: Vec::new(),
            new_dictionaries: BTreeMap::new(),
            more: BTreeMap::new(),
            less: BTreeMap::new(),
            kinds: BTreeSet::new(),
            links: Links::default(),
            root: file.root().map_or(0, |r| r.handle),
            counts: Counts::default(),
            style,
        };
        for t in file.tables() {
            let table = t.name.to_uppercase();
            m.tables.insert(table.clone(), t.head.handle);
            for r in &t.records {
                let old = m.style.name(r.name());
                let name = m.new_name(&table, &old).unwrap_or(old);
                m.records.entry((table.clone(), name)).or_insert(r.handle);
            }
        }
        m.fixed();
        Ok(m)
    }

    /// The name a record the file calls `old` (upper case) has now, when it was given another.
    pub fn new_name(&self, table: &str, old: &str) -> Option<String> {
        self.compare
            .renamed
            .iter()
            .find(|((t, o), _)| *t == table && o == old)
            .map(|(_, new)| new.to_uppercase())
    }

    pub fn take(&mut self) -> u64 {
        let h = self.next;
        self.next += 1;
        h
    }

    /// A dictionary of the file's entries by upper-case name.
    pub fn inside(&self, dictionary: u64) -> HashMap<String, u64> {
        self.objects
            .get(&dictionary)
            .map(entries)
            .unwrap_or_default()
            .into_iter()
            .map(|(n, h)| (self.style.name(n), h))
            .collect()
    }

    /// The new drawing's tables, root dictionary and what that names: the file's, where it has them.
    fn fixed(&mut self) {
        for t in self.now.file.tables() {
            if let Some(h) = self.tables.get(&t.name.to_uppercase()) {
                self.map.insert(t.head.handle, *h);
            }
        }
        let Some(root) = self.now.file.root() else {
            return;
        };
        self.map.insert(root.handle, self.root);
        let theirs = self.inside(self.root);
        for (name, h) in entries(root) {
            let Some(there) = theirs.get(&upper(name)).copied() else {
                continue;
            };
            let Some(Stands::Object(ours)) = self.now.stands(h).cloned() else {
                continue;
            };
            self.map.insert(h, there);
            if !ours.kind.starts_with("DICTIONARY") && ours.kind != "ACDBDICTIONARYWDFLT" {
                continue;
            }
            let inside = self.inside(there);
            for (name, h) in entries(&ours) {
                // A picture's definition is its file, not its name.
                if h < FIXED
                    && let Some(there) = inside.get(&upper(name))
                {
                    self.map.insert(h, *there);
                }
            }
        }
    }

    /// The new drawing's handle `h` in the file, what it stands for written there first; none: the file has no such
    /// thing and needs none.
    pub fn to(&mut self, h: u64) -> Option<u64> {
        if h == 0 {
            return Some(0);
        }
        if let Some(there) = self.map.get(&h) {
            return Some(*there);
        }
        match self.now.stands(h).cloned() {
            Some(Stands::Record(table, name)) => self.record(table, &name),
            Some(Stands::Object(o)) if h >= FIXED => Some(self.object(&o)),
            _ => None,
        }
    }

    pub fn add_record(&mut self, table: &str, text: &[u8]) {
        let entry = self.new_records.entry(table.to_owned()).or_default();
        entry.0 += 1;
        entry.1.extend_from_slice(text);
    }

    /// The record `name` of the new drawing in the file's table: the file's own, or written there.
    pub fn record(&mut self, table: &str, name: &str) -> Option<u64> {
        let table = table.to_uppercase();
        if table == "BLOCK_RECORD" {
            return self.block(name);
        }
        let key = (table.clone(), name.to_owned());
        if let Some(there) = self.records.get(&key) {
            return Some(*there);
        }
        let rec = *self.now.record(&table, name)?;
        let owner = *self.tables.get(&table)?;
        let handle = self.take();
        self.records.insert(key, handle);
        self.map.insert(rec.handle, handle);
        let text = self.write(&rec, handle, owner);
        self.add_record(&table, &text);
        Some(handle)
    }

    /// What the new drawing's own name of a block (`*D3`) is in the file.
    fn free_block(&mut self, name: &str) -> Option<String> {
        if !anonymous(name.as_bytes()) {
            return Some(name.to_owned());
        }
        if let Some(there) = self.anonymous.get(name) {
            return Some(there.clone());
        }
        let stem = name.get(..2)?;
        let free = (1u64..)
            .map(|n| format!("{stem}{n}"))
            .find(|n| !self.taken.contains(n))?;
        self.anonymous.insert(name.to_owned(), free.clone());
        self.taken.insert(free.clone());
        Some(free)
    }

    /// The block `name` of the new drawing in the file: its record's handle.
    fn block(&mut self, name: &str) -> Option<u64> {
        let free = self.free_block(name)?;
        let key = ("BLOCK_RECORD".to_owned(), free);
        if let Some(there) = self.records.get(&key) {
            return Some(*there);
        }
        let now = self.now;
        let rec = *now.record("BLOCK_RECORD", name)?;
        let block = &now.file.blocks()[now.blocks.get(name)?.at];
        let owner = *self.tables.get("BLOCK_RECORD")?;
        let handle = self.take();
        self.records.insert(key, handle);
        self.map.insert(rec.handle, handle);
        let record = self.write(&rec, handle, owner);
        self.add_record("BLOCK_RECORD", &record);
        let items: Vec<&Item> = block.items.iter().collect();
        self.reserve(&items);
        let begin = self.take();
        let mut text = self.write(&block.begin, begin, handle);
        for item in items {
            let one = self.item(item, handle, None);
            text.extend_from_slice(&one);
        }
        let end = self.take();
        let last = self.write(&block.end, end, handle);
        text.extend_from_slice(&last);
        self.new_blocks.extend_from_slice(&text);
        Some(handle)
    }

    /// Handles for `items`, which may name each other, before they are written.
    pub fn reserve(&mut self, items: &[&Item<'a>]) {
        for item in items {
            let h = self.take();
            self.map.insert(item.head.handle, h);
        }
    }

    /// The dictionary of the new drawing that holds `o` by a name others find it by, and the name.
    fn named(&self, o: &Rec<'_>) -> Option<(u64, String)> {
        let root = self.now.file.root()?;
        for (name, h) in entries(root) {
            if h == o.handle {
                return Some((root.handle, String::from_utf8_lossy(name).into_owned()));
            }
            if h == o.owner
                && let Some(Stands::Object(d)) = self.now.stands(h)
            {
                return entries(d)
                    .into_iter()
                    .find(|(_, x)| *x == o.handle)
                    .map(|(n, _)| (h, String::from_utf8_lossy(n).into_owned()));
            }
        }
        None
    }

    /// An object of the new drawing in the file, with those it holds.
    pub fn object(&mut self, o: &Rec<'a>) -> u64 {
        let Some((dictionary, name)) = self.named(o) else {
            let handle = self.take();
            self.map.insert(o.handle, handle);
            let owner = self.to(o.owner).unwrap_or(0);
            let text = self.write(o, handle, owner);
            self.new_objects.extend_from_slice(&text);
            return handle;
        };
        let owner = self.to(dictionary).unwrap_or(self.root);
        if let Some(there) = self.alike(owner, o) {
            self.map.insert(o.handle, there);
            return there;
        }
        let handle = self.take();
        self.map.insert(o.handle, handle);
        let name = self.free_entry(owner, &name);
        self.more.entry(owner).or_default().push((name, handle));
        if o.kind == "DICTIONARY" {
            // Its entries come as they are asked for.
            let mut text = Vec::new();
            for g in o.groups().take_while(|g| g.code != 3) {
                self.head(&g, handle, owner, &mut text);
            }
            self.new_dictionaries.insert(handle, text);
        } else {
            let text = self.write(o, handle, owner);
            self.new_objects.extend_from_slice(&text);
        }
        handle
    }

    /// An object of the file's dictionary that is `o`: a picture's definition of the same file.
    fn alike(&self, dictionary: u64, o: &Rec<'_>) -> Option<u64> {
        if o.kind != "IMAGEDEF" {
            return None;
        }
        let wanted = String::from_utf8_lossy(o.first(1)?.value).into_owned();
        self.inside(dictionary).into_values().find(|h| {
            self.objects.get(h).is_some_and(|r| {
                r.kind == "IMAGEDEF"
                    && r.first(1)
                        .is_some_and(|g| self.style.read(g.value) == wanted)
            })
        })
    }

    pub fn free_entry(&self, dictionary: u64, name: &str) -> String {
        let mut taken: HashSet<String> = self.inside(dictionary).into_keys().collect();
        for n in self.less.get(&dictionary).into_iter().flatten() {
            taken.remove(n);
        }
        for (n, _) in self.more.get(&dictionary).into_iter().flatten() {
            taken.insert(n.to_uppercase());
        }
        let mut free = name.to_owned();
        let mut k = 2;
        while taken.contains(&free.to_uppercase()) {
            free = format!("{name} ({k})");
            k += 1;
        }
        free
    }

    fn head(&mut self, g: &Group<'_>, handle: u64, owner: u64, out: &mut Vec<u8>) {
        match g.code {
            5 | 105 => self.style.handle(out, g.code, handle),
            330 => self.style.handle(out, 330, owner),
            _ => self.style.group(out, g),
        }
    }

    /// A record of the new drawing as the file writes it, under `handle`.
    pub fn write(&mut self, rec: &Rec<'a>, handle: u64, owner: u64) -> Vec<u8> {
        let mut out = Vec::with_capacity(rec.text.len());
        self.kinds.insert(rec.kind.to_uppercase());
        let own = if rec.kind == "DIMSTYLE" { 105 } else { 5 };
        let (mut head, mut brace, mut reactors) = (true, false, false);
        for g in rec.groups() {
            match g.code {
                102 => {
                    brace = g.text().starts_with('{');
                    if brace {
                        reactors = g.is(102, "{ACAD_REACTORS");
                    }
                    if reactors {
                        reactors = brace;
                        continue;
                    }
                }
                100 => head = false,
                _ => {}
            }
            if reactors {
                continue;
            }
            if head && !brace && (g.code == own || g.code == 330) {
                self.head(&g, handle, owner, &mut out);
            } else if g.code == 0 {
                self.style.group(&mut out, &g);
            } else {
                self.put(rec.kind, &g, &mut out);
            }
        }
        out
    }

    /// A group of the new drawing in the file: its handle and its names the file's, left out when the file has none.
    fn put(&mut self, kind: &str, g: &Group<'_>, out: &mut Vec<u8>) {
        if !self.style.has(kind, g.code) {
            return;
        }
        if g.code == 1001 {
            self.record("APPID", &upper(g.value));
        }
        if points(g.code) {
            if let Some(h) = self.to(g.handle()) {
                self.style.handle(out, g.code, h);
            }
            return;
        }
        // A block's own name, in its record and at its head (2 and 3).
        let own = matches!((kind, g.code), ("BLOCK", 2 | 3) | ("BLOCK_RECORD", 2));
        let table = if own {
            Some("BLOCK_RECORD")
        } else {
            names(kind, g.code)
        };
        if let Some(table) = table {
            let name = upper(g.value);
            if !own && !matches!(name.as_str(), "BYLAYER" | "BYBLOCK" | "") {
                self.record(table, &name);
            }
            if table == "BLOCK_RECORD"
                && let Some(free) = self.anonymous.get(&name).cloned()
            {
                self.style.put(out, g.code, &free);
                return;
            }
        }
        self.style.group(out, g);
    }

    /// What `lot`'s changes ask of the file; the handles its objects have there from now on.
    pub fn plan(
        &mut self,
        lot: &Lot<'_, 'a>,
        joined: &[(u64, u64)],
    ) -> Result<Vec<Work>, NeedsWhole> {
        let at: HashMap<u64, usize> = lot
            .file
            .iter()
            .enumerate()
            .filter(|(_, i)| i.head.handle != 0)
            .map(|(k, i)| (i.head.handle, k))
            .collect();
        let links: HashMap<&str, &[u64]> = lot
            .links
            .iter()
            .map(|(k, h)| (k.as_str(), h.as_slice()))
            .collect();
        let now: HashMap<&str, &Held> = lot.now.iter().map(|h| (h.key.as_str(), h)).collect();
        // The file's records that are one object, or belong together, as one set.
        let mut set: Vec<usize> = (0..lot.file.len()).collect();
        for (a, b) in joined {
            if let (Some(a), Some(b)) = (at.get(a), at.get(b)) {
                join(&mut set, *a, *b);
            }
        }
        let mut firsts: Vec<Option<usize>> = Vec::with_capacity(lot.base.len());
        for h in lot.base {
            let mine: Vec<usize> = links
                .get(h.key.as_str())
                .into_iter()
                .flat_map(|l| l.iter())
                .filter_map(|h| at.get(h).copied())
                .collect();
            for w in mine.windows(2) {
                join(&mut set, w[0], w[1]);
            }
            firsts.push(mine.first().copied());
        }
        // Each set's objects, and whether one of them changed.
        let mut sets: BTreeMap<usize, (Vec<usize>, bool)> = BTreeMap::new();
        for (k, h) in lot.base.iter().enumerate() {
            let same = now.get(h.key.as_str()).is_some_and(|n| {
                self.compare.same_items(
                    &lot.base_items[h.items.clone()],
                    &lot.now_items[n.items.clone()],
                )
            });
            match firsts[k] {
                Some(i) => {
                    let entry = sets.entry(top(&mut set, i)).or_default();
                    entry.0.push(k);
                    entry.1 |= !same;
                }
                None if same => {}
                None => {
                    return Err(NeedsWhole(
                        "değişen bir nesnenin dosyadaki kaydı bulunamadı".to_owned(),
                    ));
                }
            }
        }
        let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
        for i in 0..set.len() {
            members.entry(top(&mut set, i)).or_default().push(i);
        }
        let mut works = Vec::new();
        for (root, (keys, touched)) in &sets {
            let file = &members[root];
            if !touched {
                self.counts.kept += file.len();
                for k in keys {
                    let key = lot.base[*k].key.as_str();
                    let (Some(held), Some(mine)) = (now.get(key), links.get(key)) else {
                        continue;
                    };
                    for (j, item) in lot.now_items[held.items.clone()].iter().enumerate() {
                        if let Some(h) = mine.get(j).or(mine.first()) {
                            self.map.insert(item.head.handle, *h);
                        }
                    }
                }
                continue;
            }
            let there: Vec<usize> = keys
                .iter()
                .filter_map(|k| now.get(lot.base[*k].key.as_str()))
                .flat_map(|h| h.items.clone())
                .collect();
            if let ([k], [f], [n]) = (keys.as_slice(), file.as_slice(), there.as_slice())
                && lot.base[*k].items.len() == 1
            {
                self.map
                    .insert(lot.now_items[*n].head.handle, lot.file[*f].head.handle);
                works.push(Work::Change {
                    file: *f,
                    base: lot.base[*k].items.start,
                    now: *n,
                });
                continue;
            }
            for (j, n) in there.iter().enumerate() {
                let h = match file.get(j) {
                    Some(f) => lot.file[*f].head.handle,
                    None => self.take(),
                };
                self.map.insert(lot.now_items[*n].head.handle, h);
            }
            works.push(Work::Swap {
                file: file.clone(),
                now: there,
            });
        }
        let known: HashSet<&str> = lot.base.iter().map(|h| h.key.as_str()).collect();
        for h in lot.now.iter().filter(|h| !known.contains(h.key.as_str())) {
            if h.items.is_empty() {
                continue;
            }
            self.reserve(&lot.now_items[h.items.clone()]);
            works.push(Work::Add {
                key: h.key.clone(),
                now: h.items.clone().collect(),
            });
        }
        Ok(works)
    }

    /// The records each of `lot`'s objects is in the file from now on.
    pub fn linked(&self, lot: &Lot<'_, 'a>) -> Vec<(String, Vec<u64>)> {
        let old: HashMap<&str, &Vec<u64>> =
            lot.links.iter().map(|(k, h)| (k.as_str(), h)).collect();
        lot.now
            .iter()
            .map(|h| {
                let mut mine: Vec<u64> = lot.now_items[h.items.clone()]
                    .iter()
                    .filter_map(|i| self.map.get(&i.head.handle).copied())
                    .collect();
                mine.dedup();
                // An object the writer leaves out keeps the record it came from.
                if mine.is_empty()
                    || old
                        .get(h.key.as_str())
                        .is_some_and(|o| o[..].starts_with(&mine))
                {
                    let kept = old.get(h.key.as_str()).map(|o| (*o).clone());
                    mine = kept
                        .map(|o| o.into_iter().filter(|h| !self.gone.contains(h)).collect())
                        .unwrap_or(mine);
                }
                (h.key.clone(), mine)
            })
            .collect()
    }

    /// An item of the new drawing as the file writes it; `over` the file's item whose handles it takes.
    pub fn item(&mut self, item: &Item<'a>, owner: u64, over: Option<&Item<'a>>) -> Vec<u8> {
        let handle = self.map.get(&item.head.handle).copied().unwrap_or(0);
        let mut out = self.write(&item.head, handle, owner);
        let mut left: Vec<Rec> = over.map(|o| o.parts.clone()).unwrap_or_default();
        for part in &item.parts {
            let wanted = self.tag(part);
            let there = left
                .iter()
                .position(|r| self.tag(r) == wanted)
                .map(|i| left.remove(i).handle);
            let h = match there {
                Some(h) if h != 0 => h,
                _ => self.take(),
            };
            // An attribute and a vertex are the entity's own.
            let text = self.write(part, h, handle);
            out.extend_from_slice(&text);
        }
        out
    }

    /// What tells an entity's own records apart: an attribute's tag.
    fn tag(&self, r: &Rec<'_>) -> (String, Option<String>) {
        let name = (r.kind == "ATTRIB")
            .then(|| r.first(2).map(|g| self.style.name(g.value)))
            .flatten();
        (r.kind.to_owned(), name)
    }

    pub fn apply(&mut self, lot: &Lot<'_, 'a>, works: Vec<Work>) {
        for work in works {
            match work {
                Work::Change { file, base, now } => {
                    let (f, b, n) = (lot.file[file], lot.base_items[base], lot.now_items[now]);
                    let text = match self.patched(f, b, n) {
                        Some(text) => text,
                        None => self.rewritten(f, b, n, lot.owner),
                    };
                    self.changed.insert(f.head.handle, text);
                    self.counts.changed += 1;
                }
                Work::Swap { file, now } => {
                    let mut text = Vec::new();
                    for (j, n) in now.iter().enumerate() {
                        let over = file.get(j).map(|f| lot.file[*f]);
                        let one = self.item(lot.now_items[*n], lot.owner, over);
                        text.extend_from_slice(&one);
                    }
                    for (j, f) in file.iter().enumerate() {
                        let item = lot.file[*f];
                        self.changed
                            .insert(item.head.handle, std::mem::take(&mut text));
                        if j >= now.len() {
                            self.gone.extend(item.records().map(|r| r.handle));
                        }
                    }
                    if now.is_empty() {
                        self.counts.removed += 1;
                    } else {
                        self.counts.changed += 1;
                    }
                }
                Work::Add { key, now } => {
                    let mut text = Vec::new();
                    for n in now {
                        let one = self.item(lot.now_items[n], lot.owner, None);
                        text.extend_from_slice(&one);
                    }
                    self.new_items
                        .entry(lot.home)
                        .or_default()
                        .push((key, text));
                    self.counts.added += 1;
                }
            }
        }
    }

    /// What changed put into the file's own record; none when the file says it another way.
    fn patched(&mut self, f: &Item<'a>, b: &Item<'a>, n: &Item<'a>) -> Option<Vec<u8>> {
        if b.parts.len() != n.parts.len() {
            return None;
        }
        // Attributes go by their tags, vertices by their places.
        let tagged = f.head.kind == "INSERT";
        if !tagged && f.parts.len() != b.parts.len() {
            return None;
        }
        let moved = reshaped(&Place(self), &b.head, &n.head);
        let mut pairs: Vec<Option<(usize, usize)>> = Vec::with_capacity(f.parts.len());
        for (i, part) in f.parts.iter().enumerate() {
            if !tagged {
                pairs.push(Some((i, i)));
                continue;
            }
            if part.kind != "ATTRIB" {
                pairs.push(None);
                continue;
            }
            let wanted = self.tag(part);
            let find = |list: &[Rec<'_>]| list.iter().position(|r| self.tag(r) == wanted);
            match (find(&b.parts), find(&n.parts)) {
                (Some(k), Some(m)) => pairs.push(Some((k, m))),
                // One KentOS did not read would stay behind when its block moves.
                (None, None) if !moved => pairs.push(None),
                _ => return None,
            }
        }
        let written = b
            .parts
            .iter()
            .filter(|p| !tagged || p.kind == "ATTRIB")
            .count();
        if pairs.iter().flatten().count() != written {
            return None;
        }
        let mut out = patch(&mut Place(self), &f.head, &b.head, &n.head)?;
        for (part, pair) in f.parts.iter().zip(pairs) {
            match pair {
                Some((k, m)) if !self.compare.same(&b.parts[k], &n.parts[m]) => {
                    let text = patch(&mut Place(self), part, &b.parts[k], &n.parts[m])?;
                    out.extend_from_slice(&text);
                }
                _ => out.extend_from_slice(part.text),
            }
        }
        if moved {
            self.stale(&f.head);
        }
        Some(out)
    }

    /// The file's object written anew as KentOS writes it, with what the file ties to it: its extension dictionary, its
    /// reactors, other programs' extended data.
    pub fn rewritten(&mut self, f: &Item<'a>, b: &Item<'a>, n: &Item<'a>, owner: u64) -> Vec<u8> {
        let mut head = self.item(
            &Item {
                head: n.head,
                parts: Vec::new(),
            },
            owner,
            None,
        );
        let whole = self.item(n, owner, Some(f));
        let parts = whole.get(head.len()..).unwrap_or_default().to_vec();
        let own_dictionary = |r: &Rec<'_>| r.groups().any(|g| g.is(102, "{ACAD_XDICTIONARY"));
        let clipped = own_dictionary(&n.head) || own_dictionary(&b.head);
        let ours: HashSet<String> = n
            .head
            .groups()
            .chain(b.head.groups())
            .filter(|g| g.code == 1001)
            .map(|g| g.text().to_uppercase())
            .collect();
        let (mut braces, mut data) = (Vec::new(), Vec::new());
        let (mut open, mut foreign) = (false, false);
        let mut groups = f.head.groups();
        let mut from = groups.at;
        while let Some(g) = groups.next() {
            let piece = &f.head.text[from..groups.at];
            from = groups.at;
            if g.code == 1001 {
                let app = g.text().to_uppercase();
                foreign = !ours.contains(&app)
                    && !matches!(app.as_str(), "ACADANNOTATIVE" | "ACAD" | "KENTOS");
            } else if g.code == 102 {
                let start = g.text().starts_with('{');
                if start {
                    open =
                        g.is(102, "{ACAD_REACTORS") || (g.is(102, "{ACAD_XDICTIONARY") && !clipped);
                }
                if open {
                    braces.extend_from_slice(piece);
                }
                open &= start;
                continue;
            }
            if open {
                braces.extend_from_slice(piece);
            } else if foreign {
                data.extend_from_slice(piece);
            }
        }
        // After its handle.
        let own = if f.head.kind == "DIMSTYLE" { 105 } else { 5 };
        let mut groups = Groups::new(&head);
        let _ = groups.find(|g| g.code == own);
        let at = groups.at;
        head.splice(at..at, braces);
        head.extend_from_slice(&data);
        head.extend_from_slice(&parts);
        if clipped {
            // Its clipping's dictionary is the new one.
            self.gone.extend(extension(&f.head));
        }
        self.stale(&f.head);
        head
    }

    /// A table's record or an object of the file with what changed in it.
    pub fn update(&mut self, f: &Rec<'a>, b: Option<&Rec<'a>>, n: &Rec<'a>) {
        self.map.insert(n.handle, f.handle);
        let text = b
            .and_then(|b| patch(&mut Place(self), f, b, n))
            .unwrap_or_else(|| {
                let alone = |r: &Rec<'a>| Item {
                    head: *r,
                    parts: Vec::new(),
                };
                self.rewritten(&alone(f), &alone(b.unwrap_or(n)), &alone(n), f.owner)
            });
        self.changed.insert(f.handle, text);
        self.counts.changed += 1;
    }

    /// The other scales' places and the field of an object that changed: they say what it was.
    fn stale(&mut self, head: &Rec<'_>) {
        let Some(dictionary) = extension(head) else {
            return;
        };
        for (name, h) in self.inside(dictionary) {
            if name == "ACDBCONTEXTDATAMANAGER" || name == "ACAD_FIELD" {
                self.less.entry(dictionary).or_default().push(name);
                self.gone.insert(h);
            }
        }
    }
}
