//! Pafta seti (docs/adr/0347 §1; `arch.sheetSet`): the project's sheet book as a drawing set, as `cad.sheets.set` lists
//! it — the sheets by series, each viewport frame with its scale and the marks pointing at it — and the sheets the selected
//! objects' change affects, marked to print again. Paftaya git opens a sheet in the sheet mode.

use iced::widget::{Column, button, container, row};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{
    AffectReason, BuildingSectionState, BuildingSectionsEdit, BuildingSectionsOperation,
    CommandResult, ElevationState, ElevationsEdit, ElevationsOperation, OpeningTypesEdit,
    OpeningTypesOperation, SheetDependencyState as Fresh, SheetsSet, SheetsSetResult,
};
use kentos_native_application::{
    ExecutionContext, elevations_edit, elevations_query, opening_types_edit, sections_edit,
    sections_query,
};
use kentos_ui::icon::icon;
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("arch.sheetSet", |app, _id| app.open_sheet_set())];

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Pafta seti";
const CLOSE: &str = "Kapat";
const GO: &str = "Paftaya git";

#[derive(Clone, Debug)]
pub struct Window {
    pub set: SheetsSetResult,
    /// The selected objects the affected sheets are of; none: no selection.
    pub chosen: usize,
}

#[derive(Clone, Debug)]
pub enum Event {
    Go(usize),
    RefreshDrawings,
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct SheetSetWindow;
pub static WINDOW: SheetSetWindow = SheetSetWindow;

impl DialogWindow for SheetSetWindow {
    fn id(&self) -> &'static str {
        "sheet_set"
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.sheet_set_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.sheet_set_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.sheet_set_control(control)
    }

    fn closed(&self, app: &mut App) {
        app.cad.sheet_set = None;
    }
}

fn reason_words(r: AffectReason) -> &'static str {
    match r {
        AffectReason::Shows => "nesneyi gösteriyor",
        AffectReason::Table => "nesneyi okuyan tabloyu gösteriyor",
        AffectReason::Marked => "işaret ona bakıyor",
        AffectReason::Unknown => "zemini bilinmiyor",
    }
}

fn refreshed<T>(result: CommandResult<T>) -> Result<(), String> {
    match result {
        CommandResult::Completed { .. } => Ok(()),
        CommandResult::Failed { error }
        | CommandResult::NeedsInput { error }
        | CommandResult::Conflict { error } => Err(error.message),
        _ => Err("Yenileme tamamlanamadı.".into()),
    }
}

impl App {
    /// Pafta seti (`arch.sheetSet`): the set, and the sheets the selection affects.
    pub(crate) fn open_sheet_set(&mut self) {
        let Some(doc) = self.document.as_ref() else {
            self.output("Açık çizim yok.");
            return;
        };
        let uids: Vec<String> = self
            .selection
            .ids()
            .iter()
            .filter_map(|s| doc.model.uid(*s))
            .map(|u| u.to_string())
            .collect();
        let chosen = uids.len();
        let input = SheetsSet {
            uids: (!uids.is_empty()).then_some(uids),
            dependencies: true,
            ..Default::default()
        };
        match kentos_native_application::sheets_set::plan_in(&doc.model, &input) {
            kentos_commands::CommandResult::Completed { output, .. } => {
                self.cad.sheet_set = Some(Window {
                    set: output,
                    chosen,
                });
                self.show(&WINDOW);
            }
            kentos_commands::CommandResult::Failed { error } => self.warn(error.message),
            _ => {}
        }
    }

