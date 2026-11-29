//! Alanlar (docs/adr/0199 §3; the web's `ui/layers/LayerFieldsDialog.ts`): a
//! layer's fields in a table, each its name, alias, kind, length or
//! decimals, whether it is required, its default, its range and its value
//! list (Liste… opens the codes and labels). Alan ekle, Sil, Yukarı, Aşağı;
//! Verilerden al adds a field for each key the layer's objects carry that the
//! table has not, of the first kind all its values take. The list's first
//! problem is said under the table and Kaydet waits for it. Kaydet writes the
//! fields and the renamed fields' keys on the objects as one undo step
//! (“Alanlar”, `Document::set_layer_fields`); the values that do not keep the
//! new rules are counted.
//!
//! The fields change the layer tree: a cloud project without `project.edit`
//! refuses them ([`crate::layering::TREE_LOCKED`]).

use crate::gis;
use iced::widget::{Column, container, row};
use iced::{Center, Element, Fill, Length, Task};
use kentos_commands::{
    CommandResult, FieldChoice, FieldRename, LayerEditOperation, LayerField, LayerFieldKind,
    LayerNodeType, LayersEdit, check_value, fields_problem,
};
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, layers_edit};
use kentos_ui::icon::icon;
use kentos_ui::theme::typography;
use kentos_ui::{label, style};

use crate::app::{App, Dialog, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind};
use crate::icons::from_web;
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Alanlar: the active layer's fields (layer_fields.rs; the layer tree's menu gives its layer).
    command_row!("layer.fields", |app, _id| {
        let layer = app
            .document
            .as_ref()
            .map(|d| d.model.layers().active().to_owned());
        if let Some(layer) = layer {
            return app.open_layer_fields(&layer);
        }
    }),
];

/// The window's title, which a trace names it by.
pub const FIELDS_TITLE: &str = "Alanlar";
const SAVE: &str = "Kaydet";
const CANCEL: &str = "Vazgeç";
const ADD: &str = "Alan ekle";
const REMOVE: &str = "Sil";
const UP: &str = "Yukarı";
const DOWN: &str = "Aşağı";
const FROM_DATA: &str = "Verilerden al";
const MIGRATE: &str = "Değerleri biçime çevir";
const REFRESH: &str = "Kaynak şemasını yenile";
/// The fields' lists and ranges written into the data layer's table (docs/adr/9324).
const RULES: &str = "Kuralları kaynağa yaz";

/// A field as the window edits it: every value as typed, and the name it had
/// when the window opened (none: new). The web's `FieldRow`.
#[derive(Debug, Clone, PartialEq)]
pub struct FieldRow {
    pub from: Option<String>,
    pub name: String,
    pub alias: String,
    pub kind: LayerFieldKind,
    /// A text's length or a decimal's fraction digits, as typed.
    pub size: String,
    pub required: bool,
    pub default: String,
    pub min: String,
    pub max: String,
    pub values: Option<Vec<FieldChoice>>,
    /// A listed text field holds several codes (docs/adr/0408 §1).
    pub multiple: bool,
    /// Bölünce and Birleşince (docs/adr/0419).
    pub split: Option<kentos_commands::SplitPolicy>,
    pub merge: Option<kentos_commands::MergePolicy>,
    /// The project's value list it links (docs/adr/0430); its values or bounds are that list's.
    pub domain: Option<String>,
    /// Tekil, the range's ends left out and the unit (docs/adr/0438 §3, §4).
    pub unique: bool,
    pub min_exclusive: bool,
    pub max_exclusive: bool,
    pub unit: String,
    /// Dışarı verilmez (docs/adr/0638 §5): its values stay in the drawing.
    pub withheld: bool,
    /// What the bound table's column says (docs/adr/0753): kept as it is, the table writes it.
    pub column: Option<kentos_commands::FieldColumn>,
}

/// A field as the window shows it (the web's `rowOf`).
pub fn row_of(f: &LayerField) -> FieldRow {
    let size = match f.kind {
        LayerFieldKind::Text => f.length.map(|n| n.to_string()),
        LayerFieldKind::Decimal => f.scale.map(|n| n.to_string()),
        _ => None,
    };
    FieldRow {
        from: Some(f.name.clone()),
        name: f.name.clone(),
        alias: f.alias.clone().unwrap_or_default(),
        kind: f.kind,
        size: size.unwrap_or_default(),
        required: f.required,
        default: f.default.clone().unwrap_or_default(),
        min: f.min.clone().unwrap_or_default(),
        max: f.max.clone().unwrap_or_default(),
        values: f.values.clone(),
        multiple: f.multiple,
        split: f.split,
        merge: f.merge,
        domain: f.domain.clone(),
        unique: f.unique,
        min_exclusive: f.min_exclusive,
        max_exclusive: f.max_exclusive,
        unit: f.unit.clone().unwrap_or_default(),
        withheld: f.withheld,
        column: f.column.clone(),
    }
}

/// What a bound table's column says of its field (docs/adr/0753), in a sentence or two; none without it.
pub fn column_said(column: Option<&kentos_commands::FieldColumn>) -> Option<String> {
    use kentos_commands::ColumnMade;
    let c = column?;
    let mut said = Vec::new();
    match c.making() {
        Some(ColumnMade::Default(m)) => said.push(format!("Yeni satırda değerini veritabanı verir: {m}.")),
        Some(ColumnMade::Identity { always: false }) => said.push(
            "Yeni satırda boş bırakılırsa veritabanı sıradaki numarayı verir (GENERATED BY DEFAULT AS IDENTITY)."
                .to_owned(),
        ),
        Some(ColumnMade::Identity { always: true }) => said.push(
            "Değerini veritabanı her zaman kendisi numaralar (GENERATED ALWAYS AS IDENTITY); düzenlenmez.".to_owned(),
        ),
        Some(ColumnMade::Generated(e)) => said.push(match e {
            Some(e) => format!(
                "Değerini veritabanı satırın diğer değerlerinden hesaplar: {e}. Düzenlenmez; kaynağa her yazmada tablodan gelir."
            ),
            None => "Değerini veritabanı hesaplar (GENERATED ALWAYS). Düzenlenmez; kaynağa her yazmada tablodan gelir."
                .to_owned(),
        }),
        None => {}
    }
    if let Some(t) = &c.refers {
        let named = match &t.label {
            Some(l) => format!("kodu “{}”, etiketi “{l}” sütunundan", t.column),
            None => format!("kodu ve etiketi “{}” sütunundan", t.column),
        };
        said.push(format!(
            "Değer listesi “{}” tablosunun satırları ({named}); tablo her okunduğunda yenilenir.",
            t.table
        ));
    }
    // docs/adr/0755 §4: a list one of the table's CHECKs gives.
    if let Some(check) = &c.check {
        said.push(format!(
            "Değerler tablonun kısıtından ({check}); tablo her okunduğunda yenilenir."
        ));
    }
    (!said.is_empty()).then(|| said.join(" "))
}

