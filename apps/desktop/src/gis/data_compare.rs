//! Veri karşılaştır (docs/adr/0179): two sides, each a layer, a group or a
//! whole drawing (the old one may come from another drawing file), paired and
//! compared by the core (`kentos_geometry_core::ops::compare`): the
//! rows' words, the report, and Farkları çizime yaz, which
//! writes the differences' copies into a “Karşılaştırma” group in one undo
//! step “Veri karşılaştır”.
//!
//! A row is a source's record when its side is a data layer (docs/adr/9359): the outcome keeps each object's layer and
//! key, so pressing a row frames that record on the map and chooses it in the layer's table (Öznitelikler shows it),
//! Tabloda aç opens the table at it, and the row's detail lists every field by its name, the old and the new value
//! side by side. With no difference the list says so with the way back to every row, and Farkları çizime yaz is off
//! with its reason; not yet compared, could not compare and compared-without-differences are told apart.

mod detail;

use crate::gis;
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

use iced::widget::{Column, container, row, text};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{CommandResult, EntitiesCreate, Entity, LayerNode, LayerNodeType};
use kentos_domain::{NewLayer, Slot};
use kentos_geometry_core::display::fixed_comma;
use kentos_geometry_core::ops::compare::{self, Attrs, Matching, Member, Row, Settings, Status};
use kentos_interaction::layer_move::new_object;
use kentos_interaction::{Level, ViewChange};
use kentos_native_application::{ExecutionContext, create};
use kentos_ui::label;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Dialog as Frame, Segmented};

use crate::app::{App, Dialog, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Veri karşılaştır (docs/adr/0179).
    command_row!("data.compare", |app, _id| app.open_data_compare()),
];

/// The window's title, which a trace names it by.
pub const COMPARE_TITLE: &str = "Veri karşılaştır";
const SEARCH: &str = "Arama uzaklığı (m)";
const TOLERANCE: &str = "Tolerans (m)";
const ONLY: &str = "Yalnız farklar";
const COMPARE: &str = "Karşılaştır";
const FROM_FILE: &str = "Dosyadan…";
const COPY: &str = "Panoya kopyala";
const SAVE: &str = "CSV olarak kaydet…";
const WRITE: &str = "Farkları çizime yaz";
const CLOSE: &str = "Kapat";
const OLD_DATE: &str = "Eski tarih";
const NEW_DATE: &str = "Yeni tarih";

/// A finding's words.
pub fn status_words(s: Status) -> &'static str {
    match s {
        Status::Same => "Aynı",
        Status::Geometry => "Geometrisi değişti",
        Status::Attributes => "Öznitelikleri değişti",
        Status::Both => "Geometrisi ve öznitelikleri değişti",
        Status::Added => "Eklenen",
        Status::Removed => "Silinen",
        Status::Key => "Anahtar sorunu",
    }
}

/// How the window pairs, as the segmented control says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pairing {
    Location,
    Key,
}

impl std::fmt::Display for Pairing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Pairing::Location => "Konumla",
            Pairing::Key => "Anahtar alanla",
        })
    }
}

/// A side's drawing: another read from a file (the open one is the app's).
#[derive(Debug, Clone)]
pub struct Other {
    name: String,
    tree: Vec<LayerNode>,
    entities: Vec<Entity>,
    /// Each object's source record (its data layer and key), none for a drawing object (docs/adr/9359).
    keys: Vec<Option<(String, i64)>>,
    system: String,
}

/// A drawing read from a file as Eski veri: its objects and its data layers' rows read from their sources (docs/adr/9353:
/// a data layer's rows are its source's, not the drawing's objects); a source that cannot be read refuses, named.
fn other_of(name: &str, model: &kentos_domain::Document) -> Result<Other, String> {
    let mut entities: Vec<Entity> = model.entities().cloned().collect();
    let mut keys: Vec<Option<(String, i64)>> = vec![None; entities.len()];
    for node in model
        .layers()
        .leaves()
        .into_iter()
        .filter(|l| l.data.is_some())
    {
        let held = model.data_hidden(&node.id);
        let read =
            kentos_native_application::data_write::all_rows(node, model.settings(), &held, &|| {
                false
            })
            .map_err(|why| {
                format!(
                    "“{name}” dosyasının “{}” katmanının kaynağı okunamadı: {why}.",
                    node.name
                )
            })?;
        for (key, e) in read.rows {
            keys.push(Some((node.id.clone(), key)));
            entities.push(e);
        }
    }
    Ok(Other {
        name: name.to_owned(),
        tree: model.layers().nodes().to_vec(),
        entities,
        keys,
        system: system_of(model.settings()),
    })
}

/// A side's objects and the tree their layers are in.
struct Side<'a> {
    tree: &'a [LayerNode],
    entities: Vec<&'a Entity>,
    /// Each object's source record, in `entities`' order (docs/adr/9359).
    keys: Vec<Option<(String, i64)>>,
    system: String,
    here: bool,
    name: String,
    /// A layer's or a group's id; none, the whole drawing.
    node: Option<&'a str>,
    /// The moment its temporal layers are seen at (docs/adr/0210 §8).
    at: Option<f64>,
}

/// The comparison's rows with the two sides' objects they index.
#[derive(Debug, Clone)]
pub struct Outcome {
    rows: Vec<Row>,
    old: Vec<Entity>,
    new: Vec<Entity>,
    old_tree: Vec<LayerNode>,
    new_tree: Vec<LayerNode>,
    old_here: bool,
    key: Option<String>,
    /// Each side's objects' source records (a data layer and the row's key), in `old`'s and `new`'s order.
    old_keys: Vec<Option<(String, i64)>>,
    new_keys: Vec<Option<(String, i64)>>,
}

/// The window.
#[derive(Debug, Clone)]
pub struct Window {
    other: Option<Other>,
    old_here: bool,
    old_node: String,
    new_node: String,
    pairing: Pairing,
    key: String,
    search: String,
    tolerance: String,
    ignored: BTreeSet<String>,
    only_diffs: bool,
    outcome: Option<Outcome>,
    /// The outcome was made with other inputs than the window's now (GIS-056): it is shown as such and neither copied,
    /// saved nor written until Karşılaştır runs again. Yalnız farklar only filters what is shown: it leaves it fresh.
    stale: bool,
    /// The sides' dates as written (docs/adr/0210 §8): empty, every object.
    old_date: String,
    new_date: String,
    /// The row chosen in the list, by its place among those shown: its detail under the list (docs/adr/9359).
    chosen: Option<usize>,
    /// Why the last Karşılaştır could not compare (a source not read, a setting): said in the list's place.
    failed: Option<String>,
}

/// What a window opened for a purpose starts with (Zamanı karşılaştır,
/// Senaryoyu karşılaştır, a revision; docs/adr/0210 §8).
#[derive(Debug, Clone, Default)]
pub struct Preset {
    /// Eski veri from another drawing (a revision's).
    pub other: Option<Other>,
    pub old_node: Option<String>,
    pub new_node: Option<String>,
    pub old_date: String,
    pub new_date: String,
    /// Anahtar alanla, by this field.
    pub key: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// Eski veri: this drawing (true) or the file read.
    Source(bool),
    /// Eski veri: the drawing open in another tab, by its session (docs/adr/9353).
    Tab(u64),
    FromFile,
    FilePicked(Option<PathBuf>),
    OldNode(String),
    NewNode(String),
    Pairing(Pairing),
    Key(String),
    Search(String),
    Tolerance(String),
    OldDate(String),
    NewDate(String),
    /// A field compared (true) or left out.
    Field(String, bool),
    OnlyDiffs(bool),
    Compare,
    /// A row of the list (its index among those shown): chosen, its record shown on the map.
    Show(usize),
    /// Haritada göster: the chosen row's record framed and chosen again.
    Map,
    /// Tabloda aç: the chosen row's layer's table, at its record.
    Table,
    Copy,
    Save,
    Saved(Option<PathBuf>),
    Write,
    Close,
}

fn msg(event: Event) -> Message {
    Message::Gis(gis::Event::DataCompare(event))
}

fn walk<'a>(nodes: &'a [LayerNode], above: &[String], out: &mut Vec<(&'a LayerNode, String)>) {
    for n in nodes {
        let mut path = above.to_vec();
        path.push(n.name.clone());
        out.push((n, path.join(" / ")));
        walk(&n.children, &path, out);
    }
}

