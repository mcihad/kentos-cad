//! `file.import.gpkg` v1 (docs/adr/0502, plan/gis.md CBS-03): a GeoPackage's feature and attribute tables taken into
//! the drawing as one undo step “GeoPackage: ad.gpkg”, each row an object or a record with its lasting id
//! (`geopackage::read`). A table goes onto the layer `layers` names, else onto the drawing's layer of the same name,
//! else onto a new layer, with the table's columns as its fields, in a group named after the file. A file in another
//! coordinate system is refused unless `reproject` asks for its coordinates to be moved into the project's (the
//! project's datum choices taken; arcs and vertices the move does not reach are left out, said; the Zs by the rule of
//! docs/adr/9407 decision 32, `fromHeights` and `z`). The shared cases are
//! `fixtures/commands/v1/file.import.gpkg.json` (`scripts/fixtures/gpkg_import_cases.py`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kentos_commands::{
    CommandResult, CommandWarning, Entity, GpkgImported, GpkgTableImported, ImportGpkg,
    ImportedLayer, LayerNodeType, ZWay, ZsMoved,
};
use kentos_domain::{Document, Uuid};
use kentos_formats::reproject;

use crate::ExecutionContext;
use crate::checks::{Stop, error};
use crate::codes;
use crate::geopackage::{self, Read};
use crate::gpkg_profile::{self, Profile};
use crate::import_apply::{ImportPlan, LayerTarget, apply_import_with_uids, layer_named};
use crate::import_zs::{self, ImportZs};

/// The undo step's name: “GeoPackage: ad.gpkg”.
pub fn step_name(file: &str) -> String {
    format!("GeoPackage: {file}")
}

fn refuse(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.into())))
}

/// Checks `input`, reading the file.
pub fn validate(cx: &ExecutionContext<'_>, input: &ImportGpkg) -> CommandResult<()> {
    let mut copy = cx.doc.clone();
    crate::checks::passed(run(&mut copy, input, false))
}

/// What the import would take, writing nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &ImportGpkg) -> CommandResult<GpkgImported> {
    let mut copy = cx.doc.clone();
    match run(&mut copy, input, false) {
        Ok((mut output, warnings)) => {
            output.revision = cx.doc.revision().to_string();
            CommandResult::Completed { output, warnings }
        }
        Err(stop) => stop.into(),
    }
}

/// Takes the file in.
pub fn execute(cx: &mut ExecutionContext<'_>, input: ImportGpkg) -> CommandResult<GpkgImported> {
    // One step of the drawing and its own row in the journal (docs/adr/0253 §3, 0548 §4).
    crate::call::recorded(
        cx,
        kentos_commands::FILE_IMPORT_GPKG,
        kentos_commands::FILE_IMPORT_GPKG_VERSION,
        input,
        written_execute,
    )
}

/// [`execute`]'s write; `call::recorded` runs it as one step and journals it.
fn written_execute(
    cx: &mut ExecutionContext<'_>,
    input: ImportGpkg,
) -> CommandResult<GpkgImported> {
    crate::checks::completed_with(run(cx.doc, &input, true))
}

fn read_file(input: &ImportGpkg, area: Option<[f64; 4]>) -> Result<Read, Stop> {
    let path = Path::new(&input.path);
    if input.path.trim().is_empty() || !path.is_absolute() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "“{}” mutlak bir dosya yolu değil; okunacak dosyanın tam yolunu verin (/klasör/ad.gpkg).",
                input.path
            ),
            "path",
        ));
    }
    if path.is_dir() {
        return Err(refuse(
            codes::INVALID_FILE_PATH,
            format!(
                "{} bir klasör; okunacak GeoPackage dosyasının adını da verin.",
                input.path
            ),
            "path",
        ));
    }
    if !path.exists() {
        return Err(refuse(
            codes::FILE_NOT_FOUND,
            format!("{} yok; dosyanın yolunu denetleyin.", input.path),
            "path",
        ));
    }
    let wanted = (!input.tables.is_empty()).then_some(&input.tables[..]);
    geopackage::read_in(path, wanted, area).map_err(|why| {
        if let Some(i) = match &why {
            crate::table_fault::TableFault::Missing(t) => input.tables.iter().position(|w| w == t),
            crate::table_fault::TableFault::Unreadable(_) => None,
        } {
            refuse(
                codes::TABLE_NOT_FOUND,
                format!("{why}; dosyanın tablolarından birinin adını verin."),
                &format!("tables[{i}]"),
            )
        } else {
            refuse(
                codes::IMPORT_UNREADABLE,
                format!("{} GeoPackage olarak okunamadı: {why}", input.path),
                "path",
            )
        }
    })
}

