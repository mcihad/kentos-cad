//! A drawing saved as a DWG or DXF (docs/adr/9501): the file's own objects for every CAD program, and the whole
//! KentOS document beside them (`kentos_formats::dxf::own`), so it opens again as it was saved. The window's Kaydet,
//! a script and an agent write through here.
//!
//! What is written is read back before it is a file: its document byte for byte, its drawing by its digest.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kentos_commands::{DwgVersion, ExportReport, codes};
use kentos_domain::Document;
use kentos_domain::file_base::FileBase;
use kentos_formats::dxf::keep::NeedsWhole;
use kentos_formats::dxf::own::{self, Own};
use kentos_formats::dxf::trace::Trace;
use kentos_formats::watch::{Quiet, Watch};
use kentos_native_application::cad_own;

use crate::error::HeadlessError;

/// The kind of CAD file a save writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadFile {
    Dxf,
    Dwg(DwgVersion),
}

impl CadFile {
    /// What a save to `path` writes, by its name; a DWG that is there keeps its version, a new one is DWG 2018's.
    /// None for a name that is no DWG or DXF.
    pub fn of(path: &Path) -> Option<Self> {
        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "dxf" => Some(Self::Dxf),
            "dwg" => {
                use std::io::Read as _;
                let mut head = Vec::new();
                let read = std::fs::File::open(path)
                    .and_then(|f| f.take(4096).read_to_end(&mut head))
                    .is_ok();
                let kept = read.then(|| kentos_dwg::version(&head).ok()).flatten();
                Some(Self::Dwg(kept.unwrap_or(DwgVersion::AC1032)))
            }
            _ => None,
        }
    }

    /// [`CadFile::of`] for `doc`: a drawing that stands on a DWG is written in that DWG's version.
    pub fn for_drawing(doc: &Document, path: &Path) -> Option<Self> {
        let file = Self::of(path)?;
        let own = doc.file_base().filter(|b| b.dwg);
        match own.and_then(|b| kentos_dwg::version(&b.bytes).ok()) {
            Some(version) if file != Self::Dxf => Some(Self::Dwg(version)),
            _ => Some(file),
        }
    }
}

/// A file made in memory and read back.
#[derive(Debug)]
pub struct Made {
    pub bytes: Arc<Vec<u8>>,
    /// What the file's own objects do not carry for other programs; the KentOS document has it all.
    pub report: ExportReport,
    /// What the next save writes into, for a drawing that stands on a file (docs/adr/9510).
    pub base: Option<Arc<FileBase>>,
}

impl Made {
    /// Whether the file was written whole though the one before it held more than the drawing.
    pub fn rewritten(&self) -> bool {
        self.report.notes.iter().any(|n| n.what == REWRITTEN)
    }

