//! `file.import.dxf` v1 (docs/adr/0257 §3): a DXF taken into the drawing as
//! the desktop's DXF içe aktar takes it, as one undo step “DXF: ad.dxf”. The
//! file is read by the shared reader with the project's options
//! ([`read_options`]: its unit, its plot scale, its typeface) and the unit
//! the caller chose; each source layer goes onto the layer `layers` names,
//! else onto the drawing's layer of the same name, else onto a new layer in
//! the import's group; the rules of putting a reader's result in are
//! [`crate::import_apply`]'s, which the desktop's windows use too.
//!
//! The desktop's window reads the file on a thread of its own and shows
//! what it read; it writes with [`execute_read`], the command with the file
//! it already read, so the window and a script write alike and the journal
//! names the command. The shared cases are
//! `fixtures/commands/v1/file.import.dxf.json`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::Path;

use kentos_commands::encoding::sha256_hex;
use kentos_commands::{
    ClosedPolylines, CommandResult, CommandWarning, DxfImported, DxfReadOptions, FileUnit,
    HeightReference, ImportDxf, ImportLayer, ImportResult, ImportedLayer, LayerNodeType,
    LayerStyle, RenamedBlock, UnitDecision, UnitSource, Workspace, ZMove, ZsMoved,
};
use kentos_domain::Document;
use serde_json::Value;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::import_apply::{self, ImportPlan, LayerTarget, Styles, fold_turkish, layer_named};
use crate::import_zs::{self, ImportZs};

/// The source codec, independent of the filename. UI and automation share it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CadFormat {
    Dxf,
    Dwg,
    /// An NCZ drawing (docs/adr/0138): its unit is metres, its blocks references, its closed runs areas; it may name
    /// its coordinate system.
    Ncz,
}

impl CadFormat {
    pub fn command(self) -> &'static str {
        match self {
            Self::Dxf => kentos_commands::FILE_IMPORT_DXF,
            Self::Dwg => kentos_commands::FILE_IMPORT_DWG,
            Self::Ncz => kentos_commands::FILE_IMPORT_NCZ,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Dxf => "DXF",
            Self::Dwg => "DWG",
            Self::Ncz => "NCZ",
        }
    }
    pub fn step_name(self, file: &str) -> String {
        format!("{}: {file}", self.label())
    }
}

/// The undo step's name: “DXF: ad.dxf”.
pub fn step_name(file: &str) -> String {
    format!("DXF: {file}")
}

/// A DXF read for an import, and what the file was.
#[derive(Clone, Debug)]
pub struct ReadDxf {
    pub result: ImportResult,
    /// The file's name, its size and its SHA-256.
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

impl ReadDxf {
    /// What reading `bytes` (the file `name`) gave.
    pub fn of(name: &str, bytes: &[u8], result: ImportResult) -> Self {
        Self {
            result,
            file: name.to_owned(),
            bytes: bytes.len() as u64,
            sha256: sha256_hex(bytes),
        }
    }
}

/// How the drawing reads a DXF, the window's and the command's alike: a local
/// project's unit (metres with a coordinate system); the source unit
/// chosen for the file (docs/adr/0257 §1); the plot scale its styles are
/// paper mm at and the typeface a missing one takes (docs/adr/0183 §7); what
/// its closed polylines become, the project's type's choice when none is given
/// (docs/adr/0258 §1).
pub fn read_options(
    doc: &Document,
    file_unit: Option<FileUnit>,
    explode: bool,
    closed: Option<ClosedPolylines>,
) -> DxfReadOptions {
    let settings = doc.settings();
    DxfReadOptions {
        scale_reference: None,
        allow_polyline_loss: false,
        max_entities: 0,
        explode_blocks: explode,
        unit: Some(settings.unit()),
        file_unit,
        scale: Some(settings.plot_scale),
        drawing_font: settings.drawing_font,
        closed_polylines: closed.unwrap_or_else(|| closed_by_type(doc)),
    }
}

/// What a project's type makes of a file's closed polylines (docs/adr/0258 §1): a CAD
/// drawing's stay lines, any other project takes them as areas.
pub fn closed_by_type(doc: &Document) -> ClosedPolylines {
    match doc.settings().project_type() {
        Some(Workspace::Cad) => ClosedPolylines::Line,
        _ => ClosedPolylines::Area,
    }
}

fn refuse(code: &str, message: String, path: &str) -> Stop {
    Stop::failed(error(code, message, Some(path.into())))
}

/// The options the format has, the scale reference's numbers, and the path: absolute and not a folder.
fn check_path(input: &ImportDxf, format: CadFormat) -> Result<(), Stop> {
    if format == CadFormat::Ncz {
        ncz_options(input)?;
    }
    let (label, ext) = (format.label(), format.label().to_lowercase());
    if input.scale_reference.is_some_and(|r| r.factor().is_none())
        || (input.scale_reference.is_some() && input.file_unit.is_some())
    {
        return Err(refuse(codes::INVALID_SCALE,"Ölçek doğrulamasında kaynak ve gerçek uzunluk pozitif/sonlu olmalı. Dosya birimi ile ölçü doğrulamasından yalnız birini seçin.".into(),"scaleReference"));
    }
    let path = Path::new(&input.path);
    if input.path.trim().is_empty() || !path.is_absolute() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{}” mutlak bir dosya yolu değil; okunacak dosyanın tam yolunu verin (/klasör/ad.{ext}).",
                input.path
            ),
            "path",
        ));
    }
    if path.is_dir() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "{} bir klasör; okunacak {label} dosyasının adını da verin.",
                input.path
            ),
            "path",
        ));
    }
    Ok(())
}

