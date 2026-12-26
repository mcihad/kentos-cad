//! Öznitelik düzenle (docs/adr/9510): one insert's attributes, in three tabs. Öznitelik gives the value; Yazı
//! seçenekleri the insert's own alignment, height, width factor and angle; Özellikler its own colour and line weight.
//! What equals the definition's follows the definition. Uygula and Tamam ask `cad.blocks.edit` (`values`) for all of
//! them at once, one undo step “Öznitelik düzenle”; a refusal keeps the window and is said in it.
//!
//! It opens with its command on the selected insert, and with a double click on an insert that has attributes. Of a
//! selection of several inserts the first one with attributes is edited.

use std::collections::BTreeMap;

use iced::widget::{Column, container, text, text_editor};
use iced::{Color, Element, Fill, Task, Theme};
use kentos_commands::{
    AttributeLook, AttributeText, BlockEditOperation, BlocksEdit, CommandResult, Entity,
    InsertEntity, TextAlign,
};
use kentos_domain::{Document, Slot, Uuid};
use kentos_interaction::text::ALIGNS;
use kentos_native_application::{ExecutionContext, blocks_edit};
use kentos_ui::widget::color::{ColorPicker, parse_hex, to_hex};
use kentos_ui::widget::segmented::Segmented;
use kentos_ui::widget::{Dialog as Frame, Form};

use crate::app::{App, Message};
use crate::blocks_files::input;
use crate::cad_layer::colour_window;
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::form_dialog::{self, col};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[command_row!("block.attributeEdit", |app, _id| app
    .open_selected_attribute_edit())
.enabled(|app, _id| app.attribute_insert().is_some())
.why(|_app, _id| Some("Önce çizimde öznitelikli bir blok seçin.".to_owned()))];

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Öznitelik düzenle";
const OK: &str = "Tamam";
const APPLY: &str = "Uygula";
const CANCEL: &str = "Vazgeç";
const RESET: &str = "Tanımdaki gibi";

/// The line weights offered, mm; the first row is the insert's own.
const WEIGHTS: [f64; 24] = [
    0.0, 0.05, 0.09, 0.13, 0.15, 0.18, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.53, 0.6, 0.7, 0.8, 0.9,
    1.0, 1.06, 1.2, 1.4, 1.58, 2.0, 2.11,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Value,
    Text,
    Look,
}

impl std::fmt::Display for Tab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Tab::Value => "Öznitelik",
            Tab::Text => "Yazı seçenekleri",
            Tab::Look => "Özellikler",
        })
    }
}

const TABS: [Tab; 3] = [Tab::Value, Tab::Text, Tab::Look];

/// One attribute: its definition's words and what is in its fields.
#[derive(Debug)]
struct Row {
    tag: String,
    prompt: String,
    /// The definition's text options, which an attribute without its own has.
    defined: AttributeText,
    value: String,
    /// A multiline attribute's lines, in place of `value`.
    lines: Option<text_editor::Content>,
    height: String,
    width: String,
    angle: String,
    align: Option<TextAlign>,
    color: String,
    weight: Option<f64>,
}

impl Row {
    fn text(&self) -> String {
        self.lines.as_ref().map_or_else(
            || self.value.clone(),
            |c| c.text().trim_end_matches('\n').to_owned(),
        )
    }

    /// The text options into the fields.
    fn show(&mut self, t: &AttributeText) {
        let n = kentos_num::text::shortest;
        self.height = n(t.height);
        self.width = n(t.width_factor.unwrap_or(1.0));
        self.angle = n(t.rotation);
        self.align = t.align;
    }

