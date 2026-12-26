//! The commands that write files (docs/adr/0253 §10): the exports (DXF, DWG, PDF, a block, a table), the project's
//! package, the sheets' publication and the file checks, in every command's shape (`validate`, `plan`, `execute`). They
//! write no document: no undo step, and undo takes no file
//! back. `plan` makes the file's bytes and says what they would be, writing
//! nothing; `execute` writes them whole or not at all (`files::write_bytes`:
//! a temporary file beside the target, made durable, read back, renamed).
//! A write leaves a journal row with the file it wrote (its path, bytes and
//! SHA-256), and a request id is remembered as any command's.

use std::path::{Path, PathBuf};

use kentos_commands::encoding::sha256_hex;
use kentos_commands::{
    BlockFileExported, CallAnswer, CallEnvelope, CallOp, CallRecord, CommandError, CommandResult,
    CommandWarning, DxfExported, ExportBlock, ExportDxf, ExportPdf, FILE_COMMANDS,
    FILE_EXPORT_BLOCK, FILE_EXPORT_BLOCK_VERSION, FILE_EXPORT_DXF, FILE_EXPORT_DXF_VERSION,
    FILE_EXPORT_PDF, FILE_EXPORT_PDF_VERSION, FILE_PACKAGE, FILE_PACKAGE_VERSION, FileEffect,
    LayerNodeType, PackageProject, PdfExported, ReplayOutcome, ReplayStep, codes,
};
use kentos_domain::Document;
use kentos_native_application::call::{self, CallState};
use serde_json::Value;

use crate::files;

mod runs;
use runs::run_typed;
pub(crate) use runs::{refused_result, run_typed_with_progress};

/// Whether `command` is one of these.
pub fn is_file_command(command: &str) -> bool {
    FILE_COMMANDS.iter().any(|(c, _)| *c == command)
}

/// Why a file command writes nothing: its input or the file refused
/// (`failed`). Boxed: a call is refused at most once.
pub type Refused = Box<CommandError>;

pub(crate) fn refuse(code: &str, message: impl Into<String>, path: &str) -> Refused {
    Box::new(CommandError {
        code: code.to_owned(),
        message: message.into(),
        path: Some(path.to_owned()),
        ..CommandError::default()
    })
}

/// The file's path: absolute, not a folder, in a folder that is there;
/// a file there only with `overwrite`. Whether one is there.
pub(crate) fn target(path: &str, overwrite: bool) -> Result<(PathBuf, bool), Refused> {
    let p = Path::new(path);
    if path.trim().is_empty() || !p.is_absolute() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{path}” mutlak bir dosya yolu değil; dosyanın tam yolunu verin (/klasör/ad.dxf)."
            ),
            "path",
        ));
    }
    if p.is_dir() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!("{path} bir klasör; yazılacak dosyanın adını da verin."),
            "path",
        ));
    }
    if !p.parent().is_some_and(Path::is_dir) {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!("{path} dosyasının klasörü yok; önce klasörü açın ya da başka bir yol verin."),
            "path",
        ));
    }
    let exists = p.exists();
    if exists && !overwrite {
        return Err(refuse(
            codes::FILE_EXISTS,
            format!("{path} var; üzerine yazmak için overwrite: true verin."),
            "path",
        ));
    }
    // A file marked read only is not replaced: the write goes through a finished copy renamed over it,
    // which the folder would allow.
    if exists && std::fs::metadata(p).is_ok_and(|m| m.permissions().readonly()) {
        return Err(refuse(
            codes::FILE_UNWRITABLE,
            format!(
                "{path} salt okunur; üzerine yazılmadı. Dosyanın yazma iznini açın ya da başka bir ad verin."
            ),
            "path",
        ));
    }
    Ok((p.to_path_buf(), exists))
}

/// Whether the file at `path` is a CAD drawing KentOS did not write (docs/adr/1061 §5): a DXF (its text opens with
/// a SECTION) whose APPID table does not register KENTOS, or a DWG (its AC10xx signature) the codec does not read
/// back with KENTOS registered. Anything else (no file, another kind of file) is not.
pub fn foreign_cad(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    if bytes.starts_with(b"AC10") || bytes.starts_with(b"AC1.") {
        // A DWG: KentOS's own when the codec reads it back with KENTOS registered; else (another author, or one
        // the codec cannot read) foreign.
        return !kentos_dwg::written_by_kentos(&bytes);
    }
    let head = &bytes[..bytes.len().min(4096)];
    let text = String::from_utf8_lossy(head);
    let dxf = text
        .trim_start_matches('\u{feff}')
        .trim_start()
        .starts_with('0')
        && text.lines().take(4).any(|l| l.trim() == "SECTION");
    if !dxf {
        return false;
    }
    // KentOS registers its application in APPID: a record whose name (group 2) is KENTOS.
    let all = String::from_utf8_lossy(&bytes);
    let mut lines = all.lines().map(str::trim);
    let mut kentos = false;
    while let Some(code) = lines.next() {
        let Some(value) = lines.next() else { break };
        if code == "2" && value == kentos_formats::dxf::xdata::APP {
            kentos = true;
            break;
        }
    }
    !kentos
}