/// The options a DXF has and an NCZ does not: an NCZ's unit is metres, its blocks are references and its closed runs
/// areas (docs/adr/0138), so a unit, a scale reference, exploded blocks or a closed polylines' choice is refused.
fn ncz_options(input: &ImportDxf) -> Result<(), Stop> {
    let given = [
        (input.file_unit.is_some(), "fileUnit"),
        (input.scale_reference.is_some(), "scaleReference"),
        (input.explode_blocks, "explodeBlocks"),
        (input.closed_polylines.is_some(), "closedPolylines"),
    ];
    match given.into_iter().find(|(given, _)| *given) {
        Some((_, at)) => Err(refuse(
            codes::IMPORT_OPTION_UNSUPPORTED,
            format!(
                "NCZ'de {at} yok: birimi metredir, blokları yerleştirme, kapalı çizgileri alan olarak gelir. {at} vermeyin."
            ),
            at,
        )),
        None => Ok(()),
    }
}

/// An NCZ in a coordinate system other than the project's is not taken in as it is (the import window holds it the
/// same way): `reproject` moves it, else the refusal says so. Its system is `srid` when given (the user's word), else
/// the one it names. A local project, or a file in no known system, takes the coordinates as they are.
fn declared_elsewhere(doc: &Document, input: &ImportDxf, read: &ImportResult) -> Result<(), Stop> {
    let settings = doc.settings();
    let declared = input
        .srid
        .or_else(|| read.declared_crs.as_ref().and_then(|d| d.srid));
    match declared {
        Some(srid) if settings.has_system() && srid != settings.srid && !input.reproject => {
            Err(refuse(
                codes::CRS_MISMATCH,
                format!(
                    "Dosya EPSG:{srid} sisteminde, proje EPSG:{}'de: reproject ile projenin sistemine çevirin.",
                    settings.srid
                ),
                "reproject",
            ))
        }
        _ => Ok(()),
    }
}

