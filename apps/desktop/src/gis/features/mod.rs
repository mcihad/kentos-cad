//! Öznitelik tablosu, the bottom panel's Tablo tab (docs/adr/0199 §4; the
//! web's `ui/bottom/FeatureTable.ts`): a layer's objects in a table, their
//! attributes by the layer's fields. The cells are read by
//! `kentos_interaction::feature_table`; the shared core's `feature_table`
//! shows and orders them, so both platforms show the same rows.
//!
//! - Katman ▾ picks the layer (at first the first selected object's, else the
//!   active one); Ara looks in the cells as they show (`*` any run); Göster
//!   takes every object, the selected ones or the ones in the view; İfade
//!   süzgeci keeps those an expression holds for (ε opens the İfade
//!   oluşturucu on it).
//! - A header press sorts (ascending, descending, the drawing's order); a row
//!   press selects (Ctrl turns one over, Shift takes the run), the drawing's
//!   selection shows in the rows; a double click on Sıra zooms to the object.
//! - A double click on a value edits it: a value list and yes or no in a
//!   list, anything else in a field; Enter writes it (`cad.entities.set`,
//!   “Değiştir”), Tab writes and goes right, Shift+Tab left, Esc gives up; a
//!   value its field refuses stays in the cell with what was typed.
//! - Alanlar… opens the layer's fields (`layer_fields.rs`).
//!
//! The rows are worked out once for the drawing, the selection, the view
//! (while Göster takes the view's) and the query as they are (docs/adr/0120).

use crate::gis;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use iced::Task;
use kentos_commands::{EntitiesSetProperties, Entity, PropertiesOperation, trim_white};
use kentos_domain::Slot;
use kentos_geometry_core::ops::feature_table::{Query, feature_table};
use kentos_interaction::feature_table::{FeatureTable, feature_table_of};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::document::Document;
use crate::points::{click_pick, focus_field};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Öznitelik tablosu: the bottom panel's Tablo tab (features/, docs/adr/0199 §4).
    command_row!("data.featureTable", |app, _id| app
        .open_feature_table_active()),
];

#[cfg(test)]
mod chain_tests;
pub(crate) mod conditions;
pub mod data;
pub(crate) mod data_bar;
#[cfg(test)]
mod follow_tests;
pub(crate) mod joins;
#[cfg(test)]
mod joins_data_tests;
#[cfg(test)]
mod joins_tests;
pub mod outgoing;
pub(crate) mod pending_rows;
mod records;
pub(crate) mod role_fields;
#[cfg(test)]
mod scope_tests;
pub(crate) mod source;
#[cfg(test)]
mod tests;
pub(crate) mod view;
pub(crate) mod whole;
#[cfg(test)]
mod whole_tests;
pub mod write;

/// The tab's words.
pub mod texts {
    pub const LAYER: &str = "Katman";
    pub const SEARCH: &str = "Ara";
    pub const SHOW: &str = "Göster";
    pub const ALL: &str = "Tümü";
    pub const SELECTED: &str = "Seçililer";
    pub const IN_VIEW: &str = "Görünümdekiler";
    /// Göster ▾ of İstatistik and Grafik: the rows this table shows.
    pub const BY_TABLE: &str = "Tablonun süzgeciyle";
    pub const FILTER: &str = "İfade süzgeci";
    pub const FILTER_HINT: &str =
        "Yalnız koşulu sağlayan nesneler: Kat > 3 ve Kullanım = \u{2019}K\u{2019}. Boşsa hepsi.";
    pub const ZOOM: &str = "Seçime yakınlaş";
    pub const ZOOM_HINT: &str = "Seçili nesnelere yakınlaştırır";
    pub const FIELDS: &str = "Alanlar…";
    pub const ADD_RECORD: &str = "Kayıt ekle";
    pub const ADD_RECORD_HINT: &str =
        "Katmana geometrisiz bir kayıt (tablo satırı) ekler; katmanın formu varsa form açılır";
    pub const DUPLICATE: &str = "Çoğalt";
    pub const DUPLICATE_HINT: &str =
        "Seçili nesneleri yerlerinde kopyalar; bileşik ilişkilerindeki alt kayıtlar da kopyalanır";
    pub const FIELDS_HINT: &str =
        "Katmanın alanları: adları, türleri, kuralları, varsayılanları ve değer listeleri";
    pub const CALCULATE: &str = "Alan hesapla…";
    pub const CALCULATE_HINT: &str = "Bir alana her nesne için bir ifadenin değerini yazar: seçililere, gösterilenlere ya da bütün katmana; önce önizler, değerler alanların kurallarıyla denetlenir.";
    pub const PASTE: &str = "Yapıştır";
    pub const PASTE_HINT: &str = "Panodaki hücreleri (elektronik tablodan, sekmeyle ayrılmış) ilk seçili satırdan başlayarak alanlara yazar; ilk satır alan adlarıysa başlık sayılır. Önce önizler.";
    pub const EXPORT: &str = "Dışa aktar";
    pub const MORE: &str = "Diğer";
    pub const MORE_HINT: &str = "Kayıt ekle, Çoğalt, Yapıştır ve Alanlar…";
    pub const EXPORT_HINT: &str = "Tablonun gösterilen satırlarını Excel (XLSX), OpenDocument (ODS) ya da CSV dosyasına yazar; alanlar türleriyle (sayı, tarih, evet/hayır).";
    pub const NO_LAYERS: &str = "Çizimde katman yok.";
    pub const NONE: &str = "Katmanda nesne yok.";
    pub const NO_MATCH: &str = "Süzgece uyan nesne yok.";
    pub const EMPTY: &str = "—";
    /// A value never written (docs/adr/9188): apart from an empty text, which shows empty.
    pub const NULL: &str = "NULL";
}

/// How a value never written (NULL) is drawn in a table (docs/adr/9188): muted, so an empty text (drawn empty) and a
/// text that says “NULL” are told apart from it.
pub(crate) fn null_cell<'a>() -> kentos_ui::widget::elided::Elided<'a> {
    kentos_ui::widget::table::text(texts::NULL).style(kentos_ui::style::text::muted)
}

/// Göster's choices (the core's `show`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Show {
    #[default]
    All,
    Selected,
    InView,
    /// İstatistik and Grafik only: the rows the table shows now (its Ara, Göster and İfade süzgeci).
    Table,
}

impl Show {
    pub const ALL: [Show; 3] = [Show::All, Show::Selected, Show::InView];
    /// Göster ▾ of İstatistik and Grafik: the table's three and the table's own filter (docs/adr/0546 §2).
    pub const WITH_TABLE: [Show; 4] = [Show::All, Show::Selected, Show::InView, Show::Table];

    pub fn label(self) -> &'static str {
        match self {
            Show::All => texts::ALL,
            Show::Selected => texts::SELECTED,
            Show::InView => texts::IN_VIEW,
            Show::Table => texts::BY_TABLE,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Show::All => "all",
            Show::Selected => "selected",
            Show::InView => "inView",
            // The table's own list never offers it; its rows are the table's.
            Show::Table => "all",
        }
    }
}