/// The drawing's layer a table goes onto.
fn target(
    doc: &Document,
    input: &ImportGpkg,
    t: &geopackage::TableRead,
    fresh: bool,
) -> Result<LayerTarget, Stop> {
    if let Some(id) = input.layers.get(&t.name) {
        let at = format!("layers.{}", t.name);
        return match doc.layers().get(id) {
            None => Err(refuse(
                codes::LAYER_NOT_FOUND,
                format!(
                    "“{id}” kimlikli katman çizimde yok; “{}” tablosunun kayıtlarını var olan bir katmanın kimliğine yönlendirin.",
                    t.name
                ),
                &at,
            )),
            Some(node) if node.kind != LayerNodeType::Layer => Err(refuse(
                codes::NOT_A_LAYER,
                format!(
                    "“{}” bir grup; kayıtlar yalnız katmana konur. Grubun altındaki bir katmanı verin.",
                    node.name
                ),
                &at,
            )),
            Some(node) if doc.layers().is_locked(id) => Err(refuse(
                codes::LAYER_LOCKED,
                format!(
                    "“{}” katmanı kilitli; kilidi Katmanlar panelinden açın ya da başka bir katman verin.",
                    node.name
                ),
                &at,
            )),
            Some(_) => Ok(LayerTarget::Existing(id.clone())),
        };
    }
    let name = t.title.clone().unwrap_or_else(|| t.name.clone());
    if let Some(node) = layer_named(doc, &name).filter(|_| !fresh) {
        if doc.layers().is_locked(&node.id) {
            return Err(refuse(
                codes::LAYER_LOCKED,
                format!(
                    "Dosyanın “{}” tablosu çizimdeki aynı adlı “{}” katmanına gider ama o katman kilitli. Kilidi açın ya da layers ile başka bir katmana yönlendirin.",
                    t.name, node.name
                ),
                "layers",
            ));
        }
        return Ok(LayerTarget::Existing(node.id.clone()));
    }
    Ok(LayerTarget::New {
        name,
        style: Box::new(kentos_domain::default_style()),
        visible: true,
        locked: false,
        fields: t.fields.clone(),
        plot: None,
        frozen: None,
    })
}

