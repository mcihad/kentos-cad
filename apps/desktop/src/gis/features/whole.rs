//! Öznitelik tablosu's Kaynağın tümü for a bound layer (docs/adr/0591 §4; plan/gis.md CBS-20): the table shows the
//! layer's source itself, every row of it, read a page at a time by `cad.sources.query` (`scope: source`) on a
//! thread of its own with Durdur; the drawing does not wait for it.
//!
//! - A header press orders the rows: a number, date or true/false column by the source, a text one here (at most
//!   200 000 records); Sıra goes back to the source's key order. The İfade süzgeci is the question's filter: its
//!   part the source can check goes to it.
//! - Under the rows Sonraki sayfa reads the next page from where the last one ended (the answer's `next`), of the
//!   same file (`expectedStamp`): a page neither repeats nor skips a row. A file changed meanwhile is said, and the
//!   first page read again.
//! - The rows are the source's, read only here: a row the working copy holds selects its object when pressed; one it
//!   does not hold is muted. Edits are made in Çalışma kopyası.
//! - The line over the rows says how many were read of how many, who ordered them and where the filter was checked.
//! - A page the source does not give (a file moved or deleted, a table gone, a connection dropped, docs/adr/0740) leaves
//!   the pages read in the table and says which page and why, with the one way out `source_trouble` says: Yeniden dene
//!   asks it again from the same cursor, Yeniden bağla… links the layer to the file's new place and then asks it again.
//!   A page stopped with Durdur is asked again with Sürdür.

use crate::gis;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use iced::Task;
use iced::futures::channel::oneshot;
use iced::widget::text::Wrapping;
use iced::widget::{button, row};
use iced::{Center, Element, Length};
use kentos_commands::{
    QueryOrder, QueryScope, SourceLink, SourcesQueried, SourcesQuery, trim_white,
};
use kentos_domain::Uuid;
use kentos_ui::icon::{Icon, icon};
use kentos_ui::widget::segmented::Segmented;
use kentos_ui::widget::table::{Column as TableColumn, Row as TableLine, SortOrder, Table};
use kentos_ui::widget::{Tip, tip};
use kentos_ui::{label, style};

use super::{Event, texts};
use crate::app::{App, Message};
use crate::source_trouble::{self, Refused};
use kentos_native_application::sources::trouble::Trouble;

/// The words.
pub mod words {
    pub const WHOLE: &str = "Kaynağın tümü";
    pub const WHOLE_HINT: &str = "Tablo bağlı kaynağın bütün kayıtlarını kaynaktan sayfa sayfa okur; sıralama ve \
         süzgeç kaynağa gider. Kayıtlar burada salt okunur; düzenleme Çalışma kopyası'nda yapılır.";
    pub const LOADED: &str = "Çalışma kopyası";
    pub const MORE: &str = "Sonraki sayfa";
    pub const READING: &str = "Kaynak okunuyor…";
    pub const STOP: &str = "Durdur";
    pub const STOPPED: &str = "Kaynağın okunması durduruldu.";
    pub const NO_ROWS: &str = "Kaynakta soruya uyan kayıt yok.";
    /// docs/adr/0740 §2: a page stopped; Sürdür asks it again.
    pub const STOPPED_HERE: &str = "Okuma durduruldu; okunan sayfalar tabloda.";
    /// docs/adr/0740 §2: a page the source did not give.
    pub fn missed(page: usize, why: &str) -> String {
        format!("Sayfa {page} okunamadı: {why}")
    }
    pub const CHANGED: &str =
        "Kaynak ilk sayfa okunduğundan beri değişti; ilk sayfa yeniden okundu.";
    pub const BY_KEY: &str = "anahtar sırasıyla";
    pub const BY_SOURCE: &str = "kaynakta sıralandı";
    pub const BY_HERE: &str = "burada sıralandı (en çok 200 000 kayıt)";
    pub const FILTER_SENT: &str = "süzgeç kaynakta";
    pub const FILTER_BOTH: &str = "süzgeç kaynakta ve burada";
    pub const FILTER_HERE: &str = "süzgeç burada";
    /// docs/adr/0595 §4: the slider's time asked of the source and checked here.
    pub const TIME_BOTH: &str = "Zaman sürgüsünün anı kaynakta ve burada";
    pub fn read(shown: usize, total: Option<u64>) -> String {
        match total {
            Some(t) => format!("{shown} / {t} kayıt okundu"),
            None => format!("{shown} kayıt okundu"),
        }
    }
}