/// Which way an edit ends: Enter, Tab, Shift+Tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Walk {
    Right,
    Left,
}

/// Which way Tab takes the editor (the app's key handler sends it).
pub(crate) fn walk(shift: bool) -> Walk {
    if shift { Walk::Left } else { Walk::Right }
}

/// The tab's messages.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// Katman ▾: a layer by id.
    Layer(String),
    /// Etkin katmana geç: the table pinned to a layer lets go and follows the active one (the second round's T34).
    FollowActive,
    /// Düzenlenen katmanlar ▾: an edited layer made the active one and the table's (docs/adr/9347).
    EditedLayer(String),
    /// Süzülen katman (false) or Kaynağın tümü (true) on a data layer with a Katman süzgeci (docs/adr/9348).
    SourceAll(bool),
    /// The Form view's “… için form oluştur” (GIS-026): the designer's new form on this layer.
    NewFormFor(String),
    Search(String),
    Show(Show),
    Filter(String),
    /// ε: the İfade oluşturucu on the filter.
    Builder,
    /// A header pressed, by the table's column (0: Sıra).
    Sort(usize),
    /// A column's edge dragged: the model's column and its new width.
    Width(usize, f32),
    /// A column's edge double-clicked: the model's column, as wide as what it shows.
    Fit(usize),
    /// A row pressed, by its place in the order shown.
    Press(usize),
    /// A row's Sıra double-clicked: that object, zoomed to.
    Zoom(usize),
    /// Seçime yakınlaş.
    ZoomSelection,
    /// Alanlar….
    Fields,
    /// Kayıt ekle (docs/adr/0410 §4): a record without a geometry on the layer shown.
    AddRecord,
    /// Çoğalt (docs/adr/0415): the selected objects copied with the records they hold.
    Duplicate,
    /// Tablo or Form (docs/adr/0416).
    Pane(Pane),
    /// A record of the Form view's list pressed (its place among the rows shown).
    FormRow(usize),
    /// Dışa aktar ▾ (docs/adr/0223 §3): the rows shown written in a format.
    Export(kentos_commands::WorkbookFormat),
    /// A value cell double-clicked: the row and the model's column.
    Edit(usize, usize),
    /// The editor's text typed.
    Input(String),
    /// A list editor's choice: written at once.
    Choose(String),
    /// The edit ends: written and gone a way (Tab, Shift+Tab), or stopped
    /// (a press elsewhere: a refused value is given up).
    Finish(Option<Walk>),
    /// Enter: written, and the editor stops; a refused value stays in it.
    Enter,
    /// Esc: the edit given up.
    Cancel,
    /// Alan hesapla and Yapıştır (write.rs, docs/adr/0507).
    Write(write::WriteEvent),
    /// Sütunlar ▾ (outgoing.rs, docs/adr/0546 §1): a column hidden or shown.
    Columns(outgoing::ColumnsEvent),
    /// Kopyala: the rows shown on the clipboard.
    Copy,
    /// İncele ▾: İstatistik or Grafik over the rows shown.
    Analyse(outgoing::Analyse),
    /// The source line of a bound layer (source.rs, docs/adr/0546 §3).
    Source(source::SourceEvent),
    /// A data layer's table (data.rs, docs/adr/9102 §5).
    Data(data::DataEvent),
    /// Kaynağın tümü (whole.rs, docs/adr/0591 §4).
    Whole(whole::WholeEvent),
    /// Katman ▾: a join view by id (joins.rs, docs/adr/0527).
    View(String),
    /// A join view's row pressed: its records selected.
    JoinPress(usize),
    /// A join view's cell double-clicked: the row and the column.
    JoinEdit(usize, usize),
    JoinInput(String),
    /// A join view's column edge dragged: the column and its new width.
    JoinWidth(usize, f32),
    /// Enter: written to the cell's record.
    JoinEnter,
    JoinCancel,
    /// Dışa aktar ▾ on a join view: its rows in a workbook (docs/adr/0632 §3).
    JoinExport(kentos_commands::WorkbookFormat),
    /// Yeniden dene on a view whose source's table could not be read: read again (docs/adr/0740 §2).
    JoinRetry,
}

/// The rows as worked out for a drawing, a selection, the view and a query.
#[derive(Clone, Debug, Default)]
pub struct Rows {
    /// The layer shown; none without layers.
    pub layer: Option<String>,
    /// The drawing's layers: id, path and object count, in the list's order.
    pub layers: Vec<(String, String, usize)>,
    /// The layer's objects in the drawing's order.
    pub slots: Vec<Slot>,
    pub table: FeatureTable,
    /// The rows shown, by their index in `slots`, in the order shown.
    pub shown: Vec<usize>,
    pub first_selected: Option<usize>,
    /// The model's columns the table shows (the reader may hide some, docs/adr/0546 §1).
    pub visible: Vec<usize>,
    /// Why the expression filter cannot be read.
    pub filter_error: Option<String>,
    /// The sorted column in the model's columns.
    pub sorted: Option<usize>,
    /// Koşullu biçim (docs/adr/0413 §4): the layer's rules, and for each of them whether it holds
    /// for each object (by its index in `slots`); a rule that cannot be read holds for none.
    pub styles: Vec<kentos_commands::TableStyle>,
    pub holds: Vec<Vec<bool>>,
    /// The layer's fields the caller does not read, left out (docs/adr/9150).
    pub withheld: Vec<String>,
}

impl Rows {
    /// What the rules give the cell of row `at` (its index in `slots`) under `field` (none: Tür).
    pub(crate) fn look(&self, at: usize, field: Option<&str>) -> kentos_commands::CellLook {
        if self.styles.is_empty() {
            return kentos_commands::CellLook::default();
        }
        let holds: Vec<bool> = self
            .holds
            .iter()
            .map(|h| h.get(at).copied().unwrap_or(false))
            .collect();
        kentos_commands::cell_look(&self.styles, &holds, field)
    }
}

/// The open drawing (its session), its changes, the selection's version, the
/// view (while it counts) and the query's.
type Key = (u64, u64, u64, [u64; 4], u64);

/// The Tür column's sort key (no attribute is named so).
const KIND_SORT: &str = "\u{0}tür";

/// What the Tablo tab shows: the rows, or the records beside one record's form (docs/adr/0416).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Pane {
    #[default]
    Table,
    Form,
}

impl std::fmt::Display for Pane {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Pane::Table => "Tablo",
            Pane::Form => "Form",
        })
    }
}

