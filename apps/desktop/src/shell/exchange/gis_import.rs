//! GeoJSON, Shapefile ve KML/KMZ içe aktar (docs/adr/0046, 0053, 0222). The shared reader
//! reads the file once, off the UI thread (crates/shared/formats: geojson,
//! shp, kml), into points, lines, paths and areas with holes, their
//! attributes as text, and a report of what was converted or left out. A
//! Shapefile layer comes from its files chosen together, or from a zip
//! archive: each .shp in it is a layer, read one at a time. The window shows
//! the source's layers and where each goes (a project layer with the same
//! name, or a new layer in a group named after the file), the report, and
//! what the file says of its coordinate system: RFC 7946's WGS 84, a `crs`
//! member, a .prj or KML's WGS 84. A file in the project's system goes in
//! untouched; one in another system only when the user ticks “Projenin
//! sistemine çevir”, its objects then moved off the UI thread by the
//! command's own move (`file_import_gis::premove`, docs/adr/0222 §2) before the
//! window shows what will come in. Objects with Zs move by the heights' rule
//! (docs/adr/9407 decision 32): once the move finds them the window offers
//! what they are (Nesnelerin kotları) and the answer the command asks for when
//! their vertical datum changes (Z'ler: Çevrilsin, Bırakılsın); each choice
//! moves them again.
//! Nothing is transformed or guessed silently (CLAUDE.md §5); an import is one
//! undo step.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::widget::{Column, column, row};
use iced::{Center, Element, Fill, Length, Task};
use kentos_commands::{
    CommandResult, GeoJsonReadOptions, GisImported, HeightReference, ImportGeojson, ImportKml,
    ImportLayer, ImportMerge, ImportResult, ImportShp, MergeReport, ShapefileReadOptions, ZMove,
};
use kentos_domain::Slot;
use kentos_formats::shp;
use kentos_interaction::Level;
use kentos_native_application::file_import_gis::{Premoved, ReadGis, premove};
use kentos_native_application::{
    ExecutionContext, file_import_geojson, file_import_kml, file_import_shp,
};
use kentos_ui::label;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::table::{Column as TableColumn, Row as TableRow, Table};
use kentos_ui::widget::tree_view::{Check, check_box};
use kentos_ui::widget::{Dialog, overlay, swatch};

use super::apply;
use super::merge_form::{self, MergeEvent, MergeForm};
use super::words::{self, Kind as Line};
use super::zs;
use super::{Event as Exchange, Kind, Picked, Window, message, off_thread};
use crate::app::{App, Message};
use crate::crs::{CrsQuestion, Statement};
use crate::view::hex_color;

/// What the window's choices ask of the command of its source (docs/adr/0563 §2): the three inputs share them.
struct GisInput {
    path: String,
    /// A zip archive's layer (its path without `.shp`).
    entry: Option<String>,
    srid: Option<u32>,
    reproject: bool,
    /// What the objects' Zs are and the answer for them (docs/adr/9407 decision 32).
    from_heights: Option<HeightReference>,
    z: Option<ZMove>,
    skip_layers: Vec<String>,
    /// The drawing's layer every layer of the file goes onto, the merge's choice.
    layer: Option<String>,
    merge: Option<ImportMerge>,
    rejects: Option<String>,
}

impl GisInput {
    fn shp(&self) -> ImportShp {
        ImportShp {
            path: self.path.clone(),
            entry: self.entry.clone(),
            srid: self.srid,
            reproject: self.reproject,
            from_heights: self.from_heights.clone(),
            z: self.z,
            skip_layers: self.skip_layers.clone(),
            layers: BTreeMap::new(),
            layer: self.layer.clone(),
            group: None,
            expected_revision: None,
            merge: self.merge.clone(),
            rejects: self.rejects.clone(),
        }
    }

    fn geojson(&self) -> ImportGeojson {
        ImportGeojson {
            path: self.path.clone(),
            srid: self.srid,
            reproject: self.reproject,
            from_heights: self.from_heights.clone(),
            z: self.z,
            skip_layers: self.skip_layers.clone(),
            layers: BTreeMap::new(),
            layer: self.layer.clone(),
            group: None,
            expected_revision: None,
            merge: self.merge.clone(),
            rejects: self.rejects.clone(),
        }
    }

    fn kml(&self) -> ImportKml {
        ImportKml {
            path: self.path.clone(),
            srid: self.srid,
            reproject: self.reproject,
            from_heights: self.from_heights.clone(),
            z: self.z,
            skip_layers: self.skip_layers.clone(),
            layers: BTreeMap::new(),
            layer: self.layer.clone(),
            group: None,
            expected_revision: None,
            merge: self.merge.clone(),
            rejects: self.rejects.clone(),
        }
    }
}

/// Reads told apart: a late answer to an older read is dropped.
static READS: AtomicU64 = AtomicU64::new(0);

/// A Shapefile's parts beside its .shp, in the order the window lists them.
const PARTS: [&str; 4] = ["shx", "dbf", "prj", "cpg"];

/// What the window reads.
#[derive(Debug, Clone)]
pub enum Source {
    GeoJson(Picked),
    /// A KML file or a KMZ archive (docs/adr/0222 §3).
    Kml(Picked),
    /// The files a user chose together for one Shapefile layer.
    Shapefile(Vec<Picked>),
    /// A zipped Shapefile: the archive, its layers (paths without extension,
    /// known once it is read) and the one read when two of them share a name; else every layer is read and taken
    /// together, each with the system its .prj names (GIS-042).
    Zip {
        file: Picked,
        layers: Vec<String>,
        layer: usize,
        /// Each layer's name and the system its .prj says (“—” without one), once read.
        systems: Vec<(String, String)>,
    },
}

