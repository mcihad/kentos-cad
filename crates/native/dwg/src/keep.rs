//! A drawing saved into the DWG it was opened from (docs/adr/9510). The merge itself is made on the DWG's DXF text
//! (`kentos_formats::dxf::keep`); here what it changed goes into the decoded DWG, record by record under its handle,
//! and the DWG is written in its own version. What the text does not say of an untouched record stays as it was decoded.
use std::collections::{HashMap, HashSet};
use std::io::Cursor;

use acadrust::entities::EntityType;
use acadrust::objects::{ObjectType, SortEntitiesTable};
use acadrust::tables::{Table, TableEntry};
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, Handle};
use kentos_formats::dxf::keep::parts::{File, Item, Rec};

use crate::{Error, bounded, complete, error, guarded, strict, version};

/// Where the block's draw order stands in its extension dictionary.
const SORT_TABLE: &str = "ACAD_SORTENTS";

/// The DWG `source` with what `now` changed of `was`, both the DXF text of it.
pub fn apply(source: &[u8], was: &[u8], now: &[u8]) -> Result<Vec<u8>, Error> {
    let target = version(source)?;
    guarded(|| {
        let refused = |e: String| error("file_unwritable", format!("DWG verisi okunamadı: {e}"));
        let (old, new) = (
            File::read(was).map_err(refused)?,
            File::read(now).map_err(refused)?,
        );
        let mut read = DwgReader::from_stream(Cursor::new(source))
            .read_with_stats()
            .map_err(|e| refused(e.to_string()))?;
        complete(&read.stats)?;
        let made = DxfReader::from_reader(Cursor::new(now.to_vec()))
            .and_then(DxfReader::read_with_stats)
            .map_err(|e| refused(e.to_string()))?;
        if !made.stats.stream_completed {
            return Err(refused("DXF metni tam okunamadı".to_owned()));
        }
        let mut into = Into {
            inserts: inserts(&read.document),
            doc: &mut read.document,
            made: &made.document,
        };
        into.header(&old, &new);
        into.tables(&old, &new);
        into.entities(&old, &new);
        into.objects(&old, &new)?;
        into.members(&old, &new);
        into.seed();
        let expected = (
            read.document.entities().count(),
            read.document.objects.len(),
            read.document.block_records.len(),
        );
        let bytes = DwgWriter::write_to_vec(&read.document)
            .map_err(|e| error("file_unwritable", format!("DWG yazılamadı: {e}")))?;
        bounded(&bytes)?;
        let check = DwgReader::from_stream(Cursor::new(&bytes))
            .read_with_stats()
            .map_err(|e| {
                error(
                    "file_unwritable",
                    format!("Yazılan DWG yeniden okunamadı: {e}"),
                )
            })?;
        // Records the source had undecodable stay so; the save makes no new ones.
        if check.stats.recovered_errors > read.stats.recovered_errors {
            strict(&check.stats)?;
        }
        let got = (
            check.document.entities().count(),
            check.document.objects.len(),
            check.document.block_records.len(),
        );
        if version(&bytes)? != target
            || !check.stats.stream_completed
            || got.0 < expected.0
            || got.1 < expected.1
            || got.2 != expected.2
        {
            return Err(error(
                "file_unwritable",
                "Yazılan DWG'nin sürümü ya da kayıtları doğrulanamadı; hedef dosya korunuyor.",
            ));
        }
        Ok(bytes)
    })
}

/// The handles of a drawing's inserts.
fn inserts(doc: &CadDocument) -> HashSet<Handle> {
    doc.entities()
        .filter(|e| matches!(e, EntityType::Insert(_)))
        .map(|e| e.common().handle)
        .collect()
}

struct Into<'d> {
    /// The inserts the source had.
    inserts: HashSet<Handle>,
    doc: &'d mut CadDocument,
    /// The merged drawing, decoded from its DXF text.
    made: &'d CadDocument,
}

/// The records of one kind that changed, came and went, by their handles.
#[derive(Default)]
struct Diff {
    changed: Vec<u64>,
    added: Vec<u64>,
    gone: Vec<u64>,
}