/// The tab's state, kept for as long as the app lives.
#[derive(Default)]
pub struct FeaturesPanel {
    pub layer: Option<String>,
    /// Tablo or Form (docs/adr/0416).
    pub pane: Pane,
    pub search: String,
    pub show: Show,
    pub filter: String,
    pub sort: Option<String>,
    descending: bool,
    anchor: Option<usize>,
    /// The cell edited (its object and the model's column) and its text.
    editing: Option<(Slot, usize)>,
    text: String,
    version: u64,
    cache: RefCell<Option<(Key, Rows)>>,
    /// Alan hesapla or Yapıştır while open (write.rs).
    pub write: Option<write::WriteWindow>,
    /// The join view shown instead of a layer (joins.rs, docs/adr/0527).
    pub join: joins::JoinPane,
    /// The columns the reader hid, by layer and attribute key (outgoing.rs).
    pub(crate) hidden: BTreeMap<String, BTreeSet<String>>,
    /// The widths the reader gave by dragging, by what the table shows and its column; for the session.
    pub(crate) widths: BTreeMap<(String, String), f32>,
    /// A bound layer's state as last read, and Yenile's count (source.rs).
    pub(crate) source: RefCell<Option<source::SourceLine>>,
    pub(crate) source_refresh: u64,
    /// Kaynağın tümü: the bound layer's source read whole (whole.rs).
    pub(crate) whole: whole::WholePane,
    /// A data layer's rows read from its source a page at a time (data.rs, docs/adr/9102 §5).
    pub data: data::DataTable,
    /// Each layer's Ara, İfade süzgeci and order while the table shows another, and the layer the ones in the bar are
    /// of (conditions.rs, docs/adr/9132).
    pub(crate) kept: BTreeMap<conditions::Key, conditions::Conditions>,
    pub(crate) conditions_of: Option<conditions::Key>,
}

impl FeaturesPanel {
    pub(crate) fn changed(&mut self) {
        self.version += 1;
    }

    /// Whether a cell is being edited: Tab is its key then.
    pub fn editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The choices as a new session starts them (the pictures start each scene from them).
    #[cfg(any(test, feature = "testing"))]
    pub fn reset(&mut self, layer: Option<String>) {
        *self = FeaturesPanel {
            layer,
            ..FeaturesPanel::default()
        };
    }
}

/// What a join view's dragged widths are kept under, before its id (a layer's id is never this).
pub(crate) const JOIN_WIDTHS: &str = "birlesik:";

/// Under which name a column's dragged width is kept: the layer shown and the column.
pub(crate) fn column_key(rows: &Rows, j: usize) -> Option<(String, String)> {
    let column = rows.table.columns.get(j)?;
    Some((
        rows.layer.clone().unwrap_or_default(),
        column.key.clone().unwrap_or_else(|| column.label.clone()),
    ))
}

/// A column's width as wide as its header and what it shows (the first rows of a long table): in the unit of
/// `Column::width`, as a drag gives it.
fn fitted_width(rows: &Rows, header: &str, j: usize) -> f32 {
    // Measuring is cached; a table of 100 000 rows does not stop the double click.
    const MEASURED_ROWS: usize = 2_000;
    /// The sort arrow's room in the header.
    const ARROW: f32 = 15.0;
    let body = kentos_ui::theme::typography::body();
    let number = rows
        .table
        .columns
        .get(j)
        .is_some_and(|c| c.order == "number");
    let values = rows
        .shown
        .iter()
        .take(MEASURED_ROWS)
        .filter_map(|&at| rows.table.rows.get(at)?.cells.get(j))
        .map(|cell| {
            if number {
                kentos_ui::theme::typography::mono_width(&cell.shown, body)
            } else {
                kentos_ui::theme::typography::measured_width(&cell.shown, body, false)
            }
        })
        .fold(0.0, f32::max);
    let title = kentos_ui::theme::typography::measured_width(
        header,
        kentos_ui::theme::typography::caption(),
        true,
    ) + ARROW;
    kentos_ui::theme::typography::unscaled((values.max(title) + 2.0).ceil())
}

/// A header press: ascending, then descending, then the drawing's order.
pub fn next_sort(sort: &Option<String>, descending: bool, key: &str) -> (Option<String>, bool) {
    match sort {
        Some(k) if k == key && descending => (None, false),
        Some(k) if k == key => (Some(key.to_owned()), true),
        _ => (Some(key.to_owned()), false),
    }
}

impl App {
    /// The layer shown: the one chosen while it is a layer, else the first
    /// selected object's, else the active one, else the first.
    pub(crate) fn feature_layer(&self, doc: &Document) -> Option<String> {
        let layers = doc.model.layers();
        let is_layer = |id: &str| {
            layers
                .get(id)
                .is_some_and(|n| n.kind == kentos_commands::LayerNodeType::Layer)
        };
        if let Some(l) = self.gis.features.layer.as_deref().filter(|l| is_layer(l)) {
            return Some(l.to_owned());
        }
        let first = self
            .selection
            .ids()
            .iter()
            .find_map(|&s| doc.model.get(s))
            .map(|e| e.base().layer_id.clone())
            .filter(|l| is_layer(l));
        first
            .or_else(|| Some(layers.active().to_owned()).filter(|l| is_layer(l)))
            .or_else(|| layers.leaves().first().map(|n| n.id.clone()))
    }