/// A Shapefile layer among the files a user chose together: the one .shp and
/// the .shx, .dbf, .prj and .cpg of its name (compared without case). A file of another name or
/// kind is not used, and said; two .shp files are two layers, imported one
/// at a time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Set {
    /// The .shp's name without extension: the layer's.
    pub name: String,
    /// Indices into the chosen files: the .shp, then [`PARTS`]'s.
    pub shp: usize,
    pub parts_at: [Option<usize>; 4],
    /// The extensions found (“.shp, .dbf, .shx”), in the order chosen.
    pub parts: Vec<String>,
    pub unused: Vec<String>,
}

fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default()
}

pub fn shapefile_set(files: &[Picked]) -> Result<Set, String> {
    let shps: Vec<usize> = (0..files.len())
        .filter(|i| extension(&files[*i].name) == "shp")
        .collect();
    let Some(&shp) = shps.first() else {
        return Err("Seçilen dosyalarda .shp yok. Shapefile katmanının .shp dosyasını, yanındaki .shx, .dbf, .prj ve .cpg ile birlikte seçin ya da katmanın .zip arşivini seçin.".to_owned());
    };
    if shps.len() > 1 {
        let names: Vec<&str> = shps.iter().map(|i| files[*i].name.as_str()).collect();
        return Err(format!(
            "Seçilen dosyalarda {} .shp var ({}). Bir seferde bir katman alınır: “Başka dosya…” ile bir katmanın dosyalarını seçin.",
            shps.len(),
            names.join(", ")
        ));
    }
    let name = words::base_name(&files[shp].name);
    let key = name.to_lowercase();
    let mut set = Set {
        name,
        shp,
        parts_at: [None; 4],
        parts: vec![".shp".to_owned()],
        unused: Vec::new(),
    };
    for (i, f) in files.iter().enumerate() {
        if i == shp {
            continue;
        }
        let ext = extension(&f.name);
        let part = PARTS.iter().position(|p| *p == ext);
        match part {
            Some(p)
                if words::base_name(&f.name).to_lowercase() == key && set.parts_at[p].is_none() =>
            {
                set.parts_at[p] = Some(i);
                set.parts.push(format!(".{ext}"));
            }
            _ => set.unused.push(f.name.clone()),
        }
    }
    Ok(set)
}

/// The files a Shapefile pick brings: a layer's files, or one zip archive.
pub fn shapefile_source(files: Vec<Picked>) -> Result<Source, String> {
    let has_shp = files.iter().any(|f| extension(&f.name) == "shp");
    let zips: Vec<&Picked> = files
        .iter()
        .filter(|f| extension(&f.name) == "zip")
        .collect();
    match (has_shp, zips.as_slice()) {
        (false, [zip]) => Ok(Source::Zip {
            file: (*zip).clone(),
            layers: Vec::new(),
            layer: 0,
            systems: Vec::new(),
        }),
        (false, [_, _, ..]) => Err(format!(
            "Seçilen dosyalarda {} .zip var. Bir seferde bir arşiv alınır: “Başka dosya…” ile birini seçin.",
            zips.len()
        )),
        _ => Ok(Source::Shapefile(files)),
    }
}

#[derive(Debug, Clone)]
pub struct State {
    pub(super) source: Source,
    pub(super) read: u64,
    pub(super) reading: bool,
    pub(super) result: Option<Arc<ImportResult>>,
    pub(super) failed: Option<String>,
    /// The first object with a number that is not finite: nothing is imported.
    pub(super) unusable: Option<String>,
    /// Source layer names left out by the user.
    pub(super) excluded: BTreeSet<String>,
    pub(super) crs: CrsQuestion,
    /// The objects moved into the project's system, and the move (the source
    /// system they were moved from, their Zs' answers; docs/adr/0222 §2); none
    /// until the move is asked.
    pub(super) moved: Option<(Arc<ImportResult>, Premoved)>,
    /// The move running: the read it moves, the source system it moves from
    /// and the Zs' answers. Other choices made meanwhile are not waiting for it.
    pub(super) in_flight: Option<(u64, u32, zs::Answers)>,
    /// What the objects' Zs are and the answer for them (docs/adr/9407 decision 32).
    pub(super) zs: zs::Answers,
    /// Whether the move found objects with Zs: the window then offers Nesnelerin kotları and Z'ler.
    pub(super) z_asked: bool,
    /// Why the move for the choices made now does not go, as the command says it: its code and words.
    pub(super) refused: Option<(String, String)>,
    /// What the footer says, and whether it is an error.
    pub(super) status: Option<(bool, String)>,
    /// Var olan katmanla birleştir (docs/adr/0628 §8), and while it is on what the import would do: its merges, or
    /// why it would not go in.
    pub(super) merge: MergeForm,
    pub(super) merged: Option<Result<Vec<MergeReport>, String>>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Read {
        read: u64,
        result: Result<Arc<ImportResult>, String>,
        unusable: Option<String>,
        /// A zip archive's layers, once listed, and each one's system.
        layers: Option<Vec<String>>,
        systems: Vec<(String, String)>,
    },
    /// Another layer of the zip archive.
    Layer(usize),
    Toggle(String),
    ToggleAll,
    Crs(u32),
    /// “Projenin sistemine çevir” ticked or not.
    Convert(bool),
    /// The objects moved from the system of `srid` with the Zs' `answers` (for the read `read`), or why not, as the
    /// command says it: its code and words.
    Moved {
        read: u64,
        srid: u32,
        answers: zs::Answers,
        result: Result<(Arc<ImportResult>, Premoved), (String, String)>,
    },
    /// The n-th of Nesnelerin kotları's choices.
    Heights(usize),
    /// Z'ler's answer.
    Z(ZMove),
    Another,
    Merge(MergeEvent),
    Run,
}

fn event(e: Event) -> Message {
    message(Exchange::GisImport(e))
}

impl State {
    fn geojson(&self) -> bool {
        matches!(self.source, Source::GeoJson(_))
    }

    fn kml(&self) -> bool {
        matches!(self.source, Source::Kml(_))
    }

