//! Blok öznitelikleri (the web's `ui/blocks/BlockAttributesDialog.ts`,
//! docs/adr/0144 §7): the Bloklar panel's window for a block's attribute
//! definitions, a table as the Hesap windows' (calc/grid.rs): tag, prompt,
//! default, text height, turn and place (east Y and north X of the base
//! point, in the block's own units), one row each (attribute_table.rs). A
//! row's place is typed, or shown on an insert of the block (the selected
//! one, or its only one) and taken back into the definition, as the base
//! point is: the window goes for the point and comes back as it was left.
//! Every change asks `cad.blocks.edit` (`attributes`) and shows its refusal
//! under the table; Kaydet waits until it passes and writes the whole list,
//! one undo step “Blok değiştir”.

use iced::widget::tooltip::Position;
use iced::widget::{Column, button, container, row, text};
use iced::{Element, Task};
use kentos_commands::{BlockEditOperation, BlockId, BlocksEdit, CommandResult, Entity, Vec2};
use kentos_domain::Slot;
use kentos_interaction::blocks as actions;
use kentos_native_application::{ExecutionContext, blocks_edit};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::{Dialog as Frame, Select, Tip, select::Choice, tip};

use crate::app::{App, Message};
use crate::attribute_table::{self as table, COLUMNS, Extent, Row};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::entry_grid::{self as grid, Owner, Table};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("block.attributes", |app, _id| app
    .open_selected_block_attributes())
.enabled(|app, _id| {
    let doc = app.document.as_ref().map(|doc| &doc.model);
    doc.is_some_and(|d| kentos_interaction::blocks::selected_block(d, &app.selection).is_some())
})
.why(|_app, _id| Some("Önce çizimde bir blok seçin.".to_owned()))];

/// The window's title, which a trace names it by.
pub const ATTRIBUTES_TITLE: &str = "Blok öznitelikleri";
const ADD: &str = "Öznitelik ekle";
const SAVE: &str = "Kaydet";
const CANCEL: &str = "Vazgeç";
const SCOPE: &str = "Etiket taşıma kapsamı";
const ROOTS: &str = "Yalnız çizimdeki yerleştirmeler";
const NESTED: &str = "İç içe tanımlar da dahil";

/// The window: the block, its rows, and what the command answers for them.
#[derive(Debug, Clone)]
pub struct Window {
    block: BlockId,
    session: u64,
    revision: String,
    rename_nested: bool,
    nested_uses: usize,
    pub preview: Option<String>,
    name: String,
    base: Vec2,
    rows: Vec<Row>,
    /// The block's drawing east and north of its base point, for a first row's place.
    extent: Option<Extent>,
    /// A first row's text height: a Yazı's, 2.5 mm on paper.
    height: f64,
    /// The insert a place is shown on, or why none.
    via: Result<Slot, String>,
    /// The command's answer for the rows as they are: its refusal's words.
    answer: Result<(), String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Scope(bool),
    Cell(usize, usize, String),
    Paste(usize, usize, String),
    Pasted(usize, usize, Option<String>),
    Submit(usize, usize),
    Arrow(bool, iced::widget::Id),
    AddRow,
    RemoveRow(usize),
    /// The row's place, shown on the drawing.
    Pick(usize),
    /// A row's option turned on or off (docs/adr/0317 §1).
    Toggle(usize, Opt),
    /// A multiline row's box width, as typed.
    BoxWidth(usize, String),
    /// A row's field template.
    Field(usize, String),
    Save,
    Close,
}

/// An attribute's option a row turns on and off.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opt {
    Invisible,
    Constant,
    Verify,
    Preset,
    Movable,
    Multiline,
}

impl Opt {
    const ALL: [Opt; 6] = [
        Opt::Invisible,
        Opt::Constant,
        Opt::Verify,
        Opt::Preset,
        Opt::Movable,
        Opt::Multiline,
    ];