    /// The rows for the drawing, the selection, the view and the query as
    /// they are, worked out again only when one of them changed.
    pub fn feature_rows(&self, doc: &Document) -> Rows {
        let panel = &self.gis.features;
        let view = self.viewport.camera.visible_bounds();
        let view_key = if panel.show == Show::InView {
            [
                view.min_x.to_bits(),
                view.min_y.to_bits(),
                view.max_x.to_bits(),
                view.max_y.to_bits(),
            ]
        } else {
            [0; 4]
        };
        // The layer the table resolves to counts too: without a layer picked it is the active one, and making another
        // layer active changes no drawing.
        let resolved = {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            self.feature_layer(doc).hash(&mut h);
            h.finish()
        };
        let key = (
            doc.session,
            doc.model.generation(),
            self.selection.version(),
            view_key,
            panel.version.wrapping_add(resolved),
        );
        if let Some((known, rows)) = panel.cache.borrow().as_ref()
            && *known == key
        {
            return rows.clone();
        }
        let model = &doc.model;
        let layer = self.feature_layer(doc);
        let layers = model
            .layers()
            .leaves()
            .iter()
            .map(|n| {
                (
                    n.id.clone(),
                    model.layers().path(&n.id),
                    // A filtered layer counts what passes its filter (docs/adr/0211 §1).
                    self.spatial
                        .filter_counts(&n.id)
                        .map_or_else(|| model.by_layer(&n.id).count(), |(passed, _)| passed),
                )
            })
            .collect();
        let entities: Vec<&Entity> = layer
            .as_deref()
            .map(|l| {
                model
                    .by_layer(l)
                    .filter(|e| self.spatial.filter_shown(Slot(e.base().id)))
                    .collect()
            })
            .unwrap_or_default();
        let slots: Vec<Slot> = entities.iter().map(|e| Slot(e.base().id)).collect();
        let in_view: std::collections::HashSet<Slot> = if panel.show == Show::InView {
            let a = kentos_interaction::Vec2 {
                x: view.min_x,
                y: view.min_y,
            };
            let b = kentos_interaction::Vec2 {
                x: view.max_x,
                y: view.max_y,
            };
            self.spatial.in_rect(a, b, true).into_iter().collect()
        } else {
            Default::default()
        };
        let node = layer.as_deref().and_then(|l| model.layers().get(l));
        let (passes, filter_error) = filter_passes(&panel.filter, &entities, node, model, &|| {
            self.expression_variables()
        });
        // The fields a caller through forms does not read are no columns of its table (docs/adr/9150).
        let withheld = layer
            .as_deref()
            .map(|l| self.withheld_fields(l))
            .unwrap_or_default();
        let fields: Vec<kentos_commands::LayerField> = layer
            .as_deref()
            .and_then(|l| model.layers().get(l))
            .map(|n| n.fields.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|f| !withheld.contains(&f.name))
            .collect();
        let mut table = feature_table_of(
            &fields,
            &entities,
            &|e| self.selection.contains(Slot(e.base().id)),
            &|e| in_view.contains(&Slot(e.base().id)),
            passes.as_deref(),
        );
        // An attribute of the objects the caller does not read is no column either (a copy read before the role
        // changed, say): its cells go with it, the problems' places follow (docs/adr/9150).
        if !withheld.is_empty() {
            let gone: Vec<usize> = table
                .columns
                .iter()
                .enumerate()
                .filter(|(_, c)| c.key.as_ref().is_some_and(|k| withheld.contains(k)))
                .map(|(j, _)| j)
                .collect();
            for &j in gone.iter().rev() {
                table.columns.remove(j);
                for r in &mut table.rows {
                    if j < r.cells.len() {
                        r.cells.remove(j);
                    }
                }
            }
            if !gone.is_empty() {
                let moved = |j: usize| j - gone.iter().filter(|&&g| g < j).count();
                table.problems = std::mem::take(&mut table.problems)
                    .into_iter()
                    .filter(|((_, j), _)| !gone.contains(j))
                    .map(|((i, j), why)| ((i, moved(j)), why))
                    .collect();
            }
        }
        // A form's lists from other layers: their codes shown by their labels (docs/adr/0410 §4).
        if let Some(l) = layer.as_deref() {
            let labels = self.lookup_labels(doc, l, &fields);
            if !labels.is_empty() {
                kentos_interaction::feature_table::show_labels(&mut table, &labels);
            }
        }
        let sorted = match panel.sort.as_deref() {
            None => None,
            Some(KIND_SORT) => Some(0),
            Some(k) => table
                .columns
                .iter()
                .position(|c| c.key.as_deref() == Some(k)),
        };
        let columns: Vec<_> = table.columns.iter().map(|c| c.core()).collect();
        let shown: Vec<usize> = feature_table(
            &columns,
            &table.rows,
            &Query {
                search: panel.search.clone(),
                show: panel.show.word().to_owned(),
                sort: sorted,
                descending: panel.descending,
            },
        )
        .into_iter()
        .map(|i| i as usize)
        .collect();
        let first_selected = shown
            .iter()
            .position(|&i| self.selection.contains(slots[i]));
        // Koşullu biçim: each rule's condition over every object, as the filter's (docs/adr/0413 §4).
        let styles = layer
            .as_deref()
            .and_then(|l| model.layers().get(l))
            .map(|n| n.table_styles.clone())
            .unwrap_or_default();
        let holds = styles
            .iter()
            .map(|s| {
                filter_passes(&s.condition, &entities, None, model, &|| {
                    self.expression_variables()
                })
                .0
                .unwrap_or_else(|| vec![false; entities.len()])
            })
            .collect();
        let visible = kentos_interaction::feature_table::visible_columns(
            &table,
            &layer
                .as_deref()
                .and_then(|l| panel.hidden.get(l))
                .cloned()
                .unwrap_or_default(),
        );
        let rows = Rows {
            layer,
            layers,
            slots,
            table,
            shown,
            first_selected,
            visible,
            filter_error,
            sorted,
            styles,
            holds,
            withheld,
        };
        *panel.cache.borrow_mut() = Some((key, rows.clone()));
        rows
    }

    /// The fields of `layer` its form lists from other layers (docs/adr/0404), each with its codes'
    /// labels.
    fn lookup_labels(
        &self,
        doc: &Document,
        layer: &str,
        fields: &[kentos_commands::LayerField],
    ) -> Vec<(String, std::collections::BTreeMap<String, String>)> {
        lookup_labels(&doc.model, layer, fields)
    }

    /// Öznitelik tablosu (`data.featureTable`): the bottom panel on its Tablo
    /// tab, as tall as Arama's at least (the rows want room; a taller panel stays).
    /// Tablo, the ribbon's and the command's (the second round's T34): the active layer's table. A layer the table was
    /// pinned to (Katman ▾) lets go; with objects chosen on the drawing the table shows their layer, as it follows them.
    /// The callers that open the table on a layer of their own pin it after this.
    pub fn open_feature_table_active(&mut self) {
        if self.gis.features.layer.take().is_some() {
            self.gis.features.join.view = None;
            self.gis.features.editing = None;
            self.gis.features.changed();
        }
        self.open_feature_table();
        self.table_conditions_follow();
    }

    pub fn open_feature_table(&mut self) {
        // A program without the tab says where it is (module_surfaces.rs).
        if !self.open_bottom_tab(crate::bottom::BottomTab::Table) {
            return;
        }
        self.show_bottom(crate::bottom::BottomTab::Table);
        let least = crate::search::PANEL_HEIGHT;
        let bar = f64::from(kentos_ui::widget::tabs::height());
        if f64::from(self.bottom_log()) + bar < least {
            self.bottom_dragged(Some((least - bar) as f32), std::time::Instant::now());
        }
    }

    /// The objects shown now, in the order shown.
    pub(crate) fn shown_features(&self) -> Vec<Slot> {
        self.document
            .as_ref()
            .map(|doc| {
                let rows = self.feature_rows(doc);
                rows.shown.iter().map(|&i| rows.slots[i]).collect()
            })
            .unwrap_or_default()
    }

    /// The forms and the table's record left when another drawing comes on screen (GIS-022): the docked form and the
    /// forms waiting under it closed, the table's layer, search, sort and edit started again; an unsaved entry is
    /// said by its form and record so nothing is lost unseen.
    pub(crate) fn leave_forms_of_document(&mut self) {
        let unsaved = self
            .gis
            .form_entry
            .as_ref()
            .filter(|e| e.dirty_now())
            .map(|e| e.name.clone());
        self.gis.form_entry = None;
        self.gis.form_stack.clear();
        let panel = std::mem::take(&mut self.gis.features);
        self.gis.features = FeaturesPanel {
            pane: panel.pane,
            hidden: panel.hidden,
            widths: panel.widths,
            ..FeaturesPanel::default()
        };
        if let Some(name) = unsaved {
            self.say(
                kentos_interaction::Level::Warn,
                format!("“{name}” formundaki kaydedilmemiş giriş önceki projede kaldı; yazılmadı."),
            );
        }
    }

    /// Whether the docked form holds an unsaved entry: then the table does not leave its record (GIS-024), it says
    /// so; true when it may go on.
    fn docked_form_may_leave(&mut self) -> bool {
        if self
            .gis
            .form_entry
            .as_ref()
            .is_some_and(|e| e.docked && e.dirty_now())
        {
            self.say(
                kentos_interaction::Level::Warn,
                "Kaydedilmemiş değişiklik var: önce Kaydet’e basın ya da Vazgeç’le bırakın.",
            );
            return false;
        }
        true
    }