    /// What the window imports: its title and the undo step's kind.
    fn kind(&self) -> (&'static str, &'static str) {
        match &self.source {
            Source::GeoJson(_) => ("GeoJSON içe aktar", "GeoJSON"),
            Source::Kml(_) => ("KML/KMZ içe aktar", "KML"),
            Source::Shapefile(_) | Source::Zip { .. } => ("Shapefile içe aktar", "Shapefile"),
        }
    }

    /// Whether the objects are being moved from the system chosen now, with the Zs' answers given now.
    fn moving(&self) -> bool {
        self.crs.srid.is_some_and(|at| {
            matches!(&self.in_flight, Some((read, srid, answers)) if *read == self.read && *srid == at && *answers == self.zs)
        })
    }

    /// The move made for the system and the Zs' answers chosen now, once it is done.
    fn moved_now(&self) -> Option<&(Arc<ImportResult>, Premoved)> {
        self.moved.as_ref().filter(|(_, p)| {
            Some(p.from) == self.crs.srid && p.from_heights == self.zs.heights && p.z == self.zs.z
        })
    }

    /// The objects that will come in: moved when the move is asked and done
    /// for the choices made now, else as read.
    fn effective(&self) -> Option<&Arc<ImportResult>> {
        match self.moved_now() {
            Some((moved, _)) if self.crs.convert => Some(moved),
            _ => self.result.as_ref(),
        }
    }

    /// The name the import goes by (the undo step, the new layers' group).
    fn name(&self) -> String {
        match &self.source {
            Source::GeoJson(f) | Source::Kml(f) | Source::Zip { file: f, .. } => f.name.clone(),
            Source::Shapefile(files) => match shapefile_set(files) {
                Ok(set) => format!("{}.shp", set.name),
                Err(_) => files
                    .first()
                    .map_or_else(|| "Shapefile".to_owned(), |f| f.name.clone()),
            },
        }
    }
}

/// Whether an archive's layers are taken one at a time: two share a name (in two folders: the command asks for the
/// path), or their .prj files name different systems (one system answer would place some of them wrongly, CLAUDE.md
/// §5). Otherwise every layer comes in together (GIS-042).
fn one_at_a_time(layers: &[String], systems: &[(String, String)]) -> bool {
    let mut names: Vec<String> = layers
        .iter()
        .map(|l| shp::zip_layer_name(l).to_lowercase())
        .collect();
    names.sort_unstable();
    let clash = names.windows(2).any(|w| w[0] == w[1]);
    let mut said: Vec<&str> = systems.iter().map(|(_, s)| s.as_str()).collect();
    said.sort_unstable();
    said.dedup();
    clash || said.len() > 1
}

/// Each layer of an archive and the system its .prj says, read off the UI thread (GIS-042).
fn zip_systems(bytes: &[u8], layers: &[String]) -> Vec<(String, String)> {
    layers
        .iter()
        .map(|path| {
            let name = shp::zip_layer_name(path).to_owned();
            let opts = ShapefileReadOptions {
                layer: name.clone(),
                max_entities: 1,
            };
            let system = shp::read_zip(bytes, path, &opts)
                .ok()
                .and_then(|r| r.declared_crs)
                .map_or_else(
                    || "—".to_owned(),
                    |d| d.srid.map_or(d.text.clone(), |srid| format!("EPSG:{srid}")),
                );
            (name, system)
        })
        .collect()
}

/// Reads the source (off the UI thread): the result, and a zip's layers.
fn read_source(source: &Source) -> (Result<ImportResult, String>, Option<Vec<String>>) {
    match source {
        Source::GeoJson(f) => {
            let opts = GeoJsonReadOptions {
                layer: words::base_name(&f.name),
                max_entities: 0,
            };
            (
                kentos_formats::geojson::read(&f.bytes, &opts).map_err(String::from),
                None,
            )
        }
        Source::Kml(f) => (
            kentos_formats::kml::read(&f.bytes, 0).map_err(String::from),
            None,
        ),
        Source::Shapefile(files) => {
            let result = shapefile_set(files).and_then(|set| {
                let part = |p: usize| set.parts_at[p].map(|i| &*files[i].bytes);
                let parts = shp::Files {
                    shp: &files[set.shp].bytes,
                    shx: part(0),
                    dbf: part(1),
                    prj: part(2),
                    cpg: part(3),
                };
                let opts = ShapefileReadOptions {
                    layer: set.name.clone(),
                    max_entities: 0,
                };
                shp::read(&parts, &opts).map_err(String::from)
            });
            (result, None)
        }
        Source::Zip { file, layer, .. } => match shp::zip_layers(&file.bytes) {
            Err(e) => (Err(e.into()), None),
            Ok(layers) if one_at_a_time(&layers, &zip_systems(&file.bytes, &layers)) => {
                let path = layers
                    .get(*layer)
                    .or(layers.first())
                    .cloned()
                    .unwrap_or_default();
                let opts = ShapefileReadOptions {
                    layer: shp::zip_layer_name(&path).to_owned(),
                    max_entities: 0,
                };
                (
                    shp::read_zip(&file.bytes, &path, &opts).map_err(String::from),
                    Some(layers),
                )
            }
            // Every layer of the archive at once (GIS-042): one that cannot be read is said by name and left out,
            // the others come in together.
            Ok(layers) => {
                let mut read = Vec::new();
                let mut broken = Vec::new();
                for path in &layers {
                    let opts = ShapefileReadOptions {
                        layer: shp::zip_layer_name(path).to_owned(),
                        max_entities: 0,
                    };
                    match shp::read_zip(&file.bytes, path, &opts) {
                        Ok(r) => read.push(r),
                        Err(why) => broken.push((path.clone(), why)),
                    }
                }
                if read.is_empty() {
                    let why = broken.first().map_or_else(
                        || "Arşivde Shapefile katmanı yok.".to_owned(),
                        |(p, w)| format!("“{p}” okunamadı: {w}"),
                    );
                    return (Err(why), Some(layers));
                }
                let mut one = if read.len() == 1 {
                    read.remove(0)
                } else {
                    kentos_native_application::file_import_gis::merge(read)
                };
                for (path, why) in broken {
                    one.report.notes.push(kentos_commands::ReportItem {
                        severity: None,
                        details: Vec::new(),
                        what: format!("“{}” katmanı", shp::zip_layer_name(&path)),
                        count: 1,
                        reason: format!("okunamadı ({why}); alınmaz, öbür katmanlar alınır"),
                        lines: Vec::new(),
                    });
                }
                (Ok(one), Some(layers))
            }
        },
    }
}

