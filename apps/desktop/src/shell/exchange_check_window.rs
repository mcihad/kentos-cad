//! Dışa aktarma kaybı denetimi (docs/adr/1660; `file.exchangeCheck`): the drawing taken to an exchange format and back by KentOS's
//! own writer and reader (`file.exchange.check`), read only. The form names the format and the tolerance; Denetle runs
//! the trip (a temporary file, removed). The answer keeps the two kinds of change apart: Sayısal (the vertices' offset
//! from the original, heights, measures, lengths, areas) and Anlamsal (what was not written, kinds changed, curves
//! become chords, heights, measures, attributes, style and ids lost), each loss a row with its count. Kayıplıları seç
//! selects the objects the losses name. Tüm biçimler runs the trip through all six (`file.exchange.matrix`, docs/adr/1880)
//! and shows the support matrix: what each format keeps, approximates, converts, adds or loses, aspect by aspect.

use iced::widget::{Column, container};
use iced::{Element, Task};
use kentos_commands::{
    CallOp, CommandResult, ExchangeCheck, ExchangeChecked, ExchangeFormat, ExchangeMatrix,
    ExchangeMatrixed,
};
use kentos_domain::{Slot, Uuid};
use kentos_interaction::Level;
use kentos_ui::widget::{Dialog as Frame, Form};

// The matrix's and the losses' words are shared with the delivery package's report (docs/adr/2780).
pub use kentos_commands::exchange_words::{aspect_word, cell_words, loss_word};
use kentos_commands::exchange_words::{detail_words, kind_word, small};

use crate::app::{App, Message};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::road_dialog::{col, num, sheet};
use crate::style::fields;
use crate::traces::Control;

pub const TITLE: &str = "Dışa aktarma kaybı denetimi";
const CLOSE: &str = "Kapat";
const RUN: &str = "Denetle";
const SELECT: &str = "Kayıplıları seç";
/// The support matrix of all six formats (docs/adr/1880).
const MATRIX: &str = "Tüm biçimler";

#[derive(Clone, Debug)]
pub struct State {
    pub format: ExchangeFormat,
    pub tolerance: String,
    pub answer: Option<Result<ExchangeChecked, String>>,
    /// Tüm biçimler's answer (docs/adr/1880): shown instead of the one format's losses until Denetle runs again.
    pub matrix: Option<Result<ExchangeMatrixed, String>>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            format: ExchangeFormat::Gpkg,
            tolerance: "0,001".into(),
            answer: None,
            matrix: None,
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Format(String),
    Tolerance(String),
    Run,
    Matrix,
    Select,
    Close,
}

pub(crate) fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct ExchangeCheckWindow;
pub static WINDOW: ExchangeCheckWindow = ExchangeCheckWindow;

impl DialogWindow for ExchangeCheckWindow {
    fn id(&self) -> &'static str {
        "exchange_check"
    }

    fn command(&self) -> Option<&'static str> {
        Some("file.exchangeCheck")
    }

    fn open(&self, app: &mut App) -> Task<Message> {
        app.open_exchange_check()
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.exchange_check_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.exchange_check_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.exchange_check_control(control)
    }
}

fn key(f: ExchangeFormat) -> &'static str {
    match f {
        ExchangeFormat::Gpkg => "gpkg",
        ExchangeFormat::Parquet => "parquet",
        ExchangeFormat::Fgb => "fgb",
        ExchangeFormat::Gml => "gml",
        ExchangeFormat::Shp => "shp",
        ExchangeFormat::Dxf => "dxf",
    }
}