    pub(crate) fn features_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Layer(id) => {
                // Another layer leaves the record: an unsaved entry stops it, as another row does (GIS-024).
                if !self.docked_form_may_leave() {
                    return Task::none();
                }
                if self.gis.form_entry.as_ref().is_some_and(|e| e.docked) {
                    self.gis.form_entry = None;
                }
                // İstatistik and Grafik over the table's rows follow its layer.
                if self.gis.charts.show == Show::Table {
                    self.gis.charts.layer = Some(id.clone());
                    self.gis.charts.field = None;
                }
                self.gis.features.layer = Some(id);
                self.gis.features.join.view = None;
                self.gis.features.editing = None;
                self.gis.features.changed();
                // Its own Ara, İfade süzgeci and order, the ones left kept under the layer left (docs/adr/9132).
                self.table_conditions_follow();
            }
            Event::NewFormFor(layer) => {
                // The designer opened on a new form of the table's layer, its name the layer's: the fields come
                // with it whatever layer is active on the map (GIS-026).
                let name = self
                    .document
                    .as_ref()
                    .and_then(|d| d.model.layers().get(&layer).map(|n| n.name.clone()))
                    .unwrap_or_default();
                let opened = self.update(Message::Run("data.forms"));
                for e in [
                    crate::forms::designer::Event::NewForm,
                    crate::forms::designer::Event::NewLayer(layer),
                    crate::forms::designer::Event::NewName(name),
                ] {
                    let _ = self.forms_event(e);
                }
                return opened;
            }
            Event::Search(text) => {
                self.gis.features.search = text;
                self.gis.features.changed();
                return self.form_follows_rows();
            }
            Event::FollowActive => {
                if !self.docked_form_may_leave() {
                    return Task::none();
                }
                self.gis.features.layer = None;
                self.gis.features.join.view = None;
                self.gis.features.editing = None;
                self.gis.features.changed();
                self.table_conditions_follow();
            }
            Event::Show(show) => {
                self.gis.features.show = show;
                self.gis.features.changed();
                return self.form_follows_rows();
            }
            Event::Filter(text) => {
                self.gis.features.filter = text;
                self.gis.features.changed();
                let followed = self.form_follows_rows();
                return Task::batch([followed, self.whole_filtered()]);
            }
            Event::Builder => return self.open_builder_for_features(),
            Event::Write(e) => return self.features_write_event(e),
            Event::Columns(e) => self.features_columns_event(e),
            Event::Copy => return self.features_copy(),
            Event::Analyse(to) => self.features_analyse(to),
            Event::Source(e) => return self.features_source_event(e),
            Event::Whole(e) => return self.whole_event(e),
            Event::Data(e) => return self.data_table_event(e),
            Event::View(id) => {
                self.gis.features.join.view = Some(id);
                self.gis.features.editing = None;
                self.gis.features.changed();
            }
            Event::JoinPress(_)
            | Event::JoinEdit(..)
            | Event::JoinInput(_)
            | Event::JoinWidth(..)
            | Event::JoinEnter
            | Event::JoinCancel
            | Event::JoinExport(_) => return self.join_event(event),
            Event::JoinRetry => self.gis.features.changed(),
            Event::Sort(column) => {
                let Some(doc) = &self.document else {
                    return Task::none();
                };
                let rows = self.feature_rows(doc);
                let p = &mut self.gis.features;
                if column == 0 {
                    (p.sort, p.descending) = (None, false);
                } else if let Some(c) = rows.table.columns.get(column - 1) {
                    let key = c.key.clone().unwrap_or_else(|| KIND_SORT.to_owned());
                    (p.sort, p.descending) = next_sort(&p.sort, p.descending, &key);
                }
                p.changed();
                return self.form_follows_rows();
            }
            Event::Width(j, width) => {
                if let Some(doc) = &self.document {
                    let rows = self.feature_rows(doc);
                    if let Some(key) = column_key(&rows, j) {
                        self.gis.features.widths.insert(key, width);
                    }
                }
            }
            Event::Fit(j) => {
                if let Some(doc) = &self.document {
                    let rows = self.feature_rows(doc);
                    if let Some(key) = column_key(&rows, j) {
                        let width = fitted_width(&rows, &Self::feature_header(&rows, j), j);
                        self.gis.features.widths.insert(key, width);
                    }
                }
            }
            Event::Press(at) => {
                let shown = self.shown_features();
                if at >= shown.len() {
                    return Task::none();
                }
                let (ctrl, shift) = (self.modifiers.control(), self.modifiers.shift());
                let ids = click_pick(
                    self.selection.ids(),
                    &shown,
                    at,
                    self.gis.features.anchor,
                    ctrl,
                    shift,
                );
                if !shift {
                    self.gis.features.anchor = Some(at);
                }
                self.selection.set(ids);
            }
            Event::Zoom(at) => {
                if let Some(&slot) = self.shown_features().get(at) {
                    self.selection.set([slot]);
                    self.navigating(Self::zoom_selection);
                }
            }
            Event::ZoomSelection => self.navigating(Self::zoom_selection),
            Event::AddRecord => return self.feature_add_record(),
            Event::Duplicate => return self.duplicate_selected(),
            // Düzenlenen katmanlar ▾ (data_bar.rs, docs/adr/9347): the layer made the active one and the table's.
            Event::SourceAll(all) => self.gis.features.data.source_all = all,
            Event::EditedLayer(id) => {
                if let Some(doc) = self.document.as_mut() {
                    doc.model.set_active_layer(&id);
                }
                return self.features_event(Event::Layer(id));
            }
            Event::Pane(pane) => {
                // A data layer's one chosen row opens its form (the CBS review's 2nd item): for editing while its layer is
                // edited, for reading with Düzenle otherwise; without a chosen row or a form the table stays, said why.
                if pane == Pane::Form && self.data_table_layer().is_some() {
                    if let Some((layer, key)) = self.data_form_target() {
                        return self.open_form_on_row(layer, key);
                    }
                    // A new row chosen (its object in the drawing): its record's form, as Öznitelikleri gir.
                    if self
                        .one_object_layer()
                        .is_some_and(|l| Some(l) == self.data_table_layer().map(|n| n.id))
                    {
                        return self.run("data.formEdit");
                    }
                    let rows = self.data_rows_chosen();
                    self.say(
                        kentos_interaction::Level::Info,
                        crate::forms::row_target::choose_one(rows),
                    );
                    return Task::none();
                }
                if pane != Pane::Form && !self.docked_form_may_leave() {
                    return Task::none();
                }
                self.gis.features.pane = pane;
                if pane == Pane::Form {
                    return self.dock_form_on_selection();
                }
                if self.gis.form_entry.as_ref().is_some_and(|e| e.docked) {
                    self.gis.form_entry = None;
                }
            }
            Event::FormRow(i) => {
                let slot = self.shown_features().get(i).copied();
                if let Some(slot) = slot {
                    if !self.docked_form_may_leave() {
                        return Task::none();
                    }
                    self.selection.set([slot]);
                    return self.dock_form_on(slot);
                }
            }
            Event::Export(format) => return self.features_export(format),
            Event::Fields => {
                let layer = self
                    .document
                    .as_ref()
                    .and_then(|doc| self.feature_layer(doc));
                if let Some(layer) = layer {
                    return self.open_layer_fields(&layer);
                }
            }
            Event::Edit(at, column) => {
                let Some(&slot) = self.shown_features().get(at) else {
                    return Task::none();
                };
                return self.edit_feature(Some((slot, column)));
            }
            Event::Input(text) => self.gis.features.text = text,
            Event::Choose(text) => {
                self.gis.features.text = text;
                return self.finish_feature(None, true);
            }
            Event::Finish(walk) => return self.finish_feature(walk, walk.is_some()),
            Event::Enter => return self.finish_feature(None, true),
            Event::Cancel => self.gis.features.editing = None,
        }
        Task::none()
    }

    /// The cell edited from now (none: no editor), its text the value as its
    /// field shows it (a refused one as written).
    fn edit_feature(&mut self, to: Option<(Slot, usize)>) -> Task<Message> {
        self.gis.features.editing = to;
        let Some((slot, column)) = to else {
            return Task::none();
        };
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let rows = self.feature_rows(doc);
        let (Some(c), Some(e)) = (rows.table.columns.get(column), doc.model.get(slot)) else {
            self.gis.features.editing = None;
            return Task::none();
        };
        // A locked layer's cell opens no editor (GIS-028), as its form and its properties are read only: said at
        // once, not after a value is typed; choosing, copying and zooming go on.
        if doc.model.layers().is_locked(&e.base().layer_id) {
            let name = doc
                .model
                .layers()
                .get(&e.base().layer_id)
                .map_or_else(|| e.base().layer_id.clone(), |n| n.name.clone());
            self.gis.features.editing = None;
            self.warn(format!(
                "“{name}” katmanı kilitli; değeri düzenlenemez. Kilidi Katmanlar panelinden açın."
            ));
            return Task::none();
        }
        // A value the bound table always makes itself is shown, not written (docs/adr/0754 §3).
        let Some(key) = c.key.as_ref().filter(|_| {
            !c.field
                .as_ref()
                .is_some_and(kentos_commands::LayerField::made_always)
        }) else {
            self.gis.features.editing = None;
            return Task::none();
        };
        let raw = e.base().attrs.get(key).cloned().unwrap_or_default();
        self.gis.features.text = match &c.field {
            Some(f) => match kentos_commands::check_value(f, &raw) {
                Ok(v) if !v.is_empty() => kentos_commands::display_value(f, &v),
                _ => raw,
            },
            None => raw,
        };
        focus_field()
    }

    /// The edit ends with the editor's text: written (blank takes the
    /// attribute away), then the editor goes `walk`'s way (none: it stops).
    /// A value refused keeps the cell open with what was typed when a key
    /// ended it (`keep`).
    fn finish_feature(&mut self, walk: Option<Walk>, keep: bool) -> Task<Message> {
        let Some((slot, column)) = self.gis.features.editing else {
            return Task::none();
        };
        let text = std::mem::take(&mut self.gis.features.text);
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let rows = self.feature_rows(doc);
        let last = rows.table.columns.len().saturating_sub(1);
        let (Some(key), Some(uid)) = (
            rows.table.columns.get(column).and_then(|c| c.key.clone()),
            doc.model.uid(slot),
        ) else {
            self.gis.features.editing = None;
            return Task::none();
        };
        let value = (!trim_white(&text).is_empty()).then(|| text.clone());
        let input = EntitiesSetProperties {
            line_pattern: None,
            line_type: None,
            line_type_scale: None,
            transparency: None,
            wipeout: None,
            uids: vec![uid.to_string()],
            layer_id: None,
            color: None,
            line_weight: None,
            symbol: None,
            attrs: Some([(key, value)].into_iter().collect()),
            label: None,
            unlink: false,
            name_text: false,
            operation: PropertiesOperation::Attributes,
            expected_revision: None,
            attachments: None,
        };
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let written = write_attribute(&mut doc.model, input);
        if let Err(message) = written {
            self.warn(message);
            if keep {
                self.gis.features.editing = Some((slot, column));
                self.gis.features.text = text;
                return focus_field();
            }
            self.gis.features.editing = None;
            return Task::none();
        }
        // The next column the table shows: a hidden one is passed over, and one whose value the bound table always
        // makes (docs/adr/0754 §3).
        let shown = &rows.visible;
        let made = |j: usize| {
            rows.table.columns[j]
                .field
                .as_ref()
                .is_some_and(kentos_commands::LayerField::made_always)
        };
        let next = walk.and_then(|w| {
            let c = match w {
                Walk::Right => shown.iter().copied().find(|&j| j > column && !made(j))?,
                Walk::Left => shown
                    .iter()
                    .rev()
                    .copied()
                    .find(|&j| j < column && !made(j))?,
            };
            (1..=last).contains(&c).then_some((slot, c))
        });
        self.edit_feature(next)
    }
}