    fn word(self) -> &'static str {
        match self {
            Opt::Invisible => "Görünmez",
            Opt::Constant => "Sabit",
            Opt::Verify => "Doğrula",
            Opt::Preset => "Ön ayarlı",
            Opt::Movable => "Taşınabilir",
            Opt::Multiline => "Çok satırlı",
        }
    }

    fn of(self, o: &kentos_commands::AttributeOptions) -> bool {
        match self {
            Opt::Invisible => o.invisible,
            Opt::Constant => o.constant,
            Opt::Verify => o.verify,
            Opt::Preset => o.preset,
            Opt::Movable => o.movable,
            Opt::Multiline => o.multiline,
        }
    }

    fn flip(self, o: &mut kentos_commands::AttributeOptions) {
        let b = match self {
            Opt::Invisible => &mut o.invisible,
            Opt::Constant => &mut o.constant,
            Opt::Verify => &mut o.verify,
            Opt::Preset => &mut o.preset,
            Opt::Movable => &mut o.movable,
            Opt::Multiline => &mut o.multiline,
        };
        *b = !*b;
    }
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct BlockAttributesWindow;
pub static WINDOW: BlockAttributesWindow = BlockAttributesWindow;

impl DialogWindow for BlockAttributesWindow {
    fn id(&self) -> &'static str {
        "block_attributes"
    }

    fn title(&self, _app: &App) -> String {
        ATTRIBUTES_TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.block_attributes_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.block_attributes_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.block_attributes_control(control)
    }

    fn closed(&self, app: &mut App) {
        app.cad.block_attributes = None;
    }
}

/// The table's cells and messages (calc/grid.rs).
#[derive(Clone, Copy, Debug)]
struct Sheet;

impl Owner for Sheet {
    fn cell_id(self, row: usize, col: usize) -> iced::widget::Id {
        iced::widget::Id::from(format!("block-attributes-{row}-{col}"))
    }
    fn cell(self, row: usize, col: usize, text: String) -> Message {
        msg(Event::Cell(row, col, text))
    }
    fn paste(self, row: usize, col: usize, text: String) -> Message {
        msg(Event::Paste(row, col, text))
    }
    fn submit(self, row: usize, col: usize) -> Message {
        msg(Event::Submit(row, col))
    }
    fn remove_row(self, row: usize) -> Message {
        msg(Event::RemoveRow(row))
    }
    fn add_row(self) -> Message {
        msg(Event::AddRow)
    }
    fn add_label(self) -> &'static str {
        ADD
    }
}

impl Table for Window {
    fn columns(&self) -> usize {
        COLUMNS.len()
    }
    fn rows(&self) -> usize {
        self.rows.len()
    }
    fn get(&self, row: usize, col: usize) -> &str {
        &self.rows[row].cells[col]
    }
    fn set(&mut self, row: usize, col: usize, text: String) {
        if let Some(r) = self.rows.get_mut(row) {
            r.cells[col] = text;
        }
    }
    fn insert_after(&mut self, row: usize) {
        let new = table::new_row(&self.rows[..=row], self.base, self.extent, self.height);
        self.rows.insert(row + 1, new);
    }
    fn can_insert_first(&self) -> bool {
        true
    }
    fn insert_first(&mut self) {
        let new = table::new_row(&[], self.base, self.extent, self.height);
        self.rows.insert(0, new);
    }
    fn can_remove(&self, _row: usize) -> bool {
        true
    }
    fn remove(&mut self, row: usize) {
        if row < self.rows.len() {
            self.rows.remove(row);
        }
    }
}

impl Window {
    fn input(&self) -> BlocksEdit {
        let renames = self.renames();
        BlocksEdit {
            attributes: Some(self.definitions()),
            renames: (!renames.is_empty()).then_some(renames),
            rename_nested: self.rename_nested.then_some(true),
            expected_revision: Some(self.revision.clone()),
            ..actions::input(BlockEditOperation::Attributes, Some(self.block))
        }
    }
    fn renames(&self) -> std::collections::BTreeMap<String, String> {
        self.rows
            .iter()
            .filter_map(|r| {
                let from = r.original_tag.as_ref()?;
                let next = table::definition_of(r, self.base);
                (!next.options.constant && !next.tag.is_empty() && *from != next.tag)
                    .then(|| (from.clone(), next.tag))
            })
            .collect()
    }

    fn definitions(&self) -> Vec<kentos_commands::AttributeDefinition> {
        self.rows
            .iter()
            .map(|r| table::definition_of(r, self.base))
            .collect()
    }
}

/// ↑ (`up`) or ↓ with the window open: the focused field is found, then the
/// table moves the keyboard (`entry_grid::arrow`).
pub(crate) fn arrow(up: bool) -> Task<Message> {
    use iced::advanced::widget::{operate, operation::focusable::find_focused};
    operate(find_focused()).map(move |from| msg(Event::Arrow(up, from)))
}