    /// The look the fields say, empty where they are the definition's; what does not read is its words.
    fn look(&self) -> Result<AttributeLook, String> {
        let number = |label: &str, t: &str| {
            t.trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| format!("“{}”: {label} bir sayı olmalı.", self.tag))
        };
        let factor = number("genişlik çarpanı", &self.width)?;
        let own = AttributeText {
            height: number("yükseklik", &self.height)?,
            rotation: number("açı", &self.angle)?,
            align: self.align,
            width_factor: (factor != 1.0).then_some(factor),
        };
        let color = match self.color.trim() {
            "" => None,
            typed => {
                Some(colour_window::read(typed).map_err(|why| format!("“{}”: {why}", self.tag))?)
            }
        };
        let look = AttributeLook {
            text: (own != self.defined).then_some(own),
            color,
            line_weight: self.weight,
        };
        match look.problem() {
            Some((_, why)) => Err(format!("“{}”: {why}", self.tag)),
            None => Ok(look),
        }
    }
}

#[derive(Debug)]
pub struct Window {
    uid: Uuid,
    session: u64,
    /// The window's name with the block's.
    title: String,
    rows: Vec<Row>,
    chosen: usize,
    tab: Tab,
    /// What the command refused, or a field that does not read.
    refused: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Choose(usize),
    Tab(Tab),
    Value(String),
    Lines(text_editor::Action),
    Height(String),
    Width(String),
    Angle(String),
    Align(Option<TextAlign>),
    Color(String),
    Weight(Option<f64>),
    /// Yazı seçenekleri or Özellikler as the definition has them.
    Reset,
    Apply,
    Save,
    Close,
}

fn msg(event: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, event))
}

/// The insert's attributes with what it shows for each, those whose value is the insert's.
fn rows(doc: &Document, i: &InsertEntity) -> Vec<Row> {
    let Some(block) = doc.block(i.block) else {
        return Vec::new();
    };
    block
        .attributes
        .iter()
        .filter(|a| !a.options.constant)
        .map(|a| {
            let value = i
                .base
                .attrs
                .get(&a.tag)
                .cloned()
                .or_else(|| a.value.clone())
                .unwrap_or_default();
            let look = i.attribute_looks.get(&a.tag);
            let defined = AttributeText::of(a);
            let mut row = Row {
                tag: a.tag.clone(),
                prompt: a.prompt.clone().unwrap_or_default(),
                lines: a
                    .options
                    .multiline
                    .then(|| text_editor::Content::with_text(&value)),
                value,
                height: String::new(),
                width: String::new(),
                angle: String::new(),
                align: None,
                color: look
                    .and_then(|l| l.color.as_deref())
                    .map(colour_window::written)
                    .unwrap_or_default(),
                weight: look.and_then(|l| l.line_weight),
                defined,
            };
            let shown = look
                .and_then(|l| l.text.clone())
                .unwrap_or_else(|| row.defined.clone());
            row.show(&shown);
            row
        })
        .collect()
}

/// Whether the insert has an attribute whose value is its own.
fn has_attributes(doc: &Document, i: &InsertEntity) -> bool {
    doc.block(i.block)
        .is_some_and(|b| b.attributes.iter().any(|a| !a.options.constant))
}

impl App {
    /// The selection's first insert with attributes.
    pub(crate) fn attribute_insert(&self) -> Option<Slot> {
        let doc = &self.document.as_ref()?.model;
        self.selection
            .ids()
            .iter()
            .copied()
            .find(|s| matches!(doc.get(*s), Some(Entity::Insert(i)) if has_attributes(doc, i)))
    }

    /// Öznitelik düzenle on the selected insert.
    pub(crate) fn open_selected_attribute_edit(&mut self) {
        match self.attribute_insert() {
            Some(slot) => {
                self.open_attribute_edit(slot);
            }
            None => self.warn("Önce öznitelikli bir bloğun yerleştirmesini seçin."),
        }
    }