impl App {
    /// The header of the model's column `j` as the table shows it (a
    /// required field's marked).
    fn feature_header(rows: &Rows, j: usize) -> String {
        let c = &rows.table.columns[j];
        match &c.field {
            Some(f) if f.required => format!("{} *", c.label),
            _ => c.label.clone(),
        }
    }

    /// What a trace's `table` expectation reads: the count, the headers after
    /// Sıra and the rows (the cells after Sıra joined by “ | ”), as the page
    /// shows them, while the tab is open.
    pub fn features_seen(&self) -> Option<(String, Vec<String>, Vec<String>)> {
        if !self.command_expanded || self.bottom_tab != crate::bottom::BottomTab::Table {
            return None;
        }
        let doc = self.document.as_ref()?;
        let rows = self.feature_rows(doc);
        let headers = rows
            .visible
            .iter()
            .map(|&j| Self::feature_header(&rows, j))
            .collect();
        let lines = rows
            .shown
            .iter()
            .map(|&i| {
                rows.visible
                    .iter()
                    .map(|&j| rows.table.rows[i].cells[j].shown.as_str())
                    .collect::<Vec<_>>()
                    .join(" | ")
            })
            .collect();
        Some((
            format!("{} / {}", rows.shown.len(), rows.slots.len()),
            headers,
            lines,
        ))
    }