impl App {
    /// Where a source layer's objects go: the layer the merge chose, else the
    /// project layer of the same name (and whether it is locked), or a new one.
    fn gis_target(&self, state: &State, layer: &ImportLayer) -> (Option<String>, bool) {
        let Some(doc) = &self.document else {
            return (None, false);
        };
        if let Some(id) = state.merge.layer() {
            let locked = doc.model.layers().is_locked(&id);
            return (Some(id), locked);
        }
        match apply::layer_named(&doc.model, &layer.name) {
            Some(node) => (
                Some(node.id.clone()),
                doc.model.layers().is_locked(&node.id),
            ),
            None => (None, false),
        }
    }

    /// The layers that will be imported: chosen, and not onto a locked layer.
    fn gis_included<'a>(&self, state: &'a State) -> Vec<&'a ImportLayer> {
        state
            .effective()
            .map(|r| {
                r.layers
                    .iter()
                    .filter(|l| !state.excluded.contains(&l.name) && !self.gis_target(state, l).1)
                    .collect()
            })
            .unwrap_or_default()
    }

    pub(super) fn gis_import_picked(&mut self, source: Result<Source, String>) -> Task<Message> {
        let project = self.project_srid();
        let (source, failed) = match source {
            Ok(source) => (source, None),
            // Files without a layer: the window says why, “Başka dosya…” picks again.
            Err(e) => (Source::Shapefile(Vec::new()), Some(e)),
        };
        // The rows refused go beside the file, when it is on disk.
        let source_path = match &source {
            Source::GeoJson(f) | Source::Kml(f) | Source::Zip { file: f, .. } => f.path.clone(),
            Source::Shapefile(files) => shapefile_set(files)
                .ok()
                .and_then(|set| files[set.shp].path.clone()),
        }
        .unwrap_or_default();
        let mut state = State {
            source,
            read: READS.fetch_add(1, Ordering::Relaxed) + 1,
            reading: failed.is_none(),
            result: None,
            failed,
            unusable: None,
            excluded: BTreeSet::new(),
            crs: CrsQuestion::convertible(project),
            moved: None,
            in_flight: None,
            zs: zs::Answers::default(),
            z_asked: false,
            refused: None,
            status: None,
            merge: MergeForm::new(&source_path, false),
            merged: None,
        };
        if state.failed.is_some() {
            state.crs.declare(project, None, None);
            self.open_window(Window::GisImport(Box::new(state)));
            return Task::none();
        }
        let task = self.gis_read(&state);
        self.open_window(Window::GisImport(Box::new(state)));
        task
    }

    /// Reads the window's source off the UI thread.
    fn gis_read(&self, state: &State) -> Task<Message> {
        let source = state.source.clone();
        let read = state.read;
        off_thread(
            move || {
                let (result, layers) = read_source(&source);
                let unusable = result
                    .as_ref()
                    .ok()
                    .and_then(|r| apply::unusable(&r.entities))
                    .map(|(place, kind)| apply::unusable_text(place, kind));
                let systems = match (&source, &layers) {
                    (Source::Zip { file, .. }, Some(l)) if l.len() > 1 => {
                        zip_systems(&file.bytes, l)
                    }
                    _ => Vec::new(),
                };
                (result, unusable, layers, systems)
            },
            move |(result, unusable, layers, systems)| {
                Exchange::GisImport(Event::Read {
                    read,
                    result: result.map(Arc::new),
                    unusable,
                    layers,
                    systems,
                })
            },
        )
    }

    pub(super) fn gis_import_event(&mut self, e: Event) -> Task<Message> {
        let project = self.project_srid();
        let heights = self.project_heights();
        let Some(Window::GisImport(s)) = &mut self.exchange else {
            return Task::none();
        };
        match e {
            Event::Another => {
                let kind = if s.geojson() {
                    Kind::GeoJson
                } else if s.kml() {
                    Kind::Kml
                } else {
                    Kind::Shapefile
                };
                return self.pick(kind);
            }
            Event::Run => {
                self.run_gis_import();
                return Task::none();
            }
            Event::Read {
                read,
                result,
                unusable,
                layers,
                systems,
            } => {
                if read != s.read {
                    return Task::none();
                }
                s.reading = false;
                if let (
                    Source::Zip {
                        layers: known,
                        systems: said,
                        ..
                    },
                    Some(layers),
                ) = (&mut s.source, layers)
                {
                    *known = layers;
                    *said = systems;
                }
                let shapefile = !s.geojson();
                match result {
                    Ok(r) => {
                        let statement = Statement::of(r.declared_crs.as_ref(), shapefile);
                        s.crs.declare(project, Some(statement), r.bounds);
                        s.result = Some(r);
                    }
                    Err(e) => {
                        s.crs.declare(project, None, None);
                        s.failed = Some(e);
                    }
                }
                s.unusable = unusable;
                // A layer read again while the move is asked moves too.
                if s.crs.convert && s.result.is_some() {
                    return self.gis_move();
                }
            }
            Event::Layer(i) => {
                let Source::Zip { layer, layers, .. } = &mut s.source else {
                    return Task::none();
                };
                if *layer == i || i >= layers.len() {
                    return Task::none();
                }
                *layer = i;
                s.read = READS.fetch_add(1, Ordering::Relaxed) + 1;
                s.reading = true;
                s.result = None;
                s.failed = None;
                s.unusable = None;
                s.excluded.clear();
                s.status = None;
                s.moved = None;
                // Another layer's Zs are asked about afresh.
                s.zs = zs::Answers::default();
                s.z_asked = false;
                s.refused = None;
                let state = (**s).clone();
                return self.gis_read(&state);
            }
            Event::Toggle(name) => {
                if !s.excluded.remove(&name) {
                    s.excluded.insert(name);
                }
            }
            Event::ToggleAll => {
                if s.excluded.is_empty() {
                    if let Some(r) = &s.result {
                        s.excluded = r.layers.iter().map(|l| l.name.clone()).collect();
                    }
                } else {
                    s.excluded.clear();
                }
            }
            Event::Crs(srid) => {
                s.crs.pick(srid);
                if s.crs.convert {
                    return self.gis_move();
                }
            }
            Event::Convert(on) => {
                s.crs.convert = on;
                if on {
                    return self.gis_move();
                }
            }
            Event::Moved {
                read,
                srid,
                answers,
                result,
            } => {
                if s.in_flight
                    .as_ref()
                    .is_some_and(|(r, at, a)| (*r, *at, a) == (read, srid, &answers))
                {
                    s.in_flight = None;
                }
                if read == s.read && Some(srid) == s.crs.srid && answers == s.zs {
                    match result {
                        Ok(moved) => {
                            s.z_asked |= moved.1.zs.is_some();
                            s.moved = Some(moved);
                            s.refused = None;
                        }
                        Err((code, words)) => {
                            s.z_asked |= zs::asks(&code);
                            s.refused = Some((code, words));
                        }
                    }
                }
            }
            Event::Heights(i) => {
                if s.zs.pick_heights(heights.as_ref(), i) && s.crs.convert {
                    return self.gis_move();
                }
            }
            Event::Z(z) => {
                s.zs.z = Some(z);
                if s.crs.convert {
                    return self.gis_move();
                }
            }
            Event::Merge(e) => s.merge.apply(e),
        }
        self.gis_merge_replan();
        Task::none()
    }

    /// The merge's target and keys, and while it is on its counts: the window's import made on a copy of the drawing
    /// (docs/adr/0628 §8), the rows refused not written.
    fn gis_merge_replan(&mut self) {
        let Some(Window::GisImport(s)) = &self.exchange else {
            return;
        };
        let targets: Vec<String> = self
            .gis_included(s)
            .iter()
            .filter_map(|l| self.gis_target(s, l).0)
            .collect();
        let plan = (s.merge.on && self.gis_can_import(s))
            .then(|| self.gis_import_on_copy(s).map(|out| out.merged));
        let (Some(Window::GisImport(s)), Some(doc)) = (&mut self.exchange, &self.document) else {
            return;
        };
        s.merge
            .learn(&doc.model, targets.iter().map(String::as_str), &[]);
        s.merged = plan;
    }

    /// The window's import made on a copy of the drawing, writing no file.
    fn gis_import_on_copy(&self, s: &State) -> Result<GisImported, String> {
        let (_, mut input, read) = self.gis_prepared(s).ok_or("Dosya hazır değil.")?;
        input.rejects = None;
        let doc = self.document.as_ref().ok_or("Açık çizim yok.")?;
        let mut copy = doc.model.clone();
        let cx = &mut ExecutionContext::new(&mut copy);
        let answer = match &s.source {
            Source::Shapefile(_) | Source::Zip { .. } => {
                file_import_shp::execute_read(cx, input.shp(), read)
            }
            Source::GeoJson(_) => file_import_geojson::execute_read(cx, input.geojson(), read),
            Source::Kml(_) => file_import_kml::execute_read(cx, input.kml(), read),
        };
        match answer {
            CommandResult::Completed { output, .. } => Ok(output),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Err(zs::words(&error.message)),
            other => Err(format!("İçe aktarılamadı: {other:?}")),
        }
    }

    /// Moves the objects read into the project's system off the UI thread
    /// (docs/adr/0222 §2), once for each source system and Zs' answers chosen.
    fn gis_move(&mut self) -> Task<Message> {
        let own = self.project_system();
        let settings = self.document.as_ref().map(|d| d.settings().clone());
        let Some(Window::GisImport(s)) = &mut self.exchange else {
            return Task::none();
        };
        let (Some(result), Some(srid), Some(settings)) = (s.result.clone(), s.crs.srid, settings)
        else {
            return Task::none();
        };
        if s.moved_now().is_some() || s.moving() || s.crs.move_between(&own).is_none() {
            return Task::none();
        }
        let read = s.read;
        let name = s.name();
        let answers = s.zs.clone();
        s.in_flight = Some((read, srid, answers.clone()));
        s.refused = None;
        let asked = answers.clone();
        off_thread(
            move || {
                let mut moved = (*result).clone();
                premove(&settings, &name, srid, asked.heights, asked.z, &mut moved)
                    .map(|p| (Arc::new(moved), p))
                    .map_err(|e| (e.code, e.message))
            },
            move |result| {
                Exchange::GisImport(Event::Moved {
                    read,
                    srid,
                    answers,
                    result,
                })
            },
        )
    }

    fn gis_can_import(&self, s: &State) -> bool {
        let own = self.project_system();
        // Moved: the objects moved for the system chosen now.
        let placed =
            s.crs.matches(&own) || (s.crs.ready(&own) && !s.moving() && s.moved_now().is_some());
        !s.reading
            && s.result.is_some()
            && s.unusable.is_none()
            && !self.gis_included(s).is_empty()
            && placed
    }

    /// The input the window's choices make for the command of its source (docs/adr/0563 §2): the file's path (a zip's
    /// layer as its `entry`), the system answer when it is not the one the file or the project gives, the move when
    /// asked, and the layers left out (the ones the user took off and those whose same-named layer is locked).
    fn gis_input(&self, s: &State, original: &ImportResult) -> GisInput {
        let project = self.project_srid();
        // What the command takes by itself: the file's own system when the registry knows it, the project's when the
        // file says nothing; the user's other answer is the input's `srid`.
        let said = original
            .declared_crs
            .as_ref()
            .and_then(|d| d.srid)
            .filter(|srid| crate::crs::system(*srid).is_some());
        let inferred = if original.declared_crs.is_some() {
            said
        } else {
            Some(project)
        };
        let skip_layers: Vec<String> = original
            .layers
            .iter()
            .filter(|l| s.excluded.contains(&l.name) || self.gis_target(s, l).1)
            .map(|l| l.name.clone())
            .collect();
        let (path, entry) = match &s.source {
            Source::GeoJson(f) | Source::Kml(f) => (f.path.clone(), None),
            Source::Shapefile(files) => (
                shapefile_set(files)
                    .ok()
                    .and_then(|set| files[set.shp].path.clone()),
                None,
            ),
            // Every layer of the archive (GIS-042), one only when two share a name.
            Source::Zip {
                file,
                layers,
                layer,
                systems,
            } => (
                file.path.clone(),
                one_at_a_time(layers, systems)
                    .then(|| layers.get(*layer).cloned())
                    .flatten(),
            ),
        };
        GisInput {
            path: path.map_or_else(|| s.name(), |p| p.display().to_string()),
            entry,
            srid: s.crs.srid.filter(|chosen| Some(*chosen) != inferred),
            reproject: s.crs.convert,
            // The answers the move was made with (`Premoved`): the command takes them with it.
            from_heights: s.zs.heights.clone().filter(|_| s.crs.convert),
            z: s.zs.z.filter(|_| s.crs.convert),
            skip_layers,
            layer: s.merge.layer(),
            merge: s.merge.input(),
            rejects: s.merge.rejects(),
        }
    }

    /// What the command takes for the window as it stands: the file's name, the input and the file as the window
    /// read it (the objects moved into the project's system when the move was asked and done: `Premoved`).
    fn gis_prepared(&self, s: &State) -> Option<(String, GisInput, ReadGis)> {
        let original = s.result.clone()?;
        let name = s.name();
        let input = self.gis_input(s, &original);
        let bytes: Arc<[u8]> = match &s.source {
            Source::GeoJson(f) | Source::Kml(f) | Source::Zip { file: f, .. } => f.bytes.clone(),
            Source::Shapefile(files) => shapefile_set(files)
                .ok()
                .map_or_else(|| Arc::from(Vec::new()), |set| files[set.shp].bytes.clone()),
        };
        let mut read = match (s.moved_now(), s.crs.convert) {
            (Some((moved, p)), true) => {
                let mut read = ReadGis::of(&name, &bytes, (**moved).clone());
                read.premoved = Some(p.clone());
                read
            }
            _ => ReadGis::of(&name, &bytes, (*original).clone()),
        };
        // The Shapefile of a pick that is not on disk (its path unknown) is the file's name only.
        read.file = name.clone();
        Some((name, input, read))
    }

    fn run_gis_import(&mut self) {
        let Some(Window::GisImport(s)) = &self.exchange else {
            return;
        };
        if !self.gis_can_import(s) {
            return;
        }
        // The file as the window read it: the objects moved into the project's system off the UI thread when the
        // move was asked, the command taking that move as made (`Premoved`).
        let Some((name, input, read)) = self.gis_prepared(s) else {
            return;
        };
        let skipped = read.result.report.skipped.clone();
        let source = s.source.clone();
        let Some(doc) = &mut self.document else {
            return;
        };
        let first = doc.model.next_slot();
        let answer = {
            let cx = &mut ExecutionContext::new(&mut doc.model);
            match source {
                Source::Shapefile(_) | Source::Zip { .. } => {
                    file_import_shp::execute_read(cx, input.shp(), read)
                }
                Source::GeoJson(_) => file_import_geojson::execute_read(cx, input.geojson(), read),
                Source::Kml(_) => file_import_kml::execute_read(cx, input.kml(), read),
            }
        };
        let output = match answer {
            CommandResult::Completed { output, .. } => output,
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                if let Some(Window::GisImport(s)) = &mut self.exchange {
                    s.status = Some((true, zs::words(&error.message)));
                }
                return;
            }
            other => {
                if let Some(Window::GisImport(s)) = &mut self.exchange {
                    s.status = Some((true, format!("İçe aktarılamadı: {other:?}")));
                }
                return;
            }
        };
        let last = doc.model.next_slot();
        let slots: Vec<Slot> = (first..last)
            .filter_map(|n| u32::try_from(n).ok())
            .map(Slot)
            .filter(|slot| doc.model.get(*slot).is_some())
            .collect();
        if !slots.is_empty() {
            self.zoom_to(&slots);
        }
        let into = if output.layers.is_empty() {
            String::new()
        } else {
            format!("; {} yeni katman “{name}” grubunda", output.layers.len())
        };
        self.say(
            Level::Success,
            if output.merged.is_empty() {
                format!(
                    "“{name}”: {} nesne {} katmana alındı{into}. Tek adımda geri alınabilir.",
                    output.objects,
                    output.targets.len()
                )
            } else {
                merge_form::taken_words(&name, output.objects, &output.merged)
            },
        );
        if !skipped.is_empty() {
            let skipped: Vec<String> = skipped.iter().map(words::report_text).collect();
            self.warn(format!(
                "“{name}” içinde alınmayanlar: {}",
                skipped.join(" ")
            ));
        }
        self.close_exchange();
    }

    pub(super) fn gis_import_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let project = self.project_system();
        let facts = match (&s.result, &s.failed) {
            (Some(r), _) => words::facts(&r.report.source),
            (None, Some(_)) => "okunamadı".to_owned(),
            (None, None) => "okunuyor…".to_owned(),
        };
        let meta = match &s.source {
            Source::Shapefile(files) => match shapefile_set(files) {
                Ok(set) if facts.is_empty() => set.parts.join(", "),
                Ok(set) => format!("{} · {facts}", set.parts.join(", ")),
                Err(_) => facts,
            },
            _ => facts,
        };
        let mut body = Column::new()
            .spacing(12)
            .push(words::file_line(&s.name(), meta));
        if let Source::Zip {
            layers,
            layer,
            systems,
            ..
        } = &s.source
            && layers.len() > 1
            && one_at_a_time(layers, systems)
        {
            let pick = Select::new(
                layers.iter().map(|l| Choice::new(l.clone())),
                Some(*layer),
                |i| event(Event::Layer(i)),
            );
            body = body.push(words::field(
                "Arşivdeki katman",
                pick,
                Some(format!(
                    "Arşivde {} Shapefile katmanı var; adları çakıştığı ya da sistemleri farklı olduğu için bir seferde biri alınır. Öbürlerini sonra aynı arşivden alın: yeni katmanlar aynı gruba girer.",
                    layers.len()
                )),
            ));
        }
        body = body
            .push(self.gis_layers(s))
            // The system before the report: whether the file can go in at all is decided there.
            .push(s.crs.view(&project, &self.number_format(), |srid| {
                event(Event::Crs(srid))
            }));
        if let Some(convert) = s.crs.convert_view(&project, |on| event(Event::Convert(on))) {
            body = body.push(convert);
        }
        if s.crs.convert && s.z_asked {
            body = body.push(zs::choices(
                self.project_heights().as_ref(),
                &s.zs,
                |i| event(Event::Heights(i)),
                |z| event(Event::Z(z)),
            ));
        }
        body = body.push(s.merge.view(|e| event(Event::Merge(e))));
        body = body.push(self.gis_summary(s));
        if let Some((error, words)) = &s.status {
            body = body.push(words::text_line(
                if *error { Line::Error } else { Line::Info },
                words.clone(),
            ));
        }
        let can = self.gis_can_import(s);
        overlay::blocking(
            Dialog::new(s.kind().0)
                // As tall as its content; a long body (a file with many layers) scrolls, the buttons stay in view.
                .scroll(body)
                .action(words::ghost("Başka dosya…", Some(event(Event::Another))))
                .action(words::secondary("Vazgeç", Some(message(Exchange::Close))))
                .action(words::primary("İçe aktar", can.then(|| event(Event::Run))))
                .width(900.0)
                .max_height(820.0)
                .on_close(Some(message(Exchange::Close))),
        )
    }

    fn gis_layers<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let Some(r) = s.effective() else {
            return words::empty(if s.failed.is_some() {
                "Katman yok."
            } else {
                "Dosya okunuyor…"
            });
        };
        if r.layers.is_empty() {
            return words::empty("Dosyada alınacak nesne yok.");
        }
        let all = match s.excluded.len() {
            0 => Check::Checked,
            n if n == r.layers.len() => Check::Unchecked,
            _ => Check::Mixed,
        };
        let head = row![
            check_box(all, Some(event(Event::ToggleAll))),
            label::caption(format!("Bütün katmanlar ({})", r.layers.len())),
        ]
        .spacing(8)
        .align_y(Center);
        // An archive's layers each with the system its .prj says (GIS-042); a single file's, the file's.
        let systems: Vec<(String, String)> = match &s.source {
            Source::Zip { systems, .. } => systems.clone(),
            _ => Vec::new(),
        };
        let whole = r.declared_crs.as_ref().map_or_else(
            || "—".to_owned(),
            |d| d.srid.map_or(d.text.clone(), |srid| format!("EPSG:{srid}")),
        );
        let system_of = move |name: &str| {
            systems
                .iter()
                .find(|(n, _)| n == name)
                .map_or_else(|| whole.clone(), |(_, s)| s.clone())
        };
        let rows = r.layers.iter().map(|l| {
            let (existing, locked) = self.gis_target(s, l);
            let checked = !s.excluded.contains(&l.name) && !locked;
            let toggle = (!locked).then(|| event(Event::Toggle(l.name.clone())));
            let where_to = match (&existing, locked) {
                (Some(id), true) => format!(
                    "“{}” katmanı kilitli; alınmaz. Kilidini Katmanlar panelinden açın.",
                    self.layer_name(id)
                ),
                (Some(id), false) => format!("“{}” katmanına eklenir", self.layer_path(id)),
                (None, _) => "yeni katman".to_owned(),
            };
            TableRow::new([
                check_box(
                    if checked {
                        Check::Checked
                    } else {
                        Check::Unchecked
                    },
                    toggle,
                ),
                row![swatch(hex_color(&l.color)), label::body(l.name.clone())]
                    .spacing(6)
                    .align_y(Center)
                    .into(),
                label::body(l.count.to_string()).into(),
                label::caption(system_of(&l.name)).into(),
                if locked {
                    label::caption(where_to)
                        .style(kentos_ui::style::text::danger)
                        .into()
                } else {
                    label::caption(where_to).into()
                },
            ])
        });
        let table = words::fitted(
            Table::new([
                TableColumn::new("").width(22),
                TableColumn::new("Katman").width(Length::FillPortion(2)),
                TableColumn::new("Nesne").width(60).align_right(),
                TableColumn::new("Sistem").width(110),
                TableColumn::new("Nereye").width(Length::FillPortion(3)),
            ])
            .extend(rows),
            r.layers.len(),
        );
        column![head, table].spacing(6).width(Fill).into()
    }

    fn gis_summary<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let Some(r) = s.effective() else {
            return words::summary(vec![match &s.failed {
                Some(e) => words::text_line(Line::Error, e.clone()),
                None => words::text_line(
                    Line::Info,
                    "Dosya okunuyor; büyük dosyalar biraz sürebilir.",
                ),
            }]);
        };
        let included = self.gis_included(s);
        let chosen: BTreeSet<&str> = included.iter().map(|l| l.name.as_str()).collect();
        let mut counts = Vec::new();
        for e in &r.entities {
            if chosen.contains(e.base().layer_id.as_str()) {
                words::count(&mut counts, e.kind());
            }
        }
        let total: u32 = counts.iter().map(|(_, n)| n).sum();
        let created = included
            .iter()
            .filter(|l| self.gis_target(s, l).0.is_none())
            .count();
        let mut lines = vec![if total > 0 {
            let group = if created > 0 {
                format!(" {created} yeni katman “{}” grubunda kurulacak.", s.name())
            } else {
                String::new()
            };
            words::text_line(
                Line::Ok,
                format!(
                    "{total} nesne alınacak: {}.{group}",
                    words::kind_counts(&counts)
                ),
            )
        } else {
            words::text_line(Line::Warn, "Alınacak nesne yok; en az bir katman seçin.")
        }];
        let own = self.project_system();
        if s.crs.convert && s.crs.ready(&own) && !s.crs.matches(&own) {
            if s.moving() {
                lines.push(words::text_line(
                    Line::Info,
                    "Koordinatlar projenin sistemine çevriliyor…",
                ));
            } else if let Some((code, why)) = &s.refused {
                // The Zs' question is answered above (Nesnelerin kotları, Z'ler); another refusal is an error.
                let kind = if zs::asks(code) {
                    Line::Warn
                } else {
                    Line::Error
                };
                lines.push(words::text_line(kind, zs::words(why)));
            } else if let Some((_, p)) = s.moved_now() {
                lines.push(words::text_line(Line::Ok, "Koordinatlar projenin sistemine çevrildi; aşağıdaki sayılar çevrilmiş nesnelerindir."));
                if let Some(z) = p.zs {
                    lines.push(words::text_line(Line::Info, zs::import_line(z)));
                }
            }
        } else if !s.crs.matches(&own) {
            lines.push(words::text_line(
                Line::Warn,
                "Koordinatların sistemi projeninki değil: içe aktarma kapalı (yukarıdaki koordinat sistemi notuna bakın).",
            ));
        }
        if let Some(unusable) = &s.unusable {
            lines.push(words::text_line(Line::Error, unusable.clone()));
        }
        match &s.merged {
            Some(Ok(merged)) => {
                lines.extend(merge_form::report_lines(merged, |id| self.layer_path(id)))
            }
            Some(Err(why)) => lines.push(words::text_line(Line::Warn, why.clone())),
            None => {}
        }
        lines.extend(words::report_lines(&r.report.notes, Line::Info, 12));
        lines.extend(words::report_lines(&r.report.skipped, Line::Warn, 12));
        if let Source::Shapefile(files) = &s.source
            && let Ok(set) = shapefile_set(files)
            && !set.unused.is_empty()
        {
            lines.push(words::text_line(
                Line::Info,
                format!(
                    "Kullanılmayan dosyalar (başka katmanın ya da tanınmayan): {}.",
                    set.unused.join(", ")
                ),
            ));
        }
        if let Some(b) = &r.bounds {
            lines.push(words::text_line(
                Line::Info,
                words::extent_text(&self.number_format(), b),
            ));
        }
        words::summary(lines)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, byte: u8) -> Picked {
        Picked {
            name: name.to_owned(),
            bytes: vec![byte].into(),
            path: None,
        }
    }

    #[test]
    fn a_layer_is_the_shp_and_the_files_of_its_name_whatever_their_case() {
        let files = [
            file("Parsel.dbf", 2),
            file("PARSEL.SHP", 1),
            file("parsel.shx", 3),
            file("parsel.prj", 4),
            file("yol.dbf", 5),
            file("parsel.qmd", 6),
        ];
        let set = shapefile_set(&files).expect("a layer");
        assert_eq!(set.name, "PARSEL");
        assert_eq!(set.parts, [".shp", ".dbf", ".shx", ".prj"]);
        let byte = |i: Option<usize>| i.map(|i| files[i].bytes[0]);
        assert_eq!(files[set.shp].bytes[0], 1);
        assert_eq!(set.parts_at.map(byte), [Some(3), Some(2), Some(4), None]);
        assert_eq!(set.unused, ["yol.dbf", "parsel.qmd"]);
    }

    #[test]
    fn no_shp_asks_for_one_and_several_ask_for_one_layer_at_a_time() {
        let none = shapefile_set(&[file("a.dbf", 1), file("a.prj", 1)]).expect_err("no .shp");
        assert!(none.contains(".shp yok"), "{none}");
        let two = shapefile_set(&[file("a.shp", 1), file("b.shp", 1), file("a.dbf", 1)])
            .expect_err("two layers");
        assert!(
            two.contains("2 .shp var (a.shp, b.shp)") && two.contains("bir katman"),
            "{two}"
        );
        // The first of a repeated part is used, the second is not.
        let set = shapefile_set(&[file("a.shp", 1), file("a.dbf", 7), file("A.DBF", 8)])
            .expect("a layer");
        assert_eq!(set.parts_at[1], Some(1));
        assert_eq!(set.unused, ["A.DBF"]);
    }

    #[test]
    fn one_zip_without_a_shp_is_an_archive_and_two_are_refused() {
        assert!(matches!(
            shapefile_source(vec![file("katmanlar.ZIP", 1)]),
            Ok(Source::Zip { .. })
        ));
        // With a .shp the files are the layer; the archive is one of the files not used.
        assert!(matches!(
            shapefile_source(vec![file("a.shp", 1), file("a.zip", 1)]),
            Ok(Source::Shapefile(_))
        ));
        let two = shapefile_source(vec![file("a.zip", 1), file("b.zip", 1)]).expect_err("two");
        assert!(two.contains("2 .zip var"), "{two}");
    }
}