impl App {
    pub(crate) fn open_exchange_check(&mut self) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return Task::none();
        }
        self.exchange_check = State::default();
        self.show(&WINDOW);
        Task::none()
    }

    /// Denetle: the trip on the open drawing (a test calls it as the button does).
    pub(crate) fn exchange_check_run(&mut self) {
        let t = self.exchange_check.tolerance.trim().replace(',', ".");
        let tolerance = if t.is_empty() {
            None
        } else {
            t.parse::<f64>().ok()
        };
        if !t.is_empty() && tolerance.is_none() {
            self.exchange_check.answer = Some(Err(format!(
                "Tolerans “{}” bir sayı değil.",
                self.exchange_check.tolerance
            )));
            return;
        }
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let input = ExchangeCheck {
            format: self.exchange_check.format,
            layers: Vec::new(),
            tolerance,
        };
        self.exchange_check.answer = Some(
            match kentos_headless::exchange_check::run(&doc.model, &input, CallOp::Execute) {
                CommandResult::Completed { output, .. } => {
                    serde_json::from_value(output).map_err(|e| e.to_string())
                }
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => Err(error.message),
                _ => Err("Denetlenemedi.".into()),
            },
        );
    }

    /// Tüm biçimler: the trip through all six formats, read as the support matrix (a test calls it as the button does).
    pub(crate) fn exchange_matrix_run(&mut self) {
        let t = self.exchange_check.tolerance.trim().replace(',', ".");
        let tolerance = if t.is_empty() {
            None
        } else {
            t.parse::<f64>().ok()
        };
        if !t.is_empty() && tolerance.is_none() {
            self.exchange_check.matrix = Some(Err(format!(
                "Tolerans “{}” bir sayı değil.",
                self.exchange_check.tolerance
            )));
            return;
        }
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let input = ExchangeMatrix {
            formats: Vec::new(),
            layers: Vec::new(),
            tolerance,
        };
        self.exchange_check.matrix = Some(
            match kentos_headless::exchange_matrix::run(&doc.model, &input, CallOp::Execute) {
                CommandResult::Completed { output, .. } => {
                    serde_json::from_value(output).map_err(|e| e.to_string())
                }
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => Err(error.message),
                _ => Err("Denetlenemedi.".into()),
            },
        );
    }

    pub(crate) fn exchange_check_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Format(v) => {
                if let Some(f) = ExchangeFormat::ALL.into_iter().find(|f| key(*f) == v) {
                    self.exchange_check.format = f;
                    self.exchange_check.answer = None;
                }
            }
            Event::Tolerance(v) => self.exchange_check.tolerance = v,
            Event::Run => {
                self.exchange_check.matrix = None;
                self.exchange_check_run();
            }
            Event::Matrix => self.exchange_matrix_run(),
            Event::Select => {
                let Some(Ok(r)) = &self.exchange_check.answer else {
                    return Task::none();
                };
                let Some(doc) = self.document.as_ref() else {
                    return Task::none();
                };
                let n = &r.numeric;
                // The numeric differences' worst objects too (GIS-039).
                let numeric = [
                    n.offset_uid.as_ref().filter(|_| n.above > 0),
                    n.shape_uid.as_ref(),
                    n.length_uid.as_ref(),
                    n.area_uid.as_ref(),
                ];
                let mut slots: Vec<Slot> = r
                    .losses
                    .iter()
                    .filter(|l| l.kind != "identityLost")
                    .flat_map(|l| l.uids.iter())
                    .chain(numeric.into_iter().flatten())
                    .filter_map(|u| Uuid::parse_str(u).ok().and_then(|u| doc.model.slot_of(u)))
                    .collect();
                slots.sort_by_key(|s| s.0);
                slots.dedup();
                let n = slots.len();
                self.selection.set(slots);
                self.exchange_check = State::default();
                self.dialog = None;
                self.say(
                    Level::Info,
                    format!("{TITLE}: kaybı olan {n} nesne seçildi."),
                );
            }
            Event::Close => {
                self.exchange_check = State::default();
                self.dialog = None;
            }
        }
        Task::none()
    }

    /// An object of the drawing by its label (else its kind) and its layer: “P7” (Parsel).
    fn exchange_object(&self, uid: &str) -> String {
        let Some(doc) = self.document.as_ref() else {
            return String::new();
        };
        let Some(e) = Uuid::parse_str(uid)
            .ok()
            .and_then(|u| doc.model.slot_of(u))
            .and_then(|s| doc.model.get(s))
        else {
            return String::new();
        };
        let label = e
            .base()
            .label
            .as_deref()
            .map(str::trim)
            .filter(|l| !l.is_empty());
        let name = label.map_or_else(|| kind_word(e.kind()).to_lowercase(), |l| format!("“{l}”"));
        let layer = doc
            .model
            .layers()
            .get(&e.base().layer_id)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        format!("{name} ({layer} katmanı)")
    }

    pub(crate) fn exchange_check_view(&self) -> Element<'_, Message> {
        let s = &self.exchange_check;
        let f = self.format();
        let formats: Vec<(String, String)> = ExchangeFormat::ALL
            .iter()
            .map(|x| (key(*x).to_owned(), x.title().to_owned()))
            .collect();
        let form = Form::new()
            .label_width(110.0)
            .field(
                "Biçim",
                container(fields::select_owned(formats, key(s.format), |v| {
                    msg(Event::Format(v))
                }))
                .width(200),
            )
            .field(
                "Tolerans (m)",
                container(
                    fields::input(None, "0,001", &s.tolerance, false, false)
                        .on_input(|v| msg(Event::Tolerance(v))),
                )
                .width(200),
            );
        // Tüm biçimler's matrix (docs/adr/1880), until Denetle runs one format again.
        if let Some(m) = &s.matrix {
            let mut lines = Vec::new();
            let mut rows = Vec::new();
            match m {
                Ok(m) => {
                    lines.push(words::text_line(
                        Kind::Info,
                        format!(
                            "Çizim altı biçimin her birine yazılıp KentOS'un okuyucusuyla geri okundu (tolerans {}); hücre biçimin o özelliğe yaptığını söyler.",
                            f.length(m.tolerance)
                        ),
                    ));
                    for r in &m.rows {
                        let mut cells = vec![aspect_word(&r.aspect).to_owned()];
                        cells.extend(r.cells.iter().map(|c| cell_words(&r.aspect, c)));
                        rows.push(cells);
                    }
                }
                Err(why) => lines.push(words::text_line(Kind::Error, why.clone())),
            }
            let mut columns = vec![col("Özellik", 120.0)];
            columns.extend(ExchangeFormat::ALL.iter().map(|x| col(x.title(), 140.0)));
            let table = sheet(columns, rows, "Matris yok.", 360.0);
            let body = Column::new()
                .spacing(12)
                .push(form)
                .push(words::summary(lines))
                .push(table);
            return Frame::new(TITLE)
                .push(body)
                .aside(words::secondary(MATRIX, Some(msg(Event::Matrix))))
                .action(words::secondary(CLOSE, Some(msg(Event::Close))))
                .action(words::primary(RUN, Some(msg(Event::Run))))
                .width(1100.0)
                .modal(msg(Event::Close));
        }
        let mut lines = Vec::new();
        let mut rows = Vec::new();
        let mut lost = 0;
        match &s.answer {
            Some(Ok(r)) => {
                let not: u32 = r.not_written.iter().map(|k| k.count).sum();
                lines.push(words::text_line(
                    if not == 0 { Kind::Ok } else { Kind::Warn },
                    format!(
                        "{} nesneden {} geri okundu ve eşlendi; {} yazılmadı{}.",
                        r.objects,
                        r.matched,
                        not,
                        if r.not_written.is_empty() {
                            String::new()
                        } else {
                            format!(
                                " ({})",
                                r.not_written.iter().map(|k| format!("{} {}", k.count, kind_word(&k.kind).to_lowercase())).collect::<Vec<_>>().join(", ")
                            )
                        }
                    ),
                ));
                // Each difference named and decided apart (GIS-039): the vertices, the curves between them, the length
                // and the area, each against what the tolerance allows; the worst object by its name and layer.
                let n = &r.numeric;
                let opt = |v: Option<f64>| v.map_or("—".to_owned(), small);
                let who = |uid: &Option<String>| uid.as_deref().map(|u| format!(" En kötüsü {}.", self.exchange_object(u))).unwrap_or_default();
                let decided = |above: u32| if above == 0 { Kind::Ok } else { Kind::Error };
                lines.push(words::text_line(
                    decided(n.above),
                    format!(
                        "Köşe konumu: en büyük kayma {} m; tolerans {}, aşan {} nesne.{}",
                        opt(n.offset),
                        f.length(r.tolerance),
                        n.above,
                        if n.above > 0 { who(&n.offset_uid) } else { String::new() }
                    ),
                ));
                if n.shape.is_some() || n.shape_above > 0 {
                    lines.push(words::text_line(
                        decided(n.shape_above),
                        format!(
                            "Eğri biçimi: yayların köşeler arasındaki noktalarının en büyük sapması {} m; tolerans {}, aşan {} nesne.{}",
                            opt(n.shape),
                            f.length(r.tolerance),
                            n.shape_above,
                            who(&n.shape_uid)
                        ),
                    ));
                }
                lines.push(words::text_line(
                    decided(n.length_above),
                    format!(
                        "Uzunluk farkı: en çok {} m; izin köşe başına iki tolerans, aşan {} nesne.{}",
                        opt(n.length),
                        n.length_above,
                        who(&n.length_uid)
                    ),
                ));
                lines.push(words::text_line(
                    decided(n.area_above),
                    format!(
                        "Alan farkı: en çok {} m²; izin çevre × tolerans, aşan {} nesne.{}",
                        opt(n.area),
                        n.area_above,
                        who(&n.area_uid)
                    ),
                ));
                if n.height.is_some() || n.measure.is_some() {
                    lines.push(words::text_line(
                        Kind::Info,
                        format!("Kot farkı en çok {} m, ölçü (M) farkı en çok {}.", opt(n.height), opt(n.measure)),
                    ));
                }
                let numeric = [n.above, n.shape_above, n.length_above, n.area_above].iter().filter(|a| **a > 0).count();
                lost += numeric;
                for w in r.writer.iter().chain(&r.reader) {
                    lines.push(words::text_line(Kind::Info, w.clone()));
                }
                lines.push(words::text_line(
                    Kind::Info,
                    "Sonuç KentOS'un yazıcısıyla okuyucusunun birlikte yaptığıdır; başka bir programın okuduğu kendisinindir. Dosya geçicidir, silindi.",
                ));
                for l in &r.losses {
                    if l.kind != "identityLost" && l.kind != "extra" {
                        lost += l.uids.len();
                    }
                    rows.push(vec![
                        loss_word(&l.kind).to_owned(),
                        l.detail.as_deref().map(|d| detail_words(&l.kind, d)).unwrap_or_default(),
                        l.count.to_string(),
                    ]);
                }
            }
            Some(Err(why)) => lines.push(words::text_line(Kind::Error, why.clone())),
            None => lines.push(words::text_line(
                Kind::Info,
                "Denetle çizimi seçilen biçime yazar ve KentOS'un okuyucusuyla geri okur; sayısal sapmayı ve anlamsal kayıpları ayrı söyler.",
            )),
        }
        let table = sheet(
            vec![
                col("Anlamsal kayıp", 220.0),
                col("Ayrıntı", 220.0),
                num("Nesne", 80.0),
            ],
            rows,
            "Anlamsal kayıp yok.",
            260.0,
        );
        let body = Column::new()
            .spacing(12)
            .push(form)
            .push(words::summary(lines))
            .push(table);
        Frame::new(TITLE)
            .push(body)
            .aside(words::secondary(MATRIX, Some(msg(Event::Matrix))))
            .aside(words::secondary(
                SELECT,
                (lost > 0).then(|| msg(Event::Select)),
            ))
            .action(words::secondary(CLOSE, Some(msg(Event::Close))))
            .action(words::primary(RUN, Some(msg(Event::Run))))
            .width(760.0)
            .modal(msg(Event::Close))
    }

    pub(crate) fn exchange_check_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(RUN) => Some(msg(Event::Run)),
            Control::Press(SELECT) => Some(msg(Event::Select)),
            Control::Press(MATRIX) => Some(msg(Event::Matrix)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}