    /// The tab's controls by their words (a trace's `panel` step): Ara and
    /// İfade süzgeci, Katman ▾ and Göster ▾, a header, a row, the buttons, Esc.
    pub(crate) fn features_control(
        &self,
        control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        use crate::traces::Control;
        let msg = |e| Some(Message::Gis(gis::Event::Features(e)));
        let doc = self.document.as_ref().ok_or("açık çizim yok")?;
        let rows = self.feature_rows(doc);
        Ok(match control {
            Control::Fill(texts::SEARCH, t) => msg(Event::Search(t.to_owned())),
            Control::Fill(texts::FILTER, t) => msg(Event::Filter(t.to_owned())),
            Control::Pick(texts::LAYER, item) => {
                let (id, _, _) = rows
                    .layers
                    .iter()
                    .find(|(_, path, n)| format!("{path} ({n})") == item)
                    .ok_or_else(|| format!("“{item}” öğesi (Katman) yok"))?;
                msg(Event::Layer(id.clone()))
            }
            Control::Pick(texts::SHOW, item) => {
                let show = Show::ALL
                    .into_iter()
                    .find(|s| s.label() == item)
                    .ok_or_else(|| format!("“{item}” öğesi (Göster) yok"))?;
                msg(Event::Show(show))
            }
            Control::Sort("Sıra") => msg(Event::Sort(0)),
            Control::Sort(header) => {
                let j = rows
                    .visible
                    .iter()
                    .copied()
                    .find(|&j| Self::feature_header(&rows, j) == header)
                    .ok_or_else(|| format!("“{header}” başlığı yok"))?;
                msg(Event::Sort(j + 1))
            }
            Control::Row(n) => {
                if n == 0 || n > rows.shown.len() {
                    return Err(format!("{n}. satır yok"));
                }
                msg(Event::Press(n - 1))
            }
            Control::Press(texts::ZOOM) => (!self.selection.is_empty())
                .then(|| Message::Gis(gis::Event::Features(Event::ZoomSelection))),
            Control::Press(texts::ADD_RECORD) => rows
                .layer
                .as_deref()
                .filter(|l| self.add_record_refusal(l).is_none())
                .map(|_| Message::Gis(gis::Event::Features(Event::AddRecord))),
            Control::Press(texts::DUPLICATE) => (!self.selection.is_empty())
                .then(|| Message::Gis(gis::Event::Features(Event::Duplicate))),
            Control::Press(texts::FIELDS) => rows
                .layer
                .is_some()
                .then(|| Message::Gis(gis::Event::Features(Event::Fields))),
            Control::Key("Esc") => self
                .gis
                .features
                .editing
                .map(|_| Message::Gis(gis::Event::Features(Event::Cancel))),
            other => return Err(format!("“Tablo” sekmesinde {other} yok")),
        })
    }

    /// A trace's cell edit: the row's value under `header` double-clicked,
    /// `text` typed over it, Enter.
    pub fn features_edit(
        &self,
        row: usize,
        header: &str,
        text: &str,
    ) -> Result<Vec<Message>, String> {
        let doc = self.document.as_ref().ok_or("açık çizim yok")?;
        let rows = self.feature_rows(doc);
        if row == 0 || row > rows.shown.len() {
            return Err(format!("{row}. satır yok"));
        }
        let j = (0..rows.table.columns.len())
            .find(|&j| {
                Self::feature_header(&rows, j) == header && rows.table.columns[j].key.is_some()
            })
            .ok_or_else(|| format!("“{header}” sütunu yok"))?;
        let field = rows.table.columns[j].field.as_ref();
        let listed = field.is_some_and(|f| {
            f.kind == kentos_commands::LayerFieldKind::Boolean
                || f.values.as_ref().is_some_and(|v| !v.is_empty())
        });
        let write = if listed {
            // A list: the item with these words (Evet, Konut; — for none).
            let f = field.ok_or("alan yok")?;
            let code = match &f.values {
                Some(v) if !v.is_empty() => {
                    v.iter().find(|c| c.label == text).map(|c| c.code.clone())
                }
                _ => match text {
                    "Evet" => Some("true".to_owned()),
                    "Hayır" => Some("false".to_owned()),
                    _ => None,
                },
            }
            .or_else(|| (text == texts::EMPTY).then(String::new))
            .ok_or_else(|| format!("“{header}” listesinde “{text}” yok"))?;
            Message::Gis(gis::Event::Features(Event::Choose(code)))
        } else {
            Message::Gis(gis::Event::Features(Event::Enter))
        };
        // A press selects the row's object first, as the double click's first press does.
        let mut out = vec![
            Message::Gis(gis::Event::Features(Event::Press(row - 1))),
            Message::Gis(gis::Event::Features(Event::Edit(row - 1, j))),
        ];
        if !listed {
            out.push(Message::Gis(gis::Event::Features(Event::Input(
                text.to_owned(),
            ))));
        }
        out.push(write);
        Ok(out)
    }
}

/// Writes an attribute through `cad.entities.set` (“Değiştir”): its
/// warnings, or why it was refused.
pub(crate) fn write_attribute(
    model: &mut kentos_domain::Document,
    input: EntitiesSetProperties,
) -> Result<(), String> {
    let cx = &mut kentos_native_application::ExecutionContext::new(model);
    match kentos_native_application::set::execute(cx, input) {
        kentos_commands::CommandResult::Completed { .. } => Ok(()),
        kentos_commands::CommandResult::Failed { error }
        | kentos_commands::CommandResult::Conflict { error }
        | kentos_commands::CommandResult::NeedsInput { error } => Err(error.message),
        _ => Err("Değer yazılamadı.".to_owned()),
    }
}

/// Which objects the expression filter keeps (none: no filter), and why it
/// cannot be read; a filter that cannot be read keeps none. The filter is
/// evaluated when asked, so it reads the project's `@` values (docs/adr/0214
/// §2.3): `variables` gives them, asked only when the filter has a `@`. A field
/// neither `layer` nor any of its objects has is said (docs/adr/9132): its rows
/// would all be empty and none kept, as if the data said so.
fn filter_passes(
    filter: &str,
    entities: &[&Entity],
    layer: Option<&kentos_commands::LayerNode>,
    model: &kentos_domain::Document,
    variables: &dyn Fn() -> Vec<kentos_expression::Variable>,
) -> (Option<Vec<bool>>, Option<String>) {
    let source = trim_white(filter);
    if source.is_empty() {
        return (None, None);
    }
    let schema = kentos_expression::Schema {
        variables: if source.contains('@') {
            variables()
        } else {
            Vec::new()
        },
        // The table shows readings: its filter compares them in the project's unit (docs/adr/0165 §2).
        unit: kentos_native_application::expression_unit::reading_unit(model.settings()),
        ..kentos_expression::Schema::default()
    };
    match kentos_expression::compile_with(source, &schema) {
        Err(e) => (
            Some(vec![false; entities.len()]),
            Some(format!("Süzgeç okunamadı: {}", e.text())),
        ),
        Ok(expr) => {
            if let Some(node) = layer {
                let mut fields: Vec<String> = node.fields.iter().map(|f| f.name.clone()).collect();
                for e in entities {
                    for k in e.base().attrs.keys() {
                        if !fields.contains(k) {
                            fields.push(k.clone());
                        }
                    }
                }
                if let Some(why) = kentos_native_application::layers_rows::missing_fields(
                    &expr.fields,
                    &fields,
                    &node.name,
                ) {
                    return (Some(vec![false; entities.len()]), Some(why));
                }
            }
            let layer_name = |id: &str| {
                model
                    .layers()
                    .get(id)
                    .map_or_else(|| id.to_owned(), |n| n.name.clone())
            };
            let mut measures = || kentos_processing::expression::measures_of(entities);
            let values = kentos_processing::expression::evaluate_all(
                &expr,
                entities,
                &layer_name,
                &mut measures,
                kentos_expression::rows::As::Bool,
            );
            (
                Some(
                    values
                        .iter()
                        .map(|v| *v == kentos_expression::Value::Bool(true))
                        .collect(),
                ),
                None,
            )
        }
    }
}