    /// The window on the insert `slot`; false when it is no insert with attributes.
    pub(crate) fn open_attribute_edit(&mut self, slot: Slot) -> bool {
        let Some(open) = self.document.as_ref() else {
            return false;
        };
        let doc = &open.model;
        let (Some(Entity::Insert(i)), Some(uid)) = (doc.get(slot), doc.uid(slot)) else {
            return false;
        };
        if !has_attributes(doc, i) {
            return false;
        }
        if doc.layers().is_locked(&i.base.layer_id) {
            self.warn("Kilitli katmandaki bloğun öznitelikleri düzenlenemez.");
            return true;
        }
        self.cad.attribute_edit = Some(Window {
            uid,
            session: open.session,
            title: doc
                .block(i.block)
                .map_or_else(|| TITLE.to_owned(), |b| format!("{TITLE}: {}", b.name)),
            rows: rows(doc, i),
            chosen: 0,
            tab: Tab::Value,
            refused: None,
        });
        self.show(&WINDOW);
        true
    }

    /// The changed values and looks as `cad.blocks.edit`'s input; none when nothing changed.
    fn attribute_edit_input(&self) -> Result<Option<BlocksEdit>, String> {
        let (Some(w), Some(open)) = (&self.cad.attribute_edit, &self.document) else {
            return Ok(None);
        };
        let doc = &open.model;
        let insert = doc
            .slot_of(w.uid)
            .filter(|_| open.session == w.session)
            .and_then(|s| doc.get(s));
        let Some(Entity::Insert(i)) = insert else {
            return Err("Blok yerleştirmesi çizimde yok; pencereyi kapatın.".to_owned());
        };
        let (mut values, mut looks) = (BTreeMap::new(), BTreeMap::new());
        for (row, was) in w.rows.iter().zip(rows(doc, i)) {
            if row.tag != was.tag {
                return Err("Bloğun tanımı değişti; pencereyi kapatıp yeniden açın.".to_owned());
            }
            let value = row.text();
            if value != was.text() {
                values.insert(row.tag.clone(), value);
            }
            let look = row.look()?;
            if was.look().as_ref() != Ok(&look) {
                looks.insert(row.tag.clone(), look);
            }
        }
        if values.is_empty() && looks.is_empty() {
            return Ok(None);
        }
        Ok(Some(BlocksEdit {
            uids: Some(vec![w.uid.to_string()]),
            values: (!values.is_empty()).then_some(values),
            looks: (!looks.is_empty()).then_some(looks),
            ..input(BlockEditOperation::Values)
        }))
    }