/// Bounded from the open file descriptor, including a file that grows while it is read.
pub fn read_cad_bytes(path: &Path) -> Result<Vec<u8>, Box<kentos_commands::CommandError>> {
    let fail = |code: &str, message: String| Box::new(error(code, message, Some("path".into())));
    let file = std::fs::File::open(path).map_err(|e| {
        fail(
            if e.kind() == std::io::ErrorKind::NotFound {
                codes::FILE_NOT_FOUND
            } else {
                codes::IMPORT_UNREADABLE
            },
            format!(
                "{} okunamadı: {e}. Dosyanın izinlerini denetleyin.",
                path.display()
            ),
        )
    })?;
    let limit = kentos_formats::dxf::preflight::MAX_BYTES;
    if file.metadata().is_ok_and(|m| m.len() > limit as u64) {
        return Err(fail(
            codes::CAD_FILE_TOO_LARGE,
            "CAD dosyası 256 MiB sınırını aşıyor; dosyayı bölün.".into(),
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| {
            fail(
                codes::IMPORT_UNREADABLE,
                format!("{} okunamadı: {e}", path.display()),
            )
        })?;
    if bytes.len() > limit {
        return Err(fail(
            codes::CAD_FILE_TOO_LARGE,
            "CAD dosyası okuma sırasında 256 MiB sınırını aştı.".into(),
        ));
    }
    Ok(bytes)
}

/// Reads the file with the project's options; the refusal when it is not there or not a DXF.
fn read_file(doc: &Document, input: &ImportDxf, format: CadFormat) -> Result<ReadDxf, Stop> {
    let path = Path::new(&input.path);
    if !path.exists() {
        return Err(refuse(
            codes::FILE_NOT_FOUND,
            format!("{} yok; dosyanın yolunu denetleyin.", input.path),
            "path",
        ));
    }
    let bytes = read_cad_bytes(path).map_err(|e| Stop::failed(*e))?;
    let name = path
        .file_name()
        .map_or_else(|| input.path.clone(), |n| n.to_string_lossy().into_owned());
    let mut options = read_options(
        doc,
        input.file_unit,
        input.explode_blocks,
        input.closed_polylines,
    );
    options.allow_polyline_loss = input.allow_polyline_loss;
    options.scale_reference = input.scale_reference;
    let mut result = match format {
        CadFormat::Dxf => kentos_formats::dxf::read_checked(&bytes, &options).map_err(|e| {
            refuse(
                e.code,
                format!("{name} DXF olarak okunamadı: {e}"),
                if e.code == codes::POLYLINE_GEOMETRY_LOSS {
                    "allowPolylineLoss"
                } else {
                    "path"
                },
            )
        })?,
        CadFormat::Dwg => kentos_dwg::read(&bytes, &options).map_err(|e| {
            refuse(
                e.code,
                format!("{name}: {e}"),
                if e.code == codes::POLYLINE_GEOMETRY_LOSS {
                    "allowPolylineLoss"
                } else {
                    "path"
                },
            )
        })?,
        CadFormat::Ncz => {
            let options = kentos_commands::NczReadOptions {
                max_entities: 0,
                // The typeface by its id, as the import window gives it: a smart object's text is centred in it.
                drawing_font: doc
                    .settings()
                    .drawing_font
                    .and_then(|f| serde_json::to_value(f).ok())
                    .and_then(|v| v.as_str().map(str::to_owned))
                    .unwrap_or_default(),
            };
            kentos_ncz::read(&bytes, &options, &mut kentos_formats::watch::Quiet).map_err(|e| {
                refuse(
                    codes::IMPORT_UNREADABLE,
                    format!("{name} NCZ olarak okunamadı: {e}"),
                    "path",
                )
            })?
        }
    };
    if format == CadFormat::Ncz {
        declared_elsewhere(doc, input, &result)?;
    }
    prepare_cad(doc, path, &mut result)?;
    if !input.allow_polyline_loss
        && let Some(error) = kentos_formats::dxf::polyline_policy::refusal(
            result.report.notes.iter().chain(&result.report.skipped),
        )
    {
        return Err(refuse(error.code, error.message, "allowPolylineLoss"));
    }
    let unusable = import_apply::unusable(&result.entities)
        .map(|(place, kind)| import_apply::unusable_text(place, kind))
        .or_else(|| import_apply::unusable_block(&result.blocks));
    if let Some(message) = unusable {
        return Err(refuse(codes::IMPORT_UNREADABLE, message, "path"));
    }
    Ok(ReadDxf::of(&name, &bytes, result))
}

/// The same resolved paths and sheet validation for a window's already-read bytes and a command's read.
pub(crate) fn prepare_cad(
    doc: &Document,
    path: &Path,
    result: &mut ImportResult,
) -> Result<(), Stop> {
    // A sheet the book cannot hold does not cost the drawing: the model comes in, the file's sheets stay out and are said.
    if let Err(message) = crate::cad_layouts::merge(doc, &result.layouts) {
        result.report.notes.push(kentos_commands::ReportItem {
            severity: Some(kentos_commands::ReportSeverity::Warning),
            what: "Pafta (LAYOUT)".into(),
            count: result.layouts.len() as u32,
            reason: format!("Dosyanın paftaları alınmadı: {message} Model olduğu gibi alındı."),
            lines: Vec::new(),
            details: Vec::new(),
        });
        result.layouts.clear();
    }
    for note in crate::cad_layouts::diagnostics(&result.layouts) {
        if !result
            .report
            .notes
            .iter()
            .any(|n| n.what == note.what && n.reason == note.reason)
        {
            result.report.notes.push(note);
        }
    }
    for block in &mut result.blocks {
        if let Some(x) = &mut block.xref
            && !Path::new(&x.path).is_absolute()
            && !x.path.contains(':')
        {
            x.path = path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(x.path.replace('\\', "/"))
                .to_string_lossy()
                .into_owned();
        }
    }
    Ok(())
}

/// Where each source layer goes, the plan [`import_apply`] writes by: the
/// layers left out skipped, the routed ones checked, the others onto the
/// drawing's layer of the same name or a new one; the refusal of a target
/// the objects cannot go onto, or of an import with nothing to take.
fn plan_of(
    doc: &Document,
    input: &ImportDxf,
    source: &[ImportLayer],
    file: &str,
    format: CadFormat,
    paper_only: bool,
) -> Result<ImportPlan, Stop> {
    let routing = Routing {
        skip_layers: &input.skip_layers,
        layers: &input.layers,
        all_onto: None,
        group: input.group.as_ref(),
    };
    let (layers, objects) = route_layers(doc, &routing, source)?;
    if !paper_only {
        nothing_to_import(
            file,
            source.is_empty(),
            layers.is_empty(),
            objects,
            &input.skip_layers,
        )?;
    }
    Ok(ImportPlan {
        source_srid: None,
        label: format.step_name(file),
        layers,
        group: group_of(routing.group, file),
    })
}

/// How a file's layers are sent to the drawing's, the DXF's and the GIS files' alike (docs/adr/0257 §3, 0563 §1).
pub(crate) struct Routing<'a> {
    /// The file's layers (their names in the file) left out.
    pub skip_layers: &'a [String],
    /// A file's layer → the drawing's layer (its id).
    pub layers: &'a BTreeMap<String, String>,
    /// The drawing's layer every layer `layers` does not name goes onto, at `layer`.
    pub all_onto: Option<&'a String>,
    pub group: Option<&'a String>,
}

/// The group the new layers go into: the one named, else one named after the file, none when the name is empty.
pub(crate) fn group_of(group: Option<&String>, file: &str) -> Option<String> {
    match group {
        None => Some(file.to_owned()),
        Some(name) if name.trim().is_empty() => None,
        Some(name) => Some(name.trim().to_owned()),
    }
}

/// The checks of a target the objects go onto: a layer of the drawing, not a group, not locked.
fn existing_target(
    doc: &Document,
    id: &String,
    source: &str,
    at: &str,
) -> Result<LayerTarget, Stop> {
    match doc.layers().get(id) {
        None => Err(refuse(
            codes::LAYER_NOT_FOUND,
            format!(
                "“{id}” kimlikli katman çizimde yok; “{source}” katmanının nesnelerini var olan bir katmanın kimliğine yönlendirin."
            ),
            at,
        )),
        Some(node) if node.kind != LayerNodeType::Layer => Err(refuse(
            codes::NOT_A_LAYER,
            format!(
                "“{}” bir grup; nesneler yalnız katmana konur. Grubun altındaki bir katmanı verin.",
                node.name
            ),
            at,
        )),
        Some(node) if doc.layers().is_locked(id) => Err(refuse(
            codes::LAYER_LOCKED,
            format!(
                "“{}” katmanı kilitli; kilidi Katmanlar panelinden açın ya da başka bir katman verin.",
                node.name
            ),
            at,
        )),
        Some(_) => Ok(LayerTarget::Existing(id.clone())),
    }
}

/// Where each source layer goes, and how many objects go: the layers left out skipped, the routed ones (`layers`,
/// else `all_onto`) checked, the others onto the drawing's layer of the same name or a new one with the file's look.
pub(crate) fn route_layers(
    doc: &Document,
    routing: &Routing<'_>,
    source: &[ImportLayer],
) -> Result<(Vec<(String, LayerTarget)>, u64), Stop> {
    let skip: HashSet<String> = routing
        .skip_layers
        .iter()
        .map(|n| fold_turkish(n))
        .collect();
    let routes: HashMap<String, (&String, &String)> = routing
        .layers
        .iter()
        .map(|(source, id)| (fold_turkish(source), (source, id)))
        .collect();
    let mut layers = Vec::new();
    let mut objects = 0u64;
    for l in source {
        let key = fold_turkish(&l.name);
        if skip.contains(&key) {
            continue;
        }
        let target = if let Some((source, id)) = routes.get(&key) {
            existing_target(doc, id, &l.name, &format!("layers.{source}"))?
        } else if let Some(id) = routing.all_onto {
            existing_target(doc, id, &l.name, "layer")?
        } else if let Some(node) = layer_named(doc, &l.name) {
            if doc.layers().is_locked(&node.id) {
                return Err(refuse(
                    codes::LAYER_LOCKED,
                    format!(
                        "Dosyanın “{}” katmanı çizimdeki aynı adlı “{}” katmanına gider ama o katman kilitli. Kilidi açın, katmanı skipLayers ile dışarıda bırakın ya da layers ile başka bir katmana yönlendirin.",
                        l.name, node.name
                    ),
                    "layers",
                ));
            }
            LayerTarget::Existing(node.id.clone())
        } else {
            let default = kentos_domain::default_style();
            LayerTarget::New {
                plot: l.plot,
                frozen: l.frozen,
                name: l.name.clone(),
                style: Box::new(LayerStyle {
                    color: l.color.clone(),
                    line_type: l.line_type,
                    line_pattern: l.line_pattern.clone(),
                    // None or 0 is the default weight.
                    line_weight: l
                        .line_weight
                        .filter(|w| *w != 0.0)
                        .unwrap_or(default.line_weight),
                    ..default
                }),
                visible: l.visible,
                locked: l.locked,
                fields: l.fields.clone(),
            }
        };
        objects += u64::from(l.count);
        layers.push((l.name.clone(), target));
    }
    Ok((layers, objects))
}

/// The refusal of an import with no object left to take.
pub(crate) fn nothing_to_import(
    file: &str,
    no_layers_read: bool,
    none_chosen: bool,
    objects: u64,
    skip_layers: &[String],
) -> Result<(), Stop> {
    if objects > 0 {
        return Ok(());
    }
    Err(refuse(
        codes::NOTHING_TO_IMPORT,
        if no_layers_read {
            format!("{file} dosyasında alınacak nesne yok.")
        } else {
            format!("{file} dosyasının seçilen katmanlarında nesne yok; skipLayers'ı denetleyin.")
        },
        if none_chosen && !skip_layers.is_empty() {
            "skipLayers"
        } else {
            "path"
        },
    ))
}

/// The plan `input` takes `read` (the file `file`) in by, the command's own
/// ([`execute`]'s): for a host that writes the objects itself, a frame at
/// a time (the desktop's large import, docs/adr/0138). The refusal as the
/// command would answer it.
pub fn import_plan(
    doc: &Document,
    input: &ImportDxf,
    layers: &[ImportLayer],
    file: &str,
) -> Result<ImportPlan, Box<kentos_commands::CommandError>> {
    import_plan_format(doc, input, layers, file, CadFormat::Dxf)
}

pub fn import_plan_format(
    doc: &Document,
    input: &ImportDxf,
    layers: &[ImportLayer],
    file: &str,
    format: CadFormat,
) -> Result<ImportPlan, Box<kentos_commands::CommandError>> {
    plan_of(doc, input, layers, file, format, false).map_err(|stop| Box::new(stop.into_error()))
}

/// What the command says of the read: the unit's warnings (docs/adr/0257
/// §1, §2) and what the reader could not take.
fn warnings_of(result: &ImportResult) -> Vec<CommandWarning> {
    let mut out: Vec<CommandWarning> = result
        .unit
        .as_ref()
        .map(UnitDecision::warnings)
        .unwrap_or_default()
        .into_iter()
        .map(|(code, message)| CommandWarning {
            code: code.to_owned(),
            message,
            path: Some("fileUnit".into()),
        })
        .collect();
    let skipped = &result.report.skipped;
    if !skipped.is_empty() {
        let count: u64 = skipped.iter().map(|s| u64::from(s.count.max(1))).sum();
        let kinds: Vec<&str> = skipped.iter().take(3).map(|s| s.what.as_str()).collect();
        out.push(CommandWarning {
            code: codes::IMPORT_LOSSES.into(),
            message: format!(
                "Okuyucu dosyanın {count} öğesini alamadı ({}{}); nedenleri report.skipped'te.",
                kinds.join(", "),
                if skipped.len() > kinds.len() {
                    " …"
                } else {
                    ""
                }
            ),
            path: None,
        });
    }
    if kentos_formats::dxf::polyline_policy::refusal(result.report.notes.iter()).is_some() {
        out.push(CommandWarning {
            code: codes::IMPORT_LOSSES.into(),
            message: "Kabul edilen çoklu çizgi dönüşüm kayıpları report.notes içinde ayrıntılıdır."
                .into(),
            path: Some("allowPolylineLoss".into()),
        });
    }
    out
}

/// The unit a file without a decision was read in (a reader that says
/// none): metres as they are.
fn metres() -> UnitDecision {
    UnitDecision {
        scale_reference: None,
        declared: None,
        used: 6,
        name: "metre".into(),
        source: UnitSource::Metres,
        factor: 1.0,
        assumed: false,
        blocks: Vec::new(),
    }
}

/// Puts `read` into `doc` by `input` (one step: the layers, the blocks, the
/// objects and the styles).
fn write(
    doc: &mut Document,
    input: &ImportDxf,
    read: ReadDxf,
    format: CadFormat,
) -> CommandResult<DxfImported> {
    // An NCZ's closed runs are areas whatever the project (docs/adr/0138); a DXF's as chosen or by the project's type.
    let closed_polylines = match format {
        CadFormat::Ncz => ClosedPolylines::Area,
        _ => input
            .closed_polylines
            .unwrap_or_else(|| closed_by_type(doc)),
    };
    let plan = match plan_of(
        doc,
        input,
        &read.result.layers,
        &read.file,
        format,
        read.result.entities.is_empty()
            && read
                .result
                .layouts
                .iter()
                .any(|l| !l.entities.is_empty() || !l.viewports.is_empty()),
    ) {
        Ok(plan) => plan,
        Err(stop) => return stop.into(),
    };
    let ReadDxf {
        result,
        file,
        bytes,
        sha256,
    } = read;
    let warnings = warnings_of(&result);
    let report = serde_json::to_value(&result.report).unwrap_or(Value::Null);
    let unit = result.unit.clone().unwrap_or_else(metres);
    let styles = Styles {
        cad_source: Some(crate::cad_layouts::Source {
            file: file.clone(),
            sha256: Some(sha256.clone()),
        }),
        layouts: result.layouts,
        text: result.text_styles,
        dimension: result.dimension_styles,
        line_types: result.line_types,
        line_type_scale: result.line_type_scale,
        table: result.table_styles,
    };
    match import_apply::apply_styled_import(doc, result.entities, result.blocks, styles, &plan) {
        Err(message) => CommandResult::Failed {
            error: error(codes::IMPORT_UNREADABLE, message, Some("path".into())),
        },
        Ok(applied) => CommandResult::Completed {
            output: DxfImported {
                file,
                bytes,
                sha256,
                unit,
                closed_polylines,
                objects: u32::try_from(applied.slots.len()).unwrap_or(u32::MAX),
                targets: applied.targets.into_iter().collect::<BTreeMap<_, _>>(),
                layers: applied
                    .made
                    .into_iter()
                    .map(|(id, name)| ImportedLayer { id, name })
                    .collect(),
                group: applied.group,
                blocks: u32::try_from(applied.blocks).unwrap_or(u32::MAX),
                renamed: applied
                    .renamed
                    .into_iter()
                    .map(|(from, to)| RenamedBlock { from, to })
                    .collect(),
                text_styles: u32::try_from(applied.styles.0).unwrap_or(u32::MAX),
                dimension_styles: u32::try_from(applied.styles.1).unwrap_or(u32::MAX),
                report,
                revision: doc.revision().to_string(),
                z: None,
            },
            warnings,
        },
    }
}

/// Every check, the file read and made ready as execute writes it ([`prepared`]): what plan and execute stop with,
/// the question of the Zs too (plan/geometri.md GM-51).
fn check(
    doc: &Document,
    input: &ImportDxf,
    format: CadFormat,
) -> Result<(ReadDxf, Option<ZsMoved>), Stop> {
    check_path(input, format)?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    let read = read_file(doc, input, format)?;
    let (read, z) = prepared(doc, input, read)?;
    plan_of(
        doc,
        input,
        &read.result.layers,
        &read.file,
        format,
        read.result.entities.is_empty()
            && read
                .result
                .layouts
                .iter()
                .any(|l| !l.entities.is_empty() || !l.viewports.is_empty()),
    )?;
    Ok((read, z))
}

/// The file read made ready to be written: its polylines' losses refused unless allowed, its sheets and references
/// taken in ([`prepare_cad`]), and with `reproject` its objects moved into the project's system, their Zs by the rule
/// of docs/adr/9407 decision 32; what became of the Zs.
fn prepared(
    doc: &Document,
    input: &ImportDxf,
    mut read: ReadDxf,
) -> Result<(ReadDxf, Option<ZsMoved>), Stop> {
    let lost = |read: &ReadDxf| -> Result<(), Stop> {
        if !input.allow_polyline_loss
            && let Some(error) = kentos_formats::dxf::polyline_policy::refusal(
                read.result
                    .report
                    .notes
                    .iter()
                    .chain(&read.result.report.skipped),
            )
        {
            return Err(refuse(error.code, error.message, "allowPolylineLoss"));
        }
        Ok(())
    };
    lost(&read)?;
    prepare_cad(doc, Path::new(&input.path), &mut read.result)?;
    lost(&read)?;
    let z = if input.reproject {
        move_into_project(doc, MoveAsked::of(input), &mut read.result)?
    } else {
        None
    };
    Ok((read, z))
}

/// Checks `input` against the document and the file, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ImportDxf) -> CommandResult<()> {
    validate_format(cx, input, CadFormat::Dxf)
}

