//! Katmanlar as a table (docs/adr/9507 §16): the drawing's layers as rows under the standard columns, sorted by any of
//! them, several chosen at once. The tree with its groups stays one tick away in Süzgeç ▾ (layer_tree.rs).
//!
//! - A press on a head sorts by it, a second the other way; names compare naturally (`A-2` before `A-10`). The order is
//!   the view's only: the drawing keeps its own.
//! - A right press on the head lists the columns to show, fits them to what they hold and puts them back as they were.
//!   The columns, their widths and the sort are this computer's (layout_plan.rs), never the drawing's.
//! - A press chooses a row, Ctrl adds or takes one, Shift takes a run; a double press makes the layer current. What a
//!   cell or the row's menu changes is changed on every chosen layer, as one undo step.
//! - Süzgeç ▾ also keeps one group's layers.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::time::Instant;

use iced::widget::{button, column, container, tooltip};
use iced::{Element, Fill, Task};
use kentos_commands::{
    LayerEditOperation, LayerNode, LayerNodeType, LayerSetOperation, LayersEdit, LayersSet, colour,
};
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::metrics;
use kentos_ui::widget::table::{self, SortOrder, Table};
use kentos_ui::widget::{Menu, MenuButton, Tip, swatch, tip, tree_view};

use crate::app::{App, Message};
use crate::document::Document;
use crate::layout_plan::{LAYER_COLUMNS, LAYER_TREE};
use crate::ribbon_panels::LINE_TYPES;

/// A column no narrower than an icon.
const NARROWEST: f32 = 16.0;

/// A column, in the standard's order; the last two are KentOS's own and hidden at first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Col {
    Status,
    Name,
    On,
    Freeze,
    Lock,
    Color,
    LineType,
    Weight,
    Transparency,
    Plot,
    NewViewport,
    Description,
    Count,
    Snap,
}

impl Col {
    pub const ALL: [Col; 14] = [
        Col::Status,
        Col::Name,
        Col::On,
        Col::Freeze,
        Col::Lock,
        Col::Color,
        Col::LineType,
        Col::Weight,
        Col::Transparency,
        Col::Plot,
        Col::NewViewport,
        Col::Description,
        Col::Count,
        Col::Snap,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Col::Status => "Durum",
            Col::Name => "Ad",
            Col::On => "Açık",
            Col::Freeze => "Dondur",
            Col::Lock => "Kilit",
            Col::Color => "Renk",
            Col::LineType => "Çizgi tipi",
            Col::Weight => "Kalınlık",
            Col::Transparency => "Saydamlık",
            Col::Plot => "Yazdır",
            Col::NewViewport => "Yeni pencerede dondur",
            Col::Description => "Açıklama",
            Col::Count => "Öğe",
            Col::Snap => "Kenet",
        }
    }

    /// Its name in the kept layout.
    fn key(self) -> &'static str {
        match self {
            Col::Status => "status",
            Col::Name => "name",
            Col::On => "on",
            Col::Freeze => "freeze",
            Col::Lock => "lock",
            Col::Color => "color",
            Col::LineType => "lineType",
            Col::Weight => "lineWeight",
            Col::Transparency => "transparency",
            Col::Plot => "plot",
            Col::NewViewport => "viewportFrozen",
            Col::Description => "description",
            Col::Count => "count",
            Col::Snap => "snap",
        }
    }

    /// Its width at first, in the 12 px text's units.
    fn width(self) -> f32 {
        match self {
            // The dock at its first width shows as far as the colour.
            Col::Status => 18.0,
            Col::Name => 92.0,
            // Icons under an icon: a small button's width.
            Col::On | Col::Freeze | Col::Lock | Col::Plot | Col::Snap => 22.0,
            Col::Color => 92.0,
            Col::LineType => 96.0,
            Col::Weight => 76.0,
            Col::Transparency => 78.0,
            Col::NewViewport => 152.0,
            Col::Description => 180.0,
            Col::Count => 48.0,
        }
    }

    /// The icon that heads a column of icons.
    fn icon(self) -> Option<Icon> {
        Some(match self {
            Col::On => Icon::Eye,
            Col::Freeze => crate::icons::from_web(Some("freeze")),
            Col::Lock => Icon::Lock,
            Col::Plot => Icon::Print,
            Col::Snap => crate::icons::from_web(Some("magnet")),
            _ => return None,
        })
    }

    fn at_first(self) -> bool {
        !matches!(self, Col::Count | Col::Snap)
    }
}