    /// The fields written; false when they were refused.
    fn apply_attribute_edit(&mut self) -> bool {
        let made = self.attribute_edit_input();
        let refused = match (made, self.document.as_mut()) {
            (Err(why), _) => Some(why),
            (Ok(Some(input)), Some(doc)) => {
                match blocks_edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
                    CommandResult::Failed { error }
                    | CommandResult::Conflict { error }
                    | CommandResult::NeedsInput { error } => Some(error.message),
                    _ => None,
                }
            }
            _ => None,
        };
        let done = refused.is_none();
        if let Some(w) = self.cad.attribute_edit.as_mut() {
            w.refused = refused;
        }
        done
    }

    fn attribute_edit_event(&mut self, event: Event) {
        match event {
            Event::Close => {
                self.cad.attribute_edit = None;
                self.dialog = None;
                return;
            }
            Event::Apply => {
                self.apply_attribute_edit();
                return;
            }
            Event::Save => {
                if self.apply_attribute_edit() {
                    self.cad.attribute_edit = None;
                    self.dialog = None;
                }
                return;
            }
            _ => {}
        }
        let Some(w) = self.cad.attribute_edit.as_mut() else {
            return;
        };
        w.refused = None;
        let tab = w.tab;
        if let Event::Tab(tab) = event {
            w.tab = tab;
            return;
        }
        if let Event::Choose(i) = event {
            w.chosen = i.min(w.rows.len().saturating_sub(1));
            return;
        }
        let Some(row) = w.rows.get_mut(w.chosen) else {
            return;
        };
        match event {
            Event::Value(t) => match row.lines.as_mut() {
                Some(lines) => *lines = text_editor::Content::with_text(&t),
                None => row.value = t,
            },
            Event::Lines(action) => {
                if let Some(c) = row.lines.as_mut() {
                    c.perform(action);
                }
            }
            Event::Height(t) => row.height = t,
            Event::Width(t) => row.width = t,
            Event::Angle(t) => row.angle = t,
            Event::Align(a) => row.align = a,
            Event::Color(t) => row.color = t,
            Event::Weight(v) => row.weight = v,
            Event::Reset if tab == Tab::Text => {
                let defined = row.defined.clone();
                row.show(&defined);
            }
            Event::Reset => {
                row.color.clear();
                row.weight = None;
            }
            Event::Tab(_) | Event::Choose(_) | Event::Apply | Event::Save | Event::Close => {}
        }
    }

    fn attribute_edit_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.cad.attribute_edit else {
            return text("").into();
        };
        let cells: Vec<[String; 3]> = w
            .rows
            .iter()
            .map(|r| {
                let value = r.text().lines().next().unwrap_or_default().to_owned();
                [r.tag.clone(), r.prompt.clone(), value]
            })
            .collect();
        let list = form_dialog::edit_table(
            vec![
                col("Etiket", 130.0),
                col("İstem", 170.0),
                col("Değer", 200.0),
            ],
            cells.len(),
            move |i, k| {
                let cell = cells.get(i).and_then(|c| c.get(k)).cloned();
                kentos_ui::widget::table::text(cell.unwrap_or_default()).into()
            },
            Some(w.chosen),
            |i| msg(Event::Choose(i)),
            "Bloğun özniteliği yok.",
        );
        let mut form = Form::new().label_width(120.0);
        if let Some(r) = w.rows.get(w.chosen) {
            form = match w.tab {
                Tab::Value => {
                    let field: Element<'_, Message> = match &r.lines {
                        Some(content) => text_editor(content)
                            .on_action(|a| msg(Event::Lines(a)))
                            .height(96)
                            .padding([5, 8])
                            .into(),
                        None => kentos_ui::widget::text_field("Değer", &r.value)
                            .on_input(|t| msg(Event::Value(t)))
                            .on_submit(msg(Event::Save))
                            .into(),
                    };
                    form.field("Değer", field)
                }
                Tab::Text => {
                    let at = ALIGNS.iter().position(|(a, ..)| *a == r.align);
                    let names: Vec<&str> = ALIGNS.iter().map(|(_, _, name, _)| *name).collect();
                    let number = |t: &str, on: fn(String) -> Event| {
                        kentos_ui::widget::text_field("Tanımdaki", t)
                            .on_input(move |t| msg(on(t)))
                            .on_submit(msg(Event::Save))
                    };
                    form.field(
                        "Hizalama",
                        form_dialog::pick(names, at, |i| {
                            msg(Event::Align(ALIGNS.get(i).and_then(|(a, ..)| *a)))
                        }),
                    )
                    .field("Yükseklik", number(&r.height, Event::Height))
                    .field("Genişlik çarpanı", number(&r.width, Event::Width))
                    .field("Açı (°)", number(&r.angle, Event::Angle))
                    .help("Yükseklik ve açı bloğun kendi ölçüsündedir: yerleştirme ölçeklenir ya da dönerse yazı da onunla ölçeklenir ve döner.")
                }
                Tab::Look => {
                    let weights: Vec<String> = std::iter::once("Yerleştirmenin".to_owned())
                        .chain(
                            WEIGHTS
                                .iter()
                                .map(|w| format!("{} mm", form_dialog::grouped(*w, 2))),
                        )
                        .collect();
                    let at = match r.weight {
                        None => Some(0),
                        Some(v) => WEIGHTS.iter().position(|w| *w == v).map(|i| i + 1),
                    };
                    form.field("Renk", colour_field(&r.color))
                        .field(
                            "Çizgi kalınlığı",
                            form_dialog::pick(weights, at, |i| {
                                msg(Event::Weight(
                                    i.checked_sub(1).and_then(|i| WEIGHTS.get(i).copied()),
                                ))
                            }),
                        )
                        .help("Renk, numarasıyla (1–255) ya da #RRGGBB olarak yazılır. Boş renk ve “Yerleştirmenin” kalınlığı, bloğun yerleştirmesindekini kullanır.")
                }
            };
        }
        // Every tab the same height: the window does not move under the pointer.
        let form = container(Element::from(form))
            .width(Fill)
            .height(kentos_ui::theme::typography::scaled(176.0));
        let mut body = Column::new()
            .spacing(12)
            .push(list)
            .push(Segmented::new(TABS, w.tab, |t| msg(Event::Tab(t))).compact())
            .push(form);
        if let Some(why) = &w.refused {
            body = body.push(words::summary(vec![words::text_line(
                Kind::Warn,
                why.clone(),
            )]));
        }
        let mut frame = Frame::new(&w.title).push(body);
        if w.tab != Tab::Value {
            frame = frame.action(words::secondary(RESET, Some(msg(Event::Reset))));
        }
        frame
            .action(words::secondary(CANCEL, Some(msg(Event::Close))))
            .action(words::secondary(APPLY, Some(msg(Event::Apply))))
            .action(words::primary(OK, Some(msg(Event::Save))))
            .width(560.0)
            .modal(msg(Event::Close))
    }

    /// The window's controls by their words (a trace's `dialog` step).
    fn attribute_edit_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        if self.cad.attribute_edit.is_none() {
            return Err(format!("“{TITLE}” penceresi açık değil"));
        }
        Ok(Some(match control {
            Control::Fill("Değer", t) => msg(Event::Value(t.to_owned())),
            Control::Fill("Yükseklik", t) => msg(Event::Height(t.to_owned())),
            Control::Fill("Genişlik çarpanı", t) => msg(Event::Width(t.to_owned())),
            Control::Fill("Açı (°)", t) => msg(Event::Angle(t.to_owned())),
            Control::Fill("Renk", t) => msg(Event::Color(t.to_owned())),
            Control::Press(OK) => msg(Event::Save),
            Control::Press(APPLY) => msg(Event::Apply),
            Control::Press(CANCEL) => msg(Event::Close),
            Control::Press(RESET) => msg(Event::Reset),
            Control::Press(name) => match TABS.iter().find(|t| t.to_string() == name) {
                Some(t) => msg(Event::Tab(*t)),
                None => return Err(format!("“{TITLE}” penceresinde {name} yok")),
            },
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        }))
    }
}

