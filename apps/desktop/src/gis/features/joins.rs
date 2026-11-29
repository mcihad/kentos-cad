//! Öznitelik tablosu's join views (docs/adr/0527): Katman ▾ lists the project's views after the layers; one
//! chosen shows its rows as `cad.joins.query` reads them from the drawing now (`joins_query::read`, worked out
//! again only when the drawing changed), each a record of the layer beside one of its matches.
//!
//! - The bar: Katman ▾, the report (rows, matched and unmatched records, records without a key, the joined
//!   layer's records met, the cardinality), Birleşik görünümler… (the window).
//! - A double click on a cell edits it; Enter writes it to the record the cell belongs to (`cad.entities.set`
//!   on the row's left or right record), Esc gives up. A key's cell, a locked layer's and a row without its
//!   record cannot be written: the cell is muted and says why on hover.
//! - Under the rows the sums of the numeric columns, each record once however many rows it is in.
//! - A view whose layer or key is gone shows why instead of rows.
//! - Dışa aktar ▾ (docs/adr/0632 §3): the view's rows as XLSX, ODS or CSV, each column with its heading, the summing
//!   columns numbers. A source's table is named by the table.

use crate::gis;
use std::cell::RefCell;
use std::rc::Rc;

use iced::widget::text::Wrapping;
use iced::widget::{button, column, container, mouse_area, row, space};
use iced::{Center, Element, Fill, Length, Task};
use kentos_commands::{EntitiesSetProperties, JoinSide, JoinView, PropertiesOperation, trim_white};
use kentos_domain::{Slot, Uuid};
use kentos_native_application::joins_query::{JoinRead, SourceRows, read_with};
use kentos_ui::icon::icon;
use kentos_ui::widget::table::{Column as TableColumn, Row as TableLine, Table};
use kentos_ui::widget::{Tip, tip};
use kentos_ui::{label, style};

use super::{Event, texts};
use crate::app::{App, Message};
use crate::document::Document;
use crate::icons::from_web;
use crate::points::{cell, focus_field};

/// The words of the view.
pub mod words {
    pub const VIEWS: &str = "Birleşik görünümler…";
    pub const VIEWS_HINT: &str = "Projenin birleşik görünümleri: bir katmanın kayıtları başka bir katmanın kayıtlarıyla anahtarlarıyla eşlenir; bir ilişkiden de kurulur.";
    pub const NO_ROWS: &str = "Görünümde satır yok.";
    pub const NO_RECORD: &str = "Bu satırda birleşen kayıt yok; yazılacak kayıt yok.";
    pub const TOTALS: &str = "Toplam (her kayıt bir kez)";
    /// A view's mark in Katman ▾.
    pub const MARK: &str = "⋈";
    pub const EXPORT_HINT: &str = "Görünümün bütün satırları XLSX, ODS ya da CSV dosyasına: her sütun başlığıyla, toplama sütunları sayı olarak.";
}

/// The view read, by the drawing (session, changes), the tab's version and the view.
type Key = (u64, u64, u64, String);

/// The join view's state in the tab.
#[derive(Default)]
pub struct JoinPane {
    /// The view shown instead of a layer.
    pub view: Option<String>,
    /// The cell edited (the row's id, the column) and its text.
    editing: Option<(String, usize)>,
    text: String,
    cache: RefCell<Option<(Key, Rc<JoinRead>)>>,
}

fn msg(e: Event) -> Message {
    Message::Gis(gis::Event::Features(e))
}

/// A persistent id as text read back.
fn uid_of(text: &str) -> Option<Uuid> {
    text.parse().ok()
}

impl JoinPane {
    /// The cell being edited, if one is.
    #[cfg(test)]
    pub(crate) fn editing_cell(&self) -> Option<&(String, usize)> {
        self.editing.as_ref()
    }
}

impl App {
    /// The view chosen, while the project has it.
    pub(crate) fn join_view(&self, doc: &Document) -> Option<JoinView> {
        let id = self.gis.features.join.view.as_deref()?;
        doc.model
            .settings()
            .join_views
            .iter()
            .find(|v| v.id == id)
            .cloned()
    }