/// The objects of the tables moved into the project's system, one by one so each keeps its id; those the move
/// leaves out are counted by why. Their Zs go by the rule of docs/adr/9407 decision 32 with the input's answers
/// ([`import_zs`]). A bound layer's (`bound`) rows move both ways as they are read and written back, its Zs as they
/// are: it is bound only where the rule passes them as they are, and refused with the reason where it would turn or
/// drop them (decision 52). What became of each table's Zs.
fn moved<'a>(
    doc: &Document,
    input: &ImportGpkg,
    from: u32,
    tables: impl Iterator<Item = &'a mut geopackage::TableRead>,
    bound: bool,
    losses: &mut BTreeSet<String>,
) -> Result<Vec<(String, Option<ZsMoved>)>, Stop> {
    let settings = doc.settings();
    let Some(to) = kentos_project::systems::own(settings).and_then(|n| n.system) else {
        return Err(refuse(
            codes::CRS_MISMATCH,
            format!(
                "Dosya EPSG:{from} sisteminde; projenin koordinat sistemi yok (yerel proje). Projeyi bir koordinat sisteminde açın."
            ),
            "reproject",
        ));
    };
    let Some(src) = kentos_project::crs::system(from).and_then(|s| s.transform_system()) else {
        return Err(refuse(
            codes::CRS_MISMATCH,
            format!(
                "Dosyanın sistemi EPSG:{from} KentOS'un kayıtlı sistemlerinde yok; dosyayı projenin sistemine çevirip verin."
            ),
            "reproject",
        ));
    };
    let tables: Vec<&mut geopackage::TableRead> = tables.collect();
    let with = import_zs::with_z(tables.iter().flat_map(|t| t.objects.iter().map(|(_, e)| e)));
    let rule = ImportZs::of(
        &src,
        &to,
        settings,
        input.from_heights.as_ref(),
        with,
        input.z,
    );
    let rule = match rule {
        Ok(r) if !bound || r.keeps() => r,
        Err(stop) if !bound => return Err(stop),
        _ => return Err(bound_zs(from, with)),
    };
    let mut said = Vec::with_capacity(tables.len());
    for t in tables {
        let mut with_z = 0u32;
        for (uid, mut e) in std::mem::take(&mut t.objects) {
            if matches!(e, Entity::Record(_)) {
                t.objects.push((uid, e));
                continue;
            }
            let had = reproject::has_z(&e);
            if had && rule.drops() {
                reproject::drop_zs(&mut e);
            }
            match reproject::move_entity_with(&mut e, &mut |at, z| {
                rule.move_point(&src, &to, at, z)
            }) {
                Ok(()) => {
                    with_z += u32::from(had);
                    t.objects.push((uid, e));
                }
                Err(Some(why)) => {
                    losses.insert(format!(
                        "çevrilemeyen nesne alınmadı: {}",
                        reproject::why(why)
                    ));
                }
                Err(None) => {
                    losses.insert(
                        "yaylı nesne çevrilmedi, alınmadı: yay sistemden sisteme kesin taşınmaz"
                            .into(),
                    );
                }
            }
        }
        said.push((t.name.clone(), rule.said(with_z).filter(|_| !bound)));
    }
    Ok(said)
}

/// Why a table of EPSG:`from` with `with` objects with Zs is not bound: the move would turn its Zs or does not know
/// their heights, and a bound layer's rows move both ways as they are (docs/adr/9407 decision 52).
fn bound_zs(from: u32, with: u32) -> Stop {
    refuse(
        codes::CRS_MISMATCH,
        format!(
            "Tablonun {with} nesnesinin Z'si var ve EPSG:{from} sisteminden projenin sistemine geçerken Z'lerin düşey sistemi değişiyor ya da kotların ne olduğu bilinmiyor. Bağlı katman satırlarını okurken ve geri yazarken Z'leri olduğu gibi taşır, çeviremez: tabloyu projenin sistemine çevirip bağlayın ya da katmanı içe alın (içe almada Z'ler sorulur)."
        ),
        "tables",
    )
}

fn run(
    doc: &mut Document,
    input: &ImportGpkg,
    write: bool,
) -> Result<(GpkgImported, Vec<CommandWarning>), Stop> {
    run_with(doc, input, false, None, write)
}