/// The refusal of an export over a CAD drawing KentOS did not write, unless `replace` says so (docs/adr/1061 §5).
fn guard_source(path: &Path, exists: bool, replace: bool) -> Result<(), Refused> {
    if exists && !replace && foreign_cad(path) {
        return Err(refuse(
            codes::SOURCE_OVERWRITE,
            format!(
                "{} KentOS'un yazmadığı bir CAD çizimi (açtığınız kaynak olabilir); üzerine dışa aktarmak onu geri dönüşsüz değiştirir. Başka bir ad verin ya da bilerek değiştirmek için replaceSource: true verin.",
                path.display()
            ),
            "replaceSource",
        ));
    }
    Ok(())
}

/// The DXF's bytes and what they hold, or the refusal.
fn dxf(
    doc: &Document,
    input: &ExportDxf,
) -> Result<(PathBuf, bool, Vec<u8>, DxfExported), Refused> {
    dxf_selected(doc, input, None)
}

fn dxf_selected(
    doc: &Document,
    input: &ExportDxf,
    uids: Option<&[String]>,
) -> Result<(PathBuf, bool, Vec<u8>, DxfExported), Refused> {
    let (path, exists) = target(&input.path, input.overwrite)?;
    guard_source(&path, exists, input.replace_source)?;
    let mut objects: Vec<&kentos_commands::Entity> = match &input.layers {
        None => doc.entities().collect(),
        Some(ids) => {
            let mut chosen = Vec::new();
            for (i, id) in ids.iter().enumerate() {
                let Some(node) = doc.layers().get(id) else {
                    return Err(refuse(
                        codes::LAYER_NOT_FOUND,
                        format!(
                            "“{id}” kimlikli katman çizimde yok. Var olan bir katmanın kimliğini verin."
                        ),
                        &format!("layers[{i}]"),
                    ));
                };
                // A group gives its layers.
                let leaves: Vec<String> = match node.kind {
                    LayerNodeType::Layer => vec![id.clone()],
                    LayerNodeType::Group => doc
                        .layers()
                        .leaves_of(id)
                        .iter()
                        .map(|n| n.id.clone())
                        .collect(),
                };
                for leaf in leaves {
                    chosen.extend(doc.by_layer(&leaf));
                }
            }
            chosen
        }
    };
    if let Some(uids) = uids {
        let mut chosen = std::collections::HashSet::new();
        for (i, text) in uids.iter().enumerate() {
            let uid = kentos_domain::Uuid::parse_str(text).map_err(|_| {
                refuse(
                    codes::INVALID_UID,
                    "Nesne kimliği geçerli bir UUID değil.",
                    &format!("uids[{i}]"),
                )
            })?;
            let slot = doc.slot_of(uid).ok_or_else(|| {
                refuse(
                    codes::ENTITY_NOT_FOUND,
                    "Nesne çizimde yok.",
                    &format!("uids[{i}]"),
                )
            })?;
            chosen.insert(slot.0);
        }
        objects.retain(|e| chosen.contains(&e.base().id));
    }
    let mut seen = std::collections::HashSet::new();
    objects.retain(|e| seen.insert(e.base().id));
    let grouped = crate::export::by_layer(doc, objects);
    let mut dxf_input = crate::export::dxf_input(doc, &grouped);
    let own_folder = doc.file_base().and_then(|b| b.folder.as_deref());
    crate::cad_picture_files::link_from(doc, &mut dxf_input, own_folder, path.parent());
    let paper_only = input.layers.is_none()
        && uids.is_none()
        && dxf_input
            .layouts
            .iter()
            .any(|p| !p.entities.is_empty() || !p.viewports.is_empty());
    if grouped.is_empty() && !paper_only {
        return Err(refuse(
            codes::NOTHING_TO_EXPORT,
            "Seçilen katmanlarda nesne yok: DXF'e yazılacak bir şey yok.",
            if input.layers.is_some() {
                "layers"
            } else {
                "path"
            },
        ));
    }
    dxf_input.allow_polyline_loss = input.allow_polyline_loss;
    dxf_input.annotations = input.annotations.unwrap_or_default();
    let layers = u32::try_from(dxf_input.layers.len()).unwrap_or(u32::MAX);
    let (bytes, report) = kentos_formats::dxf::write_checked(&dxf_input)
        .map_err(|e| refuse(e.code, e.message, "allowPolylineLoss"))?;
    let sources = crate::cad_shape_files::plan(doc, &path, &|file| {
        dxf_input.pictures.values().any(|p| p.path == file)
    })?;
    let mut export_report = serde_json::to_value(&report).unwrap_or(Value::Null);
    for (key, pictures) in [("shapeResources", false), ("pictureFiles", true)] {
        let files = crate::cad_shape_files::report(&sources, pictures);
        if !files.is_empty() {
            export_report[key] = files.into();
        }
    }
    let output = DxfExported {
        path: path.display().to_string(),
        bytes: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        objects: report.counts.values().sum::<u32>(),
        layers,
        replaced: exists,
        report: export_report,
    };
    Ok((path, exists, bytes, output))
}