/// How the table is shown.
#[derive(Debug, Clone, PartialEq)]
pub struct LayerTable {
    columns: Vec<(Col, f32)>,
    sort: Col,
    descending: bool,
    /// The chosen layers' ids beside the row last pressed (`App::selected_layer`).
    chosen: BTreeSet<String>,
    /// Where a Shift press's run starts.
    from: Option<String>,
    /// The group whose layers are shown.
    group: Option<String>,
    /// The tree in the table's place.
    pub(crate) tree: bool,
    /// The layer whose description is written now.
    describing: Option<Describing>,
}

/// A layer's description as it is written.
#[derive(Debug, Clone, PartialEq)]
struct Describing {
    id: String,
    text: String,
    /// In its own cell, or under the table: the row's menu asks wherever the column is.
    cell: bool,
}

impl Default for LayerTable {
    fn default() -> Self {
        Self {
            columns: Col::ALL
                .into_iter()
                .filter(|c| c.at_first())
                .map(|c| (c, c.width()))
                .collect(),
            sort: Col::Name,
            descending: false,
            chosen: BTreeSet::new(),
            from: None,
            group: None,
            tree: false,
            describing: None,
        }
    }
}

impl LayerTable {
    /// The columns and the sort as the layout keeps them: `name:128 on:44 … sort:-color`.
    fn kept(&self) -> String {
        let mut out: Vec<String> = self
            .columns
            .iter()
            .map(|(c, w)| format!("{}:{}", c.key(), w.round()))
            .collect();
        let sign = if self.descending { "-" } else { "" };
        out.push(format!("sort:{sign}{}", self.sort.key()));
        out.join(" ")
    }

    /// What was kept, read; what cannot be is left as it is at first.
    fn read(&mut self, kept: &str) {
        let named = |key: &str| Col::ALL.into_iter().find(|c| c.key() == key);
        let mut columns: Vec<(Col, f32)> = Vec::new();
        for (key, value) in kept.split(' ').filter_map(|part| part.split_once(':')) {
            if key == "sort" {
                let (descending, key) = value
                    .strip_prefix('-')
                    .map_or((false, value), |key| (true, key));
                if let Some(col) = named(key) {
                    (self.sort, self.descending) = (col, descending);
                }
            } else if let (Some(col), Ok(width)) = (named(key), value.parse::<f32>())
                && width.is_finite()
                && !columns.iter().any(|(c, _)| *c == col)
            {
                columns.push((col, width.clamp(NARROWEST, 600.0)));
            }
        }
        if columns.iter().any(|(c, _)| *c == Col::Name) {
            self.columns = columns;
        }
    }

    /// One row chosen alone, by the keys.
    pub(crate) fn choose_only(&mut self, id: &str) {
        self.chosen = BTreeSet::from([id.to_owned()]);
        self.from = Some(id.to_owned());
    }

    /// Another drawing comes: what was chosen and the group filtered by were the last one's.
    pub(crate) fn leave_drawing(&mut self) {
        self.chosen.clear();
        self.from = None;
        self.group = None;
        self.describing = None;
    }

    fn shown(&self, col: Col) -> bool {
        self.columns.iter().any(|(c, _)| *c == col)
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Sort(Col),
    Resize(Col, f32),
    Fit(Col),
    FitAll,
    /// A column shown or hidden, at its place in the standard's order.
    Show(Col),
    Defaults,
    /// One group's layers, or every layer.
    Group(Option<String>),
    /// The tree in the table's place, or the table again.
    Tree,
    /// Tümünü seç, Seçimi temizle, Seçimi ters çevir, Etkin dışında tümünü seç.
    All,
    Clear,
    Invert,
    Others,
    /// The chosen layers into a group, or out of every group.
    Into(String, Option<String>),
    /// Açıklama…: a layer's description written, in its cell or under the table.
    Describe(String, bool),
    DescribeInput(String),
    DescribeDone,
    DescribeCancel,
}

pub fn msg(e: Event) -> Message {
    Message::Cad(crate::cad::Event::LayerTable(e))
}

fn layer(e: crate::layering::Event) -> Message {
    Message::Cad(crate::cad::Event::Layer(e))
}

fn describe_box<'a>(text: &str) -> Element<'a, Message> {
    tree_view::rename(
        text,
        |text| msg(Event::DescribeInput(text)),
        msg(Event::DescribeDone),
        msg(Event::DescribeCancel),
    )
}

/// Names compared as a person counts them: runs of digits by their number, letters whatever their case.
fn natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (
        crate::layer_tree::lower_tr(a),
        crate::layer_tree::lower_tr(b),
    );
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let run = |c: &mut std::iter::Peekable<std::str::Chars<'_>>| {
                    let mut digits = String::new();
                    while let Some(d) = c.next_if(char::is_ascii_digit) {
                        if !(digits.is_empty() && d == '0') {
                            digits.push(d);
                        }
                    }
                    digits
                };
                let (x, y) = (run(&mut a), run(&mut b));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return letter(x).cmp(&letter(y));
                }
                a.next();
                b.next();
            }
        }
    }
}

