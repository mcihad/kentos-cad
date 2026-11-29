//! Zaman ayarları (docs/adr/0210 §10; the web's `ui/time/TimeLayerDialog.ts`):
//! Katman (the active one, or the one the layer tree's menu named),
//! Başlangıç alanı, Bitiş alanı (Yok: the objects are moments), Kimlik alanı
//! (Yok), Birikimli; the fields offered are the layer's own and its objects'
//! attribute names. What the values give is said as they are chosen: how
//! many objects have a time, how many have none, values that do not read as
//! a date, the range, that the objects without a time always show and that the clock is UTC (docs/adr/9335). The
//! fields holding dates come first, each with how many and one of them as read; the window opens on the one holding
//! the most. Kaydet writes through `cad.layers.time` (one step
//! “Zaman ayarları”); Zamanı kaldır takes the setting away. Kayıt başlangıcı
//! and Kayıt bitişi (Yok) are the versions' system time (docs/adr/0537): when
//! each was recorded and superseded, what Bilinen gün asks.

use crate::gis;
use iced::widget::{Column, container, row, text};
use iced::{Element, Fill, Task};
use kentos_commands::{CommandResult, LayerTime, LayersTime};
use kentos_geometry_core::time::{self, Rule, Unit};
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, layers_time};
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::select::{Choice, Select};

use super::{Event as TimeEvent, msg as time_msg};
use crate::app::{App, Dialog, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("time.layer", |app, _id| app.open_time_layer(None))];

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Zaman ayarları";
const SAVE: &str = "Kaydet";
const REMOVE: &str = "Zamanı kaldır";
const CANCEL: &str = "Vazgeç";
const CUMULATIVE: &str = "Birikimli (başlangıçtan sonra hep görünür)";
const NONE_END: &str = "Yok (anlık)";
const NONE: &str = "Yok";

/// The window: the layer and the setting as chosen (an empty name: none), and the layer's fields as offered.
#[derive(Debug, Clone)]
pub struct Window {
    layer: String,
    start: String,
    end: String,
    key: String,
    cumulative: bool,
    recorded_start: String,
    recorded_end: String,
    fields: Vec<TimeField>,
}

/// A field as Zaman ayarları offers it (docs/adr/9335): how many of the objects' values read as moments, how many it
/// fills, and the first that reads, as read. The fields holding dates come first.
#[derive(Debug, Clone)]
struct TimeField {
    name: String,
    dates: usize,
    filled: usize,
    sample: Option<f64>,
}

impl TimeField {
    /// What its choice says under its name: its dates and one of them as read (UTC), or why it holds none.
    fn detail(&self) -> String {
        match self.sample {
            Some(t) => format!(
                "{} tarih · ör. {} UTC",
                self.dates,
                time::show(t, Unit::Minute)
            ),
            None if self.filled == 0 => "boş".to_owned(),
            None => format!("tarih değil ({} değer)", self.filled),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Layer(usize),
    Start(usize),
    End(usize),
    Key(usize),
    RecordedStart(usize),
    RecordedEnd(usize),
    Cumulative,
    Save,
    Remove,
    Cancel,
}

fn msg(event: Event) -> Message {
    time_msg(TimeEvent::Layer(event))
}

impl Window {
    /// The setting as chosen, or none without a start.
    fn chosen(&self) -> Option<LayerTime> {
        (!self.start.is_empty()).then(|| LayerTime {
            start: self.start.clone(),
            end: (!self.end.is_empty()).then(|| self.end.clone()),
            key: (!self.key.is_empty()).then(|| self.key.clone()),
            cumulative: self.cumulative,
            recorded_start: (!self.recorded_start.is_empty()).then(|| self.recorded_start.clone()),
            recorded_end: (!self.recorded_end.is_empty()).then(|| self.recorded_end.clone()),
        })
    }
}

impl App {
    /// The layers Zaman ayarları offers: those that hold objects, by path.
    fn time_layers(&self) -> Vec<String> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        doc.model
            .layers()
            .leaves()
            .into_iter()
            .filter(|l| l.service.is_none())
            .map(|l| l.id.clone())
            .collect()
    }

    /// A layer's attribute names: its fields first, then its objects' other keys, in the order met.
    pub(super) fn attribute_names(&self, layer: &str) -> Vec<String> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        let mut out: Vec<String> = doc
            .model
            .layers()
            .get(layer)
            .map(|n| n.fields.iter().map(|f| f.name.clone()).collect())
            .unwrap_or_default();
        for e in doc.model.by_layer(layer) {
            for k in e.base().attrs.keys() {
                if !out.contains(k) {
                    out.push(k.clone());
                }
            }
        }
        out
    }