/// What the table shows of a bound layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Scope {
    Copy,
    Whole,
}

impl std::fmt::Display for Scope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Scope::Copy => words::LOADED,
            Scope::Whole => words::WHOLE,
        })
    }
}

/// How many rows a page asks for.
pub(crate) const PAGE: u32 = 500;

/// Kaynağın tümü's state in the tab.
#[derive(Default)]
pub(crate) struct WholePane {
    /// The bound layer shown whole (none: the working copy).
    pub layer: Option<String>,
    /// The ordered column and which way (none: the source's key order).
    pub sort: Option<String>,
    pub descending: bool,
    /// The question's number: an answer to an older one is dropped.
    ticket: u64,
    pub running: Option<Arc<AtomicBool>>,
    /// The question last asked: its number, whether it goes after the rows read, and the input.
    pub asked: Option<(u64, bool, SourcesQuery)>,
    /// The pages read so far, joined, and the last page's answer (its next, plan, total and stamp).
    pub rows: Vec<kentos_commands::QueriedRow>,
    pub last: Option<SourcesQueried>,
    /// The first page's total and stamp.
    total: Option<u64>,
    stamp: Option<String>,
    /// The page the source did not give: its number and the refusal (docs/adr/0740 §2); the pages read stay.
    pub missed: Option<(usize, Refused)>,
    /// How many pages of the question were read.
    pub pages: usize,
    /// A page was being read when Durdur was pressed: Sürdür asks it again.
    pub stopped: bool,
}

/// Messages of Kaynağın tümü.
#[derive(Debug, Clone, PartialEq)]
pub enum WholeEvent {
    /// Kaynağın tümü or Çalışma kopyası.
    Toggle(bool),
    /// A header pressed, by the shown columns (0: Sıra).
    Sort(usize),
    /// A column's edge dragged, by the shown columns, and its new width.
    Width(usize, f32),
    More,
    Stop,
    /// The question last asked again, as it was: a page the source did not give or one stopped (docs/adr/0740 §2).
    Retry,
    /// A row pressed.
    Press(usize),
    /// A page's answer: the question's number, whether it goes after the rows read, and the answer (the command's
    /// refusal when refused).
    Answered(u64, bool, Box<Result<SourcesQueried, Refused>>),
}

fn msg(e: WholeEvent) -> Message {
    Message::Gis(gis::Event::Features(Event::Whole(e)))
}

impl App {
    /// The bound layer the table shows whole, while it is the layer shown and bound.
    pub(crate) fn whole_link(&self, layer: Option<&str>) -> Option<SourceLink> {
        let layer = layer?;
        if self.gis.features.whole.layer.as_deref() != Some(layer) {
            return None;
        }
        self.document
            .as_ref()?
            .model
            .settings()
            .sources
            .iter()
            .find(|s| s.layer == layer)
            .cloned()
    }