/// The import; `fresh` puts every table onto a new layer (a bound layer holds its table's objects only, docs/adr/0503);
/// `area` reads only the rows whose box meets it, in the tables' own system (a bound layer of a part, docs/adr/0510);
/// `write` writes the rejects file (`execute`).
pub(crate) fn run_with(
    doc: &mut Document,
    input: &ImportGpkg,
    fresh: bool,
    area: Option<[f64; 4]>,
    write: bool,
) -> Result<(GpkgImported, Vec<CommandWarning>), Stop> {
    let mut read = read_file(input, area)?;
    // The file's relations and layer styles (QML) (docs/adr/0627 §6, §7): another writer's relations become reference fields
    // of their tables before the tables are taken; the relations and the styles join the drawing after, in the step.
    // A bound layer (`fresh`) keeps its file's relations as they are (docs/adr/0532) and its own look.
    let path = Path::new(&input.path);
    let unreadable = |why: String| refuse(codes::IMPORT_UNREADABLE, why, "path");
    let (profile, foreign, mut left) = if fresh {
        (Profile::default(), BTreeMap::new(), Vec::new())
    } else {
        let profile = gpkg_profile::read_profile(path).map_err(unreadable)?;
        let mut left = profile.left.clone();
        let foreign = gpkg_profile::take_foreign(path, &profile, &mut read.tables, &mut left)
            .map_err(unreadable)?;
        (profile, foreign, left)
    };
    // A table that is a derivative of a drawing (docs/adr/0530): its rows are taken in as the chords they are.
    let derived: Vec<String> = crate::gis_derive::derived_tables(Path::new(&input.path))
        .into_iter()
        .filter(|(table, _)| read.tables.iter().any(|t| &t.name == table))
        .map(|(table, rec)| {
            format!(
                "“{table}” (kaynak “{}”, {} sürümü, tolerans {} m)",
                rec.source.name, rec.source.revision, rec.tolerance
            )
        })
        .collect();
    // The tables' indexes, for the layers the import makes (docs/adr/0758 §5).
    let indexes: BTreeMap<String, Vec<kentos_commands::LayerIndex>> = read
        .tables
        .iter()
        .filter(|t| !t.indexes.is_empty())
        .map(|t| (t.name.clone(), t.indexes.clone()))
        .collect();
    let (mut out, mut warnings) =
        run_read(doc, input, read, fresh, ("GeoPackage", ".gpkg"), write)?;
    if !fresh {
        take_indexes(doc, &indexes, &mut out, &mut left);
        take_profile(doc, &profile, &foreign, &mut out, &mut left);
        if !left.is_empty() {
            warnings.push(CommandWarning {
                code: codes::IMPORT_LOSSES.into(),
                message: format!(
                    "{} dosyasının ilişkilerinin ya da stillerinin bir kısmı alınmadı: {}.",
                    out.file,
                    left.join("; ")
                ),
                path: Some("path".into()),
            });
        }
    }
    if !derived.is_empty() {
        warnings.push(CommandWarning {
            code: codes::DERIVED_IMPORT.into(),
            message: format!(
                "Alınan tablolar çizimden türetilmiş GIS verisi: {}. Geometrileri kaynak yayların kirişleridir; yay olarak değil çoklu çizgi ve alan olarak alındı. Kaynak nesneler hâlâ onların çizimindedir.",
                derived.join(", ")
            ),
            path: Some("path".into()),
        });
    }
    Ok((out, warnings))
}

/// The tables' indexes on the layers the import made for them (docs/adr/0758 §5), in the import's step: an index that
/// no longer fits the layer's fields (a relation made one of them a reference) is left, and said.
fn take_indexes(
    doc: &mut Document,
    indexes: &BTreeMap<String, Vec<kentos_commands::LayerIndex>>,
    out: &mut GpkgImported,
    left: &mut Vec<String>,
) {
    let made: BTreeSet<&str> = out.layers.iter().map(|l| l.id.as_str()).collect();
    for t in &out.tables {
        let (Some(read), true) = (indexes.get(&t.table), made.contains(t.layer.as_str())) else {
            continue;
        };
        let Some(node) = doc.layers().get(&t.layer) else {
            continue;
        };
        let fits: Vec<kentos_commands::LayerIndex> = read
            .iter()
            .filter(|x| {
                kentos_commands::layer_indexes_problem(&node.fields, std::slice::from_ref(x))
                    .is_none()
            })
            .cloned()
            .collect();
        if fits.len() < read.len() {
            left.push(format!(
                "“{}” tablosunun {} dizini katmanın alanlarına uymadı",
                t.table,
                read.len() - fits.len()
            ));
        }
        let n = fits.len() as u32;
        match doc.set_layer_indexes(&t.layer, fits, crate::layers_indexes::LABEL) {
            Ok(_) => out.indexes += n,
            Err(why) => left.push(format!(
                "“{}” tablosunun dizinleri alınmadı: {}",
                t.table, why.0
            )),
        }
    }
    out.revision = doc.revision().to_string();
}