    /// The layer's fields with what their values read as (docs/adr/9335): those holding dates first, the most first,
    /// the others in their order.
    fn time_fields(&self, layer: &str) -> Vec<TimeField> {
        let mut fields: Vec<TimeField> = self
            .attribute_names(layer)
            .into_iter()
            .map(|name| TimeField {
                name,
                dates: 0,
                filled: 0,
                sample: None,
            })
            .collect();
        if let Some(doc) = &self.document {
            for e in doc.model.by_layer(layer) {
                let attrs = &e.base().attrs;
                for f in &mut fields {
                    match attrs.get(&f.name).map(|v| time::read(v)) {
                        Some(time::Read::Moment(t)) => {
                            f.dates += 1;
                            f.filled += 1;
                            f.sample.get_or_insert(t);
                        }
                        Some(time::Read::Unreadable) => f.filled += 1,
                        Some(time::Read::Empty) | None => {}
                    }
                }
            }
        }
        // Stable: equal counts keep their order.
        fields.sort_by_key(|f| std::cmp::Reverse(f.dates));
        fields
    }

    /// The window's fields for `layer`: its own setting, else the field holding the most dates (a name that looks like
    /// a start's first among equals), else the first name that looks like a date's.
    fn time_layer_load(&self, layer: String) -> Window {
        let own = self
            .document
            .as_ref()
            .and_then(|d| d.model.layers().get(&layer))
            .and_then(|n| n.time.clone());
        let fields = self.time_fields(&layer);
        let looks = |n: &str| {
            let n = n.to_lowercase();
            [
                "tarih",
                "baslangic",
                "başlangıç",
                "start",
                "date",
                "zaman",
                "time",
            ]
            .iter()
            .any(|w| n.contains(w))
        };
        let most = fields.first().map_or(0, |f| f.dates);
        let guess = fields
            .iter()
            .filter(|f| f.dates == most)
            .find(|f| looks(&f.name))
            .or_else(|| fields.first().filter(|_| most > 0))
            .or_else(|| fields.iter().find(|f| looks(&f.name)))
            .or_else(|| fields.first())
            .map(|f| f.name.clone())
            .unwrap_or_default();
        match own {
            Some(t) => Window {
                layer,
                start: t.start,
                end: t.end.unwrap_or_default(),
                key: t.key.unwrap_or_default(),
                cumulative: t.cumulative,
                recorded_start: t.recorded_start.unwrap_or_default(),
                recorded_end: t.recorded_end.unwrap_or_default(),
                fields,
            },
            None => Window {
                start: guess,
                layer,
                end: String::new(),
                key: String::new(),
                cumulative: false,
                recorded_start: String::new(),
                recorded_end: String::new(),
                fields,
            },
        }
    }