/// The same CAD export in a selected DWG binary format, verified before the atomic write.
fn dwg(
    doc: &Document,
    input: &kentos_commands::ExportDwg,
) -> Result<(PathBuf, bool, Vec<u8>, kentos_commands::DwgExported), Refused> {
    let dxf_input = ExportDxf {
        allow_polyline_loss: input.allow_polyline_loss,
        path: input.path.clone(),
        layers: input.layers.clone(),
        overwrite: input.overwrite,
        replace_source: input.replace_source,
        annotations: input.annotations,
    };
    let (path, exists, dxf, mut output) = dxf_selected(doc, &dxf_input, input.uids.as_deref())?;
    let source_version = std::str::from_utf8(&dxf)
        .ok()
        .and_then(|s| s.lines().skip_while(|l| *l != "$ACADVER").nth(2))
        .unwrap_or("unknown")
        .to_owned();
    let bytes =
        kentos_dwg::encode(&dxf, input.version).map_err(|e| refuse(e.code, e.message, "path"))?;
    output.bytes = bytes.len() as u64;
    output.sha256 = sha256_hex(&bytes);
    if let Some(loss) = crate::export::mask_loss(doc, input.version)
        && let Some(notes) = output.report["notes"].as_array_mut()
    {
        notes.push(serde_json::to_value(loss).unwrap_or(Value::Null));
    }
    if input.version == kentos_commands::DwgVersion::AC1014
        && let Some(notes) = output.report["notes"].as_array_mut()
    {
        notes.push(serde_json::json!({"what": "R14 biçimi", "count": 1,
                "reason": "INSUNITS birimi ve nesne çizgi kalınlığı bu sürümde taşınmaz. Koordinatlar metredir; alıcıda metre birimini seçin. Yeni DWG sürümü bu kaybı önler.", "lines": []}));
    }
    output.report["codec"] = serde_json::json!({
        "provider": kentos_dwg::PROVIDER, "version": kentos_dwg::VERSION, "revision": kentos_dwg::REVISION,
        "sourceFormat": "DXF", "sourceVersion": source_version,
        "targetFormat": "DWG", "targetVersion": input.version.signature(),
        "reopened": true, "independentValidation": false
    });
    Ok((path, exists, bytes, output))
}

/// The desktop and command use the same builder and atomic file writer.
pub fn export_dwg(
    doc: &Document,
    input: &kentos_commands::ExportDwg,
) -> Result<kentos_commands::DwgExported, Refused> {
    let (path, _, bytes, output) = dwg(doc, input)?;
    write_cad_files(doc, &path, &bytes, input.overwrite, &output.report)?;
    Ok(output)
}

/// The PDF's bytes and what they hold, or the refusal.
fn pdf(
    doc: &Document,
    input: &ExportPdf,
) -> Result<(PathBuf, bool, Vec<u8>, PdfExported), Refused> {
    let (path, exists) = target(&input.path, input.overwrite)?;
    if let Some(model) = &input.model {
        return model_pdf(doc, input, model, path, exists);
    }
    if doc.sheets().is_none() {
        return Err(refuse(
            codes::NO_SHEETS,
            "Projede pafta yok: önce bir pafta ekleyin (cad.sheets.edit ya da Pafta kipi).",
            "path",
        ));
    }
    let Some(sheets) = kentos_native_application::sheets_edit::sheets_in(doc) else {
        return Err(refuse(
            codes::BOOK_UNREADABLE,
            "Projenin pafta kitabı pafta çekirdeğinin okuyamadığı bir kitap; olduğu gibi kalır. Kitabı masaüstünün Pafta kipinde açıp denetleyin.",
            "path",
        ));
    };
    if sheets.is_empty() {
        return Err(refuse(
            codes::NO_SHEETS,
            "Pafta kitabında pafta yok: önce bir pafta ekleyin.",
            "path",
        ));
    }
    let wanted = input.sheets.clone().unwrap_or_default();
    for (i, id) in wanted.iter().enumerate() {
        if !sheets.iter().any(|s| s.id == *id) {
            return Err(refuse(
                codes::UNKNOWN_SHEET,
                format!("“{id}” paftası kitapta yok."),
                &format!("sheets[{i}]"),
            ));
        }
    }
    let user = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_default();
    let made = kentos_plot::book::book_pdf_at(
        doc,
        &wanted,
        &user,
        &kentos_plot::book::today(),
        input.drawing.as_deref(),
    )
    .map_err(|e| refuse(codes::PDF_UNWRITABLE, e.message, "path"))?;
    let output = PdfExported {
        path: path.display().to_string(),
        bytes: made.bytes.len() as u64,
        sha256: sha256_hex(&made.bytes),
        sheets: made.sheets,
        model: None,
        replaced: exists,
        findings: serde_json::to_value(&made.findings).unwrap_or(Value::Null),
        notes: made.notes,
    };
    Ok((path, exists, made.bytes, output))
}