/// The bound table's constraints as the Alanlar window lists them (docs/adr/0755 §6): each CHECK's sentence with how
/// much of it KentOS judges, then each unique constraint of several columns (one column's is said on its field).
pub fn constraints_said(
    link: &kentos_commands::SourceLink,
    fields: &[LayerField],
) -> Vec<(String, &'static str)> {
    use kentos_forms::table_checks::{Dialect, Judged, TableChecks};
    let checks = TableChecks::new(&link.checks, fields, Dialect::of(link.kind));
    let mut out: Vec<(String, &'static str)> = link
        .checks
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let named = c
                .name
                .as_deref()
                .map(|n| format!("{n}: "))
                .unwrap_or_default();
            let judged = match checks.judged(i) {
                Judged::Whole => "KentOS da denetler",
                Judged::Partly => "KentOS kısmen denetler",
                Judged::TableOnly => "Yalnız tablo denetler",
            };
            (format!("{named}{}", checks.said(i)), judged)
        })
        .collect();
    for u in link.uniques.iter().filter(|u| u.columns.len() > 1) {
        let named = u
            .name
            .as_deref()
            .map(|n| format!("{n}: "))
            .unwrap_or_default();
        let nulls = if u.nulls_equal {
            ", boşlar da aynı sayılır"
        } else {
            ""
        };
        out.push((
            format!("{named}{} birlikte tekil{nulls}", u.columns.join(", ")),
            "KentOS da denetler",
        ));
    }
    out
}

/// Whether the bound table keeps a field's values unique by a constraint of its one column (docs/adr/0755 §5).
pub fn unique_in_table(link: &kentos_commands::SourceLink, name: &str) -> bool {
    link.uniques
        .iter()
        .any(|u| u.columns.len() == 1 && u.columns[0] == name)
}

/// What a form says in an empty field whose value the bound table makes (docs/adr/0753 §2, 0754 §3): the default it
/// works out, an identity's next number, a generated column's expression.
pub fn made_said(column: Option<&kentos_commands::FieldColumn>) -> Option<String> {
    use kentos_commands::ColumnMade;
    Some(match column?.making()? {
        ColumnMade::Default(m) => format!("Veritabanı verir: {m}"),
        ColumnMade::Identity { .. } => "Veritabanı verir: sıradaki numara".to_owned(),
        ColumnMade::Generated(Some(e)) => format!("Veritabanı hesaplar: {e}"),
        ColumnMade::Generated(None) => "Veritabanı hesaplar".to_owned(),
    })
}

/// A size as typed: none blank, else its number; a text that is no number is
/// `Err` (the window says so).
fn count(text: &str) -> Result<Option<u32>, ()> {
    let t = text.trim();
    if t.is_empty() {
        return Ok(None);
    }
    if !t.bytes().all(|b| b.is_ascii_digit()) {
        return Err(());
    }
    Ok(Some(t.parse::<u32>().unwrap_or(u32::MAX)))
}

/// The field a row writes: what is typed, a kind's own parts only (the web's `fieldOf`).
pub fn field_of(r: &FieldRow) -> LayerField {
    let mut f = LayerField::new(r.name.clone(), r.kind);
    if !r.alias.trim().is_empty() {
        f.alias = Some(r.alias.clone());
    }
    let size = count(&r.size).ok().flatten();
    match r.kind {
        LayerFieldKind::Text => f.length = size,
        LayerFieldKind::Decimal => f.scale = size,
        _ => {}
    }
    // A number's range, and a date's, a date and time's or a time of day's (docs/adr/0436).
    if r.kind.is_number() || r.kind.is_temporal() {
        // A date typed as 7.10.2026 is kept in its one form; what does not read stays, to be said.
        let canonical = |t: &str| {
            if r.kind.is_temporal() {
                kentos_commands::check_value(&LayerField::new("aralık", r.kind), t)
                    .unwrap_or_else(|_| t.to_owned())
            } else {
                t.to_owned()
            }
        };
        if !r.min.trim().is_empty() {
            f.min = Some(canonical(&r.min));
            f.min_exclusive = r.min_exclusive;
        }
        if !r.max.trim().is_empty() {
            f.max = Some(canonical(&r.max));
            f.max_exclusive = r.max_exclusive;
        }
    }
    // A number's unit, as typed (docs/adr/0438 §4).
    if r.kind.is_number() && !r.unit.trim().is_empty() {
        f.unit = Some(r.unit.clone());
    }
    f.unique = r.unique && r.kind != LayerFieldKind::Boolean;
    if matches!(
        r.kind,
        LayerFieldKind::Text
            | LayerFieldKind::Integer
            | LayerFieldKind::BigInt
            | LayerFieldKind::Decimal
    ) {
        f.values = r.values.clone();
    }
    f.required = r.required;
    f.multiple = r.multiple && r.kind == LayerFieldKind::Text && f.values.is_some();
    if !r.default.trim().is_empty() {
        f.default = Some(r.default.clone());
    }
    f.split = r.split;
    f.merge = r.merge;
    f.domain = r.domain.clone();
    f.withheld = r.withheld;
    f.column = r.column.clone();
    f
}

/// A listed value's first (`from`) or last day as typed (docs/adr/0438 §5): a day typed as 7.10.2026 is
/// kept in its one form; what does not read stays, for the window to say.
fn set_day(w: &mut Window, i: usize, typed: String, from: bool) {
    let day = (!typed.trim().is_empty()).then(|| {
        kentos_commands::check_value(&LayerField::new("gün", LayerFieldKind::Date), &typed)
            .unwrap_or(typed.clone())
    });
    if let Some(c) = w
        .choices
        .as_mut()
        .filter(|c| c.domain.is_none())
        .and_then(|c| c.list.get_mut(i))
    {
        if from {
            c.from = day;
        } else {
            c.until = day;
        }
    }
}