/// The file's layer styles (QML) as the looks of the layers the import made for their tables, and its relations whose two
/// tables were taken as the project's (docs/adr/0627 §6, §7), in the import's step; what was not taken in `left`.
fn take_profile(
    doc: &mut Document,
    profile: &Profile,
    foreign: &BTreeMap<String, String>,
    out: &mut GpkgImported,
    left: &mut Vec<String>,
) {
    let layers: BTreeMap<String, String> = out
        .tables
        .iter()
        .filter(|t| !t.layer.is_empty())
        .map(|t| (t.table.clone(), t.layer.clone()))
        .collect();
    let made: BTreeSet<&str> = out.layers.iter().map(|l| l.id.as_str()).collect();
    for (table, style) in &profile.styles {
        let Some(layer) = layers.get(table) else {
            continue;
        };
        // A layer of the drawing keeps its own look; only one the import made takes the file's.
        if !made.contains(layer.as_str()) {
            continue;
        }
        crate::sld::add_assets(doc, &style.assets);
        let input = kentos_commands::LayersRenderer {
            layer: layer.clone(),
            renderer: Some(style.renderer.clone()),
            expected_revision: None,
        };
        match crate::layers_renderer::style_of(doc, &input) {
            Ok(look) => {
                doc.set_layer_style(layer, look, crate::layers_renderer::LABEL);
                out.styles += 1;
                if !style.lost.is_empty() {
                    left.push(format!(
                        "“{table}” tablosunun katman stilinden (QML) alınamayanlar: {}",
                        style.lost.join(", ")
                    ));
                }
            }
            Err(why) => left.push(format!(
                "“{table}” tablosunun katman stili (QML) alınmadı: {why}"
            )),
        }
    }
    // The tables' descriptions as datasets, on the layers the import made (docs/adr/0633 §5).
    for (table, dataset) in &profile.datasets {
        let Some(layer) = layers.get(table).filter(|l| made.contains(l.as_str())) else {
            continue;
        };
        if let Some(mut info) = doc.layers().info_of(layer) {
            info.dataset = Some(dataset.clone());
            match doc.set_layer_info(layer, info, crate::datasets_edit::LABEL) {
                Ok(_) => out.datasets += 1,
                Err(why) => left.push(format!(
                    "“{table}” tablosunun veri kümesi bilgisi alınmadı: {}",
                    why.0
                )),
            }
        }
    }
    out.relations = gpkg_profile::add_relations(doc, profile, &layers, foreign, left);
    out.revision = doc.revision().to_string();
}

/// Each layer the import made, told where its objects were copied from (docs/adr/9192), in the import's step: the
/// format (`word`, as the data drivers name it), the file, its table (in a GeoPackage, or a file of several), the file's
/// SHA-256, now. A layer of the drawing the rows went onto keeps what it had.
fn stamp_origins(
    doc: &mut Document,
    path: &str,
    read: &Read,
    tables: &[GpkgTableImported],
    made: &[(String, String)],
    word: &str,
) {
    let driver = match word {
        "GeoPackage" => "gpkg",
        "GeoParquet" => "parquet",
        "CSV" => "csv",
        "FlatGeobuf" => "fgb",
        "GML" => "gml",
        _ => return,
    };
    let container = driver == "gpkg" || read.tables.len() > 1;
    let now = crate::gis_derive::utc_now();
    // To the second, as the record keeps it.
    let at = format!("{}Z", now.get(..19).unwrap_or(&now));
    if !Path::new(path).is_absolute() {
        return;
    }
    let address = path.to_owned();
    for t in tables
        .iter()
        .filter(|t| made.iter().any(|(id, _)| *id == t.layer))
    {
        let Some(mut info) = doc.layers().info_of(&t.layer) else {
            continue;
        };
        info.origin = Some(kentos_commands::LayerOrigin {
            driver: driver.to_owned(),
            address: address.clone(),
            table: container.then(|| t.table.clone()),
            sha256: Some(read.sha256.clone()),
            at: at.clone(),
        });
        // A record that does not hold (a digest of another form) is left out rather than failing the import.
        let _ = doc.set_layer_info(&t.layer, info, "Kaynağı");
    }
}

