//! The file a save writes: the drawing's tables, blocks, objects, sheets, dictionaries and header variables, each what
//! it was unless it changed (`merge`), and nothing left pointing at what is gone.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::merge::{FIXED, Home, Lot, Merge};
use super::parts::{Body, File, Group, Item, Rec, entries, points};
use super::side::{Held, SheetIn, Side, Stands, Written, layout_name, layout_record, names, upper};
use super::text::Style;
use super::{BlockLinks, Counts, Links, NeedsWhole};
use crate::dxf::own::{self, Own};
use crate::dxf::writer::Handles;

/// A file merged, waiting for the KentOS document it keeps.
pub struct Merged {
    before: Vec<u8>,
    seed_at: usize,
    root: Vec<u8>,
    after: Vec<u8>,
    end: Vec<u8>,
    root_handle: u64,
    next: u64,
    style: Style,
    pub links: Links,
    pub counts: Counts,
}

impl Merged {
    /// The file, with the KentOS document `own` in it.
    pub fn file(&self, own: Option<&Own>) -> Vec<u8> {
        let room = own.map_or(0, |o| o.document.len() * 3);
        let mut out = Vec::with_capacity(self.before.len() + self.after.len() + room);
        let mut handles = Handles { next: self.next };
        let written = own.map(|o| own::write_under(o, self.root_handle, &mut handles));
        out.extend_from_slice(&self.before[..self.seed_at]);
        self.style.handle(&mut out, 5, handles.next);
        out.extend_from_slice(&self.before[self.seed_at..]);
        out.extend_from_slice(&self.root);
        if let Some((dictionary, _)) = &written {
            self.style.put(&mut out, 3, own::DICTIONARY);
            self.style.handle(&mut out, 350, *dictionary);
        }
        out.extend_from_slice(&self.after);
        if let Some((_, objects)) = written {
            out.extend(objects.bytes().filter(|b| self.style.crlf || *b != b'\r'));
        }
        out.extend_from_slice(&self.end);
        out
    }
}

/// The file `source` with what changed from `base`, the drawing as it was opened from it, to `now`; `links` the
/// records its objects came from.
pub fn merge(
    source: &[u8],
    links: &Links,
    base: &Written<'_>,
    now: &Written<'_>,
) -> Result<Merged, NeedsWhole> {
    let read = |bytes| File::read(bytes).map_err(NeedsWhole);
    let (file, was, is) = (read(source)?, read(base.dxf)?, read(now.dxf)?);
    let mut renamed = HashMap::new();
    for old in &base.places.names {
        if let Some(new) = now
            .places
            .names
            .iter()
            .find(|n| n.table == old.table && n.id == old.id)
            && new.name != old.name
        {
            renamed.insert((old.table, old.name.to_uppercase()), new.name.clone());
        }
    }
    let (b, n) = (Side::new(&was, base), Side::new(&is, now));
    let mut m = Merge::new(source, &file, &b, &n, renamed, links)?;
    m.tables_changed();
    m.blocks_changed(links)?;
    let order = m.model_changed(links)?;
    m.sheets_changed(links)?;
    m.dictionaries_changed();
    m.groups_changed(links);
    m.links.joined = links
        .joined
        .iter()
        .filter(|(a, b)| !m.gone.contains(a) && !m.gone.contains(b))
        .copied()
        .collect();
    m.finish(order)
}

/// The model's objects in the order they are drawn, when it is not the file's: runs of the file's items and new ones.
type Order = Option<Vec<Vec<Piece>>>;

enum Piece {
    File(u64),
    New(String),
}