/// A side's choices: the whole drawing, then every group and layer by its path.
fn node_choices(tree: &[LayerNode]) -> Vec<(String, String)> {
    let mut all = Vec::new();
    walk(tree, &[], &mut all);
    std::iter::once((String::new(), "Bütün çizim".to_owned()))
        .chain(all.into_iter().map(|(n, path)| (n.id.clone(), path)))
        .collect()
}

/// The layers under a node (itself when a layer); every layer for the whole drawing.
fn layers_of(tree: &[LayerNode], node: Option<&str>) -> HashSet<String> {
    fn take(n: &LayerNode, out: &mut HashSet<String>) {
        if n.kind == LayerNodeType::Layer {
            out.insert(n.id.clone());
        }
        for c in &n.children {
            take(c, out);
        }
    }
    let mut out = HashSet::new();
    let mut all = Vec::new();
    walk(tree, &[], &mut all);
    match node {
        None => tree.iter().for_each(|n| take(n, &mut out)),
        Some(id) => {
            if let Some((n, _)) = all.iter().find(|(n, _)| n.id == id) {
                take(n, &mut out);
            }
        }
    }
    out
}

/// The objects on the layers under a node (none: the whole drawing), in their
/// order; at a moment, its temporal layers' objects shown then (docs/adr/0210 §8).
fn objects_under<'e>(
    tree: &[LayerNode],
    all: Vec<&'e Entity>,
    node: &str,
    at: Option<f64>,
) -> Vec<&'e Entity> {
    let layers = layers_of(tree, (!node.is_empty()).then_some(node));
    let list: Vec<&Entity> = all
        .into_iter()
        .filter(|e| layers.contains(&e.base().layer_id))
        .collect();
    let Some(at) = at else {
        return list;
    };
    let mut nodes = Vec::new();
    walk(tree, &[], &mut nodes);
    let rules: std::collections::HashMap<&str, &kentos_commands::LayerTime> = nodes
        .iter()
        .filter(|(n, _)| n.kind == LayerNodeType::Layer && layers.contains(&n.id))
        .filter_map(|(n, _)| n.time.as_ref().map(|t| (n.id.as_str(), t)))
        .collect();
    let window = kentos_geometry_core::time::Window::Instant(at);
    list.into_iter()
        .filter(|e| {
            let Some(rule) = rules.get(e.base().layer_id.as_str()) else {
                return true;
            };
            let a = &e.base().attrs;
            let core = kentos_geometry_core::time::Rule {
                ranged: rule.end.is_some(),
                cumulative: rule.cumulative,
            };
            let read = |k: Option<&String>| {
                k.and_then(|k| a.get(k))
                    .map_or(kentos_geometry_core::time::Read::Empty, |v| {
                        kentos_geometry_core::time::read(v)
                    })
            };
            let end = if core.ranged {
                read(rule.end.as_ref())
            } else {
                kentos_geometry_core::time::Read::Empty
            };
            kentos_geometry_core::time::object_time(core, read(Some(&rule.start)), end)
                .is_none_or(|t| kentos_geometry_core::time::shows(&t, &window))
        })
        .collect()
}

/// [`objects_under`] with each object's source record carried along.
/// Objects with their data row's layer and key, where they have one.
type Keyed<'e> = Vec<(&'e Entity, Option<(String, i64)>)>;

fn keyed<'e>(tree: &[LayerNode], all: Keyed<'e>, node: &str, at: Option<f64>) -> Keyed<'e> {
    let kept: HashSet<*const Entity> =
        objects_under(tree, all.iter().map(|(e, _)| *e).collect(), node, at)
            .into_iter()
            .map(|e| e as *const Entity)
            .collect();
    all.into_iter()
        .filter(|(e, _)| kept.contains(&(*e as *const Entity)))
        .collect()
}

/// A date field's moment: none when empty, an error when it does not read.
fn date_of(words: &str, field: &str) -> Result<Option<f64>, String> {
    match kentos_geometry_core::time::read(words.trim()) {
        kentos_geometry_core::time::Read::Empty => Ok(None),
        kentos_geometry_core::time::Read::Moment(t) => Ok(Some(t)),
        kentos_geometry_core::time::Read::Unreadable => Err(format!(
            "{field} okunamadı: “{}”. Tarihi 05.03.2024 ya da 2024-03-05 gibi yazın ya da boş bırakın.",
            words.trim()
        )),
    }
}

/// A layer's path in a tree.
fn path_of(tree: &[LayerNode], id: &str) -> String {
    let mut all = Vec::new();
    walk(tree, &[], &mut all);
    all.into_iter()
        .find(|(n, _)| n.id == id)
        .map_or_else(|| id.to_owned(), |(_, p)| p)
}

/// The attribute fields of the sides' objects, each once, in the order of
/// their characters' codes (as the core's rows).
fn fields_of(sides: &[&Side<'_>]) -> Vec<String> {
    let mut out: BTreeSet<String> = BTreeSet::new();
    for s in sides {
        for e in &s.entities {
            out.extend(e.base().attrs.keys().cloned());
        }
    }
    out.into_iter().collect()
}

/// A project's coordinate system as the comparison checks it: the EPSG code,
/// or its own definition.
fn system_of(settings: &kentos_commands::ProjectSettings) -> String {
    match &settings.custom_crs {
        Some(def) => serde_json::to_string(def).unwrap_or_default(),
        None => settings.srid.to_string(),
    }
}

/// “1 eklenen, 1 silinen, 4 değişen, 2 aynı, 1 anahtar sorunu”: the counts that are not naught.
pub fn counts_text(rows: &[Row]) -> String {
    let count = |f: &dyn Fn(Status) -> bool| rows.iter().filter(|r| f(r.status)).count();
    let words = [
        (count(&|s| s == Status::Added), "eklenen"),
        (count(&|s| s == Status::Removed), "silinen"),
        (
            count(&|s| matches!(s, Status::Geometry | Status::Attributes | Status::Both)),
            "değişen",
        ),
        (count(&|s| s == Status::Same), "aynı"),
        (count(&|s| s == Status::Key), "anahtar sorunu"),
    ];
    let said: Vec<String> = words
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, w)| format!("{n} {w}"))
        .collect();
    if said.is_empty() {
        "karşılaştırılacak nesne yok: iki tarafta da seçilen katmanlarda nesne ya da satır bulunmadı".to_owned()
    } else {
        said.join(", ")
    }
}

/// The report's header (the window's columns too).
pub const REPORT_HEADER: [&str; 7] = [
    "Durum",
    "Tür",
    "Anahtar",
    "Eski katman",
    "Yeni katman",
    "Konum farkı (m)",
    "Değişen alanlar",
];

/// A row's words: Durum, Tür, Anahtar, Eski katman, Yeni katman, Konum farkı, Değişen alanlar.
fn row_words(o: &Outcome, row: &Row, metres: &dyn Fn(f64) -> String) -> Vec<String> {
    let a = row.old.map(|i| &o.old[i]);
    let b = row.new.map(|i| &o.new[i]);
    let either = b.or(a);
    vec![
        status_words(row.status).to_owned(),
        either.map_or_else(String::new, |e| {
            crate::selecting::kind_title(e.kind()).to_owned()
        }),
        match (&o.key, either) {
            (Some(k), Some(e)) => e.base().attrs.get(k).cloned().unwrap_or_default(),
            // Paired by location: the sources' records (docs/adr/9359).
            _ => detail::record_words(
                row.old.and_then(|i| o.old_keys[i].as_ref()),
                row.new.and_then(|i| o.new_keys[i].as_ref()),
            ),
        },
        a.map_or_else(String::new, |e| path_of(&o.old_tree, &e.base().layer_id)),
        b.map_or_else(String::new, |e| path_of(&o.new_tree, &e.base().layer_id)),
        row.distance.map_or_else(String::new, metres),
        row.fields.join(", "),
    ]
}

/// The report's rows: the header, then every row (the decimal comma, as the CSV file takes it).
fn report_rows(o: &Outcome, only_diffs: bool) -> Vec<Vec<String>> {
    let mut out = vec![REPORT_HEADER.iter().map(|h| (*h).to_owned()).collect()];
    for row in o
        .rows
        .iter()
        .filter(|r| !only_diffs || r.status != Status::Same)
    {
        out.push(row_words(o, row, &|m| fixed_comma(m, 3)));
    }
    out
}

impl App {
    /// Veri karşılaştır (`data.compare`): the window, Eski the first layer
    /// that is not the active one, Yeni the active layer.
    pub(crate) fn open_data_compare(&mut self) {
        self.open_data_compare_with(Preset::default());
    }