/// A file's tables, read already (a GeoPackage, a CSV: docs/adr/0522), taken into the drawing: `name` the undo step's
/// word and the file's extension its group's name drops. With `merge` a table going onto a layer of the drawing meets
/// its objects (docs/adr/0628 §5); `write` writes the rows refused to `rejects` (`execute`).
pub(crate) fn run_read(
    doc: &mut Document,
    input: &ImportGpkg,
    mut read: Read,
    fresh: bool,
    (word, ext): (&str, &str),
    write: bool,
) -> Result<(GpkgImported, Vec<CommandWarning>), Stop> {
    crate::import_merge::check_rejects_path(&input.rejects)?;
    let mut warnings = Vec::new();
    let mut losses: BTreeSet<String> = read
        .tables
        .iter()
        .flat_map(|t| t.losses.iter().cloned())
        .collect();
    // Each table's own system (gis-usage-report GIS-006, docs/adr/1072): a GeoPackage declares it per geometry
    // column, so one file may hold a table in the project's system beside one in WGS 84.
    let table_srid = |t: &geopackage::TableRead| -> Option<u32> {
        let (org, id) = read.systems.get(&t.srs_id?)?.as_ref()?;
        org.eq_ignore_ascii_case("EPSG")
            .then(|| u32::try_from(*id).ok())
            .flatten()
    };
    let srids: Vec<Option<u32>> = read.tables.iter().map(table_srid).collect();
    let declared: BTreeSet<u32> = srids.iter().flatten().copied().collect();
    let srid = declared.iter().next().copied();
    let project = doc.settings().srid;
    let mut was_moved = false;
    let mut table_zs: BTreeMap<String, ZsMoved> = BTreeMap::new();
    if declared.is_empty()
        || read
            .tables
            .iter()
            .zip(&srids)
            .any(|(t, s)| s.is_none() && t.geometry.is_some())
    {
        warnings.push(CommandWarning {
            code: codes::CRS_UNDECLARED.into(),
            message: if declared.is_empty() {
                format!(
                    "{} koordinat sistemi bildirmiyor; koordinatlar projenin sisteminde sayılıp olduğu gibi alındı.",
                    read.file
                )
            } else {
                format!(
                    "{} dosyasının bazı tabloları koordinat sistemi bildirmiyor; onların koordinatları projenin sisteminde sayılıp olduğu gibi alındı.",
                    read.file
                )
            },
            path: Some("path".into()),
        });
    }
    let foreign: BTreeSet<u32> = declared.iter().copied().filter(|&s| s != project).collect();
    if !foreign.is_empty() {
        let names = foreign
            .iter()
            .map(|s| format!("EPSG:{s}"))
            .collect::<Vec<_>>()
            .join(", ");
        // One file in one other system says it as before; several systems or the project's beside name the tables.
        let alone = foreign.len() == 1 && declared.len() == 1;
        if !input.reproject && alone {
            return Err(refuse(
                codes::CRS_MISMATCH,
                format!(
                    "{} {names} sisteminde, proje EPSG:{project}. Koordinatların projenin sistemine çevrilmesi için reproject verin ya da projeyi {names}'de açın.",
                    read.file
                ),
                "reproject",
            ));
        }
        if !input.reproject {
            let tables: Vec<&str> = read
                .tables
                .iter()
                .zip(&srids)
                .filter(|(_, s)| s.is_some_and(|s| s != project))
                .map(|(t, _)| t.name.as_str())
                .collect();
            return Err(refuse(
                codes::CRS_MISMATCH,
                format!(
                    "{} dosyasının {} tablosu {names} sisteminde, proje EPSG:{project}. Koordinatların projenin sistemine çevrilmesi için reproject verin, bu tabloları almayın ya da projeyi o sistemde açın.",
                    read.file,
                    tables
                        .iter()
                        .map(|t| format!("“{t}”"))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "reproject",
            ));
        }
        // Each foreign table moved from its own system; the project's own and the undeclared ones stay as they are.
        for from in &foreign {
            let tables = read
                .tables
                .iter_mut()
                .zip(&srids)
                .filter(|(_, s)| **s == Some(*from))
                .map(|(t, _)| t);
            table_zs.extend(
                moved(doc, input, *from, tables, fresh, &mut losses)?
                    .into_iter()
                    .filter_map(|(table, z)| z.map(|z| (table, z))),
            );
        }
        was_moved = true;
    }
    let dropped: u32 = table_zs
        .values()
        .filter(|z| z.how == ZWay::Dropped)
        .map(|z| z.objects)
        .sum();
    warnings.extend(import_zs::dropped(Some(&ZsMoved {
        how: ZWay::Dropped,
        objects: dropped,
    })));
    // The heights' system a table's compound definition names (docs/adr/0631 §4), once a system; not where the move
    // changed the Zs of a table of that system.
    for (srs, v) in &read.verticals {
        let turned = read
            .tables
            .iter()
            .any(|t| t.srs_id == Some(*srs) && import_zs::changed(table_zs.get(&t.name)));
        if turned {
            continue;
        }
        let w = crate::crs_models::vertical_said(&read.file, v.srid, &v.name, doc.settings());
        if !warnings
            .iter()
            .any(|x: &CommandWarning| x.message == w.message)
        {
            warnings.push(w);
        }
    }
    let mut layers = Vec::new();
    let mut objects: Vec<(Uuid, Entity)> = Vec::new();
    let mut updates: Vec<(kentos_domain::Slot, Entity)> = Vec::new();
    let mut merged: Vec<kentos_commands::MergeReport> = Vec::new();
    let mut rejected: Vec<crate::import_merge::Rejected> = Vec::new();
    let mut reject_columns: Vec<String> = Vec::new();
    let mut read_any = false;
    for t in &read.tables {
        if t.objects.is_empty() && !fresh {
            continue;
        }
        read_any |= !t.objects.is_empty();
        let to = target(doc, input, t, fresh)?;
        let columns: Vec<String> = t.fields.iter().map(|f| f.name.clone()).collect();
        for c in &columns {
            if !reject_columns.iter().any(|x| x.eq_ignore_ascii_case(c)) {
                reject_columns.push(c.clone());
            }
        }
        match (&input.merge, &to) {
            (Some(m), LayerTarget::Existing(id)) if !fresh => {
                let numbered: Vec<i64> = t.fids.clone();
                let mut m = crate::import_merge::merge(
                    doc, id, &t.name, &t.objects, &numbered, &columns, m, true,
                )?;
                // The rows the merge adds keep the table's name as their layer: the plan routes them.
                objects.append(&mut m.add);
                updates.append(&mut m.update);
                merged.extend(m.report);
                rejected.append(&mut m.rejected);
            }
            _ => objects.extend(t.objects.iter().cloned()),
        }
        layers.push((t.name.clone(), to));
    }
    if !read_any && !fresh {
        return Err(refuse(
            codes::NOTHING_TO_IMPORT,
            format!(
                "{} dosyasının seçilen tablolarında alınacak kayıt yok.",
                read.file
            ),
            if input.tables.is_empty() {
                "path"
            } else {
                "tables"
            },
        ));
    }
    if let Some((uid, _)) = objects.iter().find(|(u, _)| doc.slot_of(*u).is_some()) {
        // A merge gives the rows it adds free ids: only a plain import meets this.
        return Err(refuse(
            codes::ENTITY_EXISTS,
            format!(
                "Dosyadaki bir kaydın kalıcı kimliği ({uid}) çizimde zaten bir nesnenin: {} daha önce alınmış. Önceki alımı geri alın ya da başka bir çizimde açın.",
                read.file
            ),
            "path",
        ));
    }
    // One system: every new layer records it; several: each layer its table's, after the import (docs/adr/1072).
    let plan = ImportPlan {
        source_srid: (declared.len() == 1).then_some(srid).flatten(),
        label: format!("{word}: {}", read.file),
        layers,
        group: Some(read.file.trim_end_matches(ext).to_owned()),
    };
    let rejects_bytes = input
        .rejects
        .as_ref()
        .filter(|_| write)
        .map(|_| crate::import_merge::rejects_csv(&rejected, &reject_columns));
    let mut rejects_written = None;
    let applied = doc.transact(&plan.label, |doc| {
        if !updates.is_empty() {
            doc.update_many(std::mem::take(&mut updates), &plan.label);
        }
        let applied = apply_import_with_uids(doc, objects, &plan)
            .map_err(|why| refuse(codes::IMPORT_UNREADABLE, why, "path"))?;
        // A CBS project's new layer takes the type its table declares (docs/adr/1074): a POLYGON table's layer is an
        // area layer that takes no point, whatever writes it later.
        // A bound layer (`fresh`) stays of any kind: its table's later rows, a record among them, come as they are;
        // a table with rows without geometry (records) too.
        if !fresh && doc.settings().workspace == Some(kentos_commands::Workspace::Gis) {
            for t in &read.tables {
                let (Some(g), Some((_, layer))) = (
                    t.geometry
                        .as_deref()
                        .and_then(geopackage::layer_geometry_of),
                    applied.targets.iter().find(|(from, _)| *from == t.name),
                ) else {
                    continue;
                };
                if !t.objects.iter().all(|(_, e)| g.admits(e.kind())) {
                    continue;
                }
                if applied.made.iter().any(|(id, _)| id == layer) {
                    doc.set_layer_geometry(layer, Some(g), &plan.label)
                        .map_err(|r| refuse(codes::IMPORT_UNREADABLE, r.0, "path"))?;
                }
            }
        }
        if declared.len() > 1 {
            for (t, s) in read.tables.iter().zip(&srids) {
                let (Some(s), Some((_, layer))) =
                    (s, applied.targets.iter().find(|(from, _)| *from == t.name))
                else {
                    continue;
                };
                if applied.made.iter().any(|(id, _)| id == layer) {
                    doc.set_layer_source_crs(
                        layer,
                        kentos_project::wkt2::source_crs(*s),
                        &plan.label,
                    )
                    .map_err(|r| refuse(codes::IMPORT_UNREADABLE, r.0, "path"))?;
                }
            }
        }
        if let (Some(path), Some(bytes)) = (&input.rejects, &rejects_bytes) {
            rejects_written = Some(crate::import_merge::write_rejects(
                path,
                bytes,
                rejected.len() as u32,
            )?);
        }
        Ok::<_, Stop>(applied)
    })?;
    if let Some(w) = crate::import_merge::warning(&merged, &read.file) {
        warnings.push(w);
    }
    let targets: BTreeMap<&str, &str> = applied
        .targets
        .iter()
        .map(|(s, t)| (s.as_str(), t.as_str()))
        .collect();
    let skipped: u32 = read.tables.iter().map(|t| t.skipped.len() as u32).sum();
    if skipped > 0 {
        let first: Vec<String> = read
            .tables
            .iter()
            .flat_map(|t| {
                t.skipped
                    .iter()
                    .map(move |(fid, why)| format!("{} {fid}: {why}", t.name))
            })
            .take(3)
            .collect();
        losses.insert(format!("{skipped} satır alınmadı ({})", first.join("; ")));
    }
    if !losses.is_empty() {
        warnings.push(CommandWarning {
            code: codes::IMPORT_LOSSES.into(),
            message: format!(
                "{} dosyasının bazı değerleri ya da satırları olduğu gibi alınamadı: {}.",
                read.file,
                losses.iter().cloned().collect::<Vec<_>>().join("; ")
            ),
            path: Some("path".into()),
        });
    }
    let tables: Vec<GpkgTableImported> = read
        .tables
        .iter()
        .filter(|t| fresh || !t.objects.is_empty())
        .map(|t| GpkgTableImported {
            table: t.name.clone(),
            layer: targets
                .get(t.name.as_str())
                .map(|s| s.to_string())
                .unwrap_or_default(),
            read: t.read,
            objects: t.objects.len() as u32,
            records: t
                .objects
                .iter()
                .filter(|(_, e)| matches!(e, Entity::Record(_)))
                .count() as u32,
            skipped: t.skipped.len() as u32,
            z: table_zs.get(&t.name).copied(),
        })
        .collect();
    stamp_origins(doc, &input.path, &read, &tables, &applied.made, word);
    Ok((
        GpkgImported {
            file: read.file.clone(),
            bytes: read.bytes,
            sha256: read.sha256.clone(),
            srid,
            moved: was_moved,
            objects: applied.slots.len() as u32,
            tables,
            layers: applied
                .made
                .iter()
                .map(|(id, name)| ImportedLayer {
                    id: id.clone(),
                    name: name.clone(),
                })
                .collect(),
            group: applied.group.clone(),
            relations: Vec::new(),
            styles: 0,
            datasets: 0,
            indexes: 0,
            merged,
            rejects: rejects_written,
            revision: doc.revision().to_string(),
        },
        warnings,
    ))
}
