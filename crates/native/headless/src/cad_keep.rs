//! A drawing saved into the file it stands on (docs/adr/9510): the drawing as the file held it and the drawing now are
//! written by the same writer, what differs between them goes into the file, and the rest of the file stays: objects,
//! dictionaries, settings and records KentOS does not read, handles and the format's version among them.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use kentos_commands::{DxfWriteInput, ExportReport};
use kentos_domain::Document;
use kentos_domain::file_base::FileBase;
use kentos_formats::dxf::Places;
use kentos_formats::dxf::keep::{self, Links, NeedsWhole, Sheet, Written};
use kentos_formats::dxf::own::Own;
use kentos_formats::dxf::trace::Trace;
use kentos_formats::watch::{Quiet, Watch};
use kentos_native_application::cad_layouts::SheetItems;

use crate::cad_save::{CadFile, Look, Made, NOT_THE_SAME, look, stopped, unwritable};
use crate::error::HeadlessError;

/// A drawing in the writer's own DXF.
struct Drawn {
    dxf: Vec<u8>,
    places: Places,
    report: ExportReport,
    model: HashMap<u32, String>,
    sheets: Vec<Sheet>,
}

impl Drawn {
    /// `embeds`: the file is of the 2018 format on, where a multiline attribute has its lines in its record.
    fn of(doc: &Document, unit: &Document, folder: Option<&Path>, embeds: bool) -> Drawn {
        let (mut input, items) = crate::export::whole_input(doc);
        crate::cad_picture_files::link_from(doc, &mut input, None, folder);
        // The file is in the unit it was in, whatever the project counts in now.
        let settings = unit.settings();
        input.unit = (!settings.has_system()).then(|| settings.unit());
        let sheets = sheets(&input, items);
        let (dxf, report, places) = kentos_formats::dxf::write_saved(&input, None, embeds);
        let model = doc
            .entities()
            .filter_map(|e| {
                let id = e.base().id;
                Some((id, doc.uid(kentos_domain::Slot(id))?.to_string()))
            })
            .collect();
        Drawn {
            dxf,
            places,
            report,
            model,
            sheets,
        }
    }

    fn written(&self) -> Written<'_> {
        Written {
            dxf: &self.dxf,
            places: &self.places,
            model: self.model.clone(),
            sheets: self.sheets.clone(),
        }
    }
}

fn sheets(input: &DxfWriteInput, items: Vec<SheetItems>) -> Vec<Sheet> {
    items
        .into_iter()
        .zip(&input.layouts)
        .map(|(s, layout)| Sheet {
            id: s.id,
            name: layout.name.clone(),
            objects: s.objects,
            views: s.views,
        })
        .collect()
}

/// The blocks' links under the names the writer gave them (`to_file`), or back under the drawing's own.
fn block_names(links: &mut Links, doc: &Document, places: &Places, to_file: bool) {
    let written: HashMap<&str, &str> = places
        .names
        .iter()
        .filter(|n| n.table == "BLOCK_RECORD")
        .map(|n| (n.id.as_str(), n.name.as_str()))
        .collect();
    let names: HashMap<String, String> = doc
        .blocks()
        .iter()
        .filter_map(|b| {
            let own = b.name.clone();
            let file = (*written.get(b.id.to_text().as_str())?).to_owned();
            Some(if to_file {
                (own.to_uppercase(), file)
            } else {
                (file.to_uppercase(), own)
            })
        })
        .collect();
    for b in &mut links.blocks {
        if let Some(name) = names.get(&b.name.to_uppercase()) {
            b.name.clone_from(name);
        }
    }
}

/// Whether every object of the drawing with records of its own in the file is read from it again.
fn whole(links: &Links, trace: Option<&Trace>) -> bool {
    let Some(trace) = trace else {
        return false;
    };
    let read: HashSet<u64> = trace
        .model
        .iter()
        .copied()
        .chain(trace.joined.iter().flat_map(|(a, b)| [*a, *b]))
        .collect();
    links
        .model
        .iter()
        .filter(|(_, records)| !records.is_empty())
        .all(|(_, records)| records.iter().any(|h| read.contains(h)))
}

/// `doc` in the file it stands on, or why the file has to be written whole.
pub(crate) fn make(
    doc: &Document,
    base: &FileBase,
    kcad: &[u8],
    file: CadFile,
    folder: Option<&Path>,
    watch: &mut dyn Watch,
) -> Result<Result<Made, NeedsWhole>, HeadlessError> {
    let mut step = |done: u64| watch.step(done, 1000).then_some(()).ok_or_else(stopped);
    let refused = |e: kentos_dwg::Error| HeadlessError::new(e.code, e.message);
    let bridge = match base.dwg {
        true => Some(kentos_dwg::bridge(&base.bytes, &mut Quiet).map_err(refused)?),
        false => None,
    };
    let source: &[u8] = bridge.as_ref().map_or(&base.bytes[..], |b| b.dxf());
    if let Err(why) = keep::check(source) {
        return Ok(Err(why));
    }
    step(100)?;
    let embeds = keep::version(source).as_deref() >= Some("AC1032");
    let was = Drawn::of(
        &base.document,
        &base.document,
        base.folder.as_deref(),
        embeds,
    );
    let now = Drawn::of(doc, &base.document, folder, embeds);
    let mut links = base.links.clone();
    block_names(&mut links, &base.document, &was.places, true);
    let merged = match keep::merge(source, &links, &was.written(), &now.written()) {
        Ok(merged) => merged,
        Err(why) => return Ok(Err(why)),
    };
    step(300)?;
    let encode = |dxf: Vec<u8>| match (file, base.dwg) {
        (CadFile::Dxf, _) => Ok(dxf),
        // The DWG itself, its own version: what the DXF text does not say of it stays.
        (CadFile::Dwg(version), true)
            if kentos_dwg::version(&base.bytes).is_ok_and(|v| v == version) =>
        {
            kentos_dwg::keep::apply(&base.bytes, source, &dxf).map_err(refused)
        }
        (CadFile::Dwg(version), _) => kentos_dwg::encode(&dxf, version).map_err(refused),
    };
    let plain = look(&encode(merged.file(None))?, file)?;
    if !whole(&merged.links, plain.trace.as_ref()) {
        return Ok(Err(NeedsWhole(
            "dosyaya yazılan nesneler geri okununca eksik çıktı".to_owned(),
        )));
    }
    step(600)?;
    let mut links = merged.links.clone();
    block_names(&mut links, doc, &now.places, false);
    let own = Own {
        digest: plain.digest,
        document: kcad.to_vec(),
        links: Some(links.pack(&doc.uid_texts())),
    };
    let bytes = encode(merged.file(Some(&own)))?;
    step(800)?;
    let Look {
        digest, own: back, ..
    } = look(&bytes, file)?;
    if digest != own.digest || back.as_ref() != Some(&own) {
        return Err(unwritable(NOT_THE_SAME));
    }
    step(1000)?;
    let mut report = now.report;
    if let CadFile::Dwg(version) = file {
        report.notes.extend(crate::export::mask_loss(doc, version));
    }
    let bytes = Arc::new(bytes);
    let dwg = matches!(file, CadFile::Dwg(_));
    let folder = folder.map(Path::to_path_buf);
    Ok(Ok(Made {
        base: Some(FileBase::new(bytes.clone(), dwg, folder, doc, links)),
        bytes,
        report,
    }))
}