/// `file.export.pdf` with `model`: the drawing on one page without a sheet (kentos_plot::model_plot).
fn model_pdf(
    doc: &Document,
    input: &ExportPdf,
    model: &kentos_commands::ModelPlot,
    path: PathBuf,
    exists: bool,
) -> Result<(PathBuf, bool, Vec<u8>, PdfExported), Refused> {
    if input.sheets.is_some() {
        return Err(refuse(
            codes::SHEET_AMBIGUOUS_SOURCE,
            "model ve sheets birlikte verilemez: ya çizimin kendisi ya paftalar basılır.",
            "model",
        ));
    }
    let (made, page) = kentos_plot::model_plot::pdf(
        doc,
        model,
        &kentos_plot::book::current_user(),
        &kentos_plot::book::today(),
        input.drawing.as_deref(),
    )
    .map_err(|e| {
        use kentos_plot::model_plot as plot;
        let (code, at) = match e.code.as_str() {
            plot::NOTHING => (codes::NOTHING_TO_EXPORT, "model"),
            plot::BAD_WINDOW => (codes::INVALID_EXTENT, "model.window"),
            plot::BAD_PAPER => (codes::SHEET_UNKNOWN_PAPER, "model.paper"),
            plot::BAD_MARGIN => (codes::OUT_OF_RANGE, "model.margin"),
            plot::BAD_SCALE => (codes::INVALID_SCALE, "model.scale"),
            _ => (codes::PDF_UNWRITABLE, "path"),
        };
        refuse(code, e.message, at)
    })?;
    let output = PdfExported {
        path: path.display().to_string(),
        bytes: made.bytes.len() as u64,
        sha256: sha256_hex(&made.bytes),
        sheets: Vec::new(),
        model: Some(page),
        replaced: exists,
        findings: serde_json::to_value(&made.findings).unwrap_or(Value::Null),
        notes: made.notes,
    };
    Ok((path, exists, made.bytes, output))
}