/// What a record is for its lists: an object of the drawing (its persistent id), or a data layer's row read from its
/// source (its key and the row).
pub(crate) enum ListsOf<'a> {
    Object(&'a str),
    Row(i64, &'a kentos_commands::Entity),
}

/// The record's lists from other layers as its layer's form offers them (docs/adr/0404, 0439): each such field's name
/// with the codes and labels the form offers this record, a chain narrowed by the record's own values. None when the
/// layer has no form with such a list, or the form cannot be read for the record.
pub(crate) fn record_lists(
    model: &kentos_domain::Document,
    layer: &str,
    fields: &[kentos_commands::LayerField],
    record: ListsOf<'_>,
) -> Vec<(String, Vec<(String, String)>)> {
    let forms: Vec<&kentos_commands::ProjectForm> = model
        .settings()
        .forms
        .iter()
        .filter(|f| f.layer == layer)
        .collect();
    let Some(form) = forms
        .iter()
        .find(|f| !f.releases.is_empty())
        .or(forms.first())
    else {
        return Vec::new();
    };
    let draft = form.releases.is_empty();
    let body = form.releases.last().map_or(&form.draft, |r| &r.body);
    let items: Vec<(String, String)> = body
        .walk()
        .into_iter()
        .filter_map(|(_, item)| match item {
            kentos_commands::FormItem::Field(f) if f.lookup.is_some() => {
                let name = fields.iter().find(|x| x.key() == f.field)?.name.clone();
                Some((f.id.clone(), name))
            }
            _ => None,
        })
        .collect();
    if items.is_empty() {
        return Vec::new();
    }
    use kentos_native_application::forms::{record_screen, row_screen};
    let screen = match record {
        ListsOf::Object(uid) => record_screen(model, &form.id, uid, draft, None, None),
        ListsOf::Row(key, e) => {
            row_screen(model, &form.id, e, key, None, None, &Default::default())
        }
    };
    let Ok(screen) = screen else {
        return Vec::new();
    };
    items
        .into_iter()
        .filter_map(|(id, name)| {
            let offered = screen
                .prepared
                .options(&id, &screen.attrs, &screen.object)?;
            Some((
                name,
                offered.into_iter().map(|c| (c.code, c.label)).collect(),
            ))
        })
        .collect()
}

/// The fields of `layer` its form lists from other layers (docs/adr/0404, 0410 §4), each with its
/// codes' labels: by the layer's form (a released one first) at its latest release, else its draft.
pub(crate) fn lookup_labels(
    model: &kentos_domain::Document,
    layer: &str,
    fields: &[kentos_commands::LayerField],
) -> Vec<(String, std::collections::BTreeMap<String, String>)> {
    let forms: Vec<&kentos_commands::ProjectForm> = model
        .settings()
        .forms
        .iter()
        .filter(|f| f.layer == layer)
        .collect();
    let mut out: Vec<(String, std::collections::BTreeMap<String, String>)> = Vec::new();
    if let Some(form) = forms
        .iter()
        .find(|f| !f.releases.is_empty())
        .or(forms.first())
    {
        let body = form.releases.last().map_or(&form.draft, |r| &r.body);
        let world = model.form_world(body);
        out.extend(body.walk().into_iter().filter_map(|(_, item)| match item {
            kentos_commands::FormItem::Field(f) => {
                let lookup = f.lookup.as_ref()?;
                let name = fields.iter().find(|x| x.key() == f.field)?.name.clone();
                Some((name, kentos_forms::labels_of(lookup, &world)))
            }
            _ => None,
        }));
    }
    // A relation's field holds its parent's persistent id: the parent's label reads better
    // (docs/adr/0415 §2).
    for r in model
        .settings()
        .relations
        .iter()
        .filter(|r| r.child == layer)
    {
        let Some(name) = fields
            .iter()
            .find(|x| x.key() == r.field)
            .map(|x| x.name.clone())
        else {
            continue;
        };
        if out.iter().any(|(n, _)| *n == name) {
            continue;
        }
        let labels: std::collections::BTreeMap<String, String> = model
            .by_layer_with_uids(&r.parent)
            .filter_map(|(uid, e)| {
                let label = e.base().label.as_deref().filter(|l| !l.trim().is_empty())?;
                Some((uid.to_string(), label.to_owned()))
            })
            .collect();
        if !labels.is_empty() {
            out.push((name, labels));
        }
    }
    out
}

impl App {
    /// The Form view's record (docs/adr/0416): the first selected object of the table's layer, else
    /// its first row shown.
    pub(crate) fn dock_form_on_selection(&mut self) -> Task<Message> {
        let Some(doc) = self.document.as_ref() else {
            return Task::none();
        };
        let Some(layer) = self.feature_layer(doc) else {
            return Task::none();
        };
        let selected = self.selection.ids().iter().copied().find(|s| {
            doc.model
                .get(*s)
                .is_some_and(|e| e.base().layer_id == layer)
        });
        let slot = selected.or_else(|| self.shown_features().first().copied());
        match slot {
            Some(slot) => self.dock_form_on(slot),
            None => {
                self.gis.form_entry = None;
                Task::none()
            }
        }
    }

    /// The docked form after the table's rows changed (a search, Göster, the filter, the sort; GIS-023): its record
    /// still shown, its place among them again; left out, the first row shown takes its place unless the entry is
    /// unsaved, which stays and says whose it is; no row, no form.
    pub(crate) fn form_follows_rows(&mut self) -> Task<Message> {
        let Some(e) = self.gis.form_entry.as_ref().filter(|e| e.docked) else {
            return Task::none();
        };
        let slot = self.document.as_ref().and_then(|d| e.record_slot(&d.model));
        let shown = self.shown_features();
        if let Some(at) = slot.and_then(|s| shown.iter().position(|x| *x == s)) {
            if let Some(e) = self.gis.form_entry.as_mut() {
                e.set_place(at, shown.len());
            }
            return Task::none();
        }
        if e.dirty_now() {
            let name = e.record_words();
            self.say(
                kentos_interaction::Level::Warn,
                format!("Açık kayıt ({name}) tabloda artık görünmüyor; kaydedilmemiş giriş ona ait. Kaydet’e basın ya da Vazgeç’le bırakın."),
            );
            return Task::none();
        }
        match shown.first().copied() {
            Some(first) => {
                self.selection.set([first]);
                self.dock_form_on(first)
            }
            None => {
                self.gis.form_entry = None;
                Task::none()
            }
        }
    }

    /// The record's form docked in the Form view; nothing when its layer has no form.
    fn dock_form_on(&mut self, slot: Slot) -> Task<Message> {
        let layer = self
            .document
            .as_ref()
            .and_then(|d| d.model.get(slot))
            .map(|e| e.base().layer_id.clone());
        let Some(form) = layer.and_then(|l| self.form_of_layer(&l)) else {
            self.gis.form_entry = None;
            return Task::none();
        };
        self.open_entry_docked(slot, &form)
    }
}

#[cfg(test)]
#[path = "null_tests.rs"]
mod null_tests;