    pub(crate) fn sheet_set_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Go(k) => {
                self.cad.sheet_set = None;
                self.dialog = None;
                return self.update(Message::Sheet(kentos_sheet_ui::Message::Tab(k + 1)));
            }
            Event::RefreshDrawings => self.refresh_sheet_drawings(),
            Event::Close => {
                self.cad.sheet_set = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    fn refresh_sheet_drawings(&mut self) {
        let Some(doc) = self
            .document
            .as_mut()
            .filter(|_| self.cad.sheet_set.is_some())
        else {
            return;
        };
        use kentos_domain::joinery_list::JOINERY_LIST_ID;
        let group = doc.model.begin_group("Pafta görünüşlerini yenile");
        let mut changed = 0;
        let mut failures = Vec::new();
        let mut record = |name: &str, result: Result<(), String>| match result {
            Ok(()) => changed += 1,
            Err(error) => failures.push(format!("{name} · {error}")),
        };
        for section in sections_query::rows(&doc.model) {
            let Some(mark) = section
                .mark
                .filter(|_| section.state == BuildingSectionState::Stale)
            else {
                continue;
            };
            let result = sections_edit::execute(
                &mut ExecutionContext::new(&mut doc.model),
                BuildingSectionsEdit {
                    operation: BuildingSectionsOperation::Refresh { mark },
                    expected_revision: None,
                },
            );
            record(&section.name, refreshed(result));
        }
        if let CommandResult::Completed { output, .. } =
            elevations_query::execute_in(&doc.model, &Default::default())
        {
            for current in output.elevations {
                if current.state != ElevationState::Stale
                    || !current.edited.is_empty()
                    || !elevations_query::supports_batch_refresh(&doc.model, &current.layer)
                {
                    continue;
                }
                let result = elevations_edit::execute(
                    &mut ExecutionContext::new(&mut doc.model),
                    ElevationsEdit {
                        operation: ElevationsOperation::Refresh {
                            layer: current.layer,
                        },
                        expected_revision: None,
                    },
                );
                record(&current.name, refreshed(result));
            }
        }
        if doc
            .model
            .block(JOINERY_LIST_ID)
            .is_some_and(|kept| *kept != doc.model.joinery_list_block())
        {
            let result = opening_types_edit::execute(
                &mut ExecutionContext::new(&mut doc.model),
                OpeningTypesEdit {
                    operation: OpeningTypesOperation::RefreshList {},
                    on_refused: Default::default(),
                    expected_revision: None,
                },
            );
            record("Doğrama listesi", refreshed(result));
        }
        doc.model.end_group(group);
        self.open_sheet_set();
        for error in failures {
            self.warn(error);
        }
        self.say(
            kentos_interaction::Level::Info,
            format!("{changed} çizim çıktısı yenilendi."),
        );
    }

    pub(crate) fn sheet_set_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.cad.sheet_set else {
            return iced::widget::text("").into();
        };
        let affected = w.set.affected.as_deref().unwrap_or_default();
        let touched: Vec<&str> = {
            let mut v: Vec<&str> = affected.iter().map(|a| a.sheet.as_str()).collect();
            v.dedup();
            v
        };
        let sheets = w.set.sheets.len();
        let dependencies = w.set.dependencies.as_deref().unwrap_or_default();
        let line = if w.set.affected.is_none() {
            words::text_line(
                Kind::Ok,
                format!(
                    "{sheets} pafta, {} seri. Etkilenen paftaları görmek için çizimde nesne seçip yeniden açın.",
                    w.set.series.len()
                ),
            )
        } else if touched.is_empty() {
            words::text_line(
                Kind::Ok,
                format!(
                    "{sheets} pafta; seçili {} nesne hiçbir paftada görünmüyor.",
                    w.chosen
                ),
            )
        } else {
            words::text_line(
                Kind::Warn,
                format!(
                    "{sheets} pafta; seçili {} nesnenin değişikliği {} paftayı etkiler: yeniden basılmalı.",
                    w.chosen,
                    touched.len()
                ),
            )
        };
        let mut list = Column::new().spacing(12);
        if w.set.sheets.is_empty() {
            list = list.push(label::caption(
                "Projede pafta yok: Mimari › Proje'den Mimari şablonu ile ya da pafta kipinde “+” ile pafta ekleyin.",
            ));
        }
        if !dependencies.is_empty() {
            list = list.push(label::strong("Kesit, görünüş ve listeler"));
            for drawing in dependencies {
                let standing = match drawing.state {
                    Fresh::Current => "Güncel",
                    Fresh::Stale => "Yenileme bekliyor",
                    Fresh::NotDrawn => "Henüz çıkarılmadı",
                    Fresh::SourceGone => "Kaynak eksik",
                    Fresh::Edited => "Elle düzenlendi · toplu yenilemede atlanır",
                    Fresh::Legacy => "Eski üretim kaydı · tek tek yenileyin",
                };
                let code = |s: &Option<String>| {
                    s.as_ref()
                        .map_or_else(|| "—".into(), |s| s.chars().take(8).collect::<String>())
                };
                let source = kentos_domain::Uuid::parse_str(&drawing.source).map_or_else(
                    |_| drawing.source.clone(),
                    |id| format!("{:.8}…{}", drawing.source, &id.to_string()[28..]),
                );
                list = list.push(
                    Column::new()
                        .spacing(2)
                        .push(label::body(format!("{} · {standing}", drawing.name)))
                        .push(label::caption(format!(
                            "Kaynak {source} · Üretim {} · Model {}",
                            code(&drawing.generated),
                            code(&drawing.model)
                        ))),
                );
            }
        }
        for series in &w.set.series {
            let head = if series.title.is_empty() {
                series.series.clone()
            } else {
                format!("{} {}", series.series, series.title)
            };
            let mut group = Column::new().spacing(6).push(label::strong(head));
            for id in &series.sheets {
                let Some((k, s)) = w.set.sheets.iter().enumerate().find(|(_, s)| &s.id == id)
                else {
                    continue;
                };
                let hit: Vec<_> = affected.iter().filter(|a| a.sheet == s.id).collect();
                let frames = if s.frames.is_empty() {
                    "Görünüm penceresi yok".to_owned()
                } else {
                    s.frames
                        .iter()
                        .map(|f| {
                            let scale = f
                                .scale
                                .map_or_else(|| "ölçeksiz".to_owned(), |n| format!("1:{n}"));
                            let marks = if f.marks.is_empty() {
                                String::new()
                            } else {
                                format!(", {} işaret", f.marks.len())
                            };
                            format!("{} ({scale}{marks})", f.name)
                        })
                        .collect::<Vec<_>>()
                        .join("; ")
                };
                let mut text = Column::new()
                    .spacing(2)
                    .push(label::body(s.name.clone()))
                    .push(label::caption(frames));
                for output in dependencies.iter().filter(|d| d.sheets.contains(&s.id)) {
                    text = text.push(match output.state {
                        Fresh::Current => {
                            label::caption(format!("Güncel · {}", output.name)).into()
                        }
                        Fresh::Stale => words::text_line(
                            Kind::Warn,
                            format!("Yenileme bekliyor · {}", output.name),
                        ),
                        _ => words::text_line(Kind::Warn, format!("İnceleyin · {}", output.name)),
                    });
                }
                if !hit.is_empty() {
                    let why: Vec<String> = hit
                        .iter()
                        .map(|a| {
                            let name = s
                                .frames
                                .iter()
                                .find(|f| f.item == a.item)
                                .map_or("", |f| f.name.as_str());
                            let reasons: Vec<&str> =
                                a.reasons.iter().map(|r| reason_words(*r)).collect();
                            format!("{name}: {}", reasons.join(", "))
                        })
                        .collect();
                    text = text.push(label::caption(format!(
                        "Yeniden basılacak — {}",
                        why.join("; ")
                    )));
                }
                let line = row![
                    icon(crate::icons::from_web(Some(if hit.is_empty() {
                        "sheet"
                    } else {
                        "warning"
                    })))
                    .size(18.0),
                    container(text).width(Fill),
                    button(label::body(GO))
                        .on_press(msg(Event::Go(k)))
                        .padding(kentos_ui::theme::metrics::action())
                        .style(style::button::secondary),
                ]
                .spacing(10)
                .align_y(Center);
                group = group.push(
                    container(line)
                        .padding([6, 10])
                        .style(style::container::field_box)
                        .width(Fill),
                );
            }
            list = list.push(group);
        }
        let body = Column::new()
            .spacing(12)
            .push(words::summary(vec![line]))
            .push(iced::widget::scrollable(list).height(420.0));
        let rebuild = dependencies.iter().any(|d| d.state == Fresh::Stale);
        Frame::new(TITLE)
            .push(body)
            .action(words::secondary(
                "Eski çıktıları yenile",
                rebuild.then(|| msg(Event::RefreshDrawings)),
            ))
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(760.0)
            .modal(msg(Event::Close))
    }

    /// The window's buttons by their words (a trace's `dialog` step): the first sheet's.
    pub(crate) fn sheet_set_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        if self.cad.sheet_set.is_none() {
            return Err(format!("{TITLE} penceresi açık değil"));
        }
        Ok(match control {
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(GO) => Some(msg(Event::Go(0))),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}