/// WBLOCK's drawing (docs/adr/0316 §3): a block's objects, or the objects named, as a drawing of their own with the
/// layers, blocks, styles, library items and settings they use (`exchange::selection`), `base` moved to the
/// origin. A block's objects on its own layer (`""`) go onto a layer “0”. The desktop's Bloğu dosyaya yaz writes
/// the same drawing.
pub fn block_drawing(
    doc: &Document,
    input: &ExportBlock,
) -> Result<(kentos_commands::DocumentSnapshotV2, u32), Refused> {
    use kentos_commands::{EntityId, Vec2};
    let mut whole = doc.to_snapshot_v2();
    let (uids, name, base): (Vec<EntityId>, String, Option<Vec2>) = match (
        &input.block,
        &input.uids,
    ) {
        (Some(id), _) => {
            let Some(def) = doc.block(*id) else {
                return Err(refuse(
                    codes::UNKNOWN_BLOCK,
                    format!(
                        "“{}” kimlikli blok çizimde tanımlı değil. Çizimde tanımlı bir bloğun kimliğini verin.",
                        id.to_text()
                    ),
                    "block",
                ));
            };
            if def.entities.is_empty() {
                return Err(refuse(
                    codes::NOTHING_TO_EXPORT,
                    format!("“{}” bloğunda nesne yok: yazılacak bir şey yok.", def.name),
                    "block",
                ));
            }
            // The block's objects as the drawing's, on their layers or on “0”.
            let known: std::collections::HashSet<String> =
                doc.layers().leaves().iter().map(|n| n.id.clone()).collect();
            let mut zero = false;
            whole.entities = def
                .entities
                .iter()
                .map(|e| {
                    let mut e = e.clone();
                    let b = e.base_mut();
                    if b.layer_id.is_empty() || !known.contains(&b.layer_id) {
                        b.layer_id = "0".into();
                        zero = true;
                    }
                    b.look.by_layer.clear();
                    e
                })
                .collect();
            if zero && !known.contains("0") {
                let layer: kentos_commands::LayerNode = serde_json::from_value(serde_json::json!({
                    "id": "0", "name": "0", "type": "layer", "visible": true, "locked": false, "expanded": true,
                    "style": { "color": "fg", "lineType": "continuous", "lineWeight": 0.25 }, "children": []
                }))
                .map_err(|e| refuse(codes::FILE_UNWRITABLE, e.to_string(), "block"))?;
                whole.layers.insert(0, layer);
            }
            // Ids of the block and its order, so the same block makes the same file (its plan's bytes).
            whole.uids = (0..whole.entities.len())
                .map(|i| {
                    EntityId(kentos_commands::uuid_v5(
                        &id.0,
                        format!("piece/{i}").as_bytes(),
                    ))
                })
                .collect();
            let uids = whole.uids.clone();
            (uids, def.name.clone(), Some(input.base.unwrap_or(def.base)))
        }
        (None, Some(list)) => {
            if list.is_empty() {
                return Err(refuse(
                    codes::NO_ENTITIES,
                    "Yazılacak nesne verilmedi. Nesnelerin kalıcı kimliklerini verin.",
                    "uids",
                ));
            }
            let mut uids = Vec::with_capacity(list.len());
            for (i, text) in list.iter().enumerate() {
                let Ok(u) = kentos_domain::Uuid::parse_str(text) else {
                    return Err(refuse(
                        codes::INVALID_UID,
                        format!("“{text}” geçerli bir nesne kimliği değil."),
                        &format!("uids[{i}]"),
                    ));
                };
                if doc.slot_of(u).is_none() {
                    return Err(refuse(
                        codes::ENTITY_NOT_FOUND,
                        format!("“{text}” kimlikli nesne çizimde yok."),
                        &format!("uids[{i}]"),
                    ));
                }
                if doc.dimension_set_of_item(u).is_some() {
                    return Err(refuse(
                        "dimension_set_owned",
                        "Seçimde otomatik duvar ölçü grubuna ait ölçü var. WBLOCK kaynak tarifini taşımaz. Önce grubu bağımsızlaştırın veya ölçü üyelerini seçimden çıkarın. Grubu korumak için çizimin bütününü kaydedin.",
                        &format!("uids[{i}]"),
                    ));
                }
                uids.push(EntityId(*u.as_bytes()));
            }
            (uids, doc.name().to_owned(), input.base)
        }
        (None, None) => {
            return Err(refuse(
                codes::NO_BLOCK,
                "Yazılacak blok ya da nesne verilmedi. block ile bir bloğu ya da uids ile nesneleri verin.",
                "block",
            ));
        }
    };
    if let Some(b) = base
        && !(b.x.is_finite() && b.y.is_finite())
    {
        return Err(refuse(
            codes::NOT_FINITE,
            "Taban noktası sonlu bir sayı değil. Koordinatı sonlu bir sayıyla verin.",
            "base",
        ));
    }
    let mut drawing = kentos_domain::exchange::selection(&whole, &uids, &name)
        .map_err(|why| refuse(codes::FILE_UNWRITABLE, why, "path"))?;
    // The base point to the origin.
    if let Some(b) = base.filter(|b| b.x != 0.0 || b.y != 0.0) {
        let m = kentos_geometry_core::geom::affine::translation(-b.x, -b.y);
        for e in &mut drawing.entities {
            let moved = kentos_geometry_core::ops::transform::transform_shape(
                &kentos_native_application::geometry::shape(e),
                &m,
            );
            if let Some(next) = kentos_native_application::geometry::with_shape(e, moved) {
                *e = next;
            }
        }
    }
    drawing.arrays.clear();
    drawing.sheets = None;
    drawing.requests.clear();
    let objects = u32::try_from(drawing.entities.len()).unwrap_or(u32::MAX);
    Ok((drawing, objects))
}

/// WBLOCK's bytes and what they hold, or the refusal (docs/adr/0316 §3).
fn block_file(
    doc: &Document,
    input: &ExportBlock,
) -> Result<(PathBuf, bool, Vec<u8>, BlockFileExported), Refused> {
    let (path, exists) = target(&input.path, input.overwrite)?;
    let file = crate::cad_save::CadFile::of(&path)
        .ok_or_else(|| refuse(codes::INVALID_FILE_PATH, crate::cad_save::NOT_SAVED, "path"))?;
    if exists && foreign_cad(&path) {
        return Err(refuse(
            codes::SOURCE_OVERWRITE,
            format!(
                "{} KentOS'un kaydetmediği bir çizim; üzerine yazılmadı. Başka bir ad verin.",
                path.display()
            ),
            "path",
        ));
    }
    let (drawing, objects) = block_drawing(doc, input)?;
    let bytes = crate::cad_save::of_snapshot(drawing.clone(), file)
        .map_err(|e| refuse(codes::FILE_UNWRITABLE, e.message, "path"))?;
    let output = BlockFileExported {
        path: path.display().to_string(),
        bytes: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
        objects,
        blocks: u32::try_from(drawing.blocks.len()).unwrap_or(u32::MAX),
        replaced: exists,
    };
    Ok((path, exists, bytes, output))
}