/// Keys for a block's objects: those of the drawing now that are the opened one's have its keys.
fn matched<'a>(
    m: &Merge<'a, '_>,
    base: &[&Item<'a>],
    was: &[std::ops::Range<usize>],
    now: &[&Item<'a>],
    is: &[std::ops::Range<usize>],
    prefix: &str,
) -> (Vec<Held>, Vec<Held>) {
    let held = |key: String, items: &std::ops::Range<usize>| Held {
        key,
        items: items.clone(),
    };
    let b: Vec<Held> = was
        .iter()
        .enumerate()
        .map(|(i, r)| held(format!("{prefix}{i}"), r))
        .collect();
    let same = |i: usize, j: usize| {
        m.compare
            .same_items(&base[was[i].clone()], &now[is[j].clone()])
    };
    let mut to: Vec<Option<usize>> = vec![None; is.len()];
    let mut free: BTreeSet<usize> = (0..was.len()).collect();
    for (j, to) in to.iter_mut().enumerate() {
        if free.contains(&j) && same(j, j) {
            *to = Some(j);
            free.remove(&j);
        }
    }
    // The rest by what they say, then in order by their kinds.
    let looks = |items: &[&Item<'_>]| -> Vec<u8> {
        let mut all = Vec::new();
        for r in items.iter().flat_map(|i| i.records()) {
            for g in super::side::content(r) {
                if !points(g.code) && names(r.kind, g.code).is_none() {
                    all.extend_from_slice(g.value);
                    all.push(b'\n');
                }
            }
        }
        all
    };
    let mut by_looks: HashMap<Vec<u8>, Vec<usize>> = HashMap::new();
    for i in free.iter().rev() {
        by_looks
            .entry(looks(&base[was[*i].clone()]))
            .or_default()
            .push(*i);
    }
    for (j, to) in to.iter_mut().enumerate().filter(|(_, t)| t.is_none()) {
        if let Some(list) = by_looks.get_mut(&looks(&now[is[j].clone()]))
            && let Some(k) = list.iter().rposition(|i| same(*i, j))
        {
            let i = list.remove(k);
            *to = Some(i);
            free.remove(&i);
        }
    }
    let kind = |items: &[&Item<'_>]| {
        items.first().map(|i| {
            let tag = (i.head.kind == "ATTDEF")
                .then(|| i.head.first(2).map(|g| upper(g.value)))
                .flatten();
            (i.head.kind.to_owned(), tag)
        })
    };
    for (j, to) in to.iter_mut().enumerate().filter(|(_, t)| t.is_none()) {
        let wanted = kind(&now[is[j].clone()]);
        let found = free
            .iter()
            .copied()
            .find(|i| kind(&base[was[*i].clone()]) == wanted);
        if let Some(i) = found {
            *to = Some(i);
            free.remove(&i);
        }
    }
    let n = is
        .iter()
        .zip(&to)
        .enumerate()
        .map(|(j, (r, to))| {
            let key = to.map_or_else(|| format!("{prefix}n{j}"), |i| format!("{prefix}{i}"));
            held(key, r)
        })
        .collect();
    (b, n)
}

/// Each item after a block's objects: its attribute definitions.
fn attributes(items: usize, parts: &[std::ops::Range<usize>]) -> Vec<std::ops::Range<usize>> {
    (parts.last().map_or(0, |r| r.end)..items)
        .map(|i| i..i + 1)
        .collect()
}

impl<'a, 'b> Merge<'a, 'b> {
    fn tables_changed(&mut self) {
        let (base, now) = (self.base, self.now);
        for table in ["APPID", "STYLE", "LTYPE", "LAYER", "DIMSTYLE", "VIEW"] {
            let records = |s: &Side<'a>| -> Vec<Rec<'a>> {
                s.file
                    .table(table)
                    .map(|t| t.records.clone())
                    .unwrap_or_default()
            };
            let was: HashMap<String, Rec<'a>> = records(base)
                .iter()
                .map(|r| (self.compare.now_name(table, r.name()), *r))
                .collect();
            for n in records(now) {
                let name = upper(n.name());
                let there = self.records.get(&(table.to_owned(), name.clone())).copied();
                let file = there.and_then(|h| {
                    let records = &self.file.table(table)?.records;
                    records.iter().find(|r| r.handle == h).copied()
                });
                let old = was.get(&name);
                match (file, old) {
                    (Some(f), Some(b)) if !self.renamed_alike(b, &n) => {
                        self.update(&f, Some(b), &n);
                    }
                    (Some(f), Some(_)) => {
                        self.map.insert(n.handle, f.handle);
                    }
                    // A record of the name the file had and KentOS did not read: only one the user made is ours.
                    (Some(f), None) => {
                        self.map.insert(n.handle, f.handle);
                        if now_named(now, table, &name) {
                            self.update(&f, None, &n);
                        }
                    }
                    (None, None) => {
                        self.record(table, &name);
                    }
                    // The writer's own, which the file does without: written when something asks for it.
                    (None, Some(_)) => {}
                }
            }
        }
    }

    /// Whether a table's record is what it was, but for its new name.
    fn renamed_alike(&self, base: &Rec<'a>, now: &Rec<'a>) -> bool {
        let (b, n) = (super::side::content(base), super::side::content(now));
        b.len() == n.len()
            && b.iter().zip(&n).all(|(b, n)| {
                (b.code == 2 && n.code == 2) || self.compare.same_group(base.kind, b, n)
            })
    }

    fn file_block(&self, name: &str) -> Option<&'b super::parts::Block<'a>> {
        self.file
            .blocks()
            .iter()
            .find(|b| self.style.name(b.name()) == name)
    }

    fn blocks_changed(&mut self, links: &Links) -> Result<(), NeedsWhole> {
        let (base, now) = (self.base, self.now);
        let mut done: HashSet<String> = HashSet::new();
        let mut kept: HashMap<String, BlockLinks> = HashMap::new();
        for b in base.file.blocks() {
            let old = upper(b.name());
            if old.starts_with('*') {
                continue;
            }
            let new = self.compare.now_name("BLOCK_RECORD", b.name());
            let (Some(f), Some(link)) = (
                self.file_block(&old),
                links.blocks.iter().find(|l| l.name.to_uppercase() == old),
            ) else {
                continue;
            };
            let Some(there) = now.blocks.get(&new) else {
                continue;
            };
            done.insert(new.clone());
            let n = &now.file.blocks()[there.at];
            let Some(was) = base.blocks.get(&old) else {
                continue;
            };
            // Its objects are not the ones read from the file: they cannot be told apart in it.
            if was.parts.len() != link.objects.len() {
                return Err(NeedsWhole(format!(
                    "“{}” bloğunun dosyadaki kayıtları bulunamadı",
                    link.name
                )));
            }
            let (bi, ni): (Vec<&Item>, Vec<&Item>) =
                (b.items.iter().collect(), n.items.iter().collect());
            let (mut bh, mut nh) = matched(self, &bi, &was.parts, &ni, &there.parts, "");
            let count = nh.len();
            let (ba, na) = matched(
                self,
                &bi,
                &attributes(bi.len(), &was.parts),
                &ni,
                &attributes(ni.len(), &there.parts),
                "a",
            );
            bh.extend(ba);
            nh.extend(na);
            let keyed: Vec<(String, Vec<u64>)> = link
                .objects
                .iter()
                .enumerate()
                .map(|(i, h)| (i.to_string(), h.clone()))
                .chain(
                    link.attributes
                        .iter()
                        .enumerate()
                        .map(|(i, h)| (format!("a{i}"), vec![*h])),
                )
                .collect();
            let record = self
                .records
                .get(&("BLOCK_RECORD".to_owned(), new.clone()))
                .copied()
                .unwrap_or(f.begin.owner);
            let lot = Lot {
                home: Home::Block(f.begin.handle),
                owner: record,
                file: f.items.iter().collect(),
                links: &keyed,
                base: &bh,
                base_items: &bi,
                now: &nh,
                now_items: &ni,
            };
            let works = self.plan(&lot, &links.joined)?;
            self.apply(&lot, works);
            let mut linked = self.linked(&lot);
            let attributes = linked.split_off(count);
            kept.insert(
                new.clone(),
                BlockLinks {
                    name: new.clone(),
                    objects: linked.into_iter().map(|(_, h)| h).collect(),
                    attributes: attributes
                        .into_iter()
                        .map(|(_, h)| h.first().copied().unwrap_or(0))
                        .collect(),
                },
            );
            if !self.renamed_alike(&b.begin, &n.begin) && !self.block_head_alike(&b.begin, &n.begin)
            {
                self.update(&f.begin, Some(&b.begin), &n.begin);
            }
            if let (Some(x), Some(y)) = (
                base.record("BLOCK_RECORD", &old),
                now.record("BLOCK_RECORD", &new),
            ) {
                self.map.insert(y.handle, record);
                let there = self
                    .file
                    .table("BLOCK_RECORD")
                    .and_then(|t| t.records.iter().find(|r| r.handle == record))
                    .copied();
                if !self.renamed_alike(x, y)
                    && let Some(f) = there
                {
                    self.update(&f, Some(x), y);
                }
            }
        }
        for n in now.file.blocks() {
            let name = upper(n.name());
            if name.starts_with('*') || done.contains(&name) {
                continue;
            }
            self.record("BLOCK_RECORD", &name);
            let there = &now.blocks[&name];
            let of = |m: &Self, r: &std::ops::Range<usize>| -> Vec<u64> {
                n.items[r.clone()]
                    .iter()
                    .filter_map(|i| m.map.get(&i.head.handle).copied())
                    .collect()
            };
            let objects = there.parts.iter().map(|r| of(self, r)).collect();
            let attributes = attributes(n.items.len(), &there.parts)
                .iter()
                .map(|r| of(self, r).first().copied().unwrap_or(0))
                .collect();
            kept.insert(
                name.clone(),
                BlockLinks {
                    name,
                    objects,
                    attributes,
                },
            );
        }
        self.links.blocks = kept.into_values().collect();
        self.links.blocks.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(())
    }

    /// A block's head but for its name, which stands in it twice.
    fn block_head_alike(&self, base: &Rec<'a>, now: &Rec<'a>) -> bool {
        let (b, n) = (super::side::content(base), super::side::content(now));
        b.len() == n.len()
            && b.iter()
                .zip(&n)
                .all(|(b, n)| b.code == n.code && (matches!(b.code, 2 | 3) || b.value == n.value))
    }

    fn model_changed(&mut self, links: &Links) -> Result<Order, NeedsWhole> {
        let (base, now) = (self.base, self.now);
        let file: Vec<&Item> = self.file.entities().iter().filter(|i| !i.paper()).collect();
        let owner = self
            .records
            .get(&("BLOCK_RECORD".to_owned(), "*MODEL_SPACE".to_owned()))
            .copied()
            .unwrap_or(0);
        if let Some(r) = now.record("BLOCK_RECORD", "*MODEL_SPACE") {
            self.map.insert(r.handle, owner);
        }
        let lot = Lot {
            home: Home::Model,
            owner,
            file,
            links: &links.model,
            base: &base.model,
            base_items: &base.model_items,
            now: &now.model,
            now_items: &now.model_items,
        };
        let works = self.plan(&lot, &links.joined)?;
        self.apply(&lot, works);
        self.links.model = self.linked(&lot);
        let old: HashSet<&str> = base.model.iter().map(|h| h.key.as_str()).collect();
        let kept: HashSet<&str> = now.model.iter().map(|h| h.key.as_str()).collect();
        let was = base
            .model
            .iter()
            .map(|h| h.key.as_str())
            .filter(|k| kept.contains(k));
        let is = now
            .model
            .iter()
            .map(|h| h.key.as_str())
            .filter(|k| old.contains(k));
        let last = now
            .model
            .iter()
            .rposition(|h| old.contains(h.key.as_str()))
            .unwrap_or(0);
        let between = now.model[..last]
            .iter()
            .any(|h| !old.contains(h.key.as_str()));
        if was.eq(is) && !between {
            return Ok(None);
        }
        // Drawn in another order: the file's sort table says the old one, so the objects' own order says it now.
        for o in self.file.objects() {
            let of = o
                .groups()
                .skip_while(|g| g.code != 100)
                .find(|g| g.code == 330);
            if o.kind == "SORTENTSTABLE" && of.is_some_and(|g| g.handle() == owner) {
                self.gone.insert(o.handle);
            }
        }
        let mut first: HashMap<u64, &str> = HashMap::new();
        for (key, handles) in &links.model {
            for h in handles {
                first.entry(*h).or_insert(key.as_str());
            }
        }
        // An object KentOS does not read stays behind the one it came after.
        let mut head = Vec::new();
        let mut runs: HashMap<&str, Vec<Piece>> = HashMap::new();
        let mut at: Option<&str> = None;
        for i in &lot.file {
            if let Some(key) = first.get(&i.head.handle).filter(|k| kept.contains(**k)) {
                at = Some(key);
            }
            let piece = Piece::File(i.head.handle);
            match at {
                Some(key) => runs.entry(key).or_default().push(piece),
                None => head.push(piece),
            }
        }
        let mut order = vec![head];
        for h in &now.model {
            order.push(match runs.remove(h.key.as_str()) {
                Some(run) => run,
                None => vec![Piece::New(h.key.clone())],
            });
        }
        Ok(Some(order))
    }

    fn sheets_changed(&mut self, links: &Links) -> Result<(), NeedsWhole> {
        let (base, now) = (self.base, self.now);
        let layouts: Vec<Rec<'a>> = self
            .file
            .objects()
            .iter()
            .filter(|o| o.kind == "LAYOUT")
            .copied()
            .collect();
        let of_name = |m: &Self, name: &str| {
            layouts
                .iter()
                .find(|l| layout_name(l).is_some_and(|n| m.style.name(n) == name.to_uppercase()))
                .copied()
        };
        for n in &now.sheets {
            let b = base.sheets.iter().find(|b| b.id == n.id);
            let file = of_name(self, b.map_or(n.name.as_str(), |b| b.name.as_str()));
            let linked = links.sheets.iter().find(|(id, _)| *id == n.id);
            let linked = linked.map(|(_, l)| l.as_slice()).unwrap_or_default();
            let Some(f) = file else {
                self.new_sheet(n);
                continue;
            };
            let record = layout_record(&f);
            self.map.insert(n.layout.handle, f.handle);
            self.map.insert(n.record, record);
            let empty = Vec::new();
            let (bh, bi) = b.map_or((&empty, &[][..]), |b| (&b.held, b.items.as_slice()));
            let block = self.file.blocks().iter().find(|x| x.begin.owner == record);
            let Some(block) = block else {
                return Err(NeedsWhole("bir paftanın bloğu dosyada yok".to_owned()));
            };
            let active = self.style.name(block.name()) == "*PAPER_SPACE";
            let items: Vec<&Item> = self
                .file
                .entities()
                .iter()
                .filter(|i| i.paper() && i.head.owner == record)
                .chain(&block.items)
                .collect();
            let lot = Lot {
                home: if active {
                    Home::Paper
                } else {
                    Home::Block(block.begin.handle)
                },
                owner: record,
                file: items,
                links: linked,
                base: bh,
                base_items: bi,
                now: &n.held,
                now_items: &n.items,
            };
            let works = self.plan(&lot, &links.joined)?;
            // Paper measured in inches or pixels is not KentOS's millimetres.
            let inches = f.first(72).is_some_and(|g| g.text() != "1");
            let sized = b.is_none_or(|b| !self.compare.same(&b.layout, &n.layout));
            if inches && (sized || !works.is_empty()) {
                return Err(NeedsWhole(
                    "kâğıdı inç ölçüsünde olan bir pafta değişti".to_owned(),
                ));
            }
            self.apply(&lot, works);
            let of = self.linked(&lot);
            self.links.sheets.push((n.id.clone(), of));
            if sized {
                self.sheet_page(&f, b.map(|b| &b.layout), &n.layout);
            }
        }
        for b in &base.sheets {
            if now.sheets.iter().any(|n| n.id == b.id) {
                continue;
            }
            if let Some(f) = of_name(self, &b.name) {
                self.remove_sheet(&f);
            }
        }
        Ok(())
    }

    fn layouts_dictionary(&self) -> u64 {
        self.inside(self.root)
            .get("ACAD_LAYOUT")
            .copied()
            .unwrap_or(0)
    }

    /// A sheet's name, size and place among the sheets.
    fn sheet_page(&mut self, f: &Rec<'a>, base: Option<&Rec<'a>>, now: &Rec<'a>) {
        let value = |r: &Rec<'a>, own: bool, code: i32| {
            r.groups()
                .skip_while(|g| own && !g.is(100, "AcDbLayout"))
                .find(|g| g.code == code)
                .map(|g| String::from_utf8_lossy(g.value).into_owned())
        };
        let mut new: HashMap<(bool, i32), String> = HashMap::new();
        for (own, code) in [
            (false, 44),
            (false, 45),
            (true, 1),
            (true, 71),
            (true, 11),
            (true, 21),
        ] {
            let is = value(now, own, code);
            if let Some(is) = is
                && base.and_then(|b| value(b, own, code)).as_ref() != Some(&is)
            {
                new.insert((own, code), is);
            }
        }
        if new.is_empty() {
            return;
        }
        let mut out = Vec::new();
        let mut groups = f.groups();
        let (mut own, mut from) = (false, 0);
        while let Some(g) = groups.next() {
            own |= g.is(100, "AcDbLayout");
            match new.remove(&(own, g.code)) {
                Some(v) => self.style.put(&mut out, g.code, &v),
                None => out.extend_from_slice(&f.text[from..groups.at]),
            }
            from = groups.at;
        }
        self.changed.insert(f.handle, out);
        let (old, name) = (
            layout_name(f).map(|n| self.style.name(n)),
            value(now, true, 1),
        );
        if let (Some(old), Some(name)) = (old, name)
            && old != name.to_uppercase()
        {
            let d = self.layouts_dictionary();
            self.less.entry(d).or_default().push(old);
            self.more.entry(d).or_default().push((name, f.handle));
        }
    }

    fn new_sheet(&mut self, n: &'b SheetIn<'a>) {
        let now = self.now;
        let found = now
            .file
            .blocks()
            .iter()
            .find(|b| b.begin.owner == n.record)
            .zip(
                now.file
                    .table("BLOCK_RECORD")
                    .and_then(|t| t.records.iter().find(|r| r.handle == n.record)),
            );
        let (Some((block, rec)), Some(owner)) = (found, self.tables.get("BLOCK_RECORD").copied())
        else {
            return;
        };
        let Some(free) = (0..)
            .map(|k| format!("*Paper_Space{k}"))
            .find(|n| !self.taken.contains(&n.to_uppercase()))
        else {
            return;
        };
        self.taken.insert(free.to_uppercase());
        self.anonymous.insert(upper(block.name()), free);
        let record = self.take();
        self.map.insert(n.record, record);
        let text = self.write(rec, record, owner);
        self.add_record("BLOCK_RECORD", &text);
        self.to(n.layout.handle);
        self.reserve(&n.items);
        let begin = self.take();
        let mut text = self.write(&block.begin, begin, record);
        for item in &n.items {
            let one = self.item(item, record, None);
            text.extend_from_slice(&one);
        }
        let end = self.take();
        let last = self.write(&block.end, end, record);
        text.extend_from_slice(&last);
        self.new_blocks.extend_from_slice(&text);
        let links = n
            .held
            .iter()
            .map(|h| {
                let of = n.items[h.items.clone()]
                    .iter()
                    .filter_map(|i| self.map.get(&i.head.handle).copied())
                    .collect();
                (h.key.clone(), of)
            })
            .collect();
        self.links.sheets.push((n.id.clone(), links));
    }

    fn remove_sheet(&mut self, f: &Rec<'a>) {
        let record = layout_record(f);
        let d = self.layouts_dictionary();
        let name = layout_name(f)
            .map(|n| self.style.name(n))
            .unwrap_or_default();
        self.less.entry(d).or_default().push(name);
        for i in self.file.entities() {
            if i.paper() && i.head.owner == record {
                self.gone.extend(i.records().map(|r| r.handle));
            }
        }
        for b in self
            .file
            .blocks()
            .iter()
            .filter(|b| b.begin.owner == record)
        {
            self.gone
                .extend(b.items.iter().flat_map(Item::records).map(|r| r.handle));
            if self.style.name(b.name()) == "*PAPER_SPACE" {
                // The format always has this one: an empty sheet stays in it.
                let name = self.free_entry(d, "Layout1");
                self.more
                    .entry(d)
                    .or_default()
                    .push((name.clone(), f.handle));
                let mut out = Vec::new();
                let mut groups = f.groups();
                let (mut own, mut from) = (false, 0);
                while let Some(g) = groups.next() {
                    own |= g.is(100, "AcDbLayout");
                    if own && g.code == 1 {
                        self.style.put(&mut out, 1, &name);
                    } else {
                        out.extend_from_slice(&f.text[from..groups.at]);
                    }
                    from = groups.at;
                }
                self.changed.insert(f.handle, out);
            } else {
                self.gone
                    .extend([b.begin.handle, b.end.handle, record, f.handle]);
            }
        }
        self.counts.removed += 1;
    }

    /// What the root dictionary names: a style, the pictures' and masks' switches.
    fn dictionaries_changed(&mut self) {
        let (Some(was), Some(is)) = (self.base.file.root(), self.now.file.root()) else {
            return;
        };
        let object = |s: &Side<'a>, h: u64| match s.stands(h) {
            Some(Stands::Object(o)) => Some(*o),
            _ => None,
        };
        let list = |r: &Rec<'a>| -> BTreeMap<String, u64> {
            entries(r).into_iter().map(|(n, h)| (upper(n), h)).collect()
        };
        let (was, is) = (list(was), list(is));
        let theirs = self.inside(self.root);
        for (name, h) in is {
            if matches!(
                name.as_str(),
                "ACAD_LAYOUT" | "ACAD_GROUP" | "ACAD_IMAGE_DICT" | "KENTOS"
            ) {
                continue;
            }
            let Some(n) = object(self.now, h) else {
                continue;
            };
            let b = was.get(&name).and_then(|h| object(self.base, *h));
            let there = theirs.get(&name).copied();
            if n.kind != "DICTIONARY" {
                self.entry_changed(b, n, there);
                continue;
            }
            let (old, new) = (b.map(|b| list(&b)).unwrap_or_default(), list(&n));
            let inside = there.map(|d| self.inside(d)).unwrap_or_default();
            for (entry, h) in &new {
                if let Some(n) = object(self.now, *h) {
                    let b = old.get(entry).and_then(|h| object(self.base, *h));
                    self.entry_changed(b, n, inside.get(entry).copied());
                }
            }
            for entry in old.keys().filter(|e| !new.contains_key(*e)) {
                if let (Some(d), Some(h)) = (there, inside.get(entry)) {
                    self.less.entry(d).or_default().push(entry.clone());
                    self.gone.insert(*h);
                }
            }
        }
    }

    fn entry_changed(&mut self, b: Option<Rec<'a>>, n: Rec<'a>, there: Option<u64>) {
        let file = there.and_then(|h| self.objects.get(&h).copied());
        match (b, file) {
            (Some(b), _) if self.compare.same(&b, &n) => {}
            (b, Some(f)) if n.handle >= FIXED => self.update(&f, b.as_ref(), &n),
            (None, None) => {
                self.to(n.handle);
            }
            _ => {}
        }
    }
}