pub fn validate_format(
    cx: &ExecutionContext<'_>,
    input: &ImportDxf,
    format: CadFormat,
) -> CommandResult<()> {
    checks::passed(check(cx.doc, input, format).map(|_| ()))
}

/// What execute would take in, on a reading copy; the drawing is left as it is.
pub fn plan(cx: &ExecutionContext<'_>, input: &ImportDxf) -> CommandResult<DxfImported> {
    plan_format(cx, input, CadFormat::Dxf)
}

pub fn plan_format(
    cx: &ExecutionContext<'_>,
    input: &ImportDxf,
    format: CadFormat,
) -> CommandResult<DxfImported> {
    let (read, z) = match check(cx.doc, input, format) {
        Ok(checked) => checked,
        Err(stop) => return stop.into(),
    };
    let mut copy = cx.doc.reading_copy();
    let mut planned = written_with(write(&mut copy, input, read, format), z);
    if let CommandResult::Completed { output, .. } = &mut planned {
        output.revision = cx.doc.revision().to_string();
    }
    planned
}

/// Reads the file and takes it in as one undo step.
pub fn execute(cx: &mut ExecutionContext<'_>, input: ImportDxf) -> CommandResult<DxfImported> {
    execute_format(cx, input, CadFormat::Dxf)
}