impl App {
    /// Opens the window for the block `id` (the Bloklar panel's menu, `block.attributes`).
    pub(crate) fn open_block_attributes(&mut self, id: BlockId) {
        let Some(doc) = &self.document else {
            return;
        };
        let model = &doc.model;
        let Some(block) = model.block(id) else {
            return;
        };
        self.spatial.sync(model);
        let outlines = self.spatial.store().insert_outlines(
            &id.to_text(),
            kentos_interaction::Vec2::new(0.0, 0.0),
            1.0,
            0.0,
            false,
        );
        self.cad.block_attributes = Some(Window {
            block: id,
            session: doc.session,
            revision: model.revision().to_string(),
            rename_nested: false,
            nested_uses: model
                .blocks()
                .iter()
                .flat_map(|b| &b.entities)
                .filter(|e| matches!(e, Entity::Insert(i) if i.block == id))
                .count(),
            preview: None,
            name: block.name.clone(),
            base: block.base,
            rows: block
                .attributes
                .iter()
                .map(|a| table::row_of(a, block.base))
                .collect(),
            extent: table::outline_extent(&outlines),
            // As high as a text Yazı writes: typed in this drawing, else the project's (docs/adr/0205 §2).
            height: kentos_commands::paper_height(
                self.memory
                    .heights
                    .get(kentos_commands::AnnotationKind::Text)
                    .unwrap_or_else(|| {
                        model
                            .settings()
                            .annotation_mm(kentos_commands::AnnotationKind::Text)
                    }),
                model.settings().plot_scale,
            ),
            via: actions::attributes_insert(model, &self.selection, id),
            answer: Ok(()),
        });
        self.show(&WINDOW);
        self.block_attributes_check();
    }

    /// `block.attributes`: the window for the block the selected inserts place.
    pub(crate) fn open_selected_block_attributes(&mut self) {
        let block = self
            .document
            .as_ref()
            .and_then(|d| actions::selected_block(&d.model, &self.selection));
        match block {
            Some(id) => self.open_block_attributes(id),
            None => self.warn(
                "Önce bir bloğun yerleştirmesini seçin (Bloklar panelinde bloğun menüsünden de açılır).",
            ),
        }
    }