/// Whether the drawing itself has a style or a layer of the name, not only the writer.
fn now_named(now: &Side<'_>, table: &str, name: &str) -> bool {
    let fixed = now.record(table, name).is_some_and(|r| r.handle < FIXED);
    !fixed && !(table == "APPID" || (table == "STYLE" && name.starts_with("KENTOS_")))
}

/// What the file's records still name and point at.
#[derive(Default)]
struct Uses {
    handles: HashSet<u64>,
    names: HashSet<(&'static str, String)>,
}

impl<'a, 'b> Merge<'a, 'b> {
    /// The records of a layer, a style or a block the drawing has no more, unless something in the file still uses it.
    fn drop_unused(&mut self) {
        let mut candidates: Vec<(&'static str, String, u64)> = Vec::new();
        for table in ["LAYER", "STYLE", "LTYPE", "DIMSTYLE", "VIEW"] {
            let Some(t) = self.base.file.table(table) else {
                continue;
            };
            for r in t.records.iter().filter(|r| r.handle >= FIXED) {
                let name = self.compare.now_name(table, r.name());
                if self.now.record(table, &name).is_none()
                    && let Some(h) = self.records.get(&(table.to_owned(), name.clone()))
                {
                    candidates.push((table, name, *h));
                }
            }
        }
        for b in self.base.file.blocks() {
            let name = self.compare.now_name("BLOCK_RECORD", b.name());
            if !name.starts_with('*')
                && !self.now.blocks.contains_key(&name)
                && let Some(h) = self.records.get(&("BLOCK_RECORD".to_owned(), name.clone()))
            {
                candidates.push(("BLOCK_RECORD", name, *h));
            }
        }
        // A dimension's or a table's own block goes with it.
        let mut own: HashSet<String> = HashSet::new();
        for i in self.items() {
            let name = |r: &Rec<'_>| {
                r.first(2)
                    .map(|g| self.style.name(g.value))
                    .filter(|n| super::side::anonymous(n.as_bytes()))
            };
            if self.gone.contains(&i.head.handle) || self.changed.contains_key(&i.head.handle) {
                own.extend(name(&i.head));
            }
        }
        for name in own {
            if let Some(h) = self.records.get(&("BLOCK_RECORD".to_owned(), name.clone())) {
                candidates.push(("BLOCK_RECORD", name, *h));
            }
        }
        if candidates.is_empty() {
            return;
        }
        loop {
            let uses = self.uses();
            let before = self.gone.len();
            for (table, name, h) in &candidates {
                if self.gone.contains(h)
                    || uses.handles.contains(h)
                    || uses.names.contains(&(*table, name.clone()))
                {
                    continue;
                }
                self.gone.insert(*h);
                if *table == "BLOCK_RECORD" {
                    for b in self.file.blocks().iter().filter(|b| b.begin.owner == *h) {
                        self.gone.extend([b.begin.handle, b.end.handle]);
                        self.gone
                            .extend(b.items.iter().flat_map(Item::records).map(|r| r.handle));
                    }
                }
            }
            if self.gone.len() == before {
                return;
            }
        }
    }