/// A letter's place in the Turkish alphabet, between its neighbours; anything else at its own.
fn letter(c: char) -> (u32, u8) {
    let after = |base: char| (u32::from(base), 1);
    match c {
        'ç' => after('c'),
        'ğ' => after('g'),
        // ı comes before i.
        'ı' => after('h'),
        'ö' => after('o'),
        'ş' => after('s'),
        'ü' => after('u'),
        c => (u32::from(c), 0),
    }
}

fn line_type_words(node: &LayerNode) -> String {
    node.style.line_pattern.clone().unwrap_or_else(|| {
        LINE_TYPES
            .iter()
            .find(|(t, _)| *t == node.style.line_type)
            .map_or_else(String::new, |(_, name)| (*name).to_owned())
    })
}

fn weight_words(node: &LayerNode) -> String {
    if node.style.default_weight() {
        "Varsayılan".to_owned()
    } else {
        crate::ribbon_panels::weight_text(node.style.line_weight)
    }
}

fn colour_words(node: &LayerNode) -> String {
    let color = &node.style.color;
    match color.as_str() {
        "fg" => "Ana".to_owned(),
        "fg-dim" => "İkincil".to_owned(),
        _ => colour::index_words(color).unwrap_or_else(|| color.to_uppercase()),
    }
}

fn percent(node: &LayerNode) -> String {
    format!(
        "%{}",
        (node.style.transparency.unwrap_or(0.0) * 100.0).round()
    )
}

/// The layers under `nodes`, in the tree's order.
fn layers_under<'a>(nodes: &'a [LayerNode], out: &mut Vec<&'a LayerNode>) {
    for n in nodes {
        match n.kind {
            LayerNodeType::Layer => out.push(n),
            LayerNodeType::Group => layers_under(&n.children, out),
        }
    }
}

/// The groups under `nodes` with their depth.
fn groups_under(nodes: &[LayerNode], depth: usize, out: &mut Vec<(String, String, usize)>) {
    for n in nodes.iter().filter(|n| n.kind == LayerNodeType::Group) {
        out.push((n.id.clone(), n.name.clone(), depth));
        groups_under(&n.children, depth + 1, out);
    }
}

impl App {
    /// The kept columns and view, at start (layout.rs).
    pub(crate) fn layer_table_kept(&mut self) {
        let (columns, tree) = (
            self.layout.text(LAYER_COLUMNS).to_owned(),
            self.layout.flag(LAYER_TREE),
        );
        self.cad.layer_table.read(&columns);
        self.cad.layer_table.tree = tree;
    }