    /// The chosen view read from the drawing as it is.
    pub(crate) fn join_read(&self, doc: &Document, v: &JoinView) -> Rc<JoinRead> {
        let key = (
            doc.session,
            doc.model.generation(),
            self.gis.features.version,
            v.id.clone(),
        );
        if let Some((known, read)) = self.gis.features.join.cache.borrow().as_ref()
            && *known == key
        {
            return read.clone();
        }
        // A data layer's rows from those read off the interface's thread (data_rows.rs, docs/adr/9134): the view
        // waits for them, read again when they come.
        let rows = |node: &kentos_commands::LayerNode| match self.data_rows_of(&node.id) {
            Some(crate::data_rows::Rows::Ready(read)) => SourceRows::Ready(read),
            Some(crate::data_rows::Rows::Failed(why)) => SourceRows::Failed(why),
            _ => SourceRows::Reading,
        };
        let r = Rc::new(read_with(&doc.model, v, &rows));
        *self.gis.features.join.cache.borrow_mut() = Some((key, r.clone()));
        r
    }

    /// Why a view read whole has no row: its layer has no record, or no record met one of the joined layer's.
    pub(super) fn join_empty(r: &JoinRead, v: &JoinView, doc: &Document, with: &str) -> String {
        let name = |id: &str| {
            doc.model
                .layers()
                .get(id)
                .map_or_else(|| id.to_owned(), |n| n.name.clone())
        };
        if r.report.records == 0 {
            return format!(
                "“{}” katmanında kayıt yok; görünümde satır yok.",
                name(&v.layer)
            );
        }
        if r.report.with_records == 0 {
            return format!(
                "“{with}” içinde kayıt yok; yalnız eşleşenler gösterildiği için satır yok."
            );
        }
        if r.report.matched == 0 {
            return format!(
                "Hiçbir kayıt eşleşmedi: “{}” anahtarları ile “{with}” anahtarlarında ortak değer yok; yalnız eşleşenler \
                 gösteriliyor.",
                name(&v.layer)
            );
        }
        words::NO_ROWS.to_owned()
    }

    /// The report as one line: the records that matched (and of them those that matched several), those that did not
    /// (and of them those without a key), and the joined records nothing met (docs/adr/9153).
    pub(crate) fn join_report(r: &JoinRead, with: &str) -> String {
        let p = &r.report;
        // A record met by more than one joined record is more than one row.
        let mut per_record: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        for row in r.rows.iter().filter(|row| row.right.is_some()) {
            *per_record.entry(row.left.as_str()).or_default() += 1;
        }
        let several = per_record.values().filter(|n| **n > 1).count();
        let mut out = format!(
            "{} satır · {} kayıt: {} eşleşen",
            p.rows, p.records, p.matched
        );
        if several > 0 {
            out.push_str(&format!(" ({several} birden çok kayıtla)"));
        }
        out.push_str(&format!(", {} eşleşmeyen", p.unmatched));
        if p.null_keys > 0 {
            out.push_str(&format!(" ({} anahtarsız)", p.null_keys));
        }
        out.push_str(&format!(
            " · {with}: {} kayıttan {}'i eşleşti",
            p.with_records, p.with_used
        ));
        let orphans = p.with_records.saturating_sub(p.with_used);
        if orphans > 0 {
            out.push_str(&format!(", {orphans} kayda hiçbir kayıt bağlanmadı"));
        }
        if !p.cardinality.is_empty() {
            out.push_str(&format!(" · {}", p.cardinality));
        }
        out
    }