/// The renamed fields' keys: (old, new) for each field kept under another
/// name (the web's `renamesOf`).
pub fn renames_of(rows: &[FieldRow]) -> Vec<(String, String)> {
    rows.iter()
        .filter_map(|r| {
            r.from
                .as_ref()
                .filter(|from| **from != r.name)
                .map(|from| (from.clone(), r.name.clone()))
        })
        .collect()
}

/// The rows' first problem: a size that is no number, else the fields'.
pub fn problem_of(rows: &[FieldRow]) -> Option<String> {
    for r in rows {
        if count(&r.size).is_err() {
            let what = if r.kind == LayerFieldKind::Text {
                "uzunluğu"
            } else {
                "ondalık basamağı"
            };
            return Some(format!("“{}” alanının {what} bir tam sayı olmalı.", r.name));
        }
    }
    let fields: Vec<LayerField> = rows.iter().map(field_of).collect();
    fields_problem(&fields)
}

/// The value list being edited: its row and its codes and labels.
#[derive(Debug, Clone)]
pub struct Choices {
    row: usize,
    list: Vec<FieldChoice>,
    /// Several of the values may be chosen (a text field's).
    multiple: bool,
    /// The project's list it is linked to (docs/adr/0430): its codes are that list's, read-only here.
    domain: Option<String>,
}

/// The window: the layer, its rows, the fields as saved, the chosen row and
/// what it last said; the value list's window over it.
#[derive(Debug, Clone)]
pub struct Window {
    layer: String,
    rows: Vec<FieldRow>,
    saved: Vec<FieldRow>,
    chosen: Option<usize>,
    said: Option<(Kind, String)>,
    choices: Option<Choices>,
    /// A data layer's columns whose rules its source keeps (docs/adr/9324): a field's list or range is then the
    /// table's as well as the project's. None for a drawing layer or a source not read.
    source_rules: Option<Vec<String>>,
}

/// A cell of a row typed into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Name,
    Alias,
    Size,
    Default,
    Min,
    Max,
}

/// A row's box's id: `layer-field-1-name` (what a test clicks into).
pub(crate) fn cell_id(row: usize, cell: Cell) -> iced::widget::Id {
    iced::widget::Id::from(format!(
        "layer-field-{row}-{}",
        format!("{cell:?}").to_lowercase()
    ))
}

#[derive(Debug, Clone)]
pub enum Event {
    /// Değerleri biçime çevir (docs/adr/0439 §8): the layer's values in their saved fields' canonical texts.
    Migrate,
    /// A row's cell typed into.
    Type(usize, Cell, String),
    /// A row's kind chosen (by its place in the list).
    Kind(usize, usize),
    Required(usize, bool),
    /// A row pressed: it is the one Sil, Yukarı and Aşağı take.
    Choose(usize),
    /// A row's box took the focus (a click or Tab, gis-usage-report GIS-003): the row is chosen, so the settings
    /// under the table are its own; `false`: the focus left it, nothing changes.
    Focused(usize, bool),
    Add,
    Remove,
    Up,
    Down,
    FromData,
    /// Kaynak şemasını yenile (docs/adr/9318): a data layer's fields taken to its table's columns as it is now.
    Refresh,
    /// Kuralları kaynağa yaz (docs/adr/9324): the fields' lists and ranges into the table as its rules.
    Rules,
    Save,
    Cancel,
    /// Liste…: the row's value list.
    OpenList(usize),
    ListCode(usize, String),
    ListLabel(usize, String),
    /// Kullanımdan kalktı (docs/adr/0418).
    ListRetired(usize, bool),
    /// A value's description and its days (docs/adr/0438 §5), as typed.
    ListDescription(usize, String),
    ListFrom(usize, String),
    ListUntil(usize, String),
    /// The chosen row's Tekil, ends left out and unit (docs/adr/0438 §3, §4).
    Unique(bool),
    /// Dışarı verilmez (docs/adr/0638 §5).
    Withheld(bool),
    MinExclusive(bool),
    MaxExclusive(bool),
    Unit(String),
    /// Bölünce and Birleşince of a row (docs/adr/0419).
    Split(usize, Option<kentos_commands::SplitPolicy>),
    Merge(usize, Option<kentos_commands::MergePolicy>),
    ListAdd,
    ListRemove(usize),
    /// Birden çok değer seçilebilir (docs/adr/0408 §1).
    ListMultiple(bool),
    /// Projenin listesi (docs/adr/0430): the row linked to a project's list; none: its own list.
    ListDomain(Option<String>),
    ListOk,
    ListCancel,
}

fn msg(event: Event) -> Message {
    Message::Gis(gis::Event::LayerFields(event))
}

impl Window {
    /// Whether the value list's window is open over it.
    pub(crate) fn listing(&self) -> bool {
        self.choices.is_some()
    }

    /// The rows in the window (a test's own count).
    #[cfg(test)]
    pub(crate) fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// What the window says under its table now (a test reads it).
    #[cfg(test)]
    pub(crate) fn said_text(&self) -> Option<String> {
        self.said.as_ref().map(|(_, t)| t.clone())
    }

    /// The columns whose rules the data layer's source keeps (a test reads it).
    #[cfg(test)]
    pub(crate) fn source_rules_for_test(&self) -> Option<Vec<String>> {
        self.source_rules.clone()
    }

    fn changed(&self) -> bool {
        self.rows
            .iter()
            .map(field_of)
            .ne(self.saved.iter().map(field_of))
            || !renames_of(&self.rows).is_empty()
    }
}