    /// Keeps the file this one is about to replace: as `<name>.bak`, which the next save writes over, or, where what
    /// KentOS does not read of it goes, as `<name>.asil.bak`, which no save writes over (docs/adr/9516).
    pub fn keep_backup(&self, path: &Path) -> std::io::Result<()> {
        if !path.exists() {
            return Ok(());
        }
        if !self.rewritten() {
            return keep_as(path, &backup_path(path));
        }
        let there = std::fs::read(path)?;
        for n in 1u32.. {
            let kept = original_path(path, n);
            match std::fs::read(&kept) {
                // A save that failed after its copy was made is tried again.
                Ok(before) if before == there => return Ok(()),
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => return keep_as(path, &kept),
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

pub(crate) fn unwritable(message: impl Into<String>) -> HeadlessError {
    HeadlessError::new(codes::FILE_UNWRITABLE, message)
}

pub(crate) fn stopped() -> HeadlessError {
    HeadlessError::new(codes::CANCELLED, kentos_formats::watch::STOPPED)
}

/// Why a path is no place for a drawing (docs/adr/9502).
pub const NOT_SAVED: &str =
    "KentOS çizimi DWG ya da DXF olarak yazar; .dwg ya da .dxf uzantılı bir dosya verin.";

/// A drawing on no file (a block written out, a package's project) as the bytes of `file`.
pub fn of_snapshot(
    drawing: kentos_commands::DocumentSnapshotV2,
    file: CadFile,
) -> Result<Vec<u8>, HeadlessError> {
    let kept = kentos_kcad::encode_verified(&drawing).map_err(|e| unwritable(e.message))?;
    let doc = Document::from_snapshot_v2(drawing).map_err(unwritable)?;
    let made = make(&doc, kept, file, &mut Quiet)?;
    Ok(Arc::unwrap_or_clone(made.bytes))
}

/// `doc` as a DWG or DXF that keeps `kcad`, its KentOS document's bytes. `watch` hears the thousandths done and stops it.
pub fn make(
    doc: &Document,
    kcad: Vec<u8>,
    file: CadFile,
    watch: &mut dyn Watch,
) -> Result<Made, HeadlessError> {
    make_in(doc, kcad, file, None, watch)
}

/// [`make`] for a file in `folder`, from which the linked pictures' relative paths are found (docs/adr/9503).
pub fn make_in(
    doc: &Document,
    kcad: Vec<u8>,
    file: CadFile,
    folder: Option<&Path>,
    watch: &mut dyn Watch,
) -> Result<Made, HeadlessError> {
    let mut left = None;
    if let Some(base) = doc.file_base() {
        match crate::cad_keep::make(doc, base, &kcad, file, folder, watch)? {
            Ok(made) => return Ok(made),
            // The file cannot be kept: it is written whole, and what goes with it is said.
            Err(NeedsWhole(why)) => {
                left = Some(kentos_commands::ReportItem {
                    severity: Some(kentos_commands::ReportSeverity::Warning),
                    details: Vec::new(),
                    what: REWRITTEN.into(),
                    count: 1,
                    reason: format!(
                        "Dosya baştan yazıldı ({why}); KentOS'un okumadığı nesneler, sözlükler ve ayarlar bu dosyada yok. Önceki dosya yanında .asil.bak olarak duruyor; sonraki kayıtlar ona dokunmaz."
                    ),
                    lines: Vec::new(),
                });
            }
        }
    }
    let (mut input, _) = crate::export::whole_input(doc);
    crate::cad_picture_files::link_from(doc, &mut input, None, folder);
    let mut step = |done: u64| watch.step(done, 1000).then_some(()).ok_or_else(stopped);
    step(50)?;
    let encode = |dxf: Vec<u8>| match file {
        CadFile::Dxf => Ok(dxf),
        CadFile::Dwg(version) => {
            kentos_dwg::encode(&dxf, version).map_err(|e| HeadlessError::new(e.code, e.message))
        }
    };
    // The drawing the file will say it holds is the one read from the file, not the one meant.
    // A DXF is written in the 2007 format, which has no place for a multiline attribute's lines.
    let embeds = matches!(file, CadFile::Dwg(_));
    let (plain, mut report, _) = kentos_formats::dxf::write_saved(&input, None, embeds);
    report.notes.splice(0..0, left);
    if let CadFile::Dwg(version) = file {
        report.notes.extend(crate::export::mask_loss(doc, version));
    }
    let drawn = look(&encode(plain)?, file)?.digest;
    step(450)?;
    let own = Own {
        digest: drawn,
        document: kcad,
        links: None,
    };
    let (whole, ..) = kentos_formats::dxf::write_saved(&input, Some(&own), embeds);
    let bytes = encode(whole)?;
    step(750)?;
    let back = look(&bytes, file)?;
    if back.digest != own.digest || back.own.as_ref() != Some(&own) {
        return Err(unwritable(NOT_THE_SAME));
    }
    step(1000)?;
    Ok(Made {
        bytes: Arc::new(bytes),
        report,
        base: None,
    })
}

/// The report's item of a file written whole though it held more than the drawing: always said with its reason.
pub const REWRITTEN: &str = "Dosyanın öbür verileri";

pub(crate) const NOT_THE_SAME: &str =
    "Yazılan dosya geri okununca çizimle aynı çıkmadı; dosya yazılmadı.";

/// What is read of a file made.
pub(crate) struct Look {
    pub digest: String,
    pub own: Option<Own>,
    /// The records its objects were read from.
    pub trace: Option<Trace>,
}

/// A file's drawing by its digest and the document it keeps, as an open reads them.
pub(crate) fn look(bytes: &[u8], file: CadFile) -> Result<Look, HeadlessError> {
    let options = cad_own::options();
    let kept = |dxf: &[u8]| own::read(dxf).transpose().map_err(unwritable);
    let ((read, trace), own) = match file {
        CadFile::Dxf => (
            kentos_formats::dxf::read_traced(
                bytes,
                &options,
                &mut Quiet,
                kentos_native_application::cad_open::MAX_OPEN_BYTES,
            )
            .map_err(|e| unwritable(e.message))?,
            kept(bytes)?,
        ),
        CadFile::Dwg(_) => {
            let bridge = kentos_dwg::bridge(bytes, &mut Quiet)
                .map_err(|e| HeadlessError::new(e.code, e.message))?;
            (
                kentos_dwg::read_bridge_traced(&bridge, &options, &mut Quiet)
                    .map_err(|e| HeadlessError::new(e.code, e.message))?,
                kept(bridge.dxf())?,
            )
        }
    };
    Ok(Look {
        digest: cad_own::digest(&read),
        own,
        trace,
    })
}

/// Why a drawing is not saved over `source`, the CAD file it was opened from without being its own (docs/adr/9501):
/// another program's, or one KentOS saved that was changed or cut since. None when `path` is another file.
pub fn over_source(path: &Path, source: &Path) -> Option<String> {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    (real(path) == real(source)).then(|| {
        format!(
            "{} bu çizimin açıldığı kaynak dosya; içinde KentOS'un almadığı veriler olabilir, üzerine yazılmadı. Farklı kaydet ile başka bir ad verin.",
            path.display()
        )
    })
}

/// Why `doc` is not saved over the file at `path`: another program's drawing that is not the one `doc` stands on, or
/// is not any more as `doc` read it. What KentOS does not read of it would be lost.
pub fn not_replaced(doc: &Document, path: &Path) -> Option<String> {
    let its_own = || {
        let there = std::fs::read(path).ok()?;
        Some(*doc.file_base()?.bytes == there)
    };
    if !crate::file_commands::foreign_cad(path) || its_own() == Some(true) {
        return None;
    }
    Some(format!(
        "{} başka bir programın çizimi; KentOS'un okumadığı nesneleri kaybolurdu, üzerine yazılmadı. Farklı kaydet ile başka bir ad verin ya da önce o dosyayı açın.",
        path.display()
    ))
}

/// Where the file a save replaces is kept.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// Where another program's file is kept when it is written whole: the `n`th such copy beside `path`.
pub fn original_path(path: &Path, n: u32) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    if n > 1 {
        name.push(format!(".{n}"));
    }
    name.push(".asil.bak");
    PathBuf::from(name)
}

/// Copies the file at `path` to `backup`, whole or not at all.
fn keep_as(path: &Path, backup: &Path) -> std::io::Result<()> {
    let mut half = backup.as_os_str().to_owned();
    half.push(format!(".{}", kentos_domain::Uuid::now_v7()));
    let half = PathBuf::from(half);
    let done = std::fs::copy(path, &half)
        .and_then(|_| std::fs::File::open(&half)?.sync_all())
        .and_then(|()| std::fs::rename(&half, backup));
    if done.is_err() {
        let _ = std::fs::remove_file(&half);
    }
    done
}

/// Runs `write` with the shape files the drawing names written beside `path` first; they go again when it fails. One
/// that cannot be written is left out: the drawing keeps it, so the save goes on. The answer says what went beside the
/// drawing and what did not. The window writes its checked bytes this way.
pub fn with_shapes(
    doc: &Document,
    path: &Path,
    write: impl FnOnce() -> Result<(), String>,
) -> Result<Vec<kentos_commands::ReportItem>, String> {
    let (sources, left) = crate::cad_shape_files::plan_save(doc, path);
    crate::cad_shape_files::commit(&sources, || {
        write().map_err(|m| crate::file_commands::refuse(codes::FILE_UNWRITABLE, m, "path"))
    })
    .map_err(|r| r.message.clone())?;
    let mut notes = crate::cad_shape_files::beside_notes(&sources);
    notes.extend(left);
    Ok(notes)
}

/// A drawing written to its file.
pub struct Written {
    pub bytes: usize,
    /// What other programs will not see.
    pub report: ExportReport,
    /// What the drawing stands on from now on ([`Document::set_file_base`]).
    pub base: Option<Arc<FileBase>>,
}

/// Writes `doc` to `path` as the CAD file its name says, the file there kept as `.bak`.
pub fn write(doc: &Document, path: &Path, file: CadFile) -> Result<Written, HeadlessError> {
    let kcad = crate::files::encoded(doc, path)?;
    let made = make_in(doc, kcad, file, path.parent(), &mut Quiet)?;
    made.keep_backup(path).map_err(|e| {
        unwritable(format!(
            "{} kopyası (.bak) alınamadı: {e}. Dosya olduğu gibi bırakıldı.",
            path.display()
        ))
    })?;
    let left = with_shapes(doc, path, || {
        crate::files::write_bytes_with_overwrite(&made.bytes, path, true)
            .map(|_| ())
            .map_err(|e| e.message)
    })
    .map_err(unwritable)?;
    let mut report = made.report;
    report.notes.extend(left);
    Ok(Written {
        bytes: made.bytes.len(),
        report,
        base: made.base,
    })
}