    /// The Tablo tab on a join view: the bar, the rows and the sums.
    pub(crate) fn joins_tab<'a>(
        &'a self,
        doc: &'a Document,
        v: JoinView,
        bar: Element<'a, Message>,
    ) -> Element<'a, Message> {
        let r = self.join_read(doc, &v);
        let with = match &v.source {
            Some(src) => src.table.clone(),
            None => doc
                .model
                .layers()
                .get(&v.with)
                .map_or_else(|| v.with.clone(), |n| n.name.clone()),
        };
        let views = tip(
            button(
                row![
                    icon(from_web(Some("joinViews"))).size(14.0),
                    label::body(words::VIEWS)
                ]
                .spacing(6)
                .align_y(Center),
            )
            .style(style::button::secondary)
            .padding(kentos_ui::theme::metrics::action())
            .on_press(Message::Run("data.joinViews")),
            Tip::new(words::VIEWS).body(words::VIEWS_HINT),
            iced::widget::tooltip::Position::Top,
        );
        let export = super::view::bar_menu(
            from_web(Some("export")),
            None,
            texts::EXPORT.to_owned(),
            words::EXPORT_HINT,
            || {
                crate::table_write::items(kentos_ui::widget::Menu::new(), |f| {
                    msg(Event::JoinExport(f))
                })
            },
        );
        let sums: Vec<String> = r
            .totals
            .iter()
            .filter_map(|t| {
                let name = &r.columns.get(t.column as usize)?.name;
                let sum = t.sum.clone()?;
                // A column whose values are mostly not numbers is not summed for the eye.
                (t.skipped == 0).then(|| format!("{name} {sum}"))
            })
            .collect();
        let info: Element<'_, Message> = match &r.broken {
            None if r.waiting.is_some() => {
                label::muted(r.waiting.clone().unwrap_or_default()).into()
            }
            // A source's table that could not be read says why, with Yeniden dene when asking again may help
            // (docs/adr/0740 §2; a table not where the view says is set in Birleşik görünümler…).
            Some(why) => {
                let way = r.refused.clone().and_then(|code| {
                    crate::source_trouble::way_out(
                        &crate::source_trouble::Refused {
                            code,
                            why: why.clone(),
                        },
                        None,
                        msg(Event::JoinRetry),
                    )
                });
                row![
                    container(
                        label::body(why.clone())
                            .style(style::text::warning)
                            .wrapping(Wrapping::WordOrGlyph)
                    )
                    .width(Fill)
                ]
                .extend(way)
                .spacing(8)
                .align_y(Center)
                .into()
            }
            None if sums.is_empty() => label::muted(Self::join_report(&r, &with)).into(),
            None => tip(
                label::muted(format!(
                    "{} · {}: {}",
                    Self::join_report(&r, &with),
                    words::TOTALS,
                    sums.join(" · ")
                )),
                Tip::new(words::TOTALS).body(
                    "Bir kaydı birden çok satırda olan görünümde her kayıt toplama bir kez girer.",
                ),
                iced::widget::tooltip::Position::Top,
            ),
        };
        let head = container(
            column![
                row![bar, space::horizontal(), export, views]
                    .spacing(6)
                    .align_y(Center),
                info
            ]
            .spacing(6),
        )
        .padding([6, 10])
        .width(Fill);
        if r.broken.is_some() || r.waiting.is_some() {
            return column![head, kentos_ui::widget::horizontal_divider()]
                .width(Fill)
                .height(Fill)
                .into();
        }
        let mut columns = vec![
            TableColumn::new("Sıra")
                .width(Length::Fixed(56.0))
                .align_right(),
        ];
        for (j, c) in r.columns.iter().enumerate() {
            let width = self
                .gis
                .features
                .widths
                .get(&(format!("{}{}", super::JOIN_WIDTHS, v.id), c.name.clone()))
                .copied()
                .unwrap_or(140.0);
            columns.push(
                TableColumn::new(c.name.clone())
                    .width(Length::Fixed(width))
                    .resizable(move |width| msg(Event::JoinWidth(j, width))),
            );
        }
        let column_count = r.columns.len() + 1;
        let min_width = self.viewport.bounds.width;
        let read_rows = r.clone();
        let editing = self.gis.features.join.editing.clone();
        let text = self.gis.features.join.text.clone();
        let count = r.rows.len();
        let table = Table::new(columns)
            .horizontal()
            .grid()
            .min_width(min_width)
            .virtualized(count, move |i| {
                let line = &read_rows.rows[i];
                let mut cells: Vec<Element<'_, Message>> =
                    vec![label::muted((i + 1).to_string()).into()];
                for (j, c) in read_rows.columns.iter().enumerate() {
                    if editing
                        .as_ref()
                        .is_some_and(|(id, k)| *id == line.id && *k == j)
                    {
                        cells.push(cell::edit_box(
                            &text,
                            false,
                            kentos_ui::widget::table::cell_pads(j + 1, column_count),
                            |t| msg(Event::JoinInput(t)),
                            msg(Event::JoinEnter),
                            msg(Event::JoinCancel),
                            msg(Event::JoinCancel),
                        ));
                        continue;
                    }
                    let value = line.cells[j]
                        .clone()
                        .unwrap_or_else(|| texts::EMPTY.to_owned());
                    let reason = c.reason.clone().or_else(|| {
                        (c.side == JoinSide::Right && line.right.is_none())
                            .then(|| words::NO_RECORD.to_owned())
                    });
                    let face: Element<'_, Message> = match &reason {
                        Some(_) => kentos_ui::widget::table::text(value)
                            .style(kentos_ui::style::text::muted)
                            .into(),
                        None => kentos_ui::widget::table::text(value).into(),
                    };
                    // The whole cell takes the double click: an empty value too.
                    let face: Element<'_, Message> = iced::widget::container(face)
                        .width(iced::Fill)
                        .height(iced::Fill)
                        .align_y(iced::Center)
                        .into();
                    cells.push(match reason {
                        Some(why) => tip(
                            face,
                            Tip::new(c.name.clone()).body(why),
                            iced::widget::tooltip::Position::Top,
                        ),
                        None => mouse_area(face)
                            .on_double_click(msg(Event::JoinEdit(i, j)))
                            .into(),
                    });
                }
                TableLine::new(cells).on_press(msg(Event::JoinPress(i)))
            })
            .empty(Self::join_empty(&r, &v, doc, &with));
        column![head, kentos_ui::widget::horizontal_divider(), table]
            .width(Fill)
            .height(Fill)
            .into()
    }

    /// A join view's events.
    pub(crate) fn join_event(&mut self, e: Event) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let Some(v) = self.join_view(doc) else {
            return Task::none();
        };
        let r = self.join_read(doc, &v);
        match e {
            Event::JoinExport(format) => {
                if r.rows.is_empty() {
                    self.say(
                        kentos_interaction::Level::Info,
                        "Dışa aktarılacak satır yok.",
                    );
                    return Task::none();
                }
                let sheet = kentos_native_application::joins_query::sheet(&r, &v.name);
                return crate::table_write::save(vec![sheet], format, v.name.clone());
            }
            Event::JoinPress(i) => {
                let Some(line) = r.rows.get(i) else {
                    return Task::none();
                };
                let slots: Vec<Slot> = [Some(line.left.as_str()), line.right.as_deref()]
                    .into_iter()
                    .flatten()
                    .filter_map(uid_of)
                    .filter_map(|u| doc.model.slot_of(u))
                    .collect();
                self.selection.set(slots);
            }
            Event::JoinEdit(i, j) => {
                let (Some(line), Some(c)) = (r.rows.get(i), r.columns.get(j)) else {
                    return Task::none();
                };
                if !c.editable || (c.side == JoinSide::Right && line.right.is_none()) {
                    return Task::none();
                }
                self.gis.features.join.text = line.cells[j].clone().unwrap_or_default();
                self.gis.features.join.editing = Some((line.id.clone(), j));
                return focus_field();
            }
            Event::JoinInput(t) => self.gis.features.join.text = t,
            Event::JoinWidth(j, width) => {
                if let Some(c) = r.columns.get(j) {
                    self.gis.features.widths.insert(
                        (format!("{}{}", super::JOIN_WIDTHS, v.id), c.name.clone()),
                        width,
                    );
                }
            }
            Event::JoinCancel => self.gis.features.join.editing = None,
            Event::JoinEnter => {
                let Some((id, j)) = self.gis.features.join.editing.take() else {
                    return Task::none();
                };
                let text = std::mem::take(&mut self.gis.features.join.text);
                let (Some(line), Some(c)) = (r.rows.iter().find(|l| l.id == id), r.columns.get(j))
                else {
                    return Task::none();
                };
                // The record the cell belongs to: the row's left or right.
                let owner = match c.side {
                    JoinSide::Left => Some(line.left.clone()),
                    JoinSide::Right => line.right.clone(),
                    JoinSide::Aggregate => None,
                };
                let Some(owner) = owner else {
                    return Task::none();
                };
                let value = (!trim_white(&text).is_empty()).then(|| text.clone());
                let input = EntitiesSetProperties {
                    line_pattern: None,
                    line_type: None,
                    line_type_scale: None,
                    transparency: None,
                    wipeout: None,
                    uids: vec![owner],
                    layer_id: None,
                    color: None,
                    line_weight: None,
                    symbol: None,
                    attrs: Some([(c.field.clone(), value)].into_iter().collect()),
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
                if let Err(message) = super::write_attribute(&mut doc.model, input) {
                    self.warn(message);
                    self.gis.features.join.editing = Some((id, j));
                    self.gis.features.join.text = text;
                    return focus_field();
                }
                self.gis.features.changed();
            }
            _ => {}
        }
        Task::none()
    }
}