    /// What the command answers for the rows as they are now.
    fn block_attributes_check(&mut self) {
        let (Some(w), Some(doc)) = (self.cad.block_attributes.as_mut(), self.document.as_mut())
        else {
            return;
        };
        w.preview = None;
        if doc.session != w.session {
            w.answer = Err("Çizim değişti; pencereyi kapatıp güncel çizimde yeniden açın.".into());
            return;
        }
        w.answer = match blocks_edit::plan(&ExecutionContext::new(&mut doc.model), &w.input()) {
            CommandResult::Completed { output, .. } => {
                if !w.renames().is_empty() && w.nested_uses > 0 {
                    if w.rename_nested {
                        let mut names = Vec::new();
                        let mut count = 0;
                        for next in &output.changed {
                            if next.id == w.block {
                                continue;
                            }
                            let Some(old) = doc.model.block(next.id) else {
                                continue;
                            };
                            count += old
                                .entities
                                .iter()
                                .zip(&next.entities)
                                .filter(|(a, b)| a != b)
                                .count();
                            names.push(next.name.clone());
                        }
                        w.preview = Some(if count == 0 {
                            "Tanım içi kayıtlarda taşınacak eski etiket yok; ek değer değiştirilmez.".into()
                        } else {
                            format!(
                                "{count} tanım içi yerleştirmenin etiketi taşınacak: {}. Farklı değerler ve özel yazı konumları korunur. Kayıt tek geri alma adımıdır.",
                                names.join(", ")
                            )
                        });
                    } else {
                        w.preview = Some(format!(
                            "{} tanım içi kullanım kapsam dışında. Bu kayıtlardaki eski etiket taşınmaz; yeni etiket varsayılanını gösterebilir. Mevcut değerleri taşımak için kapsamı genişletin.",
                            w.nested_uses
                        ));
                    }
                }
                Ok(())
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Err(error.message),
            _ => Err("Etiket taşıma planı hazırlanamadı; yeniden deneyin.".into()),
        };
    }

    pub(crate) fn block_attributes_event(&mut self, event: Event) -> Task<Message> {
        let Some(w) = self.cad.block_attributes.as_mut() else {
            return Task::none();
        };
        let task = match event {
            Event::Scope(nested) => {
                w.rename_nested = nested;
                Task::none()
            }
            Event::Cell(row, col, text) => {
                w.set(row, col, text);
                Task::none()
            }
            Event::Paste(row, col, contents) => {
                // The field's own paste stands until the clipboard says it held a table.
                w.set(row, col, contents);
                iced::clipboard::read().map(move |t| msg(Event::Pasted(row, col, t)))
            }
            Event::Pasted(row, col, raw) => {
                match raw.and_then(|raw| grid::paste(w, row, col, &raw)) {
                    Some(at) => iced::widget::operation::focus(Sheet.cell_id(at, col)),
                    None => Task::none(),
                }
            }
            Event::Submit(row, col) => grid::submit(w, Sheet, row, col),
            Event::Arrow(up, from) => grid::arrow(w, Sheet, &from, up),
            Event::AddRow => grid::add(w, Sheet),
            Event::RemoveRow(row) => {
                w.remove(row);
                Task::none()
            }
            Event::Pick(row) => {
                self.block_attributes_pick(row);
                return Task::none();
            }
            Event::Toggle(row, opt) => {
                if let Some(r) = w.rows.get_mut(row) {
                    opt.flip(&mut r.options);
                }
                Task::none()
            }
            Event::BoxWidth(row, text) => {
                if let Some(r) = w.rows.get_mut(row) {
                    r.box_text = text;
                }
                Task::none()
            }
            Event::Field(row, text) => {
                if let Some(r) = w.rows.get_mut(row) {
                    r.options.field = Some(text);
                }
                Task::none()
            }
            Event::Save => {
                self.block_attributes_save();
                return Task::none();
            }
            Event::Close => {
                self.dialog = None;
                self.cad.block_attributes = None;
                return Task::none();
            }
        };
        self.block_attributes_check();
        task
    }

    /// Sahneden seç: the window goes for a point on the insert, and comes back (blocks_panel.rs).
    fn block_attributes_pick(&mut self, row: usize) {
        let Some(w) = &self.cad.block_attributes else {
            return;
        };
        let Ok(insert) = w.via.clone() else {
            return;
        };
        let name = w.name.clone();
        self.dialog = None;
        self.blocks_pick_place(insert, row, name);
    }

    /// The point shown for a row's place, in the definition's coordinates
    /// (none when the pick was left); the window comes back either way.
    pub(crate) fn block_attributes_picked(&mut self, row: usize, local: Option<Vec2>) {
        let Some(w) = self.cad.block_attributes.as_mut() else {
            return;
        };
        if let (Some(p), Some(r)) = (local, w.rows.get(row)) {
            w.rows[row] = table::placed(r, p, w.base);
        }
        self.show(&WINDOW);
        self.block_attributes_check();
    }

    /// Kaydet: the whole list through `cad.blocks.edit`, when the command lets it.
    fn block_attributes_save(&mut self) {
        let (Some(w), Some(doc)) = (self.cad.block_attributes.as_mut(), self.document.as_mut())
        else {
            return;
        };
        if w.answer.is_err() {
            return;
        }
        if doc.session != w.session {
            w.answer = Err("Çizim değişti; pencereyi kapatıp güncel çizimde yeniden açın.".into());
            return;
        }
        let (said, done) = actions::set_attributes_scoped(
            &mut doc.model,
            w.block,
            w.definitions(),
            w.renames(),
            w.rename_nested,
            Some(w.revision.clone()),
        );
        if !done {
            w.answer = Err(said
                .last()
                .map(|(_, line)| line.clone())
                .unwrap_or_default());
            return;
        }
        self.cad.block_attributes = None;
        self.dialog = None;
        for (level, line) in said {
            self.announce(level, line);
        }
    }

    /// Blok öznitelikleri.
    pub(crate) fn block_attributes_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.cad.block_attributes else {
            return text("").into();
        };
        let summary = words::summary(vec![
            words::text_line(
                Kind::Info,
                format!(
                    "“{}” bloğu: yerleştirmeler özniteliklerin kendi değerlerini, değeri olmayanlar varsayılanı yazar.",
                    w.name
                ),
            ),
            words::text_line(
                Kind::Info,
                "Etiketi aynı satırda değiştirince mevcut değer ve özel yazı konumu yeni etikete taşınır. İç içe tanımları dahil etmek için kapsamı seçin; çakışan kayıt veya etkilenen kilitli kullanım varsa geniş kapsamlı işlem hiç uygulanmaz."
                    .to_owned(),
            ),
        ]);
        let pick_tip = match &w.via {
            Ok(_) => format!("Yerini “{}” bloğunun yerleştirmesinde gösterin.", w.name),
            Err(why) => why.clone(),
        };
        let can_pick = w.via.is_ok();
        let sheet = grid::view_with(
            Sheet,
            &table::COLUMNS,
            w,
            |_, _| String::new(),
            1,
            move |r| {
                let pick = button(icon(Icon::Target).size(14.0))
                    .on_press_maybe(can_pick.then(|| msg(Event::Pick(r))))
                    .padding(kentos_ui::theme::metrics::icon(14.0))
                    .style(style::button::ghost);
                vec![tip(
                    pick,
                    Tip::new(format!("{}. satırın yerini seç", r + 1)).body(pick_tip.clone()),
                    Position::Top,
                )]
            },
        );
        let mut body = Column::new().spacing(12).push(summary);
        if w.nested_uses > 0 {
            body = body.push(
                row![
                    kentos_ui::label::caption(SCOPE).width(170),
                    Select::new(
                        [Choice::new(ROOTS), Choice::new(NESTED)],
                        Some(usize::from(w.rename_nested)),
                        |i| msg(Event::Scope(i == 1))
                    ),
                ]
                .spacing(12)
                .align_y(iced::Center),
            );
        }
        body = body.push(sheet).push(options_view(w));
        if let Some(preview) = &w.preview {
            body = body.push(words::text_line(
                if w.rename_nested {
                    Kind::Info
                } else {
                    Kind::Warn
                },
                preview.clone(),
            ));
        }
        if let Err(why) = &w.answer {
            body = body.push(words::text_line(Kind::Error, why.clone()));
        }
        // Scope feedback appears while typing. Keep the editor's table and actions stationary.
        let frame = Frame::new(ATTRIBUTES_TITLE);
        let frame = if w.nested_uses > 0 {
            frame
                .scroll_fill(container(body).width(iced::Fill))
                .max_height(420.0)
        } else {
            frame.scroll(container(body).width(iced::Fill))
        };
        frame
            .action(words::secondary(CANCEL, Some(msg(Event::Close))))
            .action(words::primary(
                SAVE,
                w.answer.is_ok().then(|| msg(Event::Save)),
            ))
            .width(860.0)
            .modal(msg(Event::Close))
    }