/// WBLOCK written whole, as `file.export.block` writes it: the desktop's Bloğu dosyaya yaz (docs/adr/0316 §3).
pub fn export_block(doc: &Document, input: &ExportBlock) -> Result<BlockFileExported, Refused> {
    let (path, _, bytes, output) = block_file(doc, input)?;
    write(&path, &bytes)?;
    Ok(output)
}

type TableMade = (
    PathBuf,
    Vec<u8>,
    kentos_commands::TableExported,
    Vec<CommandWarning>,
);

fn table(doc: &Document, input: &kentos_commands::ExportTable) -> Result<TableMade, Refused> {
    let (path, _) = target(&input.path, input.overwrite)?;
    let made = kentos_native_application::table_export::export(doc, input)
        .map_err(|(code, message, at)| refuse(&code, message, &at))?;
    let mut output = made.output;
    output.path = path.display().to_string();
    Ok((path, made.bytes, output, Vec::new()))
}

/// The table written whole, as `file.export.table` writes it (docs/adr/0733 §7).
pub fn export_table(
    doc: &Document,
    input: &kentos_commands::ExportTable,
) -> Result<(kentos_commands::TableExported, Vec<CommandWarning>), Refused> {
    let (path, bytes, output, warnings) = table(doc, input)?;
    write(&path, &bytes)?;
    Ok((output, warnings))
}

/// Writes `bytes` to `path` whole (`files::write_bytes`), or the refusal.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), Refused> {
    files::write_bytes(bytes, path)
        .map(|_| ())
        .map_err(|e| refuse(codes::FILE_UNWRITABLE, e.message, "path"))
}

fn write_guarded(path: &Path, bytes: &[u8], overwrite: bool) -> Result<(), Refused> {
    files::write_bytes_with_overwrite(bytes, path, overwrite)
        .map(|_| ())
        .map_err(|e| refuse(e.code, e.message, "path"))
}

/// Commit a shared-builder DXF together with its embedded SHX sources and the pictures it names.
/// The drawing's overwrite permission never replaces a different file beside it.
pub fn write_cad_bytes(
    doc: &Document,
    path: &Path,
    bytes: &[u8],
    overwrite: bool,
) -> Result<(), Refused> {
    let text = std::str::from_utf8(bytes).unwrap_or_default();
    let sources = crate::cad_shape_files::plan(doc, path, &|file| text.contains(file))?;
    crate::cad_shape_files::commit(&sources, || write_guarded(path, bytes, overwrite))
}

/// [`write_cad_bytes`] for a DXF or DWG whose export `report` lists the pictures it names.
fn write_cad_files(
    doc: &Document,
    path: &Path,
    bytes: &[u8],
    overwrite: bool,
    report: &Value,
) -> Result<(), Refused> {
    let named = |file: &str| {
        report["pictureFiles"]
            .as_array()
            .is_some_and(|l| l.iter().any(|p| p["file"] == file))
    };
    let sources = crate::cad_shape_files::plan(doc, path, &named)?;
    crate::cad_shape_files::commit(&sources, || write_guarded(path, bytes, overwrite))
}

/// What a file command answers with, written or planned: its output as JSON.
struct Done {
    output: Value,
    effect: Option<FileEffect>,
}

fn version_of(command: &str) -> u32 {
    match command {
        kentos_commands::FILE_EXPORT_DWG => kentos_commands::FILE_EXPORT_DWG_VERSION,
        kentos_commands::FILE_PUBLISH_SHEETS => kentos_commands::FILE_PUBLISH_SHEETS_VERSION,
        kentos_commands::FILE_PREFLIGHT_SHEETS => kentos_commands::FILE_PREFLIGHT_SHEETS_VERSION,
        kentos_commands::FILE_PUBLISH_STATUS => kentos_commands::FILE_PUBLISH_STATUS_VERSION,
        kentos_commands::FILE_REVIEW_PACKAGE => kentos_commands::FILE_REVIEW_PACKAGE_VERSION,
        FILE_EXPORT_PDF => FILE_EXPORT_PDF_VERSION,
        FILE_EXPORT_BLOCK => FILE_EXPORT_BLOCK_VERSION,
        kentos_commands::FILE_EXPORT_TABLE => kentos_commands::FILE_EXPORT_TABLE_VERSION,
        FILE_PACKAGE => FILE_PACKAGE_VERSION,
        kentos_commands::FILE_EXCHANGE_CHECK => kentos_commands::FILE_EXCHANGE_CHECK_VERSION,
        kentos_commands::FILE_EXCHANGE_MATRIX => kentos_commands::FILE_EXCHANGE_MATRIX_VERSION,
        _ => FILE_EXPORT_DXF_VERSION,
    }
}