/// The colour's swatch, opening the kit's picker, then the colour as Renk seç writes it: an index colour's number or a
/// true colour's code; empty is the insert's.
fn colour_field<'a>(typed: &str) -> Element<'a, Message> {
    let shown = colour_window::read(typed)
        .ok()
        .and_then(|c| parse_hex(kentos_commands::colour::drawn(&c)));
    let size = kentos_ui::theme::typography::scaled(22.0);
    let face = container(iced::widget::Space::new())
        .width(size * 1.6)
        .height(size)
        .style(move |t: &Theme| container::Style {
            background: Some(iced::Background::Color(shown.unwrap_or(Color::TRANSPARENT))),
            border: iced::Border {
                color: kentos_ui::theme::Tokens::of(t).muted,
                width: 1.0,
                radius: kentos_ui::theme::shape::radius(3.0).into(),
            },
            ..container::Style::default()
        });
    let picker = ColorPicker::new(shown.unwrap_or(Color::BLACK), |c| {
        msg(Event::Color(to_hex(c)))
    })
    .anchor(face);
    let field =
        kentos_ui::widget::text_field("Yerleştirmenin", typed).on_input(|t| msg(Event::Color(t)));
    iced::widget::row![picker, field]
        .spacing(8)
        .align_y(iced::Center)
        .into()
}

/// The window, as the shell knows it (dialogs.rs).
#[derive(Debug)]
pub(crate) struct AttributeEditWindow;

pub(crate) static WINDOW: AttributeEditWindow = AttributeEditWindow;