    /// Revizyonla karşılaştır (docs/adr/0210 §8): a revision's or a
    /// checkpoint's drawing, downloaded to `path`, as Eski veri; Yeni the open
    /// drawing; both sides the whole drawing. The file is read, then removed.
    pub(crate) fn compare_with_file(&mut self, name: &str, path: &std::path::Path) {
        let read = crate::document::Document::read(path);
        let _ = std::fs::remove_file(path);
        match read {
            Ok(read) => {
                let other = match other_of(name, &read.model) {
                    Ok(o) => o,
                    Err(why) => {
                        self.warn(why);
                        return;
                    }
                };
                self.open_data_compare_with(Preset {
                    other: Some(other),
                    old_node: Some(String::new()),
                    new_node: Some(String::new()),
                    ..Preset::default()
                });
            }
            Err(why) => self.warn(why),
        }
    }

    /// The window as a purpose opens it (Zamanı karşılaştır, Senaryoyu
    /// karşılaştır, a revision; docs/adr/0210 §8): what the preset gives, the rest as Veri karşılaştır's.
    pub(crate) fn open_data_compare_with(&mut self, preset: Preset) {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        let layers = doc.model.layers();
        let active = layers.active().to_owned();
        let mut all = Vec::new();
        walk(layers.nodes(), &[], &mut all);
        let first = all
            .iter()
            .find(|(n, _)| n.kind == LayerNodeType::Layer && n.id != active)
            .map(|(n, _)| n.id.clone())
            .unwrap_or_default();
        let old_here = preset.other.is_none();
        self.gis.data_compare = Some(Window {
            other: preset.other,
            old_here,
            old_node: preset.old_node.unwrap_or(first),
            new_node: preset.new_node.unwrap_or(active),
            pairing: if preset.key.is_some() {
                Pairing::Key
            } else {
                Pairing::Location
            },
            key: preset.key.unwrap_or_default(),
            search: "1".to_owned(),
            tolerance: "0.001".to_owned(),
            ignored: BTreeSet::new(),
            only_diffs: true,
            outcome: None,
            stale: false,
            old_date: preset.old_date,
            new_date: preset.new_date,
            chosen: None,
            failed: None,
        });
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::DataCompare));
    }

    /// The two sides as the window sets them; `rows`: the open drawing with its data layers' rows (docs/adr/9353), its
    /// side's objects then.
    fn compare_sides<'a>(
        &'a self,
        copy: Option<&'a crate::exchange::source_copy::SourceCopy>,
    ) -> Option<(Side<'a>, Side<'a>)> {
        let (Some(w), Some(doc)) = (&self.gis.data_compare, &self.document) else {
            return None;
        };
        let model = copy.map_or(&doc.model, |c| &c.doc);
        let here_tree = model.layers().nodes();
        let here_system = system_of(model.settings());
        // A data layer's row in the open drawing's copy: its layer and key by the copy's slot (docs/adr/9359).
        let here_key = |e: &Entity| copy.and_then(|c| c.rows.get(&e.base().id).cloned());
        let (old_tree, old_all, old_system, old_name): (&[LayerNode], Keyed, String, String) =
            match (&w.other, w.old_here) {
                (Some(o), false) => (
                    &o.tree,
                    o.entities.iter().zip(o.keys.iter().cloned()).collect(),
                    o.system.clone(),
                    o.name.clone(),
                ),
                _ => (
                    here_tree,
                    model.entities().map(|e| (e, here_key(e))).collect(),
                    here_system.clone(),
                    "Bu çizim".to_owned(),
                ),
            };
        let old_at = date_of(&w.old_date, OLD_DATE).ok().flatten();
        let new_at = date_of(&w.new_date, NEW_DATE).ok().flatten();
        let old_keyed = keyed(old_tree, old_all, &w.old_node, old_at);
        let new_keyed = keyed(
            here_tree,
            model.entities().map(|e| (e, here_key(e))).collect(),
            &w.new_node,
            new_at,
        );
        let old = Side {
            tree: old_tree,
            entities: old_keyed.iter().map(|(e, _)| *e).collect(),
            keys: old_keyed.into_iter().map(|(_, k)| k).collect(),
            system: old_system,
            here: w.old_here || w.other.is_none(),
            name: old_name,
            node: (!w.old_node.is_empty()).then_some(w.old_node.as_str()),
            at: old_at,
        };
        let new = Side {
            tree: here_tree,
            entities: new_keyed.iter().map(|(e, _)| *e).collect(),
            keys: new_keyed.into_iter().map(|(_, k)| k).collect(),
            system: here_system,
            here: true,
            name: "Bu çizim".to_owned(),
            node: (!w.new_node.is_empty()).then_some(w.new_node.as_str()),
            at: new_at,
        };
        Some((old, new))
    }

    /// Why the sides cannot be compared, or none.
    fn compare_refused(old: &Side<'_>, new: &Side<'_>) -> Option<String> {
        // The same layers at two different dates are two states of them (docs/adr/0210 §8).
        let dated = matches!((old.at, new.at), (Some(a), Some(b)) if a != b);
        if old.here && new.here && !dated {
            let a = layers_of(old.tree, old.node);
            let b = layers_of(new.tree, new.node);
            if a.iter().any(|id| b.contains(id)) {
                return Some(
                    "Eski ve Yeni aynı katmanları içeriyor; ayrı katmanlar ya da gruplar seçin ya da iki tarafa farklı tarihler yazın."
                        .to_owned(),
                );
            }
        }
        (old.system != new.system).then(|| {
            format!(
                "“{}” başka bir koordinat sisteminde; dönüştürme yapılmaz. Bu çizimle aynı koordinat sistemindeki bir çizim seçin.",
                old.name
            )
        })
    }

    /// Compares the sides as the window sets them; the outcome, or why not.
    fn run_compare(&self) -> Result<Outcome, String> {
        let Some(w) = &self.gis.data_compare else {
            return Err("Açık çizim yok.".to_owned());
        };
        date_of(&w.old_date, OLD_DATE)?;
        date_of(&w.new_date, NEW_DATE)?;
        // The open drawing's data layers are read with their rows (docs/adr/9353); while they are read, said so.
        let rows = self.source_copy();
        if let Some(r) = rows.as_ref().filter(|r| !r.reading.is_empty()) {
            return Err(format!(
                "Kaynaktan okunuyor: {}. Satırlar okununca karşılaştırın.",
                r.reading.join(", ")
            ));
        }
        if let Some((name, why)) = rows.as_ref().and_then(|r| r.failed.first()) {
            return Err(format!(
                "“{name}” katmanının kaynağı okunamadı: {why}. Karşılaştırma yapılmadı."
            ));
        }
        let Some((old, new)) = self.compare_sides(rows.as_deref()) else {
            return Err("Açık çizim yok.".to_owned());
        };
        if let Some(why) = Self::compare_refused(&old, &new) {
            return Err(why);
        }
        if w.pairing == Pairing::Key && w.key.is_empty() {
            return Err(
                "Anahtar alanı seçin: eşleşen nesnelerde aynı değeri taşıyan öznitelik.".to_owned(),
            );
        }
        let number = |t: &str| t.trim().replace(',', ".").parse::<f64>().ok();
        let (Some(search), Some(tolerance)) = (number(&w.search), number(&w.tolerance)) else {
            return Err(
                "Arama uzaklığı ve tolerans sıfır ya da artı birer sayı olmalı (metre).".to_owned(),
            );
        };
        if !(search >= 0.0 && tolerance >= 0.0) {
            return Err(
                "Arama uzaklığı ve tolerans sıfır ya da artı birer sayı olmalı (metre).".to_owned(),
            );
        }
        let member = |e: &Entity| Member {
            shape: kentos_native_application::geometry::shape(e),
            attrs: Attrs(
                e.base()
                    .attrs
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            ),
        };
        let a: Vec<Member> = old.entities.iter().map(|e| member(e)).collect();
        let b: Vec<Member> = new.entities.iter().map(|e| member(e)).collect();
        let settings = Settings {
            matching: match w.pairing {
                Pairing::Location => Matching::Location,
                Pairing::Key => Matching::Key,
            },
            key: (w.pairing == Pairing::Key).then(|| w.key.clone()),
            search,
            tolerance,
            ignore: Some(w.ignored.iter().cloned().collect()),
        };
        let rows = compare::compare(&a, &b, &settings);
        Ok(Outcome {
            rows,
            old: old.entities.iter().map(|e| (*e).clone()).collect(),
            new: new.entities.iter().map(|e| (*e).clone()).collect(),
            old_tree: old.tree.to_vec(),
            new_tree: new.tree.to_vec(),
            old_here: old.here,
            key: settings.key,
            old_keys: old.keys.clone(),
            new_keys: new.keys.clone(),
        })
    }

    /// Farkları çizime yaz: a “Karşılaştırma” group (a name of its own) with a
    /// layer for each kind of difference there is — Eklenen (green), Silinen
    /// (red), Değişen (yellow) — holding the copies of the new side's added and
    /// changed objects and the old side's removed ones, with their own
    /// properties; one undo step “Veri karşılaştır”. An insert of a block this
    /// drawing lacks is left out and said. Whether it wrote.
    fn write_differences(&mut self) -> bool {
        if let Some(locked) = self.tree_locked() {
            self.warn(locked);
            return false;
        }
        let Some(o) = self
            .gis
            .data_compare
            .as_ref()
            .and_then(|w| w.outcome.clone())
        else {
            return false;
        };
        let Some(doc) = self.document.as_ref() else {
            return false;
        };
        let model = &doc.model;
        let pick = |pred: &dyn Fn(Status) -> bool, old: bool| -> Vec<Entity> {
            o.rows
                .iter()
                .filter(|r| pred(r.status))
                .filter_map(|r| {
                    if old {
                        r.old.map(|i| o.old[i].clone())
                    } else {
                        r.new.map(|i| o.new[i].clone())
                    }
                })
                .collect()
        };
        let sets = [
            ("Eklenen", "#5FBF77", pick(&|s| s == Status::Added, false)),
            ("Silinen", "#E5484D", pick(&|s| s == Status::Removed, true)),
            (
                "Değişen",
                "#F2C94C",
                pick(
                    &|s| matches!(s, Status::Geometry | Status::Attributes | Status::Both),
                    false,
                ),
            ),
        ];
        let kept: Vec<(&str, &str, Vec<Entity>)> = sets
            .into_iter()
            .map(|(name, color, list)| {
                let fit: Vec<Entity> = list
                    .into_iter()
                    .filter(|e| match e {
                        Entity::Insert(i) => model.block(i.block).is_some(),
                        _ => true,
                    })
                    .collect();
                (name, color, fit)
            })
            .collect();
        let total: usize = kept.iter().map(|(_, _, l)| l.len()).sum();
        let all: usize = o
            .rows
            .iter()
            .filter(|r| r.status != Status::Same && r.status != Status::Key)
            .count();
        let skipped = all - total;
        if total == 0 {
            self.say(Level::Info, "Yazılacak fark yok: bütün nesneler aynı.");
            return false;
        }
        let Some(doc) = self.document.as_mut() else {
            return false;
        };
        let model = &mut doc.model;
        let group_name = model.layers().unique_name("Karşılaştırma");
        let step = model.begin_group("Veri karşılaştır");
        let group = match model.add_layer(NewLayer::group(group_name.clone()), None, false) {
            Ok(id) => id,
            Err(refused) => {
                model.cancel_group(step);
                self.warn(refused.to_string());
                return false;
            }
        };
        let mut warnings = Vec::new();
        let mut said = Vec::new();
        // What the copy cannot carry (a plan object is written by its own command), by kind: said, not counted.
        let mut unwritten: std::collections::BTreeMap<&'static str, usize> = Default::default();
        let mut written = 0;
        for (name, color, list) in &kept {
            let mut objects = Vec::new();
            for e in list {
                match new_object(e) {
                    Some(o) => objects.push(o),
                    None => *unwritten.entry(kentos_forms::kind_label(e)).or_default() += 1,
                }
            }
            if objects.is_empty() {
                continue;
            }
            let mut new = NewLayer::layer(*name);
            new.style.color = (*color).to_owned();
            let layer = match model.add_layer(new, Some(&group), false) {
                Ok(id) => id,
                Err(refused) => {
                    model.cancel_group(step);
                    self.warn(refused.to_string());
                    return false;
                }
            };
            let count = objects.len();
            let input = EntitiesCreate {
                layer_id: layer,
                objects,
                operation: None,
                expected_revision: None,
            };
            match create::execute(&mut ExecutionContext::new(model), input) {
                CommandResult::Completed { warnings: w, .. } => {
                    warnings.extend(w.into_iter().map(|w| w.message));
                }
                other => {
                    model.cancel_group(step);
                    let why = match other {
                        CommandResult::Failed { error }
                        | CommandResult::Conflict { error }
                        | CommandResult::NeedsInput { error } => error.message,
                        _ => "Farklar yazılamadı.".to_owned(),
                    };
                    self.warn(why);
                    return false;
                }
            }
            written += count;
            said.push(format!("{count} {}", name.to_lowercase()));
        }
        if written == 0 {
            model.cancel_group(step);
            self.warn(format!(
                "Farklar çizime yazılamadı: {} bu yolla kopyalanamaz; satırlarına tıklayarak çizimde görün.",
                kinds_said(&unwritten)
            ));
            return false;
        }
        model.end_group(step);
        for text in warnings {
            self.warn(text);
        }
        let done = format!(
            "Farklar çizime yazıldı: “{group_name}” grubunda {} nesne.",
            said.join(", ")
        );
        if unwritten.is_empty() {
            self.say(Level::Success, done);
        } else {
            // A part written is not the whole: the message says what is missing and how many.
            let missing: usize = unwritten.values().sum();
            self.warn(format!(
                "{done} {missing} fark yazılmadı ({}): bu nesneler yalnız kendi komutlarıyla çizilir; satırlarına tıklayarak çizimde görün.",
                kinds_said(&unwritten)
            ));
        }
        if skipped > 0 {
            self.warn(format!(
                "{skipped} blok yerleştirmesi yazılmadı: bloğu bu çizimde yok."
            ));
        }
        true
    }

    /// A row's record on the map (docs/adr/9359): the new side's, else the old one's of this drawing. A data layer's
    /// row is chosen in its layer's table (the map outlines it, Öznitelikler shows it) and framed, its geometry changed
    /// or not; a drawing object is selected and framed; another drawing's is only framed, said so. `table`: Tabloda aç,
    /// the table showing the chosen row.
    fn show_compare_row(&mut self, index: usize, table: bool) -> Task<Message> {
        let Some(w) = self.gis.data_compare.as_ref() else {
            return Task::none();
        };
        let Some(o) = w.outcome.as_ref() else {
            return Task::none();
        };
        let Some(row) = detail::shown_rows(o, w.only_diffs).nth(index).cloned() else {
            return Task::none();
        };
        let new = row.new.map(|i| (o.new[i].clone(), o.new_keys[i].clone()));
        let old_here = row
            .old
            .filter(|_| o.old_here)
            .map(|i| (o.old[i].clone(), o.old_keys[i].clone()));
        let old_away = row.old.filter(|_| !o.old_here).map(|i| o.old[i].clone());
        match new.or(old_here) {
            Some((e, Some((layer, key)))) => {
                self.gis.features.data.choose_rows(&layer, [key].into());
                self.open_feature_table();
                let _ = self.features_event(crate::features::Event::Layer(layer.clone()));
                if table {
                    let _ = self.features_event(crate::features::Event::Show(
                        crate::features::Show::Selected,
                    ));
                }
                if let Some(b) = detail::bounds_of(&e) {
                    self.viewport.change(ViewChange::Fit {
                        bounds: b,
                        padding: 96.0,
                    });
                }
                let name = self
                    .document
                    .as_ref()
                    .and_then(|d| d.model.layers().get(&layer).map(|l| l.name.clone()))
                    .unwrap_or_default();
                self.say(
                    Level::Info,
                    format!(
                        "“{name}” katmanının {key} numaralı kaydı haritada ve tabloda seçildi."
                    ),
                );
                Task::none()
            }
            Some((e, None)) => {
                self.selection.set([Slot(e.base().id)]);
                if table {
                    self.open_feature_table();
                    let _ = self
                        .features_event(crate::features::Event::Layer(e.base().layer_id.clone()));
                }
                self.run("view.zoomSelection")
            }
            None => {
                if let Some(b) = old_away.as_ref().and_then(detail::bounds_of) {
                    self.viewport.change(ViewChange::Fit {
                        bounds: b,
                        padding: 96.0,
                    });
                }
                self.say(
                    Level::Info,
                    "Silinen kayıt Eski verinin çizimindedir: yalnız yeri gösterildi; bu çizimde seçilemez.",
                );
                Task::none()
            }
        }
    }

    pub(crate) fn data_compare_event(&mut self, event: Event) -> Task<Message> {
        // An input changed (GIS-056): the outcome no longer answers the window's settings.
        let input = matches!(
            event,
            Event::Source(_)
                | Event::FilePicked(Some(_))
                | Event::OldNode(_)
                | Event::NewNode(_)
                | Event::Pairing(_)
                | Event::Key(_)
                | Event::Search(_)
                | Event::Tolerance(_)
                | Event::OldDate(_)
                | Event::NewDate(_)
                | Event::Field(..)
        );
        if input && let Some(w) = self.gis.data_compare.as_mut() {
            w.stale = w.outcome.is_some();
        }
        // Another list: the row chosen in it is no longer the same place.
        if matches!(event, Event::OnlyDiffs(_) | Event::Compare)
            && let Some(w) = self.gis.data_compare.as_mut()
        {
            w.chosen = None;
        }
        if matches!(event, Event::Copy | Event::Save | Event::Write)
            && self.gis.data_compare.as_ref().is_some_and(|w| w.stale)
        {
            self.warn("Ayarlar değişti: önce yeniden Karşılaştır'a basın.".to_owned());
            return Task::none();
        }
        match event {
            Event::Source(here) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.old_here = here;
                    w.old_node.clear();
                }
            }
            Event::Tab(session) => {
                let read = self
                    .doc_tabs
                    .parked
                    .iter()
                    .find(|p| p.document.session == session)
                    .map(|p| {
                        (
                            p.document.name().to_owned(),
                            other_of(p.document.name(), &p.document.model),
                        )
                    });
                match read {
                    Some((_, Ok(other))) => {
                        let count = other.entities.len();
                        let name = other.name.clone();
                        if let Some(w) = self.gis.data_compare.as_mut() {
                            w.other = Some(other);
                            w.old_here = false;
                            w.old_node.clear();
                        }
                        self.say(
                            Level::Info,
                            format!(
                                "“{name}” sekmesi okundu: {count} nesne; Eski veri olarak seçildi."
                            ),
                        );
                    }
                    Some((_, Err(why))) => self.warn(why),
                    None => {}
                }
            }
            Event::FromFile => {
                return Task::perform(
                    async {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Karşılaştırılacak çizim")
                            .add_filter("KentOS projeleri (.kcad, .kcdb)", &["kcad", "kcdb"])
                            .pick_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    |path| msg(Event::FilePicked(path)),
                );
            }
            Event::FilePicked(None) => {}
            Event::FilePicked(Some(path)) => match crate::document::Document::read(&path) {
                Ok(read) => {
                    let name = path
                        .file_name()
                        .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
                    let other = match other_of(&name, &read.model) {
                        Ok(o) => o,
                        Err(why) => {
                            self.warn(why);
                            return Task::none();
                        }
                    };
                    let count = other.entities.len();
                    if let Some(w) = self.gis.data_compare.as_mut() {
                        w.other = Some(other);
                        w.old_here = false;
                        w.old_node.clear();
                    }
                    self.say(
                        Level::Info,
                        format!("“{name}” okundu: {count} nesne; Eski veri olarak seçildi."),
                    );
                }
                Err(why) => self.warn(why),
            },
            Event::OldNode(id) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.old_node = id;
                }
            }
            Event::NewNode(id) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.new_node = id;
                }
            }
            Event::Pairing(p) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.pairing = p;
                }
            }
            Event::Key(k) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.key = k;
                }
            }
            Event::Search(t) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.search = t;
                }
            }
            Event::Tolerance(t) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.tolerance = t;
                }
            }
            Event::OldDate(t) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.old_date = t;
                }
            }
            Event::NewDate(t) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.new_date = t;
                }
            }
            Event::Field(name, on) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    if on {
                        w.ignored.remove(&name);
                    } else {
                        w.ignored.insert(name);
                    }
                }
            }
            Event::OnlyDiffs(on) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.only_diffs = on;
                }
            }
            Event::Compare => match self.run_compare() {
                Ok(outcome) => {
                    if let Some(w) = self.gis.data_compare.as_mut() {
                        w.failed = None;
                    }
                    let said = counts_text(&outcome.rows);
                    // Nothing on either side to compare: a warning, not a success.
                    let level = if outcome.rows.is_empty() {
                        Level::Warn
                    } else {
                        Level::Success
                    };
                    if let Some(w) = self.gis.data_compare.as_mut() {
                        w.outcome = Some(outcome);
                        w.stale = false;
                    }
                    self.say(level, format!("Karşılaştırıldı: {said}."));
                }
                Err(why) => {
                    if let Some(w) = self.gis.data_compare.as_mut() {
                        w.failed = Some(why.clone());
                    }
                    self.warn(why);
                }
            },
            Event::Show(i) => {
                if let Some(w) = self.gis.data_compare.as_mut() {
                    w.chosen = Some(i);
                }
                return self.show_compare_row(i, false);
            }
            Event::Map => {
                if let Some(i) = self.gis.data_compare.as_ref().and_then(|w| w.chosen) {
                    return self.show_compare_row(i, false);
                }
            }
            Event::Table => {
                if let Some(i) = self.gis.data_compare.as_ref().and_then(|w| w.chosen) {
                    return self.show_compare_row(i, true);
                }
            }
            Event::Copy => {
                if let Some(w) = &self.gis.data_compare
                    && let Some(o) = &w.outcome
                {
                    let lines = report_rows(o, w.only_diffs);
                    let n = lines.len() - 1;
                    let text = crate::layer_list::tsv(&lines);
                    self.say(
                        Level::Success,
                        format!("Karşılaştırma raporu panoya kopyalandı ({n} satır; elektronik tabloya yapıştırılabilir)."),
                    );
                    return iced::clipboard::write(text);
                }
            }
            Event::Save => {
                let name = self
                    .document
                    .as_ref()
                    .map_or_else(|| "cizim".to_owned(), |d| d.model.name().to_owned());
                return Task::perform(
                    async move {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Karşılaştırma raporunu kaydet")
                            .add_filter("CSV (.csv)", &["csv"])
                            .set_file_name(format!("{name}-karsilastirma.csv"))
                            .save_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    |path| msg(Event::Saved(path)),
                );
            }
            Event::Saved(None) => {}
            Event::Saved(Some(path)) => {
                if let Some(w) = &self.gis.data_compare
                    && let Some(o) = &w.outcome
                {
                    let lines = report_rows(o, w.only_diffs);
                    match std::fs::write(&path, crate::layer_list::csv(&lines)) {
                        Ok(()) => {
                            let file = path
                                .file_name()
                                .map_or_else(String::new, |f| f.to_string_lossy().into_owned());
                            self.say(
                                Level::Success,
                                format!(
                                    "Karşılaştırma raporu CSV olarak kaydedildi: {file} ({} satır).",
                                    lines.len() - 1
                                ),
                            );
                        }
                        Err(e) => self.warn(format!(
                            "Rapor kaydedilemedi ({e}); başka bir klasör seçip yeniden deneyin."
                        )),
                    }
                }
            }
            Event::Write => {
                self.write_differences();
            }
            Event::Close => {
                self.gis.data_compare = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    pub(crate) fn data_compare_view(&self) -> Element<'_, Message> {
        let (Some(w), Some(doc)) = (&self.gis.data_compare, &self.document) else {
            return text("").into();
        };
        let model = &doc.model;
        let here_tree = model.layers().nodes();
        let old_tree: &[LayerNode] = match (&w.other, w.old_here) {
            (Some(o), false) => &o.tree,
            _ => here_tree,
        };
        // Eski veri: this drawing, the file read, or a drawing open in another tab (docs/adr/9353).
        let mut sources = vec![Choice::new("Bu çizim")];
        if let Some(o) = &w.other {
            sources.push(Choice::new(o.name.clone()));
        }
        let tabs: Vec<(u64, String)> = self
            .doc_tabs
            .parked
            .iter()
            .map(|p| (p.document.session, format!("Sekme: {}", p.document.name())))
            .collect();
        let first_tab = sources.len();
        sources.extend(tabs.iter().map(|(_, n)| Choice::new(n.clone())));
        let tab_sessions: Vec<u64> = tabs.iter().map(|(s, _)| *s).collect();
        let had_other = w.other.is_some();
        let source = Select::new(
            sources,
            Some(if w.old_here { 0 } else { 1 }),
            move |i| match i {
                0 => msg(Event::Source(true)),
                1 if had_other => msg(Event::Source(false)),
                i => msg(Event::Tab(
                    tab_sessions.get(i - first_tab).copied().unwrap_or_default(),
                )),
            },
        );
        let pick = |tree: &[LayerNode], chosen: &str, on: fn(String) -> Event| {
            let choices = node_choices(tree);
            let at = choices.iter().position(|(id, _)| id == chosen);
            let ids: Vec<String> = choices.iter().map(|(id, _)| id.clone()).collect();
            Select::new(
                choices
                    .into_iter()
                    .map(|(_, p)| Choice::new(p))
                    .collect::<Vec<_>>(),
                at,
                move |i| msg(on(ids.get(i).cloned().unwrap_or_default())),
            )
        };
        let first = row![
            container(words::field(
                "Eski veri",
                row![
                    source,
                    words::secondary(FROM_FILE, Some(msg(Event::FromFile)))
                ]
                .spacing(8)
                .align_y(Center),
                None
            ))
            .width(iced::Length::FillPortion(2)),
            container(words::field(
                "Eski katman",
                pick(old_tree, &w.old_node, Event::OldNode),
                None
            ))
            .width(iced::Length::FillPortion(2)),
            container(words::field(
                "Yeni katman",
                pick(here_tree, &w.new_node, Event::NewNode),
                None
            ))
            .width(iced::Length::FillPortion(2)),
        ]
        .spacing(18);
        let rows = self.source_copy();
        let fields = self
            .compare_sides(rows.as_deref())
            .map(|(o, n)| fields_of(&[&o, &n]))
            .unwrap_or_default();
        let key_choices: Vec<Choice> = std::iter::once(Choice::new("Seçin"))
            .chain(fields.iter().map(|f| Choice::new(f.clone())))
            .collect();
        let key_at = if w.key.is_empty() {
            Some(0)
        } else {
            fields.iter().position(|f| *f == w.key).map(|i| i + 1)
        };
        let key_fields = fields.clone();
        let key_choices: Vec<Choice> = if w.pairing == Pairing::Key {
            key_choices
        } else {
            // Paired by location there is no key: the list is off.
            vec![Choice::new("Konumla eşlemede yok").disabled()]
        };
        let key_at = if w.pairing == Pairing::Key {
            key_at
        } else {
            Some(0)
        };
        let key = Select::new(key_choices, key_at, move |i| {
            msg(Event::Key(if i == 0 {
                String::new()
            } else {
                key_fields.get(i - 1).cloned().unwrap_or_default()
            }))
        });
        let number = |value: &str, on: fn(String) -> Event| {
            kentos_ui::widget::text_field("", value)
                .on_input(move |t| msg(on(t)))
                .width(110)
        };
        let second = row![
            words::field(
                "Eşleme",
                Segmented::new([Pairing::Location, Pairing::Key], w.pairing, |p| msg(
                    Event::Pairing(p)
                )),
                None
            ),
            words::field("Anahtar alan", key, None),
            words::field(SEARCH, number(&w.search, Event::Search), None),
            words::field(TOLERANCE, number(&w.tolerance, Event::Tolerance), None),
            column_bottom(words::primary(COMPARE, Some(msg(Event::Compare)))),
        ]
        .spacing(18)
        .align_y(iced::Alignment::End);
        let mut checks = row![].spacing(16);
        if fields.is_empty() {
            checks = checks.push(label::caption("İki tarafın nesnelerinde öznitelik yok."));
        }
        for f in &fields {
            let on = !w.ignored.contains(f);
            checks = checks.push(words::check(
                on,
                f.clone(),
                Some(msg(Event::Field(f.clone(), !on))),
            ));
        }
        let third = row![
            container(words::field(
                "Karşılaştırılan öznitelikler",
                checks.wrap(),
                None
            ))
            .width(Fill),
            words::field(
                "Liste",
                words::check(
                    w.only_diffs,
                    ONLY,
                    Some(msg(Event::OnlyDiffs(!w.only_diffs)))
                ),
                None
            ),
        ]
        .spacing(18);
        let summary = match &w.outcome {
            Some(o) => words::summary(vec![words::text_line(
                // Nothing to compare is no success: said as a warning (docs/adr/9353).
                if o.rows.is_empty() {
                    Kind::Warn
                } else if o.rows.iter().any(|r| r.status != Status::Same) {
                    Kind::Info
                } else {
                    Kind::Ok
                },
                // How many were compared before what they came to (docs/adr/9353): “6 nesne karşılaştırıldı: 6 aynı.”
                if o.rows.is_empty() {
                    format!("{}.", counts_text(&o.rows))
                } else {
                    format!(
                        "{} nesne karşılaştırıldı: {}.",
                        o.rows.len(),
                        counts_text(&o.rows)
                    )
                },
            )]),
            None => words::summary(vec![words::text_line(
                Kind::Info,
                "Eski ve Yeni veriyi seçip Karşılaştır’a basın. Konumla eşlemede arama uzaklığı içindeki aynı türden nesneler eşlenir; tolerans içinde kalan geometri aynı sayılır.",
            )]),
        };
        let format = self.format();
        // The rows, or what stands in their place; the chosen row's detail under them (detail.rs, docs/adr/9359).
        let list = detail::list(w, detail::shown_words(w, &|m| format.length(m)));
        let any = w.outcome.is_some();
        // Each side's date (docs/adr/0210 §8): empty, every object; a date, the temporal layers' objects shown then.
        let date = |value: &str, on: fn(String) -> Event| {
            kentos_ui::widget::text_field("GG.AA.YYYY", value)
                .on_input(move |t| msg(on(t)))
                .width(150)
        };
        let dates = row![
            words::field(OLD_DATE, date(&w.old_date, Event::OldDate), None),
            words::field(NEW_DATE, date(&w.new_date, Event::NewDate), None),
            column_bottom(
                label::caption("Tarih yazılan tarafta zamansal katmanların o anda görünen nesneleri karşılaştırılır.")
                    .style(kentos_ui::style::text::muted)
                    .into()
            ),
        ]
        .spacing(18)
        .align_y(iced::Alignment::End);
        // A stale outcome (GIS-056): said, and none of it goes out.
        let fresh = any && !w.stale;
        let summary: Element<'_, Message> = if w.stale {
            Column::new()
                .spacing(6)
                .push(words::text_line(
                    Kind::Warn,
                    "Ayarlar değişti: aşağıdaki sonuç önceki ayarlarla. Kopyalamak, kaydetmek ya da çizime yazmak için yeniden Karşılaştır'a basın.",
                ))
                .push(summary)
                .into()
        } else {
            summary
        };
        let mut content = Column::new()
            .spacing(12)
            .push(first)
            .push(dates)
            .push(second)
            .push(third)
            .push(summary)
            .push(list);
        if let Some(d) = detail::detail(w) {
            content = content.push(d);
        }
        // Farkları çizime yaz with nothing to write is off, its reason said beside the actions (docs/adr/9359).
        let differences = w.outcome.as_ref().map_or(0, detail::writable);
        if fresh && differences == 0 {
            content = content.push(
                label::caption("Farkları çizime yaz kapalı: yazılacak fark yok.")
                    .style(kentos_ui::style::text::muted),
            );
        }
        Frame::new(COMPARE_TITLE)
            .push(content)
            .action(words::secondary(COPY, fresh.then(|| msg(Event::Copy))))
            .action(words::secondary(SAVE, fresh.then(|| msg(Event::Save))))
            .action(words::secondary(
                WRITE,
                (fresh && differences > 0).then(|| msg(Event::Write)),
            ))
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(920.0)
            .modal(msg(Event::Close))
    }

    /// The window's controls by their words (a trace's `dialog` step).
    pub(crate) fn data_compare_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.gis.data_compare else {
            return Err(format!("{COMPARE_TITLE} penceresi açık değil"));
        };
        let any = w.outcome.is_some();
        Ok(match control {
            Control::Fill(SEARCH, t) => Some(msg(Event::Search(t.to_owned()))),
            Control::Fill(TOLERANCE, t) => Some(msg(Event::Tolerance(t.to_owned()))),
            Control::Fill(OLD_DATE, t) => Some(msg(Event::OldDate(t.to_owned()))),
            Control::Fill(NEW_DATE, t) => Some(msg(Event::NewDate(t.to_owned()))),
            Control::Check(ONLY, on) => (w.only_diffs != on).then(|| msg(Event::OnlyDiffs(on))),
            Control::Press(COMPARE) => Some(msg(Event::Compare)),
            Control::Press(COPY) => any.then(|| msg(Event::Copy)),
            Control::Press(WRITE) => (any
                && w.outcome.as_ref().is_some_and(|o| detail::writable(o) > 0))
            .then(|| msg(Event::Write)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(words) if words == Pairing::Location.to_string() => {
                Some(msg(Event::Pairing(Pairing::Location)))
            }
            Control::Press(words) if words == Pairing::Key.to_string() => {
                Some(msg(Event::Pairing(Pairing::Key)))
            }
            Control::Check(field, on) => {
                let now = !w.ignored.contains(field);
                (now != on).then(|| msg(Event::Field(field.to_owned(), on)))
            }
            other => return Err(format!("“{COMPARE_TITLE}” penceresinde {other} yok")),
        })
    }
}