/// The input as its type writes it back, or the refusal.
fn normalize(command: &str, input: &Value) -> Result<Value, String> {
    let text = |e: serde_json::Error| {
        format!("{command} girdisi okunamadı: {e}. Kataloğun girdi şemasına bakın.")
    };
    match command {
        kentos_commands::FILE_EXPORT_DWG => {
            serde_json::from_value::<kentos_commands::ExportDwg>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        FILE_EXPORT_DXF => serde_json::from_value::<ExportDxf>(input.clone())
            .map_err(text)
            .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string())),
        FILE_EXPORT_BLOCK => serde_json::from_value::<ExportBlock>(input.clone())
            .map_err(text)
            .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string())),
        kentos_commands::FILE_EXPORT_TABLE => {
            serde_json::from_value::<kentos_commands::ExportTable>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        kentos_commands::FILE_PREFLIGHT_SHEETS => {
            serde_json::from_value::<kentos_commands::PreflightSheets>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        kentos_commands::FILE_PUBLISH_SHEETS => {
            serde_json::from_value::<kentos_commands::PublishSheets>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        kentos_commands::FILE_PUBLISH_STATUS => {
            serde_json::from_value::<kentos_commands::PublishStatus>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        kentos_commands::FILE_REVIEW_PACKAGE => {
            serde_json::from_value::<kentos_commands::ReviewPackage>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        FILE_PACKAGE => serde_json::from_value::<PackageProject>(input.clone())
            .map_err(text)
            .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string())),
        kentos_commands::FILE_EXCHANGE_CHECK => {
            serde_json::from_value::<kentos_commands::ExchangeCheck>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        kentos_commands::FILE_EXCHANGE_MATRIX => {
            serde_json::from_value::<kentos_commands::ExchangeMatrix>(input.clone())
                .map_err(text)
                .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string()))
        }
        _ => serde_json::from_value::<ExportPdf>(input.clone())
            .map_err(text)
            .and_then(|t| serde_json::to_value(t).map_err(|e| e.to_string())),
    }
}

/// A file command by the protocol (docs/adr/0253 §4, §10): its call's
/// faults, its request, its answer; an execute's write in the journal.
pub fn call(doc: &mut Document, envelope: CallEnvelope) -> CallAnswer {
    call_without(doc, envelope, &[])
}

/// [`call`] for an agent: the file made from the drawing without the fields `hidden`, its call
/// checked against and recorded in the drawing itself.
pub fn call_without(doc: &mut Document, envelope: CallEnvelope, hidden: &[String]) -> CallAnswer {
    let command = envelope.command.clone();
    let version = version_of(&command);
    let failed = |code: &str, message: String, path: &str| {
        CallAnswer::of(CommandResult::Failed {
            error: CommandError {
                code: code.to_owned(),
                message,
                path: Some(path.to_owned()),
                ..CommandError::default()
            },
        })
    };
    let input = match normalize(&command, &envelope.input) {
        Ok(v) => v,
        Err(message) => return failed(codes::INVALID_INPUT, message, "input"),
    };
    let state = match call::preflight(doc, &envelope, version, &input) {
        Ok(state) => state,
        Err(answer) => return crate::delivery_integrity::checked_replay(&command, *answer),
    };
    let mut answer = run_answer(doc, &command, version, envelope.op, &input, &state, hidden);
    call::complete(&mut answer, &input);
    answer
}

fn run_answer(
    doc: &mut Document,
    command: &str,
    version: u32,
    op: CallOp,
    input: &Value,
    state: &CallState,
    hidden: &[String],
) -> CallAnswer {
    let made = if hidden.is_empty() {
        run_typed(doc, command, op, input.clone())
    } else {
        run_typed(
            &doc.reading_copy_without(hidden),
            command,
            op,
            input.clone(),
        )
    };
    match made {
        Ok((result, effect)) => {
            let mut answer = CallAnswer::of(result);
            if let Some(effect) = effect {
                let call = call::record_effect(doc, command, version, input, vec![effect], state);
                answer.call = Some(call);
                if state.request().is_some()
                    && let Ok(text) = serde_json::to_string(&answer)
                {
                    doc.set_request_answer(call, text);
                }
            }
            answer
        }
        Err(message) => CallAnswer::of(CommandResult::Failed {
            error: CommandError {
                code: codes::INVALID_INPUT.into(),
                message,
                path: Some("input".into()),
                ..CommandError::default()
            },
        }),
    }
}