    /// The columns shown: the layer's fields (a bound layer has its table's columns), the reader's hidden left out;
    /// a layer without fields shows the keys the rows have, in the order first met.
    pub(crate) fn whole_columns(&self, layer: &str) -> Vec<String> {
        let hidden = self.gis.features.hidden.get(layer);
        let fields: Vec<String> = self
            .document
            .as_ref()
            .and_then(|d| d.model.layers().get(layer))
            .map(|n| n.fields.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default();
        let mut out: Vec<String> = if fields.is_empty() {
            let mut seen = Vec::new();
            for r in &self.gis.features.whole.rows {
                for k in r.attrs.keys() {
                    if !seen.contains(k) {
                        seen.push(k.clone());
                    }
                }
            }
            seen
        } else {
            fields
        };
        out.retain(|c| hidden.is_none_or(|h| !h.contains(c)));
        out
    }

    /// Asks a page: the first (`more` false) or the one after the rows read.
    pub(crate) fn whole_ask(&mut self, more: bool) -> Task<Message> {
        let Some(layer) = self.gis.features.whole.layer.clone() else {
            return Task::none();
        };
        let Some(link) = self.whole_link(Some(&layer)) else {
            return Task::none();
        };
        let time = self.source_time(&layer);
        let p = &mut self.gis.features.whole;
        let cursor = if more {
            match p.last.as_ref().and_then(|l| l.next.clone()) {
                Some(next) => Some(next),
                None => return Task::none(),
            }
        } else {
            p.rows.clear();
            p.last = None;
            p.total = None;
            p.stamp = None;
            p.pages = 0;
            None
        };
        let filter = trim_white(&self.gis.features.filter).to_owned();
        let input = SourcesQuery {
            layer: Some(link.layer.clone()),
            scope: Some(QueryScope::Source),
            filter: (!filter.is_empty()).then_some(filter),
            limit: Some(PAGE),
            count: Some(!more),
            order: p.sort.clone().map(|field| QueryOrder {
                field,
                descending: p.descending,
            }),
            cursor,
            expected_stamp: if more { p.stamp.clone() } else { None },
            ..SourcesQuery::default()
        };
        // A temporal layer's rows at the slider's time (docs/adr/0595 §4).
        let input = SourcesQuery { time, ..input };
        self.whole_send(more, input)
    }

    /// Asks the question last asked again, as it was (docs/adr/0740 §2): a page the source did not give, or one
    /// stopped, from the same cursor and of the same file; the pages read stay.
    pub(crate) fn whole_retry(&mut self) -> Task<Message> {
        match self.gis.features.whole.asked.clone() {
            Some((_, more, input)) => self.whole_send(more, input),
            None => self.whole_ask(false),
        }
    }

    /// Sends a page's question to the source on a thread of its own.
    fn whole_send(&mut self, more: bool, input: SourcesQuery) -> Task<Message> {
        let Some(layer) = self.gis.features.whole.layer.clone() else {
            return Task::none();
        };
        let (Some(link), Some(doc)) = (self.whole_link(Some(&layer)), self.document.as_ref())
        else {
            return Task::none();
        };
        let settings = doc.model.settings().clone();
        let revision = doc.model.revision().to_string();
        let p = &mut self.gis.features.whole;
        if let Some(stop) = p.running.take() {
            stop.store(true, Ordering::Relaxed);
        }
        p.missed = None;
        p.stopped = false;
        p.ticket += 1;
        let ticket = p.ticket;
        let stop = Arc::new(AtomicBool::new(false));
        p.running = Some(stop.clone());
        p.asked = Some((ticket, more, input.clone()));
        let (done, wait) = oneshot::channel();
        std::thread::spawn(move || {
            let answer = kentos_native_application::sources_query::ask_source(
                &settings,
                link.kind,
                &link.path,
                &link.table,
                &link.layer,
                &input,
                revision,
                &|| stop.load(Ordering::Relaxed),
            );
            let _ = done.send(Refused::of(answer, words::STOPPED));
        });
        Task::perform(wait, move |answer| {
            msg(WholeEvent::Answered(
                ticket,
                more,
                Box::new(answer.unwrap_or_else(|_| {
                    Err(Refused {
                        code: "cancelled".into(),
                        why: words::STOPPED.into(),
                    })
                })),
            ))
        })
    }

    /// The filter changed while the table shows the source: the first page is asked again.
    pub(crate) fn whole_filtered(&mut self) -> Task<Message> {
        if self.gis.features.whole.layer.is_some() {
            return self.whole_ask(false);
        }
        Task::none()
    }

    pub(crate) fn whole_event(&mut self, e: WholeEvent) -> Task<Message> {
        match e {
            WholeEvent::Toggle(on) => {
                self.whole_stop();
                let p = &mut self.gis.features.whole;
                p.rows.clear();
                p.last = None;
                p.missed = None;
                p.stopped = false;
                p.pages = 0;
                if !on {
                    p.layer = None;
                    return Task::none();
                }
                let Some(doc) = &self.document else {
                    return Task::none();
                };
                let layer = self.feature_layer(doc);
                self.gis.features.whole.layer = layer;
                self.gis.features.whole.sort = None;
                self.gis.features.whole.descending = false;
                return self.whole_ask(false);
            }
            WholeEvent::Width(j, width) => {
                let Some(layer) = self.gis.features.whole.layer.clone() else {
                    return Task::none();
                };
                if let Some(c) = self.whole_columns(&layer).get(j) {
                    self.gis.features.widths.insert((layer, c.clone()), width);
                }
            }
            WholeEvent::Sort(column) => {
                let Some(layer) = self.gis.features.whole.layer.clone() else {
                    return Task::none();
                };
                let columns = self.whole_columns(&layer);
                let p = &mut self.gis.features.whole;
                if column == 0 {
                    (p.sort, p.descending) = (None, false);
                } else if let Some(c) = columns.get(column - 1) {
                    (p.sort, p.descending) = super::next_sort(&p.sort, p.descending, c);
                }
                return self.whole_ask(false);
            }
            WholeEvent::More => return self.whole_ask(true),
            WholeEvent::Retry => return self.whole_retry(),
            WholeEvent::Stop => {
                let reading = self.gis.features.whole.running.is_some();
                self.whole_stop();
                self.gis.features.whole.stopped = reading;
                self.say(kentos_interaction::Level::Info, words::STOPPED);
            }
            WholeEvent::Press(i) => {
                let (Some(doc), Some(r)) = (&self.document, self.gis.features.whole.rows.get(i))
                else {
                    return Task::none();
                };
                if let Some(slot) = r
                    .uid
                    .parse::<Uuid>()
                    .ok()
                    .and_then(|u| doc.model.slot_of(u))
                {
                    self.selection.set(vec![slot]);
                }
            }
            WholeEvent::Answered(ticket, more, answer) => {
                if ticket != self.gis.features.whole.ticket {
                    return Task::none();
                }
                self.gis.features.whole.running = None;
                match *answer {
                    Ok(page) => {
                        let p = &mut self.gis.features.whole;
                        if !more {
                            p.total = page.total;
                            p.stamp = page.stamp.clone();
                            p.pages = 0;
                        }
                        p.pages += 1;
                        p.rows.extend(page.rows.iter().cloned());
                        p.last = Some(page);
                    }
                    // The file changed between pages: its first page again, said.
                    Err(r) if more && r.way() == Some(Trouble::Changed) => {
                        self.say(kentos_interaction::Level::Warn, words::CHANGED);
                        return self.whole_ask(false);
                    }
                    Err(r) if r.code == "cancelled" => {}
                    // The pages read stay; the page and why are said, with what helps (docs/adr/0740 §2).
                    Err(r) => {
                        let page = self.gis.features.whole.pages + 1;
                        self.say(kentos_interaction::Level::Warn, words::missed(page, &r.why));
                        self.gis.features.whole.missed = Some((page, r));
                    }
                }
            }
        }
        Task::none()
    }

    fn whole_stop(&mut self) {
        if let Some(stop) = self.gis.features.whole.running.take() {
            stop.store(true, Ordering::Relaxed);
        }
    }

    /// Çalışma kopyası | Kaynağın tümü on the source line.
    pub(crate) fn whole_switch<'a>(&self, layer: &str) -> Element<'a, Message> {
        let on = self.gis.features.whole.layer.as_deref() == Some(layer);
        tip(
            Segmented::new(
                [Scope::Copy, Scope::Whole],
                if on { Scope::Whole } else { Scope::Copy },
                |s| msg(WholeEvent::Toggle(s == Scope::Whole)),
            )
            .compact(),
            Tip::new(words::WHOLE).body(words::WHOLE_HINT),
            iced::widget::tooltip::Position::Top,
        )
    }

    /// The line over the rows: how many were read, who ordered them, where the filter was checked.
    fn whole_report(&self) -> String {
        let p = &self.gis.features.whole;
        let mut out = vec![words::read(p.rows.len(), p.total)];
        if let Some(plan) = p.last.as_ref().map(|l| &l.plan) {
            out.push(
                match plan.order.as_str() {
                    "column" => words::BY_SOURCE,
                    "here" => words::BY_HERE,
                    _ => words::BY_KEY,
                }
                .to_owned(),
            );
            if plan.local.iter().any(|l| l == "time") {
                out.push(words::TIME_BOTH.into());
            }
            let filtered = plan.local.iter().any(|l| l == "filter");
            // A time alone sends its own condition, no filter's.
            let timed_only = !filtered && plan.local.iter().any(|l| l == "time");
            match (&plan.pushed, filtered && !plan.exact) {
                _ if timed_only => {}
                (Some(_), false) => out.push(words::FILTER_SENT.into()),
                (Some(_), true) => out.push(words::FILTER_BOTH.into()),
                (None, _) if filtered => out.push(words::FILTER_HERE.into()),
                _ => {}
            }
        }
        out.join(" · ")
    }

    /// The table on the source: the report, the rows and Sonraki sayfa.
    pub(crate) fn whole_table<'a>(&'a self, layer: &str) -> Element<'a, Message> {
        let p = &self.gis.features.whole;
        let columns_shown = self.whole_columns(layer);
        let mut columns = vec![
            TableColumn::new("Sıra")
                .width(Length::Fixed(56.0))
                .align_right()
                .sortable(None, msg(WholeEvent::Sort(0))),
        ];
        for (j, c) in columns_shown.iter().enumerate() {
            let order = (p.sort.as_deref() == Some(c.as_str())).then_some(if p.descending {
                SortOrder::Descending
            } else {
                SortOrder::Ascending
            });
            let width = self
                .gis
                .features
                .widths
                .get(&(layer.to_owned(), c.clone()))
                .copied()
                .unwrap_or(140.0);
            columns.push(
                TableColumn::new(c.clone())
                    .width(Length::Fixed(width))
                    .sortable(order, msg(WholeEvent::Sort(j + 1)))
                    .resizable(move |width| msg(WholeEvent::Width(j, width))),
            );
        }
        let min_width = self.viewport.bounds.width;
        let held: Vec<bool> = {
            let doc = self.document.as_ref();
            p.rows
                .iter()
                .map(|r| {
                    doc.zip(r.uid.parse::<Uuid>().ok())
                        .is_some_and(|(d, u)| d.model.slot_of(u).is_some())
                })
                .collect()
        };
        let rows = &p.rows;
        let shown = columns_shown.clone();
        let table = Table::new(columns)
            .height(iced::Fill)
            .horizontal()
            .grid()
            .min_width(min_width)
            .virtualized(rows.len(), move |i| {
                let r = &rows[i];
                let mut cells: Vec<Element<'_, Message>> =
                    vec![label::muted((i + 1).to_string()).into()];
                for c in &shown {
                    let value = r
                        .attrs
                        .get(c)
                        .cloned()
                        .unwrap_or_else(|| texts::EMPTY.to_owned());
                    cells.push(if held[i] {
                        kentos_ui::widget::table::text(value).into()
                    } else {
                        kentos_ui::widget::table::text(value)
                            .style(style::text::muted)
                            .into()
                    });
                }
                TableLine::new(cells).on_press(msg(WholeEvent::Press(i)))
            })
            .empty(if p.running.is_some() {
                words::READING.to_owned()
            } else if let Some((page, r)) = &p.missed {
                words::missed(*page, &r.why)
            } else if p.stopped {
                words::STOPPED.to_owned()
            } else {
                words::NO_ROWS.to_owned()
            });
        table.into()
    }
}