fn diff<'a>(
    was: impl Iterator<Item = &'a Rec<'a>>,
    now: impl Iterator<Item = &'a Rec<'a>>,
) -> Diff {
    let old: HashMap<u64, &[u8]> = was.map(|r| (r.handle, r.text)).collect();
    let mut out = Diff::default();
    let mut there = HashSet::new();
    for r in now {
        there.insert(r.handle);
        match old.get(&r.handle) {
            Some(text) if *text == r.text => {}
            Some(_) => out.changed.push(r.handle),
            None => out.added.push(r.handle),
        }
    }
    out.gone = old.into_keys().filter(|h| !there.contains(h)).collect();
    out.gone.sort_unstable();
    out
}

/// A table's records from the merged drawing under their handles.
fn table<T: TableEntry + Clone>(into: &mut Table<T>, from: &Table<T>, diff: &Diff) {
    let name_of = |t: &Table<T>, h: u64| {
        t.iter()
            .find(|e| e.handle().value() == h)
            .map(|e| e.name().to_owned())
    };
    for h in &diff.gone {
        if let Some(name) = name_of(into, *h) {
            into.remove(&name);
        }
    }
    for h in &diff.changed {
        let (Some(old), Some(new)) = (
            name_of(into, *h),
            from.iter().find(|e| e.handle().value() == *h),
        ) else {
            continue;
        };
        if old != new.name() && into.rename(&old, new.name()).is_err() {
            continue;
        }
        if let Some(e) = into.get_mut(new.name()) {
            *e = new.clone();
        }
    }
    for h in &diff.added {
        if let Some(new) = from.iter().find(|e| e.handle().value() == *h) {
            into.add_or_replace(new.clone());
        }
    }
}

/// Every item of a file: the drawing's objects and the blocks'.
fn items<'f, 'a>(file: &'f File<'a>) -> impl Iterator<Item = &'f Item<'a>> {
    file.entities()
        .iter()
        .chain(file.blocks().iter().flat_map(|b| &b.items))
}

/// Whether two records of an object differ in nothing but its layer's name.
fn layer_only(was: &Item<'_>, now: &Item<'_>) -> bool {
    let (mut a, mut b) = (
        was.records().flat_map(Rec::groups),
        now.records().flat_map(Rec::groups),
    );
    loop {
        match (a.next(), b.next()) {
            (None, None) => return true,
            (Some(x), Some(y)) if x.code == y.code && (x.code == 8 || x.value == y.value) => {}
            _ => return false,
        }
    }
}