/// A button set at the bottom of its row, beside fields with labels above them.
fn column_bottom<'a>(e: Element<'a, Message>) -> Element<'a, Message> {
    Column::new().push(e).into()
}

/// “3 Kapı/pencere, 1 Kolon”: the kinds a write left out, with how many of each.
fn kinds_said(kinds: &std::collections::BTreeMap<&'static str, usize>) -> String {
    kinds
        .iter()
        .map(|(k, n)| format!("{n} {k}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use crate::app::Message;
    use crate::files_testing::app_with_drawing;
    use kentos_domain::NewLayer;
    use serde_json::json;

    /// Two lines added and one removed, one plan column added: three written, the column said, not counted.
    #[test]
    fn a_write_counts_what_it_drew_and_says_the_kinds_it_left_out() {
        let mut app = app_with_drawing();
        let model = &mut app.document.as_mut().expect("a drawing").model;
        let old = model
            .add_layer(NewLayer::layer("Eski"), None, false)
            .expect("a layer");
        let new = model
            .add_layer(NewLayer::layer("Yeni"), None, false)
            .expect("a layer");
        for (layer, e) in [
            (
                &old,
                json!({"kind":"line","a":{"x":500.,"y":500.},"b":{"x":510.,"y":500.}}),
            ),
            (
                &new,
                json!({"kind":"line","a":{"x":600.,"y":600.},"b":{"x":610.,"y":600.}}),
            ),
            (
                &new,
                json!({"kind":"line","a":{"x":700.,"y":700.},"b":{"x":710.,"y":700.}}),
            ),
            (
                &new,
                json!({"kind":"column","at":{"x":800.,"y":800.},"width":0.5,"depth":0.6}),
            ),
        ] {
            let mut e = e;
            e["id"] = json!(0);
            e["layerId"] = json!(layer);
            e["attrs"] = json!({});
            model
                .add(serde_json::from_value(e).expect("an object"))
                .expect("added");
        }
        let before = model.entities().count();
        app.open_data_compare_with(super::Preset {
            old_node: Some(old.clone()),
            new_node: Some(new.clone()),
            ..super::Preset::default()
        });
        let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(
            super::Event::Compare,
        )));
        let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(
            super::Event::Write,
        )));
        let after = app
            .document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .count();
        assert_eq!(after - before, 3, "two added lines and the removed one");
        let said = crate::files_testing::last_said(&app);
        assert!(
            said.contains("2 eklenen") && said.contains("1 silinen"),
            "{said}"
        );
        assert!(said.contains("1 fark yazılmadı (1 Kolon)"), "{said}");
    }

    /// GIS-056 (docs/adr/1116): a parcel moved 0.4 m reads changed at 0.001 m; the tolerance made 2 m without comparing
    /// again marks the outcome stale: Kopyala, Kaydet and Çizime yaz are off (and refused); Yalnız farklar leaves it
    /// fresh; compared again at 2 m the parcel is not a difference any more.
    #[test]
    fn a_changed_tolerance_makes_the_outcome_stale_until_compared_again() {
        let mut app = app_with_drawing();
        let model = &mut app.document.as_mut().expect("a drawing").model;
        let old = model
            .add_layer(NewLayer::layer("Eski"), None, false)
            .expect("a layer");
        let new = model
            .add_layer(NewLayer::layer("Yeni"), None, false)
            .expect("a layer");
        let square = |dx: f64| json!([{"x":500.0+dx,"y":500.0},{"x":510.0+dx,"y":500.0},{"x":510.0+dx,"y":510.0},{"x":500.0+dx,"y":510.0}]);
        for (layer, dx) in [(&old, 0.0), (&new, 0.4)] {
            let e = json!({"kind":"polygon","id":0,"layerId":layer,"attrs":{"No":"2"},"pts":square(dx)});
            model
                .add(serde_json::from_value(e).expect("an object"))
                .expect("added");
        }
        app.open_data_compare_with(super::Preset {
            old_node: Some(old.clone()),
            new_node: Some(new.clone()),
            key: Some("No".into()),
            ..super::Preset::default()
        });
        let ev = |app: &mut crate::app::App, e: super::Event| {
            let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(e)));
        };
        ev(&mut app, super::Event::Compare);
        let changed = |app: &crate::app::App| {
            app.gis
                .data_compare
                .as_ref()
                .and_then(|w| w.outcome.as_ref())
                .map_or(0, |o| {
                    o.rows
                        .iter()
                        .filter(|r| r.status != super::Status::Same)
                        .count()
                })
        };
        assert_eq!(changed(&app), 1, "0.4 m at 0.001 m");
        ev(&mut app, super::Event::OnlyDiffs(false));
        assert!(
            !app.gis.data_compare.as_ref().expect("open").stale,
            "a filter of what is shown"
        );
        ev(&mut app, super::Event::Tolerance("2".into()));
        assert!(app.gis.data_compare.as_ref().expect("open").stale);
        let before = app
            .document
            .as_ref()
            .expect("a drawing")
            .model
            .entities()
            .count();
        ev(&mut app, super::Event::Write);
        assert_eq!(
            app.document
                .as_ref()
                .expect("a drawing")
                .model
                .entities()
                .count(),
            before,
            "refused while stale"
        );
        assert!(crate::files_testing::last_said(&app).contains("yeniden Karşılaştır"));
        ev(&mut app, super::Event::Compare);
        assert!(!app.gis.data_compare.as_ref().expect("open").stale);
        assert_eq!(changed(&app), 0, "at 2 m the parcel is the same");
    }

    /// The second round's T36 (docs/adr/9353): two data layers reading the same table of two GeoPackages, no object of
    /// the drawing on them. Compared by location the six rows of each are paired: “Karşılaştırıldı: 6 aynı”, not an
    /// empty success. Read from a file as Eski veri, a drawing's data layers bring their rows too.
    #[test]
    fn two_data_layers_are_compared_by_their_rows() {
        crate::data_layers::register();
        let (a, b) = (
            crate::data_layers_tests::municipal("karsilastir-a"),
            crate::data_layers_tests::municipal("karsilastir-b"),
        );
        let mut app = app_with_drawing();
        let ids = app
            .add_data_layers(vec![
                crate::data_layers::describe(&a.display().to_string(), "bakim").expect("described"),
                crate::data_layers::describe(&b.display().to_string(), "bakim").expect("described"),
            ])
            .expect("added");
        let _ = app.source_copy();
        let task = app.data_rows_tasks();
        crate::files_testing::drive(&mut app, task);
        app.open_data_compare_with(super::Preset {
            old_node: Some(ids[0].clone()),
            new_node: Some(ids[1].clone()),
            ..super::Preset::default()
        });
        let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(
            super::Event::Compare,
        )));
        let said = crate::files_testing::last_said(&app);
        assert_eq!(said, "Karşılaştırıldı: 6 aynı.");
        let model = &app.document.as_ref().expect("a drawing").model;
        let other = super::other_of("kopya.kcad", model).expect("read");
        assert_eq!(
            other.entities.len() - model.entities().count(),
            12,
            "both layers' rows"
        );
    }

    /// Two data layers on two copies of `bakim`, the second's B02 renamed: by location one row changed, five same.
    fn changed_rows(tag: &str) -> (crate::app::App, Vec<String>) {
        crate::data_layers::register();
        let (a, b) = (
            crate::data_layers_tests::municipal(&format!("{tag}-a")),
            crate::data_layers_tests::municipal(&format!("{tag}-b")),
        );
        let gp = kentos_geopackage::GeoPackage::open(&b, true).expect("the file");
        gp.connection()
            .execute(
                "UPDATE bakim SET mahalle = 'Mahalle A' WHERE kod = 'B02'",
                [],
            )
            .expect("renamed");
        drop(gp);
        let mut app = app_with_drawing();
        let ids = app
            .add_data_layers(vec![
                crate::data_layers::describe(&a.display().to_string(), "bakim").expect("described"),
                crate::data_layers::describe(&b.display().to_string(), "bakim").expect("described"),
            ])
            .expect("added");
        let _ = app.source_copy();
        let task = app.data_rows_tasks();
        crate::files_testing::drive(&mut app, task);
        app.open_data_compare_with(super::Preset {
            old_node: Some(ids[0].clone()),
            new_node: Some(ids[1].clone()),
            ..super::Preset::default()
        });
        (app, ids)
    }

    fn compare_event(app: &mut crate::app::App, e: super::Event) {
        let task = app.update(Message::Gis(crate::gis::Event::DataCompare(e)));
        crate::files_testing::drive(app, task);
    }

    /// G30-03 (docs/adr/9359): a changed row of a data layer keeps its source records; pressed, the new side's record
    /// is chosen in its layer's table and framed (no “not in the drawing” word); its detail lists the fields old and
    /// new side by side (M1 → Mahalle A); Tabloda aç shows the chosen row; the Anahtar column says the records.
    #[test]
    fn a_changed_row_finds_its_record_and_shows_old_and_new_values() {
        let (mut app, ids) = changed_rows("karsilastir-fark");
        compare_event(&mut app, super::Event::Compare);
        assert_eq!(
            crate::files_testing::last_said(&app),
            "Karşılaştırıldı: 1 değişen, 5 aynı."
        );
        let w = app.gis.data_compare.as_ref().expect("open");
        let o = w.outcome.as_ref().expect("compared");
        let shown: Vec<_> = super::detail::shown_rows(o, w.only_diffs)
            .cloned()
            .collect();
        assert_eq!(shown.len(), 1);
        let r = &shown[0];
        assert_eq!(r.fields, ["mahalle"]);
        let (old, new) = (
            o.old_keys[r.old.expect("old")].clone().expect("a record"),
            o.new_keys[r.new.expect("new")].clone().expect("a record"),
        );
        assert_eq!(
            (old.0.as_str(), new.0.as_str()),
            (ids[0].as_str(), ids[1].as_str())
        );
        let words = super::row_words(o, r, &|m| m.to_string());
        assert_eq!(
            words[2],
            format!("kayıt {}", new.1),
            "the Anahtar column says the record"
        );
        let lines = super::detail::detail_lines(o, r);
        let mahalle = lines.iter().find(|l| l.0 == "mahalle").expect("its field");
        assert_eq!(
            (mahalle.1.as_str(), mahalle.2.as_str(), mahalle.3),
            ("M1", "Mahalle A", true)
        );
        assert!(
            lines
                .iter()
                .any(|l| l.0 == "kod" && l.1 == "B02" && l.2 == "B02" && !l.3)
        );
        // Pressed: chosen in the new layer's table, the view on it.
        let before = app.viewport.camera.visible_bounds();
        compare_event(&mut app, super::Event::Show(0));
        assert_eq!(app.gis.data_compare.as_ref().expect("open").chosen, Some(0));
        assert!(
            app.gis.features.data.any_selected_of(&ids[1]),
            "the record chosen in its table"
        );
        assert_eq!(app.gis.features.layer.as_deref(), Some(ids[1].as_str()));
        let said = crate::files_testing::last_said(&app);
        assert!(
            said.ends_with("numaralı kaydı haritada ve tabloda seçildi."),
            "{said}"
        );
        assert_ne!(
            format!("{:?}", app.viewport.camera.visible_bounds()),
            format!("{before:?}"),
            "the view framed the record"
        );
        compare_event(&mut app, super::Event::Table);
        assert_eq!(app.gis.features.show, crate::features::Show::Selected);
    }

    /// G30-04 (docs/adr/9359): with no difference Farkları çizime yaz is off (its trace refused too), the list says
    /// “Fark bulunmadı · 6 kayıt aynı.” with Tüm kayıtları göster; not yet compared and could not compare are told
    /// apart.
    #[test]
    fn no_difference_turns_the_write_off_and_says_so_in_the_list() {
        let (mut app, ids) = changed_rows("karsilastir-yok");
        let w = app.gis.data_compare.as_ref().expect("open");
        assert_eq!(
            super::detail::empty_words(w).map(|(t, _)| t).as_deref(),
            Some("Henüz karşılaştırılmadı: Eski ve Yeni veriyi seçip Karşılaştır'a basın.")
        );
        // The same layer both sides: refused, said in the list's place.
        compare_event(&mut app, super::Event::NewNode(ids[0].clone()));
        compare_event(&mut app, super::Event::Compare);
        let w = app.gis.data_compare.as_ref().expect("open");
        assert!(
            super::detail::empty_words(w)
                .is_some_and(|(t, _)| t.starts_with("Karşılaştırılamadı: Eski ve Yeni aynı")),
            "{:?}",
            super::detail::empty_words(w)
        );
        // The first layer against a copy of itself: no difference.
        let a = app.data_compare_control(crate::traces::Control::Press(super::WRITE));
        assert!(matches!(a, Ok(None)), "{a:?}");
        let mut app = same_rows("karsilastir-ayni");
        compare_event(&mut app, super::Event::Compare);
        let w = app.gis.data_compare.as_ref().expect("open");
        assert_eq!(
            super::detail::writable(w.outcome.as_ref().expect("compared")),
            0
        );
        assert_eq!(
            super::detail::empty_words(w),
            Some(("Fark bulunmadı · 6 kayıt aynı.".to_owned(), true))
        );
        let a = app.data_compare_control(crate::traces::Control::Press(super::WRITE));
        assert!(matches!(a, Ok(None)), "Farkları çizime yaz is off: {a:?}");
        compare_event(&mut app, super::Event::OnlyDiffs(false));
        assert!(super::detail::empty_words(app.gis.data_compare.as_ref().expect("open")).is_none());
    }

    /// The pictures of G30-03 and G30-04 (docs/adr/9359), into `.run/gui-evidence/kullanim-9359/`.
    #[test]
    #[ignore = "pictures: cargo test -p kentos-desktop --lib data_compare::tests::screens_9359 -- --ignored --nocapture"]
    fn screens_9359() {
        crate::drawing_fonts::load();
        crate::files_testing::usage_shots("9359", "01-fark-ayrintisi", || {
            let (mut app, _) = changed_rows("karsilastir-resim-fark");
            compare_event(&mut app, super::Event::Compare);
            compare_event(&mut app, super::Event::Show(0));
            app
        });
        crate::files_testing::usage_shots("9359", "02-fark-yok", || {
            let mut app = same_rows("karsilastir-resim-ayni");
            compare_event(&mut app, super::Event::Compare);
            app
        });
    }

    /// Two data layers on two equal copies of `bakim`, the window open on them.
    fn same_rows(tag: &str) -> crate::app::App {
        crate::data_layers::register();
        let (a, b) = (
            crate::data_layers_tests::municipal(&format!("{tag}-a")),
            crate::data_layers_tests::municipal(&format!("{tag}-b")),
        );
        let mut app = app_with_drawing();
        let ids = app
            .add_data_layers(vec![
                crate::data_layers::describe(&a.display().to_string(), "bakim").expect("described"),
                crate::data_layers::describe(&b.display().to_string(), "bakim").expect("described"),
            ])
            .expect("added");
        let _ = app.source_copy();
        let task = app.data_rows_tasks();
        crate::files_testing::drive(&mut app, task);
        app.open_data_compare_with(super::Preset {
            old_node: Some(ids[0].clone()),
            new_node: Some(ids[1].clone()),
            ..super::Preset::default()
        });
        app
    }

    /// The 9353 picture: two data layers compared by their rows.
    #[test]
    #[ignore = "pictures: cargo test -p kentos-desktop --lib data_compare::tests::rows_screens -- --ignored --nocapture"]
    fn rows_screens() {
        crate::drawing_fonts::load();
        crate::files_testing::usage_shots("9353", "02-veri-karsilastir", || {
            crate::data_layers::register();
            let (a, b) = (
                crate::data_layers_tests::municipal("karsilastir-ra"),
                crate::data_layers_tests::municipal("karsilastir-rb"),
            );
            let mut app = app_with_drawing();
            let ids = app
                .add_data_layers(vec![
                    crate::data_layers::describe(&a.display().to_string(), "bakim")
                        .expect("described"),
                    crate::data_layers::describe(&b.display().to_string(), "bakim")
                        .expect("described"),
                ])
                .expect("added");
            let _ = app.source_copy();
            let task = app.data_rows_tasks();
            crate::files_testing::drive(&mut app, task);
            app.open_data_compare_with(super::Preset {
                old_node: Some(ids[0].clone()),
                new_node: Some(ids[1].clone()),
                ..super::Preset::default()
            });
            let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(
                super::Event::OnlyDiffs(false),
            )));
            let _ = app.update(Message::Gis(crate::gis::Event::DataCompare(
                super::Event::Compare,
            )));
            app
        });
    }
}