/// A file command run as a job (docs/adr/0253 §9): its file made and
/// written on a reading copy on another thread, its row recorded on the
/// document when the job is looked at.
pub fn job_work(
    envelope: CallEnvelope,
    hidden: Vec<String>,
) -> impl FnOnce(
    Document,
    &kentos_native_application::jobs::Progress,
) -> kentos_native_application::jobs::JobOutcome
+ Send
+ 'static {
    move |copy, progress| {
        use kentos_native_application::jobs::{Effect, JobOutcome};
        let command = envelope.command.clone();
        let version = version_of(&command);
        let input = match normalize(&command, &envelope.input) {
            Ok(v) => v,
            Err(message) => {
                return JobOutcome {
                    answer: CallAnswer::of(CommandResult::Failed {
                        error: CommandError {
                            code: codes::INVALID_INPUT.into(),
                            message,
                            path: Some("input".into()),
                            ..CommandError::default()
                        },
                    }),
                    copy: None,
                    effect: None,
                };
            }
        };
        let state = match call::preflight(&copy, &envelope, version, &input) {
            Ok(state) => state,
            Err(answer) => {
                return JobOutcome {
                    answer: crate::delivery_integrity::checked_replay(&command, *answer),
                    copy: None,
                    effect: None,
                };
            }
        };
        // An agent's file is made without the fields the drawing hides; the call is checked
        // against the drawing as it is.
        let made = if hidden.is_empty() {
            run_typed_with_progress(&copy, &command, envelope.op, input.clone(), Some(progress))
        } else {
            let without = copy.reading_copy_without(&hidden);
            run_typed_with_progress(
                &without,
                &command,
                envelope.op,
                input.clone(),
                Some(progress),
            )
        };
        match made {
            Ok((result, effect)) => {
                let mut answer = CallAnswer::of(result);
                call::complete(&mut answer, &input);
                // The copy is not the document: the row is recorded there when the job is staged.
                JobOutcome {
                    answer,
                    copy: None,
                    effect: effect.map(|e| Effect {
                        command,
                        version,
                        input,
                        effects: vec![e],
                        state,
                    }),
                }
            }
            Err(message) => JobOutcome {
                answer: CallAnswer::of(CommandResult::Failed {
                    error: CommandError {
                        code: codes::INVALID_INPUT.into(),
                        message,
                        path: Some("input".into()),
                        ..CommandError::default()
                    },
                }),
                copy: None,
                effect: None,
            },
        }
    }
}

/// A file command's plain answer (`Session::run`, the `run` request): the
/// `CommandResult` as the catalog writes it; an execute's write in the journal.
pub fn run(doc: &mut Document, command: &str, op: CallOp, input: Value) -> Result<Value, String> {
    run_without(doc, command, op, input, &[])
}

/// [`run`] for an agent: the file made without the fields `hidden`.
pub fn run_without(
    doc: &mut Document,
    command: &str,
    op: CallOp,
    input: Value,
    hidden: &[String],
) -> Result<Value, String> {
    let normalized = normalize(command, &input)?;
    let state = CallState::default();
    let answer = run_answer(
        doc,
        command,
        version_of(command),
        op,
        &normalized,
        &state,
        hidden,
    );
    serde_json::to_value(&answer.result).map_err(|e| e.to_string())
}

/// A journal row that wrote a file, replayed (docs/adr/0253 §10): the file
/// planned again on `doc` as the replay has it and not written; `same` when
/// its bytes' SHA-256 is the one written then, `differs` when not (a PDF
/// carries the day it is made), `skipped` when it cannot be planned here
/// (its folder is not on this machine, …), with the refusal.
pub fn replay_row(doc: &mut Document, row: &CallRecord) -> Option<ReplayStep> {
    let command = row.command.as_deref()?;
    let mut input = row.input.clone()?;
    if command == kentos_commands::FILE_PUBLISH_SHEETS {
        return Some(crate::delivery_integrity::replay_row(row));
    }
    // A plan writes nothing: the file written then may be there.
    input["overwrite"] = Value::Bool(true);
    let (answer, _) = run_typed(doc, command, CallOp::Plan, input).ok()?;
    let mut step = ReplayStep {
        seq: row.seq,
        command: Some(command.to_owned()),
        outcome: ReplayOutcome::Same,
        note: None,
        error: None,
        created: Vec::new(),
    };
    match answer {
        CommandResult::Completed { output, .. } => {
            let now = output["sha256"].as_str().unwrap_or_default();
            let then = row.effects.first().map_or("", |e| e.sha256.as_str());
            if now != then {
                step.outcome = ReplayOutcome::Differs;
                step.note = Some(format!(
                    "Dosya yazılmadı; yazılsaydı başka olurdu (SHA-256 {now}, kayıtta {then})."
                ));
            } else {
                step.note = Some("Dosya yazılmadı; yazılsaydı aynısı olurdu.".to_owned());
            }
        }
        CommandResult::Failed { error }
        | CommandResult::Conflict { error }
        | CommandResult::NeedsInput { error } => {
            step.outcome = ReplayOutcome::Skipped;
            step.note = Some(format!(
                "Dosya burada planlanamadı ({}): karşılaştırılmadı.",
                error.code
            ));
            step.error = Some(error);
        }
        CommandResult::Queued { .. } | CommandResult::Cancelled => return None,
    }
    Some(step)
}