impl Into<'_> {
    fn header(&mut self, was: &File<'_>, now: &File<'_>) {
        let text = |f: &File<'_>, name: &str| {
            f.header()
                .iter()
                .find(|v| v.name.eq_ignore_ascii_case(name))
                .map(|v| v.text.to_vec())
        };
        let (to, from) = (&mut self.doc.header, &self.made.header);
        for v in now.header() {
            let name = v.name.to_uppercase();
            if text(was, &name).as_deref() == Some(v.text) {
                continue;
            }
            match name.as_str() {
                "$LTSCALE" => to.linetype_scale = from.linetype_scale,
                "$EXTMIN" => to.model_space_extents_min = from.model_space_extents_min,
                "$EXTMAX" => to.model_space_extents_max = from.model_space_extents_max,
                "$LIMMIN" => to.model_space_limits_min = from.model_space_limits_min,
                "$LIMMAX" => to.model_space_limits_max = from.model_space_limits_max,
                "$LUPREC" => to.linear_unit_precision = from.linear_unit_precision,
                "$AUNITS" => to.angular_unit_format = from.angular_unit_format,
                "$PDMODE" => to.point_display_mode = from.point_display_mode,
                "$PDSIZE" => to.point_display_size = from.point_display_size,
                "$INSUNITS" => to.insertion_units = from.insertion_units,
                "$ATTMODE" => to.attribute_visibility = from.attribute_visibility,
                "$XCLIPFRAME" => to.xclip_frame = from.xclip_frame,
                _ => {}
            }
        }
    }

    fn tables(&mut self, was: &File<'_>, now: &File<'_>) {
        let of = |name: &str| {
            let list = |f: &'_ File<'_>| -> Vec<(u64, Vec<u8>)> {
                f.table(name)
                    .map(|t| {
                        t.records
                            .iter()
                            .map(|r| (r.handle, r.text.to_vec()))
                            .collect()
                    })
                    .unwrap_or_default()
            };
            let (a, b) = (list(was), list(now));
            let rec = |(h, t): &(u64, Vec<u8>)| (*h, t.clone());
            let old: HashMap<u64, Vec<u8>> = a.iter().map(rec).collect();
            let there: HashSet<u64> = b.iter().map(|(h, _)| *h).collect();
            Diff {
                changed: b
                    .iter()
                    .filter(|(h, t)| old.get(h).is_some_and(|o| o != t))
                    .map(|(h, _)| *h)
                    .collect(),
                added: b
                    .iter()
                    .filter(|(h, _)| !old.contains_key(h))
                    .map(|(h, _)| *h)
                    .collect(),
                gone: a
                    .iter()
                    .map(|(h, _)| *h)
                    .filter(|h| !there.contains(h))
                    .collect(),
            }
        };
        table(&mut self.doc.app_ids, &self.made.app_ids, &of("APPID"));
        table(
            &mut self.doc.text_styles,
            &self.made.text_styles,
            &of("STYLE"),
        );
        table(
            &mut self.doc.line_types,
            &self.made.line_types,
            &of("LTYPE"),
        );
        table(&mut self.doc.layers, &self.made.layers, &of("LAYER"));
        table(
            &mut self.doc.dim_styles,
            &self.made.dim_styles,
            &of("DIMSTYLE"),
        );
        table(&mut self.doc.views, &self.made.views, &of("VIEW"));
        // A block's own head and record are its table entry; the objects it holds are `members`'.
        let mut blocks = of("BLOCK_RECORD");
        let heads: HashMap<u64, &[u8]> = was
            .blocks()
            .iter()
            .map(|b| (b.begin.owner, b.begin.text))
            .collect();
        for b in now.blocks() {
            let h = b.begin.owner;
            let same = heads.get(&h).is_none_or(|t| *t == b.begin.text);
            if !same && !blocks.changed.contains(&h) {
                blocks.changed.push(h);
            }
        }
        let kept: HashMap<Handle, acadrust::tables::BlockRecord> = self
            .doc
            .block_records
            .iter()
            .map(|b| (b.handle, b.clone()))
            .collect();
        table(
            &mut self.doc.block_records,
            &self.made.block_records,
            &blocks,
        );
        for b in self.doc.block_records.iter_mut() {
            let Some(old) = kept.get(&b.handle) else {
                continue;
            };
            b.entity_handles.clone_from(&old.entity_handles);
            b.insert_handles.clone_from(&old.insert_handles);
            b.block_entity_handle = old.block_entity_handle;
            b.block_end_handle = old.block_end_handle;
        }
        for (h, x) in &self.made.object_xdata {
            let mine = |d: &Diff| d.added.contains(&h.value()) || d.changed.contains(&h.value());
            if ["LAYER", "STYLE", "LTYPE", "DIMSTYLE", "BLOCK_RECORD"]
                .iter()
                .any(|t| mine(&of(t)))
            {
                self.doc.object_xdata.insert(*h, x.clone());
            }
        }
    }

    /// The object `h` as the merged drawing has it, in place of the source's or beside the others.
    fn place(&mut self, h: u64) {
        let h = Handle::new(h);
        let Some(e) = self.made.get_entity_arc(h) else {
            return;
        };
        if self.doc.get_entity(h).is_some() {
            self.doc.replace_entity_arc(h, e);
        } else {
            self.doc.restore_entity_arc(e);
        }
    }

    fn entities(&mut self, was: &File<'_>, now: &File<'_>) {
        let old: HashMap<u64, &Item> = items(was).map(|i| (i.head.handle, i)).collect();
        let mut there = HashSet::new();
        for i in items(now) {
            there.insert(i.head.handle);
            let same = |o: &Item<'_>| {
                o.parts.len() == i.parts.len()
                    && o.records().zip(i.records()).all(|(a, b)| a.text == b.text)
            };
            match old.get(&i.head.handle) {
                Some(o) if same(o) => continue,
                Some(o) if layer_only(o, i) => {
                    if let (Some(from), Some(to)) = (
                        self.made.get_entity(Handle::new(i.head.handle)),
                        self.doc.get_entity_mut(Handle::new(i.head.handle)),
                    ) {
                        to.common_mut().layer.clone_from(&from.common().layer);
                        to.common_mut().layer_handle = None;
                    }
                }
                Some(o) => {
                    let mine: HashSet<u64> = i.records().map(|r| r.handle).collect();
                    for r in o.records().filter(|r| !mine.contains(&r.handle)) {
                        self.doc.remove_entity_arc(Handle::new(r.handle));
                    }
                    for r in i.records() {
                        self.place(r.handle);
                    }
                }
                None => {
                    for r in i.records() {
                        self.place(r.handle);
                    }
                }
            }
        }
        for (_, o) in old.iter().filter(|(h, _)| !there.contains(*h)) {
            for r in o.records() {
                self.doc.remove_entity_arc(Handle::new(r.handle));
            }
        }
        // The blocks' own begin and end records.
        let ends = |f: &File<'_>| -> Vec<(u64, Vec<u8>)> {
            f.blocks()
                .iter()
                .flat_map(|b| [&b.begin, &b.end])
                .map(|r| (r.handle, r.text.to_vec()))
                .collect()
        };
        let (before, after) = (ends(was), ends(now));
        let had: HashMap<u64, &Vec<u8>> = before.iter().map(|(h, t)| (*h, t)).collect();
        let has: HashSet<u64> = after.iter().map(|(h, _)| *h).collect();
        for (h, text) in &after {
            if had.get(h) != Some(&text) {
                self.place(*h);
            }
        }
        for h in had.keys().filter(|h| !has.contains(*h)) {
            self.doc.remove_entity_arc(Handle::new(*h));
        }
    }

    fn objects(&mut self, was: &File<'_>, now: &File<'_>) -> Result<(), Error> {
        let d = diff(was.objects().iter(), now.objects().iter());
        for h in &d.gone {
            self.doc.objects.remove(&Handle::new(*h));
        }
        for h in d.added.iter().chain(&d.changed) {
            let h = Handle::new(*h);
            let Some(new) = self.made.objects.get(&h) else {
                return Err(error(
                    "file_unwritable",
                    format!(
                        "DWG kodeği {:X} nesnesini almadı; dosya yazılmadı.",
                        h.value()
                    ),
                ));
            };
            // A dictionary may hold what its text does not say: its entries change one by one.
            if let ObjectType::Dictionary(new) = new
                && let Some(ObjectType::Dictionary(d)) = self.doc.objects.get_mut(&h)
            {
                let old: HashSet<u64> = was
                    .objects()
                    .iter()
                    .find(|r| r.handle == h.value())
                    .map(|r| {
                        let of = kentos_formats::dxf::keep::parts::entries(r);
                        of.into_iter().map(|(_, h)| h).collect()
                    })
                    .unwrap_or_default();
                let kept: HashSet<&(String, Handle)> = new.entries.iter().collect();
                d.entries
                    .retain(|e| kept.contains(e) || !old.contains(&e.1.value()));
                for e in &new.entries {
                    if !d.entries.contains(e) {
                        d.entries.push(e.clone());
                    }
                }
                continue;
            }
            self.doc.objects.insert(h, new.clone());
        }
        Ok(())
    }

    /// Which objects each block holds, and in what order they are drawn.
    fn members(&mut self, was: &File<'_>, now: &File<'_>) {
        let known: HashSet<u64> = items(was).map(|i| i.head.handle).collect();
        let lists = |f: &File<'_>| -> HashMap<u64, Vec<u64>> {
            let mut out: HashMap<u64, Vec<u64>> = HashMap::new();
            for b in f.blocks() {
                let list = out.entry(b.begin.owner).or_default();
                list.extend(b.items.iter().map(|i| i.head.handle));
            }
            for i in f.entities() {
                out.entry(i.head.owner).or_default().push(i.head.handle);
            }
            out
        };
        let (before, after) = (lists(was), lists(now));
        let mut sorted = Vec::new();
        for b in self.doc.block_records.iter_mut() {
            let h = b.handle.value();
            let new = after.get(&h).map(Vec::as_slice).unwrap_or_default();
            let old = before.get(&h).map(Vec::as_slice).unwrap_or_default();
            if new == old {
                continue;
            }
            // What the text does not carry stays behind the object it came after.
            let mut behind: HashMap<u64, Vec<Handle>> = HashMap::new();
            let mut at = 0;
            let place: HashSet<u64> = new.iter().copied().collect();
            for e in &b.entity_handles {
                if known.contains(&e.value()) {
                    if place.contains(&e.value()) {
                        at = e.value();
                    }
                } else {
                    behind.entry(at).or_default().push(*e);
                }
            }
            let mut list = behind.remove(&0).unwrap_or_default();
            for e in new {
                list.push(Handle::new(*e));
                list.extend(behind.remove(e).unwrap_or_default());
            }
            // The writer keeps the order of a block whose objects are the same ones: a table says the new one.
            let mut common = old.iter().filter(|h| place.contains(h));
            let had: HashSet<u64> = old.iter().copied().collect();
            let moved = !new
                .iter()
                .filter(|h| had.contains(h))
                .all(|h| common.next() == Some(h));
            if moved && new.len() == old.len() {
                sorted.push((b.handle, list.clone()));
            }
            b.entity_handles = list;
        }
        for (block, list) in sorted {
            self.sort(block, &list);
        }
        self.inserts();
    }

    /// The draw order of a block as a sort table in its extension dictionary.
    fn sort(&mut self, block: Handle, list: &[Handle]) {
        let dictionary = self.doc.ensure_extension_dictionary(block);
        let handle = self.doc.allocate_handle();
        let mut t = SortEntitiesTable::for_block(block);
        t.handle = handle;
        t.owner_handle = dictionary;
        let mut places = list.to_vec();
        places.sort_unstable();
        for (e, place) in list.iter().zip(places) {
            t.add_entry(*e, place);
        }
        self.doc
            .objects
            .insert(handle, ObjectType::SortEntitiesTable(t));
        if let Some(ObjectType::Dictionary(d)) = self.doc.objects.get_mut(&dictionary) {
            d.entries
                .retain(|(n, _)| !n.eq_ignore_ascii_case(SORT_TABLE));
            d.entries.push((SORT_TABLE.to_owned(), handle));
        }
    }

    /// The inserts each block's record names: those there are, and those the codec did not decode.
    fn inserts(&mut self) {
        let mut by: HashMap<String, Vec<Handle>> = HashMap::new();
        for e in self.doc.entities() {
            if let EntityType::Insert(i) = e {
                by.entry(i.block_name.to_uppercase())
                    .or_default()
                    .push(e.common().handle);
            }
        }
        for b in self.doc.block_records.iter_mut() {
            let now = by.remove(&b.name.to_uppercase()).unwrap_or_default();
            let there: HashSet<Handle> = now.iter().copied().collect();
            let mut list: Vec<Handle> = Vec::with_capacity(now.len());
            let left = |h: &&Handle| there.contains(h) || !self.inserts.contains(h);
            list.extend(b.insert_handles.iter().filter(left));
            let had: HashSet<Handle> = list.iter().copied().collect();
            list.extend(now.into_iter().filter(|h| !had.contains(h)));
            b.insert_handles = list;
        }
    }

    /// New handles are given after every record's.
    fn seed(&mut self) {
        let last = self
            .doc
            .objects
            .keys()
            .map(|h| h.value())
            .chain(self.doc.entities().map(|e| e.common().handle.value()))
            .chain(self.doc.block_records.iter().map(|b| b.handle.value()))
            .chain(self.doc.layers.iter().map(|l| l.handle.value()))
            .chain([self.made.next_handle().saturating_sub(1)])
            .max()
            .unwrap_or(0);
        while self.doc.next_handle() <= last {
            self.doc.allocate_handle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block names an insert the codec does not decode: a save that changes nothing leaves the name, one that
    /// removes an insert takes that one's out.
    #[test]
    fn an_insert_not_decoded_stays_named_by_its_block() {
        let dxf = std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../../fixtures/exchange/v1/kinds.dxf"),
        )
        .expect("the drawing");
        let mut doc = DxfReader::from_reader(Cursor::new(dxf))
            .and_then(DxfReader::read)
            .expect("read");
        let made = CadDocument::new();
        let names = |doc: &CadDocument| {
            let block = doc.block_records.iter().find(|b| b.name == "PARCA");
            block.expect("the block").insert_handles.clone()
        };
        let inserts = inserts(&doc);
        let of_block: Vec<Handle> = doc
            .entities()
            .filter(|e| matches!(e, EntityType::Insert(i) if i.block_name == "PARCA"))
            .map(|e| e.common().handle)
            .collect();
        assert_eq!(of_block.len(), 2);
        let lost = Handle::new(0xFFF0);
        for b in doc.block_records.iter_mut().filter(|b| b.name == "PARCA") {
            b.insert_handles = vec![of_block[0], lost, of_block[1]];
        }
        let gather = |doc: &mut CadDocument| {
            let inserts = inserts.clone();
            let made = &made;
            Into { inserts, doc, made }.inserts();
        };
        gather(&mut doc);
        assert_eq!(names(&doc), [of_block[0], lost, of_block[1]]);
        doc.remove_entity(of_block[0]);
        gather(&mut doc);
        assert_eq!(names(&doc), [lost, of_block[1]]);
    }
}