    /// The window's controls by their words (a trace's `dialog` step): the
    /// cells as the web names them (`1. satır Etiket`), the rows' buttons
    /// (`1. satırın yerini seç`, `1. satırı sil`) and the window's.
    pub(crate) fn block_attributes_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.cad.block_attributes else {
            return Err("Blok öznitelikleri penceresi açık değil".to_owned());
        };
        /// `N. <rest>`: the row N−1 and the rest.
        fn numbered(words: &str) -> Option<(usize, &str)> {
            let (n, rest) = words.split_once(". ")?;
            let n: usize = n.parse().ok()?;
            Some((n.checked_sub(1)?, rest))
        }
        let missing = |what: String| format!("“{ATTRIBUTES_TITLE}” penceresinde {what} yok");
        Ok(match control {
            Control::Pick(SCOPE, value) if w.nested_uses > 0 => {
                Some(msg(Event::Scope(match value {
                    ROOTS => false,
                    NESTED => true,
                    _ => return Err(missing(control.to_string())),
                })))
            }
            Control::Fill(label, t) => {
                let found = numbered(label).and_then(|(r, rest)| {
                    let col = COLUMNS
                        .iter()
                        .position(|c| rest.strip_prefix("satır ") == Some(c.label))?;
                    (r < w.rows.len()).then_some((r, col))
                });
                let (r, col) = found.ok_or_else(|| missing(control.to_string()))?;
                Some(msg(Event::Cell(r, col, t.to_owned())))
            }
            Control::Press(ADD) => Some(msg(Event::AddRow)),
            Control::Press(SAVE) => w.answer.is_ok().then(|| msg(Event::Save)),
            Control::Press(CANCEL) => Some(msg(Event::Close)),
            Control::Press(words) => {
                let (r, rest) = numbered(words)
                    .filter(|(r, _)| *r < w.rows.len())
                    .ok_or_else(|| missing(control.to_string()))?;
                match rest {
                    "satırın yerini seç" => w.via.is_ok().then(|| msg(Event::Pick(r))),
                    "satırı sil" => Some(msg(Event::RemoveRow(r))),
                    _ => return Err(missing(control.to_string())),
                }
            }
            other => return Err(missing(other.to_string())),
        })
    }
}