impl DialogWindow for AttributeEditWindow {
    fn id(&self) -> &'static str {
        "attribute_edit"
    }

    fn title(&self, app: &App) -> String {
        match &app.cad.attribute_edit {
            Some(w) => w.title.clone(),
            None => TITLE.to_owned(),
        }
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.attribute_edit_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        if let Some(event) = event.take::<Event>() {
            app.attribute_edit_event(event);
        }
        Task::none()
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.attribute_edit_control(control)
    }

    fn closed(&self, app: &mut App) {
        app.cad.attribute_edit = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A drawing with a door of two attributes and a constant one, and one insert of it, selected.
    fn door(app: &mut App) -> Slot {
        let doc = &mut app.document.as_mut().expect("a drawing").model;
        let layer = doc
            .layers()
            .leaves()
            .into_iter()
            .find(|l| !l.locked && l.visible)
            .expect("an open layer")
            .id
            .clone();
        let id = "0192f5a0-7c3e-7d4a-9b1e-4c2f8a6d7a01";
        let block = serde_json::from_value(json!({
            "id": id, "name": "Kapı", "base": {"x": 0, "y": 0},
            "entities": [{"kind": "line", "id": 1, "layerId": "", "attrs": {}, "a": {"x": 0, "y": 0}, "b": {"x": 0.9, "y": 0}}],
            "attributes": [
                {"tag": "NUMARA", "prompt": "Kapı numarası", "value": "K-0", "p": {"x": 0.1, "y": 0.5}, "height": 0.2, "rotation": 0},
                {"tag": "KAT", "value": "1", "p": {"x": 0.1, "y": 0.2}, "height": 0.2, "rotation": 0},
                {"tag": "ÜRETİCİ", "value": "Sabit", "constant": true, "p": {"x": 0.1, "y": -0.2}, "height": 0.2, "rotation": 0}
            ]
        }))
        .expect("a block");
        doc.add_block(block).expect("added");
        let insert = serde_json::from_value(json!({
            "kind": "insert", "id": 0, "layerId": layer, "attrs": {"NUMARA": "K-7"}, "block": id,
            "p": {"x": 487030.0, "y": 4420010.0}, "scale": 1, "rotation": 0
        }))
        .expect("an insert");
        let slot = doc.add(insert).expect("added");
        app.selection.set([slot]);
        slot
    }

    fn insert(app: &App, slot: Slot) -> InsertEntity {
        match app.document.as_ref().expect("open").model.get(slot) {
            Some(Entity::Insert(i)) => i.clone(),
            other => panic!("an insert, not {other:?}"),
        }
    }

    #[test]
    fn the_three_tabs_write_the_insert_s_attribute_in_one_step() {
        let mut app = crate::files_testing::app_with_drawing();
        let slot = door(&mut app);
        let was = insert(&app, slot);
        app.open_selected_attribute_edit();
        let w = app.cad.attribute_edit.as_ref().expect("the window");
        assert_eq!(w.rows.len(), 2, "the constant one is not the insert's");
        assert_eq!(
            (w.rows[0].value.as_str(), w.rows[1].value.as_str()),
            ("K-7", "1")
        );
        for e in [
            Event::Value("K-8".into()),
            Event::Tab(Tab::Text),
            Event::Height("0,35".into()),
            Event::Angle("30".into()),
            Event::Align(Some(TextAlign::MiddleCenter)),
            Event::Tab(Tab::Look),
            Event::Color("#FF0000".into()),
            Event::Weight(Some(0.5)),
        ] {
            let _ = app.update(msg(e));
        }
        let _ = app.update(msg(Event::Save));
        assert!(app.cad.attribute_edit.is_none(), "it closed");
        let now = insert(&app, slot);
        assert_eq!(
            now.base.attrs.get("NUMARA").map(String::as_str),
            Some("K-8")
        );
        assert!(
            !now.base.attrs.contains_key("KAT"),
            "an untouched one stays the definition's"
        );
        let look = now.attribute_looks.get("NUMARA").expect("its own look");
        let own = look.text.as_ref().expect("its own text options");
        assert_eq!((own.height, own.rotation), (0.35, 30.0));
        assert_eq!(own.align, Some(TextAlign::MiddleCenter));
        assert_eq!(own.width_factor, None);
        assert_eq!(look.color.as_deref(), Some("#FF0000"));
        assert_eq!(look.line_weight, Some(0.5));
        let doc = &mut app.document.as_mut().expect("open").model;
        assert_eq!(doc.undo().as_deref(), Some("Öznitelik düzenle"));
        assert_eq!(insert(&app, slot), was);
    }

    #[test]
    fn a_field_that_does_not_read_keeps_the_window_and_reset_goes_back_to_the_definition() {
        let mut app = crate::files_testing::app_with_drawing();
        let slot = door(&mut app);
        let was = insert(&app, slot);
        app.open_selected_attribute_edit();
        let _ = app.update(msg(Event::Tab(Tab::Text)));
        let _ = app.update(msg(Event::Height("yüksek".into())));
        let _ = app.update(msg(Event::Save));
        let w = app.cad.attribute_edit.as_ref().expect("still open");
        assert!(
            w.refused
                .as_deref()
                .is_some_and(|r| r.contains("yükseklik"))
        );
        let _ = app.update(msg(Event::Reset));
        let _ = app.update(msg(Event::Save));
        assert!(app.cad.attribute_edit.is_none());
        assert_eq!(insert(&app, slot), was, "nothing of its own is left");
    }

    #[test]
    fn a_double_click_opens_it_and_a_locked_layer_is_said() {
        let mut app = crate::files_testing::app_with_drawing();
        let slot = door(&mut app);
        let layer = insert(&app, slot).base.layer_id;
        app.spatial
            .sync(&app.document.as_ref().expect("open").model);
        let on = kentos_interaction::Vec2::new(487030.45, 4420010.0);
        let _ = app.maybe_edit(on);
        let _ = app.maybe_edit(on);
        assert!(app.cad.attribute_edit.is_some());
        let _ = app.update(msg(Event::Close));
        let doc = &mut app.document.as_mut().expect("open").model;
        doc.toggle_layer_locked(&layer);
        assert!(app.open_attribute_edit(slot));
        assert!(app.cad.attribute_edit.is_none());
        assert_eq!(
            crate::files_testing::last_said(&app),
            "Kilitli katmandaki bloğun öznitelikleri düzenlenemez."
        );
    }

    #[test]
    fn a_block_is_placed_without_its_question_when_the_prompt_is_off() {
        let mut app = crate::files_testing::app_with_drawing();
        let slot = door(&mut app);
        let block = insert(&app, slot).block;
        assert_eq!(app.checked("draft.attributePrompt"), Some(true));
        app.open_attribute_values(block);
        assert!(app.cad.attribute_values.is_some());
        app.attribute_values_closed();
        let _ = app.run("draft.attributePrompt");
        assert_eq!(app.checked("draft.attributePrompt"), Some(false));
        app.open_attribute_values(block);
        assert!(app.cad.attribute_values.is_none(), "it does not ask");
    }

    /// The window's pictures (`.run/gui-evidence/oznitelik-duzenle/`): its three tabs, light and dark.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/oznitelik-duzenle");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
            let mut app = crate::files_testing::app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            door(&mut app);
            app.open_selected_attribute_edit();
            for (k, tab) in TABS.into_iter().enumerate() {
                let _ = app.update(msg(Event::Tab(tab)));
                if tab == Tab::Look {
                    let _ = app.update(msg(Event::Color("#c0392b".into())));
                }
                let mut snapshot =
                    kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                        .expect("a renderer");
                let mut update = |app: &mut App, m: Message| {
                    let _ = app.update(m);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("{}-{name}.png", k + 1));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes");
                println!("{}", file.display());
            }
        }
    }
}