pub fn execute_format(
    cx: &mut ExecutionContext<'_>,
    input: ImportDxf,
    format: CadFormat,
) -> CommandResult<DxfImported> {
    crate::call::recorded(cx, format.command(), 1, input, |cx, input| {
        write_execute(cx, input, None, format)
    })
}

/// [`execute`] with the file its host already read (the desktop's window
/// reads it on a thread of its own and shows it first): `read` must be
/// what [`read_options`] reads of `input.path` with `input`'s unit and
/// blocks. The journal names the command and its input, as [`execute`]'s.
pub fn execute_read(
    cx: &mut ExecutionContext<'_>,
    input: ImportDxf,
    read: ReadDxf,
) -> CommandResult<DxfImported> {
    execute_read_format(cx, input, read, CadFormat::Dxf)
}

pub fn execute_read_format(
    cx: &mut ExecutionContext<'_>,
    input: ImportDxf,
    read: ReadDxf,
    format: CadFormat,
) -> CommandResult<DxfImported> {
    crate::call::recorded(cx, format.command(), 1, input, move |cx, input| {
        write_execute(cx, input, Some(read), format)
    })
}

/// The journal's row of a large import the desktop wrote a frame at a time
/// with [`crate::import_apply::Progressive`] (docs/adr/0138), by the same
/// rules: the command, its input and the objects made, as [`execute`] would
/// have recorded them. `base` is the revision before the import.
pub fn record_progressive(
    doc: &mut Document,
    input: &ImportDxf,
    file: &str,
    created: &[kentos_domain::Slot],
    warnings: &[CommandWarning],
    base: u64,
) -> u64 {
    record_progressive_format(doc, input, file, created, warnings, base, CadFormat::Dxf)
}