/// The rows' options (docs/adr/0317 §1): a line for each row, its tag, the six options, a multiline one's box width
/// and its field template.
fn options_view(w: &Window) -> Element<'_, Message> {
    use iced::widget::row;
    use kentos_ui::widget::tree_view::{Check, check_box};
    let mut list = Column::new()
        .spacing(6)
        .push(kentos_ui::label::caption("Seçenekler"));
    for (r, item) in w.rows.iter().enumerate() {
        let tag = kentos_interaction::trim_white(&item.cells[table::TAG]);
        let name = if tag.is_empty() {
            format!("{}. satır", r + 1)
        } else {
            tag.to_owned()
        };
        let mut line = row![text(name).size(typography::body()).width(110)]
            .spacing(10)
            .align_y(iced::Center);
        for opt in Opt::ALL {
            let on = opt.of(&item.options);
            line = line.push(
                row![
                    check_box(
                        if on { Check::Checked } else { Check::Unchecked },
                        Some(msg(Event::Toggle(r, opt))),
                    ),
                    text(opt.word()).size(typography::caption()),
                ]
                .spacing(4)
                .align_y(iced::Center),
            );
        }
        if item.options.multiline {
            line = line.push(
                kentos_ui::widget::text_field("Kutu genişliği", &item.box_text)
                    .on_input(move |t| msg(Event::BoxWidth(r, t)))
                    .width(96),
            );
        }
        line = line.push(
            kentos_ui::widget::text_field(
                "Alan şablonu, ör. {NO}/{TUR}",
                item.options.field.as_deref().unwrap_or(""),
            )
            .on_input(move |t| msg(Event::Field(r, t)))
            .width(iced::Fill),
        );
        list = list.push(line);
    }
    list.into()
}

#[cfg(test)]
mod tests {
    use kentos_commands::{BlockId, DocumentSnapshotV1};
    use kentos_domain::Slot;

    use super::{ATTRIBUTES_TITLE, Event};
    use crate::app::{App, Message};
    use crate::document::Document;
    use crate::traces::Control;

    /// The traces' blocks drawing (fixtures/interaction/v1/blocks.kcad): Rögar
    /// has no attributes; its inserts 4, 5 and 6 hold NO = R-1, R-2, R-3.
    fn blocks() -> (App, BlockId) {
        let (mut app, _) = App::boot(None);
        let snapshot = DocumentSnapshotV1::from_json(include_str!(
            "../../../../fixtures/interaction/v1/blocks.kcad"
        ))
        .expect("the drawing reads");
        let doc = Document::new(snapshot, None).expect("opens");
        let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
        let model = &app.document.as_ref().expect("open").model;
        let id = model
            .blocks()
            .iter()
            .find(|b| b.name == "Rögar")
            .expect("Rögar")
            .id;
        (app, id)
    }

    fn send(app: &mut App, event: Event) {
        let _ = app.update(crate::block_attributes::msg(event));
    }

    fn answer(app: &App) -> Option<Result<(), String>> {
        app.cad.block_attributes.as_ref().map(|w| w.answer.clone())
    }

    fn attributes(app: &App, id: BlockId) -> Vec<kentos_commands::AttributeDefinition> {
        let model = &app.document.as_ref().expect("open").model;
        model.block(id).expect("the block").attributes.clone()
    }

    fn parametric() -> (App, BlockId) {
        let snapshot = kentos_kcad::decode(include_bytes!(
            "../../../../fixtures/interaction/v1/block-parametric-component.kcad"
        ))
        .unwrap();
        let id = snapshot.blocks[0].id;
        let (mut app, _) = App::boot(None);
        let doc = Document::from_v2(snapshot, None).unwrap();
        let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
        (app, id)
    }