    fn items(&self) -> impl Iterator<Item = &'b Item<'a>> {
        let file = self.file;
        file.entities()
            .iter()
            .chain(file.blocks().iter().flat_map(|b| &b.items))
    }

    fn uses(&self) -> Uses {
        let mut uses = Uses::default();
        let mut read = |rec: &Rec<'_>| {
            for g in super::side::content(rec) {
                if points(g.code) {
                    // A view window's frozen layers and a dictionary's entries do not keep a record.
                    let list = matches!((rec.kind, g.code), ("VIEWPORT", 331 | 341))
                        || rec.kind == "DICTIONARY";
                    if !list {
                        uses.handles.insert(g.handle());
                    }
                } else if let Some(table) = names(rec.kind, g.code) {
                    let old = self.style.name(g.value);
                    uses.names
                        .insert((table, self.new_name(table, &old).unwrap_or(old)));
                }
            }
        };
        for r in self.file.records() {
            if self.gone.contains(&r.handle) {
                continue;
            }
            match self.changed.get(&r.handle) {
                None => read(r),
                Some(text) => {
                    for r in records_of(text) {
                        read(&r);
                    }
                }
            }
        }
        // What was written new is in the drawing, whose records are all there.
        uses
    }

    /// Everything that hangs on what is gone goes with it.
    fn close_gone(&mut self) {
        loop {
            let more: Vec<u64> = self
                .file
                .objects()
                .iter()
                .filter(|o| !self.gone.contains(&o.handle))
                .filter(|o| {
                    self.gone.contains(&o.owner)
                        || (o.kind == "DIMASSOC"
                            && o.groups()
                                .any(|g| points(g.code) && self.gone.contains(&g.handle())))
                })
                .map(|o| o.handle)
                .collect();
            if more.is_empty() {
                return;
            }
            self.gone.extend(more);
        }
    }