pub fn record_progressive_format(
    doc: &mut Document,
    input: &ImportDxf,
    file: &str,
    created: &[kentos_domain::Slot],
    warnings: &[CommandWarning],
    base: u64,
    format: CadFormat,
) -> u64 {
    let input = serde_json::to_value(input).unwrap_or(Value::Null);
    crate::call::record_written(
        doc,
        format.command(),
        1,
        &input,
        &format.step_name(file),
        created,
        warnings,
        base,
    )
}

/// What the command says of a file its host read ([`execute_read`]'s
/// warnings, for a host that writes the objects itself).
pub fn warnings_of_read(read: &ImportResult) -> Vec<CommandWarning> {
    warnings_of(read)
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ImportDxf,
    read: Option<ReadDxf>,
    format: CadFormat,
) -> CommandResult<DxfImported> {
    let read = match read {
        Some(read) => {
            let checked =
                checks::revision(cx.doc, input.expected_revision.as_deref()).and_then(|()| {
                    if format == CadFormat::Ncz {
                        ncz_options(&input)?;
                        declared_elsewhere(cx.doc, &input, &read.result)?;
                    }
                    Ok(())
                });
            if let Err(stop) = checked {
                return stop.into();
            }
            read
        }
        None => {
            let checked = check_path(&input, format)
                .and_then(|()| checks::revision(cx.doc, input.expected_revision.as_deref()))
                .and_then(|()| read_file(cx.doc, &input, format));
            match checked {
                Ok(read) => read,
                Err(stop) => return stop.into(),
            }
        }
    };
    let (read, z) = match prepared(cx.doc, &input, read) {
        Ok(ready) => ready,
        Err(stop) => return stop.into(),
    };
    written_with(write(cx.doc, &input, read, format), z)
}