    /// The table's rows as shown: the layers the search, the properties and the group keep, sorted.
    pub(crate) fn layer_table_rows<'a>(&self, doc: &'a Document) -> Vec<&'a LayerNode> {
        let table = &self.cad.layer_table;
        let layers = doc.model.layers();
        let mut rows = Vec::new();
        match table.group.as_deref().and_then(|g| layers.get(g)) {
            Some(group) => layers_under(&group.children, &mut rows),
            None => layers_under(layers.nodes(), &mut rows),
        }
        let search = self.layer_search_state();
        rows.retain(|n| search.keeps(n));
        let active = layers.active();
        let by = |a: &LayerNode, b: &LayerNode| match table.sort {
            Col::Status => (b.id == active).cmp(&(a.id == active)),
            Col::Name => Ordering::Equal,
            Col::On => b.visible.cmp(&a.visible),
            Col::Freeze => (a.frozen == Some(true)).cmp(&(b.frozen == Some(true))),
            Col::Lock => a.locked.cmp(&b.locked),
            Col::Color => match (
                colour::index_of(&a.style.color),
                colour::index_of(&b.style.color),
            ) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                (None, None) => a.style.color.cmp(&b.style.color),
            },
            Col::LineType => natural(&line_type_words(a), &line_type_words(b)),
            Col::Weight => (!a.style.default_weight())
                .cmp(&!b.style.default_weight())
                .then(a.style.line_weight.total_cmp(&b.style.line_weight)),
            Col::Transparency => a
                .style
                .transparency
                .unwrap_or(0.0)
                .total_cmp(&b.style.transparency.unwrap_or(0.0)),
            Col::Plot => layers.printed(&b.id).cmp(&layers.printed(&a.id)),
            Col::NewViewport => {
                (a.viewport_frozen == Some(true)).cmp(&(b.viewport_frozen == Some(true)))
            }
            Col::Description => natural(
                a.description.as_deref().unwrap_or(""),
                b.description.as_deref().unwrap_or(""),
            ),
            Col::Count => doc.model.count(&a.id).cmp(&doc.model.count(&b.id)),
            Col::Snap => a.snap.is_some().cmp(&b.snap.is_some()),
        };
        rows.sort_by(|a, b| {
            let order = by(a, b).then_with(|| natural(&a.name, &b.name));
            if table.descending {
                order.reverse()
            } else {
                order
            }
        });
        rows
    }

    /// The layers what is done on `id`'s row reaches: every chosen one when it is among them.
    pub(crate) fn layer_targets(&self, id: &str) -> Vec<String> {
        let chosen = &self.cad.layer_table.chosen;
        if self.cad.layer_table.tree || self.layers_follow || !chosen.contains(id) {
            return vec![id.to_owned()];
        }
        let Some(doc) = &self.document else {
            return vec![id.to_owned()];
        };
        let mut layers = Vec::new();
        layers_under(doc.model.layers().nodes(), &mut layers);
        layers
            .into_iter()
            .map(|n| n.id.clone())
            .filter(|id| chosen.contains(id))
            .collect()
    }

    /// `cad.layers.edit` on every layer the row reaches, as one undo step.
    pub(crate) fn edit_chosen_layers(&mut self, input: LayersEdit) {
        let targets = input
            .layer
            .as_deref()
            .map_or_else(Vec::new, |id| self.layer_targets(id));
        if targets.len() < 2 {
            self.edit_layers(input);
            return;
        }
        self.as_one_layer_step("Katman stili", |app| {
            for id in targets {
                let mut input = input.clone();
                input.layer = Some(id);
                app.edit_layers(input);
            }
        });
    }

    /// `cad.layers.set` on every layer the row reaches, as one undo step.
    pub(crate) fn set_chosen_layers(&mut self, input: LayersSet) {
        let targets = input
            .layer
            .as_deref()
            .map_or_else(Vec::new, |id| self.layer_targets(id));
        if targets.len() < 2 {
            self.set_layers(input);
            return;
        }
        self.as_one_layer_step("Katman durumu", |app| {
            for id in targets {
                let mut input = input.clone();
                input.layer = Some(id);
                app.set_layers(input);
            }
        });
    }

    fn as_one_layer_step(&mut self, label: &str, run: impl FnOnce(&mut App)) {
        let Some(group) = self.document.as_mut().map(|d| d.model.begin_group(label)) else {
            return;
        };
        run(self);
        if let Some(doc) = &mut self.document {
            doc.model.end_group(group);
        }
    }

    /// A row pressed: chosen alone, with `add` (Ctrl) added or taken away, with `run` (Shift) the run from the last one.
    pub(crate) fn choose_layer(&mut self, id: &str, add: bool, run: bool) {
        let ids: Vec<String> = match (&self.document, run) {
            (Some(doc), true) => self
                .layer_table_rows(doc)
                .iter()
                .map(|n| n.id.clone())
                .collect(),
            _ => Vec::new(),
        };
        // With nothing chosen by hand a Ctrl or Shift press goes on from the row last pressed.
        let last = self.selected_layer.clone();
        let table = &mut self.cad.layer_table;
        if let Some(last) = last.filter(|l| (add || run) && !table.chosen.contains(l)) {
            table.chosen = BTreeSet::from([last.clone()]);
            table.from = Some(last);
        }
        let place = |id: &str| ids.iter().position(|x| x == id);
        if run && let (Some(a), Some(b)) = (table.from.as_deref().and_then(place), place(id)) {
            let rows = ids[a.min(b)..=a.max(b)].iter().cloned();
            if add {
                table.chosen.extend(rows);
            } else {
                table.chosen = rows.collect();
            }
        } else {
            table.from = Some(id.to_owned());
            if !add {
                table.chosen = BTreeSet::from([id.to_owned()]);
            } else if !table.chosen.remove(id) {
                table.chosen.insert(id.to_owned());
            }
        }
        // The row the keys go on from: the pressed one, or another chosen one once it is taken away.
        self.selected_layer = if self.cad.layer_table.chosen.contains(id) {
            Some(id.to_owned())
        } else {
            self.cad.layer_table.chosen.first().cloned()
        };
    }

    /// Whether the table shows the row chosen.
    fn layer_chosen(&self, id: &str) -> bool {
        if self.layers_follow {
            return self.selection_layers.iter().any(|layer| layer == id);
        }
        let chosen = &self.cad.layer_table.chosen;
        match self.selected_layer.as_deref() {
            Some(last) if chosen.contains(last) => chosen.contains(id),
            last => last == Some(id),
        }
    }

    pub(crate) fn layer_table_event(&mut self, event: Event) -> Task<Message> {
        let every = |app: &App| -> Vec<String> {
            app.document.as_ref().map_or_else(Vec::new, |doc| {
                app.layer_table_rows(doc)
                    .iter()
                    .map(|n| n.id.clone())
                    .collect()
            })
        };
        let choose = |app: &mut App, ids: BTreeSet<String>| {
            app.layers_follow = false;
            app.selected_layer = ids.first().cloned();
            app.cad.layer_table.from = app.selected_layer.clone();
            app.cad.layer_table.chosen = ids;
        };
        match event {
            Event::Sort(col) => {
                let table = &mut self.cad.layer_table;
                table.descending = table.sort == col && !table.descending;
                table.sort = col;
            }
            Event::Resize(col, width) => {
                if let Some((_, w)) = self
                    .cad
                    .layer_table
                    .columns
                    .iter_mut()
                    .find(|(c, _)| *c == col)
                {
                    *w = width.clamp(NARROWEST, 600.0);
                }
            }
            Event::Fit(col) => self.fit_layer_columns(Some(col)),
            Event::FitAll => self.fit_layer_columns(None),
            Event::Show(col) => {
                let table = &mut self.cad.layer_table;
                if table.shown(col) {
                    table.columns.retain(|(c, _)| *c != col || *c == Col::Name);
                } else {
                    let at = table
                        .columns
                        .iter()
                        .position(|(c, _)| *c > col)
                        .unwrap_or(table.columns.len());
                    table.columns.insert(at, (col, col.width()));
                }
            }
            Event::Defaults => {
                let first = LayerTable::default();
                let table = &mut self.cad.layer_table;
                table.columns = first.columns;
                table.sort = first.sort;
                table.descending = first.descending;
            }
            Event::Group(group) => {
                self.cad.layer_table.group = group;
                return Task::none();
            }
            Event::Tree => {
                let tree = !self.cad.layer_table.tree;
                self.cad.layer_table.tree = tree;
                self.layout.keep(LAYER_TREE, tree.into(), Instant::now());
                return Task::none();
            }
            Event::All => {
                let ids = every(self).into_iter().collect();
                choose(self, ids);
                return Task::none();
            }
            Event::Clear => {
                choose(self, BTreeSet::new());
                return Task::none();
            }
            Event::Invert => {
                let ids = every(self)
                    .into_iter()
                    .filter(|id| !self.layer_chosen(id))
                    .collect();
                choose(self, ids);
                return Task::none();
            }
            Event::Others => {
                let active = self
                    .document
                    .as_ref()
                    .map(|d| d.model.layers().active().to_owned());
                let ids = every(self)
                    .into_iter()
                    .filter(|id| Some(id) != active.as_ref())
                    .collect();
                choose(self, ids);
                return Task::none();
            }
            Event::Describe(id, cell) => {
                let node = self
                    .document
                    .as_ref()
                    .and_then(|d| d.model.layers().get(&id));
                let Some(text) = node.map(|n| n.description.clone().unwrap_or_default()) else {
                    return Task::none();
                };
                self.renaming = None;
                self.cad.layer_table.describing = Some(Describing { id, text, cell });
                return iced::widget::operation::focus(tree_view::RENAME);
            }
            Event::DescribeInput(text) => {
                if let Some(describing) = &mut self.cad.layer_table.describing {
                    describing.text = text;
                }
                return Task::none();
            }
            Event::DescribeDone => {
                if let Some(Describing { id, text, .. }) = self.cad.layer_table.describing.take() {
                    let mut input = LayersSet::new(LayerSetOperation::Describe, Some(id));
                    input.description = Some(text);
                    self.set_chosen_layers(input);
                }
                return Task::none();
            }
            Event::DescribeCancel => {
                self.cad.layer_table.describing = None;
                return Task::none();
            }
            Event::Into(id, group) => {
                let targets = self.layer_targets(&id);
                self.as_one_layer_step("Katmanı taşı", |app| {
                    for id in targets {
                        let mut input = LayersEdit::new(LayerEditOperation::Move);
                        input.layer = Some(id);
                        input.parent = group.clone();
                        app.edit_layers(input);
                    }
                });
                return Task::none();
            }
        }
        let kept = self.cad.layer_table.kept();
        self.layout.keep(LAYER_COLUMNS, kept.into(), Instant::now());
        Task::none()
    }

    /// The columns as wide as what they hold: a letter is about 6.4 units in the 12 px text.
    fn fit_layer_columns(&mut self, only: Option<Col>) {
        let Some(doc) = &self.document else { return };
        let rows = self.layer_table_rows(doc);
        let widest = |col: Col| {
            // Its head is an icon or nothing: the width is its own.
            if col == Col::Status || col.icon().is_some() {
                return col.width();
            }
            let letters = |text: &str| text.chars().count();
            let held = rows
                .iter()
                .map(|n| match col {
                    Col::Name => letters(&n.name),
                    // The swatch and its gap.
                    Col::Color => letters(&colour_words(n)) + 3,
                    Col::LineType => letters(&line_type_words(n)),
                    Col::Weight => letters(&weight_words(n)),
                    Col::Transparency => letters(&percent(n)),
                    Col::Description => n.description.as_deref().map_or(0, letters),
                    Col::Count => letters(&doc.model.count(&n.id).to_string()),
                    _ => 3,
                })
                .max()
                .unwrap_or(0);
            // The head's arrow has room beside its words.
            (held.max(letters(col.title()) + 2) as f32 * 6.4 + 6.0).clamp(NARROWEST, 600.0)
        };
        let widths: Vec<(Col, f32)> = self
            .cad
            .layer_table
            .columns
            .iter()
            .map(|(c, w)| {
                (
                    *c,
                    if only.is_none_or(|o| o == *c) {
                        widest(*c)
                    } else {
                        *w
                    },
                )
            })
            .collect();
        self.cad.layer_table.columns = widths;
    }

    /// The head's menu: the columns shown, their fit and the way back.
    fn layer_columns_menu(&self) -> Menu<Message> {
        let table = &self.cad.layer_table;
        let menu = Col::ALL
            .into_iter()
            .fold(Menu::new().header("Sütunlar"), |menu, col| {
                if col == Col::Name {
                    return menu;
                }
                menu.check(col.title(), table.shown(col), msg(Event::Show(col)))
                    .stay()
            });
        menu.separator()
            .item("Bütün sütunları sığdır", msg(Event::FitAll))
            .item("Varsayılan sütunlara dön", msg(Event::Defaults))
    }

    /// Süzgeç ▾'s part on groups: one group's layers, and the tree.
    pub(crate) fn layer_group_menu(&self, menu: Menu<Message>) -> Menu<Message> {
        let mut groups = Vec::new();
        if let Some(doc) = &self.document {
            groups_under(doc.model.layers().nodes(), 0, &mut groups);
        }
        let table = &self.cad.layer_table;
        let menu = if groups.is_empty() || table.tree {
            menu
        } else {
            let menu = menu.separator().header("Grup süzgeci").radio(
                "Tümü",
                table.group.is_none(),
                msg(Event::Group(None)),
            );
            groups.into_iter().fold(menu, |menu, (id, name, depth)| {
                let on = table.group.as_deref() == Some(id.as_str());
                menu.radio(
                    format!("{}{name}", "    ".repeat(depth)),
                    on,
                    msg(Event::Group(Some(id))),
                )
            })
        };
        menu.separator()
            .check("Grupları ağaç olarak göster", table.tree, msg(Event::Tree))
    }

    /// The row's menu items the table adds: what is chosen, and the group the layers are in.
    pub(crate) fn layer_choice_menu(&self, node: &LayerNode, menu: Menu<Message>) -> Menu<Message> {
        if self.cad.layer_table.tree || node.kind == LayerNodeType::Group {
            return menu;
        }
        let choice = Menu::new()
            .item("Tümünü seç", msg(Event::All))
            .shortcut("Ctrl+A")
            .item("Seçimi temizle", msg(Event::Clear))
            .item("Etkin dışında tümünü seç", msg(Event::Others))
            .item("Seçimi ters çevir", msg(Event::Invert));
        let menu = menu
            .submenu("Katman seçimi", choice)
            .icon(crate::icons::from_web(Some("select")));
        let menu = menu
            .item("Açıklama…", msg(Event::Describe(node.id.clone(), false)))
            .icon(crate::icons::from_web(Some("text")));
        let mut groups = Vec::new();
        let parent = self.document.as_ref().and_then(|doc| {
            let layers = doc.model.layers();
            groups_under(layers.nodes(), 0, &mut groups);
            layers.parent(&node.id).map(|g| g.id.clone())
        });
        if groups.is_empty() {
            return menu;
        }
        let id = &node.id;
        let into = groups.into_iter().fold(
            Menu::new().radio(
                "Grupsuz",
                parent.is_none(),
                msg(Event::Into(id.clone(), None)),
            ),
            |menu, (group, name, depth)| {
                menu.radio(
                    format!("{}{name}", "    ".repeat(depth)),
                    parent.as_deref() == Some(group.as_str()),
                    msg(Event::Into(id.clone(), Some(group))),
                )
            },
        );
        menu.submenu("Grubu", into)
            .icon(crate::icons::from_web(Some("folderAdd")))
    }

    /// Katmanlar's body as the table: the current layer's name, the rows, and how many of the layers they are.
    pub(crate) fn layer_table_view<'a>(&'a self, doc: &'a Document) -> Element<'a, Message> {
        let rows = self.layer_table_rows(doc);
        let (shown, total) = (rows.len(), doc.model.layers().leaves().len());
        let reveal = if self.layers_follow {
            match self.selection_layers.as_slice() {
                [layer] => rows.iter().position(|n| n.id == *layer),
                _ => None,
            }
        } else {
            self.layer_reveal
                .as_ref()
                .and_then(|id| rows.iter().position(|n| n.id == *id))
        };
        let table = &self.cad.layer_table;
        let order = if table.descending {
            SortOrder::Descending
        } else {
            SortOrder::Ascending
        };
        let columns = table.columns.iter().map(|&(col, width)| {
            // The standard's first column is an icon's width: its title is the menu's alone.
            let title = if col == Col::Status { "" } else { col.title() };
            let head = table::Column::new(title)
                .width(width)
                .sortable((table.sort == col).then_some(order), msg(Event::Sort(col)))
                .resizable(move |w| msg(Event::Resize(col, w)))
                .on_fit(msg(Event::Fit(col)));
            let head = match col.icon() {
                Some(icon) => head.icon(icon),
                None => head,
            };
            if matches!(col, Col::Count | Col::Transparency | Col::Weight) {
                head.align_right()
            } else {
                head
            }
        });
        let shape: Vec<Col> = table.columns.iter().map(|(c, _)| *c).collect();
        let filtered =
            !self.layer_query.trim().is_empty() || self.layer_props_on() || table.group.is_some();
        let list = Table::new(columns)
            .virtualized(rows.len(), move |i| {
                let node = rows[i];
                table::Row::new(shape.iter().map(|col| self.layer_cell(doc, node, *col)))
                    .selected(self.layer_chosen(&node.id))
                    .on_press(Message::LayerSelected(node.id.clone()))
                    .menu(move |_| {
                        self.layer_menu(node, doc.model.layers().active() == node.id.as_str())
                    })
            })
            .reveal(reveal)
            .head_menu(move |_| self.layer_columns_menu())
            .empty(if filtered {
                "Süzgeçle eşleşen katman yok."
            } else {
                "Katman yok."
            })
            .horizontal()
            .height(Fill);
        let layers = doc.model.layers();
        let active = layers
            .get(layers.active())
            .map_or_else(String::new, |n| n.name.clone());
        let line = |text: String| container(label::caption(text)).padding([4, 10]).width(Fill);
        let foot: Element<'a, Message> = match &table.describing {
            Some(d) if !d.cell => {
                let name = layers.get(&d.id).map_or("", |n| n.name.as_str());
                container(
                    column![
                        label::caption(format!("“{name}” katmanının açıklaması")),
                        describe_box(&d.text),
                    ]
                    .spacing(4),
                )
                .padding([4, 10])
                .width(Fill)
                .into()
            }
            _ => line(if shown == total {
                format!("{total} katman")
            } else {
                format!("{total} katmanın {shown} tanesi gösteriliyor")
            })
            .into(),
        };
        column![line(format!("Etkin katman: {active}")), list, foot,].into()
    }

    /// A row's cell.
    fn layer_cell<'a>(
        &'a self,
        doc: &'a Document,
        node: &'a LayerNode,
        col: Col,
    ) -> Element<'a, Message> {
        let layers = doc.model.layers();
        let web = |name: &str| crate::icons::from_web(Some(name));
        let set = |operation, value: bool| {
            let mut input = LayersSet::new(operation, Some(node.id.clone()));
            input.value = Some(value);
            layer(crate::layering::Event::Set(input))
        };
        // What stands out is drawn in the text's own strength, what is as usual faint.
        let flag = |glyph: Icon, strong: bool, words: &'static str, message: Message| {
            tip(
                button(icon(glyph).size(14.0).tone(if strong {
                    Tone::Accent
                } else {
                    Tone::Muted
                }))
                .on_press(message)
                .padding(metrics::icon_small(14.0))
                .style(style::button::ghost),
                Tip::new(words),
                tooltip::Position::Top,
            )
        };
        let faint = !layers.is_visible(&node.id) || layers.is_frozen(&node.id);
        let words = |text: String| -> Element<'a, Message> {
            let text = table::text(text);
            if faint {
                text.style(style::text::muted).into()
            } else {
                text.into()
            }
        };
        match col {
            Col::Status => {
                if layers.active() == node.id {
                    tip(
                        icon(Icon::Check).size(14.0).tone(Tone::Accent),
                        Tip::new("Etkin katman: yeni nesneler buna çizilir"),
                        tooltip::Position::Top,
                    )
                } else {
                    iced::widget::space().into()
                }
            }
            Col::Name => match &self.renaming {
                Some((id, name)) if *id == node.id => tree_view::rename(
                    name,
                    |text| layer(crate::layering::Event::RenameInput(text)),
                    layer(crate::layering::Event::RenameDone),
                    layer(crate::layering::Event::RenameCancel),
                ),
                _ => tip(
                    words(node.name.clone()),
                    Tip::new(layers.path(&node.id)),
                    tooltip::Position::Top,
                ),
            },
            Col::On => flag(
                if node.visible {
                    Icon::Eye
                } else {
                    Icon::EyeOff
                },
                !node.visible,
                if node.visible {
                    "Açık: kapatmak için tıklayın"
                } else {
                    "Kapalı: açmak için tıklayın"
                },
                set(LayerSetOperation::Visible, !node.visible),
            ),
            Col::Freeze => {
                let frozen = node.frozen == Some(true);
                flag(
                    web(if frozen { "freeze" } else { "sun" }),
                    frozen,
                    if frozen {
                        "Donmuş: çözmek için tıklayın"
                    } else {
                        "Dondurmak için tıklayın"
                    },
                    set(LayerSetOperation::Frozen, !frozen),
                )
            }
            Col::Lock => flag(
                if node.locked {
                    Icon::Lock
                } else {
                    Icon::Unlock
                },
                node.locked,
                if node.locked {
                    "Kilitli: açmak için tıklayın"
                } else {
                    "Kilitlemek için tıklayın"
                },
                set(LayerSetOperation::Locked, !node.locked),
            ),
            Col::Plot => {
                let printed = layers.printed(&node.id);
                flag(
                    if printed {
                        Icon::Print
                    } else {
                        web("printOff")
                    },
                    !printed,
                    if printed {
                        "Yazdırılır: yazdırmamak için tıklayın"
                    } else {
                        "Yazdırılmaz: yazdırmak için tıklayın"
                    },
                    set(LayerSetOperation::Plot, !printed),
                )
            }
            Col::NewViewport => {
                let frozen = node.viewport_frozen == Some(true);
                flag(
                    web(if frozen { "freeze" } else { "sun" }),
                    frozen,
                    if frozen {
                        "Yeni görünüm pencerelerinde donuk gelir: vazgeçmek için tıklayın"
                    } else {
                        "Yeni görünüm pencerelerinde dondurmak için tıklayın"
                    },
                    set(LayerSetOperation::ViewportFrozen, !frozen),
                )
            }
            Col::Color => {
                let face = iced::widget::row![
                    swatch(self.drawing_color(&node.style.color)),
                    words(colour_words(node)),
                ]
                .spacing(6)
                .align_y(iced::Center);
                MenuButton::new(face, move || self.layer_colors(node)).into()
            }
            Col::LineType => MenuButton::new(words(line_type_words(node)), move || {
                self.layer_line_types(node)
            })
            .into(),
            Col::Weight => {
                MenuButton::new(words(weight_words(node)), move || self.layer_weights(node)).into()
            }
            Col::Transparency => MenuButton::new(words(percent(node)), move || {
                self.layer_transparencies(node)
            })
            .into(),
            Col::Description => match &self.cad.layer_table.describing {
                Some(d) if d.cell && d.id == node.id => describe_box(&d.text),
                _ => button(
                    container(words(node.description.clone().unwrap_or_default())).width(Fill),
                )
                .on_press(msg(Event::Describe(node.id.clone(), true)))
                .padding(0)
                .width(Fill)
                .style(style::button::ghost)
                .into(),
            },
            Col::Count => table::number(doc.model.count(&node.id).to_string()).into(),
            Col::Snap => MenuButton::new(
                icon(web(if node.snap.is_some() {
                    "magnetKinds"
                } else {
                    "magnet"
                }))
                .size(14.0)
                .tone(if node.snap.is_some() {
                    Tone::Accent
                } else {
                    Tone::Muted
                }),
                move || self.layer_snap_menu(layers, node),
            )
            .into(),
        }
    }
}

#[cfg(test)]
#[path = "layer_table_tests.rs"]
mod tests;