    #[test]
    fn nested_scope_is_explicit_previews_actual_changes_and_cancel_is_readonly() {
        let (mut app, id) = parametric();
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.open_block_attributes(id);
        assert!(!app.cad.block_attributes.as_ref().unwrap().rename_nested);
        send(&mut app, Event::Cell(0, super::table::TAG, "ODA".into()));
        assert!(
            app.cad
                .block_attributes
                .as_ref()
                .unwrap()
                .preview
                .as_ref()
                .unwrap()
                .contains("kapsam dışında")
        );
        let event = app
            .dialog_control(Control::Pick(super::SCOPE, super::NESTED))
            .unwrap()
            .unwrap();
        let _ = app.update(event);
        let w = app.cad.block_attributes.as_ref().unwrap();
        assert!(w.rename_nested);
        assert!(w.preview.as_ref().unwrap().contains("1 tanım içi"));
        assert!(w.preview.as_ref().unwrap().contains("İç içe kapılı giriş"));
        assert_eq!(w.input().rename_nested, Some(true));
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        send(&mut app, Event::Close);
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
        app.open_block_attributes(id);
        assert!(!app.cad.block_attributes.as_ref().unwrap().rename_nested);
    }

    #[test]
    fn nested_save_preserves_distinct_values_with_one_undo_and_stale_revision_refuses() {
        let (mut app, id) = parametric();
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.open_block_attributes(id);
        send(&mut app, Event::Scope(true));
        send(&mut app, Event::Cell(0, super::table::TAG, "O".into()));
        send(&mut app, Event::Cell(0, super::table::TAG, "ODA".into()));
        send(&mut app, Event::Save);
        assert!(app.cad.block_attributes.is_none());
        let model = &mut app.document.as_mut().unwrap().model;
        let after = model.to_snapshot_v2();
        assert_eq!(after.entities[0].base().attrs["ODA"], "K-1");
        assert_eq!(after.entities[1].base().attrs["ODA"], "K-2");
        assert_eq!(after.blocks[1].entities[0].base().attrs["ODA"], "İÇ-1");
        model.undo();
        assert_eq!(model.to_snapshot_v2(), before);
        model.redo();
        assert_eq!(model.to_snapshot_v2(), after);
        app.open_block_attributes(id);
        send(&mut app, Event::Scope(true));
        send(&mut app, Event::Cell(0, super::table::TAG, "KOD".into()));
        app.document.as_mut().unwrap().model.undo();
        let current = app.document.as_ref().unwrap().model.to_snapshot_v2();
        send(&mut app, Event::Save);
        assert!(matches!(answer(&app), Some(Err(_))));
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            current
        );
    }

    #[test]
    fn nested_editor_cannot_write_to_another_open_document_session() {
        let (mut app, id) = parametric();
        app.open_block_attributes(id);
        send(&mut app, Event::Cell(0, super::table::TAG, "ODA".into()));
        let doc = app.document.as_mut().unwrap();
        doc.session += 1;
        let before = doc.model.to_snapshot_v2();
        send(&mut app, Event::Save);
        assert!(matches!(answer(&app),Some(Err(why)) if why.contains("Çizim değişti")));
        assert_eq!(
            app.document.as_ref().unwrap().model.to_snapshot_v2(),
            before
        );
    }

    #[test]
    fn a_row_added_filled_and_saved_is_the_blocks_attribute_in_one_step() {
        let (mut app, id) = blocks();
        // The command asks for a selected insert of one block.
        assert!(!app.available("block.attributes"));
        app.selection.set([Slot(5)]);
        assert!(app.available("block.attributes"));
        let _ = app.update(Message::Run("block.attributes"));
        assert!(app.shows(&super::WINDOW));
        assert_eq!(app.dialog_title().as_deref(), Some(ATTRIBUTES_TITLE));
        // Öznitelik ekle: the first row right of the drawing, a Yazı's height (2.5 mm at 1:500).
        send(&mut app, Event::AddRow);
        let w = app.cad.block_attributes.as_ref().expect("open");
        assert_eq!(w.rows.len(), 1);
        assert_eq!(w.rows[0].cells[super::table::HEIGHT], "1.25");
        // An empty tag is refused under the table; Kaydet does nothing.
        assert!(matches!(answer(&app), Some(Err(why)) if why.contains("etiket")));
        assert!(matches!(
            app.dialog_control(Control::Press("Kaydet")),
            Ok(None)
        ));
        // The cells by the web's names.
        for (label, text) in [
            ("1. satır Etiket", "NO"),
            ("1. satır Yükseklik", "0,5"),
            ("1. satır X", "0.9"),
            ("1. satır Y", "0.15"),
        ] {
            let m = app
                .dialog_control(Control::Fill(label, text))
                .expect("a cell")
                .expect("a message");
            let _ = app.update(m);
        }
        assert_eq!(answer(&app), Some(Ok(())));
        let before = app.document.as_ref().map(|d| d.model.revision());
        let _ = app.update(
            app.dialog_control(Control::Press("Kaydet"))
                .expect("Kaydet")
                .expect("on"),
        );
        assert_eq!(app.dialog, None);
        assert!(app.cad.block_attributes.is_none());
        let a = attributes(&app, id);
        assert_eq!(a.len(), 1);
        assert_eq!(
            (a[0].tag.as_str(), a[0].height, a[0].p.x, a[0].p.y),
            ("NO", 0.5, 0.9, 0.15)
        );
        assert!(app.document.as_ref().map(|d| d.model.revision()) != before);
        let label = app.document.as_mut().and_then(|d| d.model.undo());
        assert_eq!(label.as_deref(), Some("Blok değiştir"));
        assert!(attributes(&app, id).is_empty());
    }

    #[test]
    fn a_place_shown_on_the_insert_comes_back_into_the_row_and_vazgec_writes_nothing() {
        let (mut app, id) = blocks();
        app.selection.set([Slot(6)]);
        app.open_block_attributes(id);
        send(&mut app, Event::AddRow);
        // Sahneden seç: the window goes, the point comes back on the insert at (487030, 4420008.5).
        send(&mut app, Event::Pick(0));
        assert_eq!(app.dialog, None);
        assert!(app.blocks_picked(Some(kentos_interaction::Vec2::new(487031.25, 4420008.0))));
        assert!(app.shows(&super::WINDOW));
        let w = app.cad.block_attributes.as_ref().expect("back");
        let cells = &w.rows[0].cells;
        assert_eq!(
            (
                cells[super::table::EAST].as_str(),
                cells[super::table::NORTH].as_str()
            ),
            ("1.25", "-0.5")
        );
        // A pick left with Esc brings the window back as it was.
        send(&mut app, Event::Pick(0));
        assert!(app.blocks_picked(None));
        assert!(app.shows(&super::WINDOW));
        // Vazgeç: nothing written.
        let _ = app.update(
            app.dialog_control(Control::Press("Vazgeç"))
                .expect("Vazgeç")
                .expect("on"),
        );
        assert_eq!(app.dialog, None);
        assert!(attributes(&app, id).is_empty());
    }
    #[test]
    fn renaming_a_row_keeps_existing_instance_values_through_repeated_typing_and_one_undo() {
        let (mut app, id) = blocks();
        let def=serde_json::from_value(serde_json::json!({"tag":"NO","value":"default","height":0.3,"rotation":0,"p":{"x":0,"y":0}})).unwrap();
        assert!(
            kentos_interaction::blocks::set_attributes(
                &mut app.document.as_mut().unwrap().model,
                id,
                vec![def]
            )
            .1
        );
        let before = app.document.as_ref().unwrap().model.to_snapshot_v2();
        app.open_block_attributes(id);
        send(&mut app, Event::Cell(0, super::table::TAG, "GEÇİCİ".into()));
        send(&mut app, Event::Cell(0, super::table::TAG, "KOD".into()));
        send(
            &mut app,
            Event::Cell(0, super::table::VALUE, "new default".into()),
        );
        send(&mut app, Event::AddRow);
        let w = app.cad.block_attributes.as_ref().unwrap();
        assert!(w.rows.last().unwrap().original_tag.is_none());
        send(&mut app, Event::RemoveRow(1));
        assert_eq!(
            app.cad.block_attributes.as_ref().unwrap().renames(),
            std::collections::BTreeMap::from([("NO".into(), "KOD".into())])
        );
        assert_eq!(answer(&app), Some(Ok(())));
        send(&mut app, Event::Save);
        assert!(app.cad.block_attributes.is_none());
        let model = &mut app.document.as_mut().unwrap().model;
        for (slot, value) in [(4, "R-1"), (5, "R-2"), (6, "R-3")] {
            let e = model.get(Slot(slot)).unwrap();
            assert_eq!(e.base().attrs.get("KOD").map(String::as_str), Some(value));
            assert!(!e.base().attrs.contains_key("NO"));
        }
        assert_eq!(
            model.block(id).unwrap().attributes[0].value.as_deref(),
            Some("new default")
        );
        model.undo().unwrap();
        assert_eq!(model.to_snapshot_v2(), before);
    }
}
