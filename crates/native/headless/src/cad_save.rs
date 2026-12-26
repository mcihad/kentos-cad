//! A drawing saved as a DWG or DXF (docs/adr/9501): the file's own objects for every CAD program, and the whole
//! KentOS document beside them (`kentos_formats::dxf::own`), so it opens again as it was saved. The window's Kaydet,
//! a script and an agent write through here.
//!
//! What is written is read back before it is a file: its document byte for byte, its drawing by its digest.
use std::path::{Path, PathBuf};

use kentos_commands::{DwgVersion, ExportReport, codes};
use kentos_domain::Document;
use kentos_formats::dxf::own::{self, Own};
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
}

/// A file made in memory and read back.
#[derive(Debug)]
pub struct Made {
    pub bytes: Vec<u8>,
    /// What the file's own objects do not carry for other programs; the KentOS document has it all.
    pub report: ExportReport,
}

fn unwritable(message: impl Into<String>) -> HeadlessError {
    HeadlessError::new(codes::FILE_UNWRITABLE, message)
}

fn stopped() -> HeadlessError {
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
    Ok(make(&doc, kept, file, &mut Quiet)?.bytes)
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
    let grouped = crate::export::by_layer(doc, doc.entities());
    let mut input = crate::export::dxf_input(doc, &grouped);
    crate::cad_picture_files::link_from(doc, &mut input, folder);
    // A saved drawing keeps the layers nothing is on yet.
    input.layers = crate::export::every_layer(doc);
    // What DXF cannot say of a polyline is said in the report; the KentOS document keeps it.
    input.allow_polyline_loss = true;
    let mut step = |done: u64| watch.step(done, 1000).then_some(()).ok_or_else(stopped);
    step(50)?;
    let encode = |dxf: Vec<u8>| match file {
        CadFile::Dxf => Ok(dxf),
        CadFile::Dwg(version) => {
            kentos_dwg::encode(&dxf, version).map_err(|e| HeadlessError::new(e.code, e.message))
        }
    };
    // The drawing the file will say it holds is the one read from the file, not the one meant.
    let (plain, mut report) = kentos_formats::dxf::write_with(&input, None);
    if let CadFile::Dwg(version) = file {
        report.notes.extend(crate::export::mask_loss(doc, version));
    }
    let drawn = look(&encode(plain)?, file)?.0;
    step(450)?;
    let own = Own {
        digest: drawn,
        document: kcad,
    };
    let (whole, _) = kentos_formats::dxf::write_with(&input, Some(&own));
    let bytes = encode(whole)?;
    step(750)?;
    let (digest, back) = look(&bytes, file)?;
    if digest != own.digest || back.as_ref() != Some(&own) {
        return Err(unwritable(
            "Yazılan dosya geri okununca çizimle aynı çıkmadı; dosya yazılmadı.",
        ));
    }
    step(1000)?;
    Ok(Made { bytes, report })
}

/// A file's drawing by its digest and the document it keeps, as an open reads them.
fn look(bytes: &[u8], file: CadFile) -> Result<(String, Option<Own>), HeadlessError> {
    let options = cad_own::options();
    let kept = |dxf: &[u8]| own::read(dxf).transpose().map_err(unwritable);
    let (read, own) = match file {
        CadFile::Dxf => (
            kentos_formats::dxf::read_checked_watched_within(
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
                kentos_dwg::read_bridge(&bridge, &options, &mut Quiet)
                    .map_err(|e| HeadlessError::new(e.code, e.message))?,
                kept(bridge.dxf())?,
            )
        }
    };
    Ok((cad_own::digest(&read), own))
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

/// Where the file a save replaces is kept.
pub fn backup_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".bak");
    PathBuf::from(name)
}

/// Keeps the file a save is about to replace as `<name>.bak`, whole or not at all; nothing when there is none.
pub fn keep_backup(path: &Path) -> std::io::Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let backup = backup_path(path);
    let mut half = backup.as_os_str().to_owned();
    half.push(format!(".{}", kentos_domain::Uuid::now_v7()));
    let half = PathBuf::from(half);
    let done = std::fs::copy(path, &half)
        .and_then(|_| std::fs::File::open(&half)?.sync_all())
        .and_then(|()| std::fs::rename(&half, &backup));
    if done.is_err() {
        let _ = std::fs::remove_file(&half);
    }
    done
}

/// Runs `write` with the shape files the drawing names written beside `path` first; they go again when it fails. One
/// that cannot be written is left out and said in the answer: the drawing keeps it, so the save goes on. The window
/// writes its checked bytes this way.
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
    Ok(left)
}

/// Writes `doc` to `path` as the CAD file its name says, the file there kept as `.bak`. The bytes written and what
/// other programs will not see.
pub fn write(
    doc: &Document,
    path: &Path,
    file: CadFile,
) -> Result<(usize, ExportReport), HeadlessError> {
    let kcad = crate::files::encoded(doc, path)?;
    let made = make_in(doc, kcad, file, path.parent(), &mut Quiet)?;
    keep_backup(path).map_err(|e| {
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
    Ok((made.bytes.len(), report))
}