    /// A record of the file as it goes out: as it is, under its new names, without what it names that is gone.
    fn emit(&self, rec: &Rec<'_>, out: &mut Vec<u8>) {
        if let Some(text) = self.changed.get(&rec.handle) {
            out.extend_from_slice(text);
        } else if !self.gone.contains(&rec.handle) {
            self.emit_kept(rec, out);
        }
    }

    fn emit_kept(&self, rec: &Rec<'_>, out: &mut Vec<u8>) {
        let mut groups = rec.groups();
        let mut from = 0;
        let mut brace = false;
        let mut pending: Option<(usize, usize)> = None;
        // Hatch boundaries: where the count of a path's sources stands, and how many there are.
        let mut sources: Option<(usize, i64)> = None;
        let start = out.len();
        let own_name = |code: i32| match rec.kind {
            "BLOCK" if matches!(code, 2 | 3) => Some("BLOCK_RECORD"),
            "LAYER" | "STYLE" | "DIMSTYLE" | "BLOCK_RECORD" if code == 2 => {
                ["LAYER", "STYLE", "DIMSTYLE", "BLOCK_RECORD"]
                    .into_iter()
                    .find(|t| *t == rec.kind)
            }
            _ => names(rec.kind, code),
        };
        let mut skip_pair = false;
        while let Some(g) = groups.next() {
            let piece = &rec.text[from..groups.at];
            from = groups.at;
            if g.code == 102 {
                brace = g.text().starts_with('{');
            }
            if rec.kind == "HATCH" && g.code == 97 {
                sources = Some((out.len(), g.text().parse().unwrap_or(0)));
            }
            // An entry of a dictionary: its name waits for its object.
            if rec.kind.starts_with("DICTIONARY") || rec.kind == "ACDBDICTIONARYWDFLT" {
                if g.code == 3 {
                    pending = Some((out.len(), out.len() + piece.len()));
                } else if matches!(g.code, 350 | 360)
                    && self.gone.contains(&g.handle())
                    && let Some((at, _)) = pending.take()
                {
                    out.truncate(at);
                    continue;
                }
            }
            if std::mem::take(&mut skip_pair) && g.code == 5 {
                continue;
            }
            if points(g.code) && self.gone.contains(&g.handle()) {
                match (rec.kind, g.code) {
                    _ if brace => continue,
                    ("GROUP", 340) => continue,
                    ("VIEWPORT", 331 | 341) => continue,
                    ("SORTENTSTABLE", 331) => {
                        skip_pair = true;
                        continue;
                    }
                    ("HATCH", 330) => {
                        if let Some((at, n)) = &mut sources {
                            *n -= 1;
                            let mut count = Vec::new();
                            self.style.put(&mut count, 97, &n.to_string());
                            let end = Groups97::end(&out[*at..]) + *at;
                            out.splice(*at..end, count);
                        }
                        continue;
                    }
                    _ => {
                        self.style.put(out, g.code, "0");
                        continue;
                    }
                }
            }
            if !self.compare.renamed.is_empty()
                && let Some(table) = own_name(g.code)
                && let Some(new) = self.compare.renamed.get(&(table, self.style.name(g.value)))
            {
                self.style.put(out, g.code, new);
                continue;
            }
            out.extend_from_slice(piece);
        }
        debug_assert!(out.len() >= start);
        self.dictionary_entries(rec.handle, out, start);
    }