/// A written import's answer with what became of the Zs, and the warning when they were dropped.
fn written_with(
    mut written: CommandResult<DxfImported>,
    z: Option<ZsMoved>,
) -> CommandResult<DxfImported> {
    if let CommandResult::Completed { output, warnings } = &mut written {
        warnings.extend(import_zs::dropped(z.as_ref()));
        output.z = z;
    }
    written
}

/// What a move of a file's objects into the project's system takes from its input (docs/adr/9407 decision 32): the
/// file's system (absent: the one it declares), the objects' heights and the answer for their Zs.
#[derive(Clone, Copy, Debug, Default)]
pub struct MoveAsked<'a> {
    pub srid: Option<u32>,
    pub from_heights: Option<&'a HeightReference>,
    pub z: Option<ZMove>,
}

impl<'a> MoveAsked<'a> {
    /// What `input` asks.
    pub fn of(input: &'a ImportDxf) -> Self {
        Self {
            srid: input.srid,
            from_heights: input.from_heights.as_ref(),
            z: input.z,
        }
    }
}

/// [`move_into_project`] for the desktop's large import, written a frame at a time, and its window's own formats: what
/// became of the Zs, or why not, as the command says it (its code tells the Zs' question from a refusal).
pub fn moved_into_project(
    doc: &Document,
    asked: MoveAsked<'_>,
    result: &mut ImportResult,
) -> Result<Option<ZsMoved>, Box<kentos_commands::CommandError>> {
    move_into_project(doc, asked, result).map_err(|stop| Box::new(stop.into_error()))
}