impl App {
    /// Alanlar for `layer` (a layer, not a group).
    pub(crate) fn open_layer_fields(&mut self, layer: &str) -> Task<Message> {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return Task::none();
        };
        let Some(node) = doc
            .model
            .layers()
            .get(layer)
            .filter(|n| n.kind == LayerNodeType::Layer)
        else {
            self.warn("Alanlar yalnız bir katmanın olur; Katmanlar panelinden bir katman seçin.");
            return Task::none();
        };
        let rows: Vec<FieldRow> = node.fields.iter().map(row_of).collect();
        // The rules the data layer's source keeps, read from its catalog (docs/adr/9324).
        let source_rules = node.data.as_ref().and_then(|d| {
            let source = kentos_data::registry().source(&d.address).ok()?;
            Some(
                source
                    .rules(&d.table)
                    .ok()?
                    .into_iter()
                    .map(|r| r.column)
                    .collect(),
            )
        });
        self.gis.layer_fields = Some(Window {
            layer: layer.to_owned(),
            chosen: (!rows.is_empty()).then_some(0),
            saved: rows.clone(),
            rows,
            said: None,
            choices: None,
            source_rules,
        });
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::LayerFields));
        Task::none()
    }

    /// Where a saved field of `layer` is named (docs/adr/0414 §1), by its saved name.
    pub(crate) fn saved_field_uses(
        &self,
        layer: &str,
        name: &str,
    ) -> Vec<kentos_commands::FieldUse> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        let model = &doc.model;
        model
            .layers()
            .get(layer)
            .and_then(|n| n.fields.iter().find(|f| f.name == name))
            .map(|f| {
                kentos_forms::field_refs::uses(model.settings(), model.layers().nodes(), layer, f)
            })
            .unwrap_or_default()
    }

    pub(crate) fn layer_fields_event(&mut self, event: Event) -> Task<Message> {
        // Sil on a field named elsewhere says what it breaks (docs/adr/0414 §4).
        let removed = match &event {
            Event::Remove => self.gis.layer_fields.as_ref().and_then(|w| {
                let r = w.chosen.and_then(|i| w.rows.get(i))?;
                let from = r.from.as_deref()?;
                Some((r.name.clone(), self.saved_field_uses(&w.layer, from).len()))
            }),
            _ => None,
        };
        let domains = self
            .document
            .as_ref()
            .map(|d| d.model.settings().domains.clone())
            .unwrap_or_default();
        let Some(w) = self.gis.layer_fields.as_mut() else {
            return Task::none();
        };
        w.said = None;
        match event {
            Event::Type(i, cell, text) => {
                if let Some(r) = w.rows.get_mut(i) {
                    *match cell {
                        Cell::Name => &mut r.name,
                        Cell::Alias => &mut r.alias,
                        Cell::Size => &mut r.size,
                        Cell::Default => &mut r.default,
                        Cell::Min => &mut r.min,
                        Cell::Max => &mut r.max,
                    } = text;
                }
                w.chosen = Some(i);
            }
            Event::Kind(i, k) => {
                if let (Some(r), Some(kind)) = (w.rows.get_mut(i), LayerFieldKind::ALL.get(k)) {
                    r.kind = *kind;
                }
                w.chosen = Some(i);
            }
            Event::Required(i, on) => {
                if let Some(r) = w.rows.get_mut(i) {
                    r.required = on;
                }
                w.chosen = Some(i);
            }
            Event::Choose(i) | Event::Focused(i, true) => w.chosen = Some(i),
            Event::Focused(_, false) => {}
            Event::Add => {
                let n = w.rows.len() + 1;
                w.rows.push(FieldRow {
                    from: None,
                    name: format!("Alan {n}"),
                    alias: String::new(),
                    kind: LayerFieldKind::Text,
                    size: String::new(),
                    required: false,
                    default: String::new(),
                    min: String::new(),
                    max: String::new(),
                    values: None,
                    multiple: false,
                    split: None,
                    merge: None,
                    domain: None,
                    unique: false,
                    min_exclusive: false,
                    max_exclusive: false,
                    unit: String::new(),
                    withheld: false,
                    column: None,
                });
                w.chosen = Some(w.rows.len() - 1);
            }
            Event::Remove => {
                if let Some(i) = w.chosen.filter(|&i| i < w.rows.len()) {
                    w.rows.remove(i);
                    w.chosen = (!w.rows.is_empty()).then(|| i.min(w.rows.len() - 1));
                }
                if let Some((name, n)) = removed.filter(|(_, n)| *n > 0) {
                    w.said = Some((
                        Kind::Warn,
                        format!(
                            "“{name}” alanı {n} yerde kullanılıyor; kaydederseniz oralar bozulur. Vazgeç alanları kaydetmeden kapatır."
                        ),
                    ));
                }
            }
            Event::Up | Event::Down => {
                let up = matches!(event, Event::Up);
                if let Some(i) = w.chosen {
                    let to = if up { i.checked_sub(1) } else { Some(i + 1) };
                    if let Some(to) = to.filter(|&t| t < w.rows.len()) {
                        w.rows.swap(i, to);
                        w.chosen = Some(to);
                    }
                }
            }
            Event::FromData => {
                let found = self
                    .document
                    .as_ref()
                    .map(|doc| doc.model.fields_from_data(&w.layer))
                    .unwrap_or_default();
                let taken: Vec<String> = w
                    .rows
                    .iter()
                    .flat_map(|r| [r.name.clone(), r.from.clone().unwrap_or_default()])
                    .collect();
                let new: Vec<FieldRow> = found
                    .iter()
                    .filter(|f| !taken.contains(&f.name))
                    .map(row_of)
                    .collect();
                if new.is_empty() {
                    w.said = Some((
                        Kind::Info,
                        "Nesnelerin her anahtarı tabloda: eklenecek alan yok.".to_owned(),
                    ));
                }
                w.rows.extend(new);
                if w.chosen.is_none() && !w.rows.is_empty() {
                    w.chosen = Some(0);
                }
            }
            Event::Migrate => {
                if w.changed() {
                    w.said = Some((
                        Kind::Warn,
                        "Önce alanları kaydedin; değerler kaydedilmiş alanların biçimine çevrilir."
                            .to_owned(),
                    ));
                    return Task::none();
                }
                let layer = w.layer.clone();
                return self.migrate_layer_values(&layer);
            }
            Event::Refresh => {
                if w.changed() {
                    w.said = Some((
                        Kind::Warn,
                        "Önce değişiklikleri kaydedin ya da Vazgeç'e basın: yenileme alanları tablodan yeniden okur."
                            .to_owned(),
                    ));
                    return Task::none();
                }
                let layer = w.layer.clone();
                return self.refresh_layer_columns(&layer);
            }
            Event::Rules => {
                if w.changed() {
                    w.said = Some((
                        Kind::Warn,
                        "Önce değişiklikleri kaydedin ya da Vazgeç'e basın: kaynağa kaydedilmiş alanların kuralları yazılır."
                            .to_owned(),
                    ));
                    return Task::none();
                }
                let layer = w.layer.clone();
                return self.write_layer_rules(&layer);
            }
            Event::Save => return self.save_layer_fields(),
            Event::Cancel => {
                self.gis.layer_fields = None;
                self.dialog = None;
            }
            Event::OpenList(i) => {
                let list = w
                    .rows
                    .get(i)
                    .and_then(|r| r.values.clone())
                    .unwrap_or_default();
                let multiple = w.rows.get(i).is_some_and(|r| r.multiple);
                let domain = w.rows.get(i).and_then(|r| r.domain.clone());
                w.chosen = Some(i);
                w.choices = Some(Choices {
                    row: i,
                    list,
                    multiple,
                    domain,
                });
            }
            Event::ListCode(i, t) => {
                if let Some(c) = w
                    .choices
                    .as_mut()
                    .filter(|c| c.domain.is_none())
                    .and_then(|c| c.list.get_mut(i))
                {
                    c.code = t;
                }
            }
            Event::ListLabel(i, t) => {
                if let Some(c) = w
                    .choices
                    .as_mut()
                    .filter(|c| c.domain.is_none())
                    .and_then(|c| c.list.get_mut(i))
                {
                    c.label = t;
                }
            }
            Event::Split(i, p) => {
                if let Some(r) = w.rows.get_mut(i) {
                    r.split = p;
                }
            }
            Event::Merge(i, p) => {
                if let Some(r) = w.rows.get_mut(i) {
                    r.merge = p;
                }
            }
            Event::ListRetired(i, on) => {
                if let Some(c) = w
                    .choices
                    .as_mut()
                    .filter(|c| c.domain.is_none())
                    .and_then(|c| c.list.get_mut(i))
                {
                    c.retired = on;
                }
            }
            Event::ListDescription(i, t) => {
                if let Some(c) = w
                    .choices
                    .as_mut()
                    .filter(|c| c.domain.is_none())
                    .and_then(|c| c.list.get_mut(i))
                {
                    c.description = (!t.trim().is_empty()).then_some(t);
                }
            }
            // A day typed as 7.10.2026 is kept in its one form; what does not read stays, to be said.
            Event::ListFrom(i, t) => set_day(w, i, t, true),
            Event::ListUntil(i, t) => set_day(w, i, t, false),
            Event::Unique(on) => {
                if let Some(r) = w.chosen.and_then(|i| w.rows.get_mut(i)) {
                    r.unique = on;
                }
            }
            Event::Withheld(on) => {
                if let Some(r) = w.chosen.and_then(|i| w.rows.get_mut(i)) {
                    r.withheld = on;
                }
            }
            Event::MinExclusive(on) => {
                if let Some(r) = w.chosen.and_then(|i| w.rows.get_mut(i)) {
                    r.min_exclusive = on;
                }
            }
            Event::MaxExclusive(on) => {
                if let Some(r) = w.chosen.and_then(|i| w.rows.get_mut(i)) {
                    r.max_exclusive = on;
                }
            }
            Event::Unit(t) => {
                if let Some(r) = w.chosen.and_then(|i| w.rows.get_mut(i)) {
                    r.unit = t;
                }
            }
            Event::ListAdd => {
                if let Some(c) = w.choices.as_mut().filter(|c| c.domain.is_none()) {
                    c.list.push(FieldChoice::new("", ""));
                }
            }
            Event::ListRemove(i) => {
                if let Some(c) = w
                    .choices
                    .as_mut()
                    .filter(|c| i < c.list.len() && c.domain.is_none())
                {
                    c.list.remove(i);
                }
            }
            Event::ListMultiple(on) => {
                if let Some(c) = w.choices.as_mut() {
                    c.multiple = on;
                }
            }
            Event::ListDomain(id) => {
                let found = id
                    .as_ref()
                    .and_then(|id| domains.iter().find(|d| d.id == *id));
                if let Some(c) = w.choices.as_mut() {
                    if let Some(d) = found {
                        c.list = d.values.clone().unwrap_or_default();
                    }
                    c.domain = id;
                }
            }
            Event::ListOk => {
                if let Some(c) = w.choices.take()
                    && let Some(r) = w.rows.get_mut(c.row)
                {
                    let found = c
                        .domain
                        .as_ref()
                        .and_then(|id| domains.iter().find(|d| d.id == *id));
                    match found {
                        // A range's bounds are the row's; a list's codes its values.
                        Some(d) if !d.coded() => {
                            r.values = None;
                            r.min = d.min.clone().unwrap_or_default();
                            r.max = d.max.clone().unwrap_or_default();
                        }
                        _ => r.values = (!c.list.is_empty()).then_some(c.list),
                    }
                    r.domain = c.domain;
                    r.multiple = c.multiple && r.values.is_some();
                }
            }
            Event::ListCancel => w.choices = None,
        }
        Task::none()
    }

    /// Kaydet: the fields and the renamed keys, one undo step; says what it
    /// did and how many values do not keep the new rules, or why not.
    fn save_layer_fields(&mut self) -> Task<Message> {
        if let Some(locked) = self.tree_locked() {
            if let Some(w) = self.gis.layer_fields.as_mut() {
                w.said = Some((Kind::Warn, locked.to_owned()));
            }
            return Task::none();
        }
        let (Some(w), Some(doc)) = (self.gis.layer_fields.as_mut(), self.document.as_mut()) else {
            return Task::none();
        };
        if let Some(p) = problem_of(&w.rows) {
            w.said = Some((Kind::Error, p));
            return Task::none();
        }
        let fields: Vec<LayerField> = w.rows.iter().map(field_of).collect();
        // A data layer's field is a column of its table (docs/adr/9318): a new one is added to the table first
        // (`cad.layers.columns`); a renamed one is refused, the table's column keeps its name and the layer would read a
        // column the table does not have. A field taken off the layer is no longer read; the column stays.
        if doc
            .model
            .layers()
            .get(&w.layer)
            .is_some_and(|n| n.data.is_some())
        {
            if let Some(r) = w
                .rows
                .iter()
                .find(|r| r.from.as_deref().is_some_and(|f| f != r.name))
            {
                w.said = Some((
                    Kind::Error,
                    format!(
                        "“{}” tablonun sütunu; adı burada değişmez. Takma ad verin ya da sütunu kaynakta yeniden adlandırıp {REFRESH}'e basın.",
                        r.from.as_deref().unwrap_or_default()
                    ),
                ));
                return Task::none();
            }
            let new: Vec<LayerField> = w
                .rows
                .iter()
                .filter(|r| r.from.is_none())
                .map(field_of)
                .collect();
            if !new.is_empty() {
                let input = kentos_commands::LayersColumns {
                    action: kentos_commands::LayerColumnsAction::Add,
                    layer: w.layer.clone(),
                    fields: Some(new),
                    expected_revision: None,
                };
                match kentos_native_application::layers_columns::execute(
                    &mut ExecutionContext::new(&mut doc.model),
                    input,
                ) {
                    CommandResult::Completed { .. } => {}
                    CommandResult::Failed { error }
                    | CommandResult::Conflict { error }
                    | CommandResult::NeedsInput { error } => {
                        w.said = Some((Kind::Error, error.message));
                        return Task::none();
                    }
                    CommandResult::Queued { .. } | CommandResult::Cancelled => return Task::none(),
                }
            }
        }
        // Through `cad.layers.edit`'s fields (docs/adr/0248 §1); its refusal in the window.
        let mut input = LayersEdit::new(LayerEditOperation::Fields);
        input.layer = Some(w.layer.clone());
        input.fields = Some(fields.clone());
        input.renames = Some(
            renames_of(&w.rows)
                .into_iter()
                .map(|(from, to)| FieldRename { from, to })
                .collect(),
        );
        match layers_edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { .. } => {}
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                w.said = Some((Kind::Error, error.message));
                return Task::none();
            }
            CommandResult::Queued { .. } | CommandResult::Cancelled => return Task::none(),
        }
        let model = &doc.model;
        let bad = model
            .by_layer(&w.layer)
            .flat_map(|e| {
                fields.iter().filter(|f| {
                    e.base()
                        .attrs
                        .get(&f.name)
                        .is_some_and(|v| !v.trim().is_empty() && check_value(f, v).is_err())
                })
            })
            .count();
        let name = model
            .layers()
            .get(&w.layer)
            .map_or_else(|| w.layer.clone(), |n| n.name.clone());
        self.gis.layer_fields = None;
        self.dialog = None;
        let tail = if bad > 0 {
            format!(
                " {bad} değer alanların kurallarına uymuyor; Tablo'da uyarı rengiyle gösterilir."
            )
        } else {
            String::new()
        };
        self.announce(
            Level::Info,
            format!("“{name}” katmanının alanları kaydedildi.{tail}"),
        );
        Task::none()
    }

    /// Kaynak şemasını yenile (docs/adr/9318): `cad.layers.columns`' refresh, the window's rows read again from the layer
    /// and what changed said under the table (nothing written when nothing changed).
    pub(crate) fn refresh_layer_columns(&mut self, layer: &str) -> Task<Message> {
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let input = kentos_commands::LayersColumns {
            action: kentos_commands::LayerColumnsAction::Refresh,
            layer: layer.to_owned(),
            fields: None,
            expected_revision: None,
        };
        let said = match kentos_native_application::layers_columns::execute(
            &mut ExecutionContext::new(&mut doc.model),
            input,
        ) {
            CommandResult::Completed { output, .. } => {
                let names = |list: &[String]| {
                    list.iter()
                        .map(|n| format!("“{n}”"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let text = match (output.added.is_empty(), output.removed.is_empty()) {
                    (true, true) => {
                        "Katmanın alanları tablonun sütunlarıyla aynı; bir şey değişmedi."
                            .to_owned()
                    }
                    (false, true) => format!("Tablodan alındı: {}.", names(&output.added)),
                    (true, false) => format!(
                        "Tabloda artık olmayan alanlar katmandan çıktı: {}.",
                        names(&output.removed)
                    ),
                    (false, false) => format!(
                        "Tablodan alındı: {}. Tabloda artık olmayan alanlar katmandan çıktı: {}.",
                        names(&output.added),
                        names(&output.removed)
                    ),
                };
                (Kind::Info, text)
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => (Kind::Error, error.message),
            CommandResult::Queued { .. } | CommandResult::Cancelled => return Task::none(),
        };
        let rows: Vec<FieldRow> = doc
            .model
            .layers()
            .get(layer)
            .map(|n| n.fields.iter().map(row_of).collect())
            .unwrap_or_default();
        if let Some(w) = self.gis.layer_fields.as_mut().filter(|w| w.layer == layer) {
            w.chosen = (!rows.is_empty()).then_some(0);
            w.saved = rows.clone();
            w.rows = rows;
            w.said = Some(said);
        }
        Task::none()
    }

    /// Kuralları kaynağa yaz (docs/adr/9324): `cad.layers.columns`' rules; which columns took a rule and the values the
    /// rows hold outside them said under the table.
    pub(crate) fn write_layer_rules(&mut self, layer: &str) -> Task<Message> {
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        // A database keeps its check constraints at every write; a GeoPackage's schema extension is read, not enforced.
        let database = doc
            .model
            .layers()
            .get(layer)
            .and_then(|n| n.data.as_ref())
            .is_some_and(|d| d.driver == "postgis");
        let input = kentos_commands::LayersColumns {
            action: kentos_commands::LayerColumnsAction::Rules,
            layer: layer.to_owned(),
            fields: None,
            expected_revision: None,
        };
        let said = match kentos_native_application::layers_columns::execute(
            &mut ExecutionContext::new(&mut doc.model),
            input,
        ) {
            CommandResult::Completed { output, .. } => {
                let names = output
                    .ruled
                    .iter()
                    .map(|n| format!("“{n}”"))
                    .collect::<Vec<_>>()
                    .join(", ");
                let outside: Vec<String> = output
                    .outside
                    .iter()
                    .flat_map(|o| {
                        o.values
                            .iter()
                            .map(move |v| format!("{} {} ({} satır)", o.field, v.value, v.rows))
                    })
                    .collect();
                let mut text = if database {
                    format!(
                        "Kaynağa kural olarak yazıldı: {names}. Veritabanı bundan sonraki her yazmayı bu kurallarla denetler."
                    )
                } else {
                    format!(
                        "Kaynağa kural olarak yazıldı: {names}. GeoPackage şema uzantısında tutar; başka programlar alanın \
                         listesini okur, dosya yazmayı kendisi denetlemez."
                    )
                };
                if !outside.is_empty() {
                    text.push_str(&format!(
                        " Kurala uymayan eski değerler satırlarında kaldı: {}.",
                        outside.join(", ")
                    ));
                    if database {
                        text.push_str(" O satırlar değer düzeltilmeden değiştirilemez.");
                    }
                }
                (
                    if outside.is_empty() {
                        Kind::Info
                    } else {
                        Kind::Warn
                    },
                    text,
                )
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => (Kind::Error, error.message),
            CommandResult::Queued { .. } | CommandResult::Cancelled => return Task::none(),
        };
        let ruled = said.0 != Kind::Error;
        if let Some(w) = self.gis.layer_fields.as_mut().filter(|w| w.layer == layer) {
            w.said = Some(said);
            if ruled {
                let mut columns = w.source_rules.clone().unwrap_or_default();
                for r in &w.rows {
                    if r.values.is_some() || !r.min.is_empty() || !r.max.is_empty() {
                        columns.push(r.name.clone());
                    }
                }
                columns.sort();
                columns.dedup();
                w.source_rules = Some(columns);
            }
        }
        Task::none()
    }

    /// Kullanıldığı yerler (docs/adr/0414 §4): the chosen saved field's places; a rename says what
    /// follows it and what a published release keeps.
    fn field_usage_box<'a>(&self, w: &Window) -> Element<'a, Message> {
        let Some(r) = w.chosen.and_then(|i| w.rows.get(i)) else {
            return iced::widget::space().into();
        };
        let Some(from) = r.from.as_deref() else {
            return container(label::muted(
                "Yeni alan: kaydedilince formlarda, koşullarda ve kurallarda kullanılabilir.",
            ))
            .into();
        };
        let uses = self.saved_field_uses(&w.layer, from);
        if uses.is_empty() {
            return container(label::muted(format!(
                "“{from}” alanı başka bir yerde kullanılmıyor."
            )))
            .into();
        }
        let kept = uses.iter().filter(|u| u.kept).count();
        let mut list = Column::new().spacing(2);
        for u in &uses {
            let mut line = row![
                icon(from_web(Some(match u.how {
                    kentos_commands::FieldUseHow::Key => "formEdit",
                    kentos_commands::FieldUseHow::Name => "layerFields",
                    kentos_commands::FieldUseHow::Expression => "expression",
                    kentos_commands::FieldUseHow::Template => "text",
                })))
                .size(14.0),
                label::body(u.place.clone()),
            ]
            .spacing(6)
            .align_y(Center);
            if u.kept {
                line = line.push(label::muted("yayımlanmış sürüm, değişmez"));
            }
            list = list.push(line);
        }
        let mut out = Column::new().spacing(6).push(label::strong(format!(
            "Kullanıldığı yerler ({})",
            uses.len()
        )));
        if r.name != from {
            let follows = uses
                .iter()
                .filter(|u| !u.kept && u.how != kentos_commands::FieldUseHow::Key)
                .count();
            let mut said = format!(
                "“{from}” adı “{}” olunca {follows} yer yeni adla güncellenecek; alanın anahtarıyla bağlı olanlar bağlı kalır.",
                r.name
            );
            if kept > 0 {
                said.push_str(&format!(
                    " Yayımlanmış sürümlerdeki {kept} yer değişmez: formu yeniden yayınlayın."
                ));
            }
            out = out.push(words::text_line(Kind::Warn, said));
        }
        out.push(
            container(
                iced::widget::scrollable(container(list).padding([4, 8]).width(Fill))
                    .width(Fill)
                    .height(Length::Fixed(typography::scaled(100.0))),
            )
            .style(style::container::field_box)
            .width(Fill),
        )
        .into()
    }

    /// The window's controls by their words (a trace's `dialog` step): the
    /// chosen row's fields by their headers (Ad, Takma ad, Varsayılan, En
    /// az, En çok, Uzunluk / Basamak), its Zorunlu box, a row by its number,
    /// the buttons.
    pub(crate) fn layer_fields_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.gis.layer_fields else {
            return Err(format!("{FIELDS_TITLE} penceresi açık değil"));
        };
        let chosen = || w.chosen.ok_or_else(|| "seçili alan yok".to_owned());
        Ok(match control {
            Control::Fill(label_words, t) => {
                let cell = match label_words {
                    "Ad" => Cell::Name,
                    "Takma ad" => Cell::Alias,
                    "Uzunluk / Basamak" => Cell::Size,
                    "Varsayılan" => Cell::Default,
                    "En az" => Cell::Min,
                    "En çok" => Cell::Max,
                    other => {
                        return Err(format!("“{FIELDS_TITLE}” penceresinde “{other}” alanı yok"));
                    }
                };
                Some(msg(Event::Type(chosen()?, cell, t.to_owned())))
            }
            Control::Check("Zorunlu", on) => {
                let i = chosen()?;
                (w.rows[i].required != on).then(|| msg(Event::Required(i, on)))
            }
            Control::Row(n) if n >= 1 && n <= w.rows.len() => Some(msg(Event::Choose(n - 1))),
            Control::Press(SAVE) => {
                (problem_of(&w.rows).is_none() && w.changed()).then(|| msg(Event::Save))
            }
            Control::Press(CANCEL) => Some(msg(Event::Cancel)),
            Control::Press(ADD) => Some(msg(Event::Add)),
            Control::Press(REMOVE) => w.chosen.map(|_| msg(Event::Remove)),
            Control::Press(UP) => w.chosen.filter(|&i| i > 0).map(|_| msg(Event::Up)),
            Control::Press(DOWN) => w
                .chosen
                .filter(|&i| i + 1 < w.rows.len())
                .map(|_| msg(Event::Down)),
            Control::Press(FROM_DATA) => Some(msg(Event::FromData)),
            Control::Press(MIGRATE) => Some(msg(Event::Migrate)),
            other => return Err(format!("“{FIELDS_TITLE}” penceresinde {other} yok")),
        })
    }
}

impl App {
    /// The layer's values written in their fields' canonical texts through `cad.fields.migrate`, as one
    /// undo step; the window says what changed and what did not fit (docs/adr/0439 §8).
    fn migrate_layer_values(&mut self, layer: &str) -> Task<Message> {
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let result = kentos_native_application::fields_migrate::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            kentos_commands::FieldsMigrate {
                layer: layer.to_owned(),
                fields: Vec::new(),
                expected_revision: None,
            },
        );
        let (said, done) = match result {
            kentos_commands::CommandResult::Completed { output, warnings } => {
                let changed: u32 = output.fields.iter().map(|f| f.changed).sum();
                let unfit: u32 = output.fields.iter().map(|f| f.unfit).sum();
                let mut text = if changed == 0 {
                    "Değerler zaten alanların biçiminde; bir şey değişmedi.".to_owned()
                } else {
                    format!(
                        "{} kayıtta {changed} değer alanların biçimine çevrildi.",
                        output.objects
                    )
                };
                if unfit > 0 {
                    text.push_str(&format!(
                        " {unfit} değer alanına uymadığı için yazıldığı gibi kaldı."
                    ));
                }
                if !output.unknown.is_empty() {
                    text.push_str(&format!(
                        " Alanı olmayan öznitelikler korundu: {}.",
                        output.unknown.join(", ")
                    ));
                }
                let kind = if warnings.is_empty() {
                    Kind::Ok
                } else {
                    Kind::Warn
                };
                ((kind, text), changed > 0)
            }
            kentos_commands::CommandResult::Failed { error }
            | kentos_commands::CommandResult::Conflict { error }
            | kentos_commands::CommandResult::NeedsInput { error } => {
                ((Kind::Error, error.message), false)
            }
            _ => return Task::none(),
        };
        if done {
            self.say(kentos_interaction::Level::Success, said.1.clone());
        }
        if let Some(w) = self.gis.layer_fields.as_mut() {
            w.said = Some(said);
        }
        Task::none()
    }
}

#[path = "layer_fields_view.rs"]
mod layer_fields_view;

#[cfg(test)]
#[path = "layer_fields_tests.rs"]
mod layer_fields_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// UR-063's pictures: Alanlar on the drawing's active layer with a field added, `.run/gui-evidence/kullanim-063/`.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        crate::files_testing::usage_shots("063", "alanlar", || {
            let mut app = crate::files_testing::app_with_drawing();
            let _ = app.update(Message::Run("layer.fields"));
            let _ = app.update(msg(Event::Add));
            app
        });
    }

    /// Where the box of `id` is drawn.
    fn box_at(
        snapshot: &mut kentos_ui::snapshot::Snapshot,
        app: &crate::app::App,
        id: iced::widget::Id,
    ) -> Option<iced::Rectangle> {
        use iced::Rectangle;
        use iced::advanced::widget::operation::TextInput;
        use iced::advanced::widget::{Id, Operation};
        use std::sync::{Arc, Mutex};
        struct Find(Id, Arc<Mutex<Option<Rectangle>>>);
        impl Operation for Find {
            fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
                operate(self);
            }
            fn text_input(&mut self, id: Option<&Id>, bounds: Rectangle, _: &mut dyn TextInput) {
                if id == Some(&self.0) {
                    *self.1.lock().expect("a lock") = Some(bounds);
                }
            }
        }
        let found = Arc::new(Mutex::new(None));
        snapshot.operate(app.view(), Box::new(Find(id, found.clone())));
        *found.lock().expect("a lock")
    }

    /// GIS-003: a press on the second field in the list chooses it at once, so Tekil in the settings is its own; saved,
    /// only the second field changed. With `KENTOS_SHOTS=1` the picture goes to `.run/gui-evidence/gis-003/`.
    #[test]
    fn a_click_into_a_rows_box_chooses_that_row() {
        use kentos_ui::snapshot::Input;
        let mut app = crate::files_testing::app_with_drawing();
        let layer = app
            .document
            .as_ref()
            .expect("open")
            .model
            .layers()
            .active()
            .to_owned();
        let _ = app.update(Message::Run("layer.fields"));
        for (i, name) in ["park_kodu", "bank_sayisi"].into_iter().enumerate() {
            let _ = app.update(msg(Event::Add));
            let _ = app.update(msg(Event::Type(i, Cell::Name, name.into())));
        }
        let _ = app.update(msg(Event::Choose(0)));
        let _ = app.update(msg(Event::Unique(true)));
        let _ = app.update(msg(Event::Save));
        let _ = app.update(Message::Run("layer.fields"));
        let w = app.gis.layer_fields.as_ref().expect("Alanlar is open");
        assert_eq!(w.chosen, Some(0));
        let mut shot = crate::files_testing::offscreen(iced::Size::new(1440., 900.));
        let mut update = |app: &mut crate::app::App, m| drop(app.update(m));
        shot.settle(&mut app, crate::app::App::view, &mut update);
        // The list's second field pressed (docs/adr/9349): its settings are the form's, its name box there.
        let at = crate::files_testing::find_text(&mut shot, &app, "bank_sayisi")
            .expect("the second field in the list");
        shot.input(
            &mut app,
            crate::app::App::view,
            &mut update,
            Input::Click(at.center()),
        );
        assert_eq!(
            app.gis.layer_fields.as_ref().expect("open").chosen,
            Some(1),
            "the clicked row is chosen"
        );
        shot.settle(&mut app, crate::app::App::view, &mut update);
        assert!(
            box_at(&mut shot, &app, cell_id(1, Cell::Name)).is_some(),
            "its name box in the settings"
        );
        crate::files_testing::evidence(&mut shot, &app, "gis-003", "ikinci-satir-secili");
        let _ = app.update(msg(Event::Unique(true)));
        let _ = app.update(msg(Event::Save));
        let doc = &app.document.as_ref().expect("open").model;
        let fields = &doc.layers().get(&layer).expect("the layer").fields;
        let unique: Vec<(&str, bool)> =
            fields.iter().map(|f| (f.name.as_str(), f.unique)).collect();
        assert_eq!(unique, [("park_kodu", true), ("bank_sayisi", true)]);
    }

    #[test]
    fn a_row_writes_its_kinds_own_parts_and_renames_say_old_and_new() {
        let mut r = row_of(&LayerField {
            alias: Some("Kat sayısı".into()),
            min: Some("1".into()),
            ..LayerField::new("Kat", LayerFieldKind::Integer)
        });
        r.size = "5".into();
        r.name = "Katlar".into();
        let f = field_of(&r);
        assert_eq!(
            (f.length, f.scale),
            (None, None),
            "an integer takes no size"
        );
        assert_eq!(f.min.as_deref(), Some("1"));
        assert_eq!(
            renames_of(&[r.clone()]),
            [("Kat".to_owned(), "Katlar".to_owned())]
        );
        r.kind = LayerFieldKind::Text;
        r.size = "x".into();
        assert!(problem_of(&[r]).is_some_and(|p| p.contains("uzunluğu bir tam sayı")));
    }
}