impl App {
    /// The foot under the source's rows: how many were read of how many, who ordered them, where the filter was
    /// checked; Sonraki sayfa, or Durdur while a page is read; a page not read says why with its way out, a stopped
    /// one Sürdür (docs/adr/0740 §2).
    pub(crate) fn whole_foot<'a>(&self) -> Element<'a, Message> {
        let p = &self.gis.features.whole;
        let mut words = row![label::caption(self.whole_report()).style(style::text::muted)]
            .spacing(8)
            .align_y(Center);
        // With no row read the table's own line says it; the foot keeps the count and the way out.
        if let Some((page, r)) = p.missed.as_ref().filter(|_| !p.rows.is_empty()) {
            words = words.push(
                label::caption(words::missed(*page, &r.why))
                    .style(style::text::warning)
                    .wrapping(Wrapping::WordOrGlyph)
                    .width(Length::Fill),
            );
        } else if p.stopped && !p.rows.is_empty() {
            words = words.push(label::caption(words::STOPPED_HERE).style(style::text::muted));
        }
        let end: Option<Element<'a, Message>> = if p.running.is_some() {
            Some(
                row![
                    label::caption(words::READING).style(style::text::muted),
                    button(label::caption(words::STOP))
                        .on_press(msg(WholeEvent::Stop))
                        .padding([2, 8])
                        .style(style::button::ghost),
                ]
                .spacing(6)
                .align_y(Center)
                .into(),
            )
        } else if let Some((_, r)) = &p.missed {
            let link = self.whole_link(p.layer.as_deref());
            source_trouble::way_out(r, link.as_ref(), msg(WholeEvent::Retry))
        } else if p.stopped {
            Some(
                button(label::caption(source_trouble::GO_ON))
                    .on_press(msg(WholeEvent::Retry))
                    .padding([2, 8])
                    .style(style::button::ghost)
                    .into(),
            )
        } else if p.last.as_ref().is_some_and(|l| l.next.is_some()) {
            Some(
                button(
                    row![
                        label::caption(words::MORE),
                        icon(Icon::ChevronRight).size(12.0)
                    ]
                    .spacing(4)
                    .align_y(Center),
                )
                .on_press(msg(WholeEvent::More))
                .padding([2, 8])
                .style(style::button::ghost)
                .into(),
            )
        } else {
            None
        };
        super::view::foot_line(words.into(), end)
    }
}