    /// Zaman ayarları (`time.layer`): the window over `layer`, else the active layer.
    pub(crate) fn open_time_layer(&mut self, layer: Option<String>) {
        let layers = self.time_layers();
        if layers.is_empty() {
            self.warn("Çizimde nesne tutan katman yok.");
            return;
        }
        let active = self
            .document
            .as_ref()
            .map(|d| d.model.layers().active().to_owned())
            .unwrap_or_default();
        let want = layer.unwrap_or(active);
        let layer = if layers.contains(&want) {
            want
        } else {
            layers[0].clone()
        };
        self.gis.time.layer = Some(self.time_layer_load(layer));
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::TimeLayer));
    }

    pub(crate) fn time_layer_event(&mut self, event: Event) -> Task<Message> {
        let Some(w) = self.gis.time.layer.clone() else {
            return Task::none();
        };
        let names: Vec<String> = w.fields.iter().map(|f| f.name.clone()).collect();
        let named = |i: usize| names.get(i).cloned().unwrap_or_default();
        let mut next = w.clone();
        match event {
            Event::Layer(i) => {
                if let Some(id) = self.time_layers().get(i).cloned() {
                    next = self.time_layer_load(id);
                }
            }
            Event::Start(i) => next.start = named(i),
            // The first item of Bitiş and Kimlik is Yok.
            Event::End(i) => next.end = if i == 0 { String::new() } else { named(i - 1) },
            Event::Key(i) => next.key = if i == 0 { String::new() } else { named(i - 1) },
            Event::RecordedStart(i) => {
                next.recorded_start = if i == 0 { String::new() } else { named(i - 1) };
                if next.recorded_start.is_empty() {
                    next.recorded_end.clear();
                }
            }
            Event::RecordedEnd(i) => {
                next.recorded_end = if i == 0 { String::new() } else { named(i - 1) }
            }
            Event::Cumulative => next.cumulative = !next.cumulative,
            Event::Save => {
                if let Some(t) = w.chosen() {
                    self.write_time(&w.layer, Some(t));
                }
                return Task::none();
            }
            Event::Remove => {
                self.write_time(&w.layer, None);
                return Task::none();
            }
            Event::Cancel => {
                self.gis.time.layer = None;
                self.dialog = None;
                return Task::none();
            }
        }
        self.gis.time.layer = Some(next);
        Task::none()
    }

    /// Writes a layer's time setting through `cad.layers.time`, says what it did and closes the window.
    fn write_time(&mut self, layer: &str, time: Option<LayerTime>) {
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let model = &mut doc.model;
        let name = model
            .layers()
            .get(layer)
            .map_or_else(|| layer.to_owned(), |n| n.name.clone());
        let input = LayersTime {
            layer: layer.to_owned(),
            time: time.clone(),
            expected_revision: None,
        };
        match layers_time::execute(&mut ExecutionContext::new(model), input) {
            CommandResult::Completed { output, .. } => {
                let said = match (&time, output.changed) {
                    (_, false) => format!("“{name}” katmanının zaman ayarı zaten böyle."),
                    (Some(t), true) => format!(
                        "“{name}” katmanı zamansal: {}{}.",
                        t.start,
                        match (&t.end, t.cumulative) {
                            (Some(e), _) => format!(" – {e}"),
                            (None, true) => " (birikimli)".to_owned(),
                            (None, false) => " (anlık)".to_owned(),
                        }
                    ),
                    (None, true) => format!("“{name}” katmanının zamanı kaldırıldı."),
                };
                self.announce(
                    if output.changed {
                        Level::Success
                    } else {
                        Level::Info
                    },
                    said,
                );
                self.gis.time.layer = None;
                self.dialog = None;
                if let Some(doc) = &self.document {
                    self.spatial.sync(&doc.model);
                }
                self.time_refresh();
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.warn(error.message),
            _ => {}
        }
    }

    /// What the chosen setting gives, line by line, and whether Kaydet may write.
    fn time_layer_summary(&self, w: &Window) -> (bool, Vec<(Kind, String)>) {
        let Some(t) = w.chosen() else {
            let words = if w.fields.is_empty() {
                "Katmanın nesnelerinde öznitelik yok; önce tarihleri bir alana yazın."
            } else {
                "Nesnelerin başlangıç tarihini tutan alanı seçin."
            };
            return (false, vec![(Kind::Info, words.to_owned())]);
        };
        if let Some(problem) = t.problem() {
            return (false, vec![(Kind::Warn, format!("Ayar: {problem}."))]);
        }
        let Some(doc) = &self.document else {
            return (false, Vec::new());
        };
        let list: Vec<_> = doc.model.by_layer(&w.layer).collect();
        let (_, s) = time::layer_times(
            Rule {
                ranged: t.end.is_some(),
                cumulative: t.cumulative,
            },
            list.iter().map(|e| {
                let a = &e.base().attrs;
                (
                    a.get(&t.start).map(String::as_str),
                    t.end.as_ref().and_then(|k| a.get(k)).map(String::as_str),
                )
            }),
        );
        let range = s.extent.map_or_else(String::new, |(a, b)| {
            format!(
                "; kapsam {} – {}",
                time::show(a, Unit::Day),
                time::show(b, Unit::Day)
            )
        });
        let mut lines = vec![(
            if s.timed > 0 { Kind::Ok } else { Kind::Warn },
            format!(
                "{} nesne: {} zamanlı, {} zamansız{range}.",
                list.len(),
                s.timed,
                s.timeless
            ),
        )];
        // What the slider does with the objects without a time, and what the clock means (docs/adr/9335).
        if s.timeless > 0 {
            lines.push((
                Kind::Info,
                format!(
                    "{} zamansız nesne sürgü açıkken de hep görünür.",
                    s.timeless
                ),
            ));
        }
        if s.timed > 0 {
            lines.push((
                Kind::Info,
                "Saatler UTC'dir: “Z” ya da “+03:00” gibi dilimi yazılan değer UTC'ye çevrilir, dilimsiz değer \
                 yazıldığı gibi alınır."
                    .to_owned(),
            ));
        }
        if s.unreadable > 0 {
            lines.push((
                Kind::Warn,
                format!(
                    "{} değer tarih olarak okunamadı (05.03.2024, 2024-03-05 ya da 2024-03-05T14:30 gibi yazılmalı); o nesnelerin o ucu boş sayılır.",
                    s.unreadable
                ),
            ));
        }
        if t.end.is_some() && t.cumulative {
            lines.push((
                Kind::Info,
                "Birikimli: nesne başlangıcından sonra hep görünür, bitişi göz ardı edilir."
                    .to_owned(),
            ));
        }
        (true, lines)
    }

    pub(crate) fn time_layer_view(&self) -> Element<'_, Message> {
        let (Some(w), Some(doc)) = (&self.gis.time.layer, &self.document) else {
            return text("").into();
        };
        let layers = self.time_layers();
        let names: Vec<String> = w.fields.iter().map(|f| f.name.clone()).collect();
        let picked = |v: &str| names.iter().position(|n| n == v);
        // A date field's choice says how many dates it holds and one of them as read (docs/adr/9335).
        let dated = |f: &TimeField| Choice::new(f.name.clone()).detail(f.detail());
        let layer_choices: Vec<Choice> = layers
            .iter()
            .map(|id| Choice::new(self.layer_path(id)))
            .collect();
        let layer = Select::new(
            layer_choices,
            layers.iter().position(|id| *id == w.layer),
            |i| msg(Event::Layer(i)),
        );
        let start_choices: Vec<Choice> = w.fields.iter().map(dated).collect();
        let start = Select::new(start_choices, picked(&w.start), |i| msg(Event::Start(i)))
            .placeholder("Seçin");
        let with_none = |first: &str| -> Vec<Choice> {
            std::iter::once(Choice::new(first.to_owned()))
                .chain(w.fields.iter().map(dated))
                .collect()
        };
        let end = Select::new(
            with_none(NONE_END),
            if w.end.is_empty() {
                Some(0)
            } else {
                picked(&w.end).map(|i| i + 1)
            },
            |i| msg(Event::End(i)),
        );
        let key = Select::new(
            with_none(NONE),
            if w.key.is_empty() {
                Some(0)
            } else {
                picked(&w.key).map(|i| i + 1)
            },
            |i| msg(Event::Key(i)),
        );
        let none_or = |value: &str| {
            if value.is_empty() {
                Some(0)
            } else {
                picked(value).map(|i| i + 1)
            }
        };
        let recorded_start = Select::new(with_none(NONE), none_or(&w.recorded_start), |i| {
            msg(Event::RecordedStart(i))
        });
        let recorded_end = Select::new(with_none(NONE), none_or(&w.recorded_end), |i| {
            msg(Event::RecordedEnd(i))
        });
        let (ready, said) = self.time_layer_summary(w);
        let lines = said
            .into_iter()
            .map(|(kind, line)| words::text_line(kind, line))
            .collect();
        let has_time = doc
            .model
            .layers()
            .get(&w.layer)
            .is_some_and(|n| n.time.is_some());
        let body = Column::new()
            .spacing(12)
            .push(container(words::field("Katman", layer, None)).width(Fill))
            .push(
                row![
                    container(words::field("Başlangıç alanı", start, None)).width(Fill),
                    container(words::field("Bitiş alanı", end, None)).width(Fill),
                    container(words::field("Kimlik alanı", key, None)).width(Fill),
                ]
                .spacing(10),
            )
            .push(words::field(
                "Gösterim",
                words::check(w.cumulative, CUMULATIVE, Some(msg(Event::Cumulative))),
                None,
            ))
            .push(
                row![
                    container(words::field(
                        "Kayıt başlangıcı",
                        recorded_start,
                        Some(
                            "Sürümün sisteme kaydedildiği an: Bilinen gün bununla sorulur."
                                .to_owned()
                        ),
                    ))
                    .width(Fill),
                    container(words::field(
                        "Kayıt bitişi",
                        recorded_end,
                        Some(
                            "Yerine başka sürümün geçtiği an; boş: hâlâ geçerli kayıt.".to_owned()
                        ),
                    ))
                    .width(Fill),
                ]
                .spacing(10),
            )
            .push(words::summary(lines));
        Frame::new(TITLE)
            .push(body)
            .action(words::secondary(
                REMOVE,
                has_time.then(|| msg(Event::Remove)),
            ))
            .action(words::secondary(CANCEL, Some(msg(Event::Cancel))))
            .action(words::primary(SAVE, ready.then(|| msg(Event::Save))))
            .width(640.0)
            .modal(msg(Event::Cancel))
    }

    /// The window's controls by their words (a trace's `dialog` step): a
    /// field's attribute by its name (`fill`), Birikimli, Kaydet, Zamanı kaldır, Vazgeç.
    pub(crate) fn time_layer_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.gis.time.layer else {
            return Err(format!("{TITLE} penceresi açık değil"));
        };
        let names: Vec<String> = w.fields.iter().map(|f| f.name.clone()).collect();
        let index = |words: &str| {
            names
                .iter()
                .position(|n| n == words)
                .ok_or_else(|| format!("“{TITLE}” penceresinde “{words}” alanı yok"))
        };
        Ok(match control {
            Control::Fill("Katman", words) => {
                let layers = self.time_layers();
                let i = layers
                    .iter()
                    .position(|id| self.layer_path(id) == words)
                    .ok_or_else(|| format!("“{TITLE}” penceresinde “{words}” katmanı yok"))?;
                Some(msg(Event::Layer(i)))
            }
            Control::Fill("Başlangıç alanı", words) => Some(msg(Event::Start(index(words)?))),
            Control::Fill("Bitiş alanı", words) => Some(msg(Event::End(if words == NONE_END {
                0
            } else {
                index(words)? + 1
            }))),
            Control::Fill("Kimlik alanı", words) => Some(msg(Event::Key(if words == NONE {
                0
            } else {
                index(words)? + 1
            }))),
            Control::Check(CUMULATIVE, on) => (w.cumulative != on).then(|| msg(Event::Cumulative)),
            Control::Press(SAVE) => w.chosen().is_some().then(|| msg(Event::Save)),
            Control::Press(REMOVE) => Some(msg(Event::Remove)),
            Control::Press(CANCEL) => Some(msg(Event::Cancel)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

#[cfg(test)]
#[path = "layer_tests.rs"]
mod tests;