/// What the command says of the Zs [`moved_into_project`] moved, after the read's ([`warnings_of_read`]), for a host
/// that writes the objects itself: Zs dropped (docs/adr/9407 decision 32).
pub fn warnings_of_move(z: Option<&ZsMoved>) -> Vec<CommandWarning> {
    import_zs::dropped(z).into_iter().collect()
}

/// The file's coordinates moved into the project's system (GIS-052, docs/adr/1109): from `asked.srid`, else the system
/// the file declares; exactly, points and straight-edged paths only, the rest left out and said in the report. The Zs
/// go by the rule of docs/adr/9407 decision 32 ([`import_zs`]): what became of them, none when no object moved had one.
pub(crate) fn move_into_project(
    doc: &Document,
    asked: MoveAsked<'_>,
    result: &mut ImportResult,
) -> Result<Option<ZsMoved>, Stop> {
    let srid = asked.srid;
    let settings = doc.settings();
    if !settings.has_system() {
        return Err(refuse(
            codes::CRS_MISMATCH,
            "Projenin koordinat sistemi yok (yerel proje): çevrilecek bir sistem yok. reproject vermeyin; koordinatlar olduğu gibi alınır.".into(),
            "reproject",
        ));
    }
    let Some(from_srid) = srid.or_else(|| result.declared_crs.as_ref().and_then(|d| d.srid)) else {
        return Err(refuse(
            codes::CRS_MISMATCH,
            "Dosyanın koordinat sistemi bilinmiyor: srid ile verin.".into(),
            "srid",
        ));
    };
    if from_srid == settings.srid {
        return Ok(None);
    }
    let from = kentos_project::crs::system(from_srid).and_then(|s| s.transform_system());
    let to = kentos_project::systems::own(settings).and_then(|n| n.system);
    let (Some(from), Some(to)) = (from, to) else {
        return Err(refuse(
            codes::CRS_MISMATCH,
            format!(
                "EPSG:{from_srid} ya da projenin sistemi KentOS'un çevirebildiği sistemlerde yok; dosyayı projenin sistemine çevirip verin."
            ),
            "reproject",
        ));
    };
    let with = import_zs::with_z(result.entities.iter());
    let rule = ImportZs::of(&from, &to, settings, asked.from_heights, with, asked.z)?;
    let moved = rule.reproject(result, &from, &to);
    Ok(rule.said(moved.with_z))
}