    /// The entries `more` and `less` ask of the dictionary written from `start` on.
    fn dictionary_entries(&self, handle: u64, out: &mut Vec<u8>, start: usize) {
        if let Some(less) = self.less.get(&handle) {
            let text = out.split_off(start);
            let rec = Rec {
                kind: "DICTIONARY",
                handle,
                owner: 0,
                text: &text,
            };
            let mut groups = rec.groups();
            let (mut from, mut drop) = (0, false);
            while let Some(g) = groups.next() {
                let piece = &text[from..groups.at];
                from = groups.at;
                if g.code == 3 {
                    drop = less.contains(&self.style.name(g.value));
                    if drop {
                        continue;
                    }
                } else if drop && matches!(g.code, 350 | 360) {
                    drop = false;
                    continue;
                }
                out.extend_from_slice(piece);
            }
        }
        for (name, h) in self.more.get(&handle).into_iter().flatten() {
            self.style.put(out, 3, name);
            self.style.handle(out, 350, *h);
        }
    }

    fn header(&self, out: &mut Vec<u8>) -> usize {
        let value = |s: &Side<'a>, name: &str| {
            s.file
                .header()
                .iter()
                .find(|v| v.name.eq_ignore_ascii_case(name))
                .map(|v| v.text)
        };
        let mut seed = None;
        let write = |out: &mut Vec<u8>, text: &[u8]| {
            for g in super::parts::Groups::new(text) {
                self.style.group(out, &g);
            }
        };
        let mut had: HashSet<String> = HashSet::new();
        for v in self.file.header() {
            let name = v.name.to_uppercase();
            had.insert(name.clone());
            if name == "$HANDSEED" {
                self.style.put(out, 9, "$HANDSEED");
                seed = Some(out.len());
                continue;
            }
            let (b, n) = (value(self.base, &name), value(self.now, &name));
            let code = |t: &[u8]| super::parts::Groups::new(t).nth(1).map(|g| g.code);
            match (b, n) {
                (b, Some(n)) if b != Some(n) && code(n) == code(v.text) && name != "$ACADVER" => {
                    write(out, n);
                }
                _ => out.extend_from_slice(v.text),
            }
        }
        for v in self.now.file.header() {
            let name = v.name.to_uppercase();
            if !had.contains(&name)
                && self.style.version.as_str() >= "AC1021"
                && value(self.base, &name) != Some(v.text)
                && self.now.file.variable("$ACADVER").unwrap_or("") <= self.style.version.as_str()
            {
                write(out, v.text);
            }
        }
        seed.unwrap_or_else(|| {
            self.style.put(out, 9, "$HANDSEED");
            out.len()
        })
    }

    fn finish(mut self, order: Order) -> Result<Merged, NeedsWhole> {
        // KentOS's own data is written again.
        if let Some(h) = self.inside(self.root).get(own::DICTIONARY) {
            self.gone.insert(*h);
        }
        self.drop_unused();
        self.close_gone();
        let style = self.style.clone();
        let mut before = Vec::new();
        let (mut root, mut after, mut end) = (Vec::new(), Vec::new(), Vec::new());
        let mut seed_at = None;
        let mut past = false;
        let mut classes = false;
        let endsec = |out: &mut Vec<u8>| style.put(out, 0, "ENDSEC");
        for s in &self.file.sections {
            let out = if past { &mut end } else { &mut before };
            match &s.body {
                Body::Header(_) => {
                    out.extend_from_slice(s.head);
                    seed_at = Some(self.header(out));
                    endsec(out);
                }
                Body::Classes(list) => {
                    classes = true;
                    out.extend_from_slice(s.head);
                    for r in list {
                        out.extend_from_slice(r.text);
                    }
                    self.classes(list, out);
                    endsec(out);
                }
                Body::Tables(list) => {
                    if !std::mem::replace(&mut classes, true) {
                        style.put(out, 0, "SECTION");
                        style.put(out, 2, "CLASSES");
                        self.classes(&[], out);
                        endsec(out);
                    }
                    out.extend_from_slice(s.head);
                    for t in list {
                        self.table(t, out);
                    }
                    endsec(out);
                }
                Body::Blocks(list) => {
                    out.extend_from_slice(s.head);
                    for b in list {
                        self.emit(&b.begin, out);
                        for i in &b.items {
                            self.emit_item(i, out);
                        }
                        for (_, text) in self
                            .new_items
                            .get(&Home::Block(b.begin.handle))
                            .into_iter()
                            .flatten()
                        {
                            out.extend_from_slice(text);
                        }
                        self.emit(&b.end, out);
                    }
                    out.extend_from_slice(&self.new_blocks);
                    endsec(out);
                }
                Body::Entities(list) => {
                    out.extend_from_slice(s.head);
                    self.entities(list, &order, out);
                    endsec(out);
                }
                Body::Objects(list) => {
                    out.extend_from_slice(s.head);
                    for o in list {
                        if o.handle == self.root {
                            self.emit(o, &mut root);
                        } else {
                            self.emit(o, &mut after);
                        }
                    }
                    for (h, text) in &self.new_dictionaries {
                        let start = after.len();
                        after.extend_from_slice(text);
                        self.dictionary_entries(*h, &mut after, start);
                    }
                    after.extend_from_slice(&self.new_objects);
                    past = true;
                    endsec(&mut end);
                }
                Body::Other => out.extend_from_slice(s.text),
            }
        }
        style.put(&mut end, 0, "EOF");
        let Some(seed_at) = seed_at else {
            return Err(NeedsWhole("dosyanın başlığı yok".to_owned()));
        };
        Ok(Merged {
            before,
            seed_at,
            root,
            after,
            end,
            root_handle: self.root,
            next: self.next,
            style: self.style,
            links: self.links,
            counts: self.counts,
        })
    }

    fn emit_item(&self, item: &Item<'_>, out: &mut Vec<u8>) {
        // An entity written anew has its own records in its text.
        if let Some(text) = self.changed.get(&item.head.handle) {
            out.extend_from_slice(text);
            return;
        }
        for r in item.records() {
            self.emit(r, out);
        }
    }

    fn entities(&self, list: &[Item<'_>], order: &Order, out: &mut Vec<u8>) {
        let new = |home: Home| self.new_items.get(&home).into_iter().flatten();
        match order {
            None => {
                for i in list {
                    self.emit_item(i, out);
                }
                for (_, text) in new(Home::Model) {
                    out.extend_from_slice(text);
                }
            }
            Some(order) => {
                let by: HashMap<u64, &Item> = list.iter().map(|i| (i.head.handle, i)).collect();
                let made: HashMap<&str, &Vec<u8>> =
                    new(Home::Model).map(|(k, t)| (k.as_str(), t)).collect();
                for piece in order.iter().flatten() {
                    match piece {
                        Piece::File(h) => {
                            if let Some(i) = by.get(h) {
                                self.emit_item(i, out);
                            }
                        }
                        Piece::New(key) => {
                            if let Some(text) = made.get(key.as_str()) {
                                out.extend_from_slice(text);
                            }
                        }
                    }
                }
                for i in list.iter().filter(|i| i.paper()) {
                    self.emit_item(i, out);
                }
            }
        }
        for (_, text) in new(Home::Paper) {
            out.extend_from_slice(text);
        }
    }

    fn classes(&self, list: &[Rec<'_>], out: &mut Vec<u8>) {
        let name = |r: &Rec<'_>| r.first(1).map(|g| g.text().to_uppercase());
        let had: HashSet<String> = list.iter().filter_map(name).collect();
        for c in self.now.file.classes() {
            if let Some(n) = name(c)
                && self.kinds.contains(&n)
                && !had.contains(&n)
            {
                for g in c.groups() {
                    // How many there are came with the 2004 format.
                    if g.code != 91 || self.style.version.as_str() >= "AC1018" {
                        self.style.group(out, &g);
                    }
                }
            }
        }
    }

    fn table(&self, t: &super::parts::Table<'_>, out: &mut Vec<u8>) {
        let (added, text) = self
            .new_records
            .get(&t.name.to_uppercase())
            .map_or((0, &[][..]), |(n, t)| (*n, t.as_slice()));
        let gone = t
            .records
            .iter()
            .filter(|r| self.gone.contains(&r.handle))
            .count();
        let count = t.records.len() + added - gone;
        let mut groups = t.head.groups();
        let (mut from, mut said) = (0, false);
        while let Some(g) = groups.next() {
            if g.code == 70 && !std::mem::replace(&mut said, true) && added + gone > 0 {
                self.style.put(out, 70, &count.to_string());
            } else {
                out.extend_from_slice(&t.head.text[from..groups.at]);
            }
            from = groups.at;
        }
        for r in &t.records {
            self.emit(r, out);
        }
        out.extend_from_slice(text);
        out.extend_from_slice(t.end);
    }
}

/// Where the first group of a piece of text ends.
struct Groups97;

impl Groups97 {
    fn end(text: &[u8]) -> usize {
        let mut g = super::parts::Groups::new(text);
        g.next();
        g.at
    }
}

/// The records of a text written here.
fn records_of(text: &[u8]) -> Vec<Rec<'_>> {
    let mut out = Vec::new();
    let mut groups = super::parts::Groups::new(text);
    let mut open: Option<(&str, usize)> = None;
    loop {
        let at = groups.at;
        let g: Option<Group> = groups.next();
        if g.is_none_or(|g| g.code == 0)
            && let Some((kind, from)) = open.take()
        {
            out.push(Rec {
                kind,
                handle: 0,
                owner: 0,
                text: &text[from..at],
            });
        }
        match g {
            Some(g) if g.code == 0 => open = Some((g.text(), at)),
            Some(_) => {}
            None => return out,
        }
    }
}
