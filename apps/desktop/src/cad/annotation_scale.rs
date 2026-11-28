//! The plot scale and the annotations that follow it (docs/adr/0205 §3, §4;
//! the web's `app/annotationScale.ts` and `ui/settings/PlotScaleDialog.ts`):
//! a scale chosen on the ribbon or typed in Ölçek yaz…, and Proje ayarları'
//! Kaydet, give the texts, leaders, dimensions and tables at the old general
//! height the new one: a new scale and they are one undo step “Çizim
//! ölçeği”, so undo gives both back; new general heights alone are “Yazı
//! yüksekliklerini uydur” (`kentos_interaction::annotation_scale`); what was
//! changed by hand stays; those on a locked layer are counted.

use iced::widget::{Id, column, operation, row};
use iced::{Center, Element, Task};
use kentos_commands::{CommandResult, ScaleChange, SettingsSet};
use kentos_interaction::Level;
use kentos_interaction::annotation_scale::follow_annotation_change;
use kentos_native_application::{ExecutionContext, settings_set};
use kentos_project::wizard::scale_text;
use kentos_ui::theme::typography;
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words;
use crate::screen_scale::typed_scale;

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Çizim ölçeği";
/// The largest scale denominator that may be typed.
pub const MAX_PLOT_SCALE: f64 = 1_000_000.0;
const FIELD: &str = "cizim-olcegi";

#[derive(Debug, Clone)]
pub enum Event {
    /// Ölçek yaz…: the window opens with the project's scale.
    Open,
    Edit(String),
    /// Tamam or Enter: a scale that holds is set.
    Submit,
    Close,
    /// Ölçeklerin özeti's row: its value to the clipboard (docs/adr/1231).
    CopyValue(String, String),
}

pub fn event(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct PlotScaleWindow;
pub static WINDOW: PlotScaleWindow = PlotScaleWindow;

impl DialogWindow for PlotScaleWindow {
    fn id(&self) -> &'static str {
        "plot_scale"
    }

    fn title(&self, _app: &App) -> String {
        "PlotScale".to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> iced::Element<'a, Message> {
        app.plot_scale_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> iced::Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.plot_scale_event(event),
            None => iced::Task::none(),
        }
    }

    fn control(
        &self,
        _app: &App,
        _control: crate::traces::Control<'_>,
    ) -> Result<Option<Message>, String> {
        Err("PlotScale penceresi izden yanıtlanamıyor".to_owned())
    }
}

/// A typed plot scale: a whole number from 1 to `MAX_PLOT_SCALE` (1:N, N,
/// dots between its digits); none for anything else (the web's `typedPlotScale`).
pub fn typed_plot_scale(text: &str) -> Option<f64> {
    typed_scale(text).filter(|n| *n <= MAX_PLOT_SCALE)
}

/// The status bar's drawing scale of a CAD project (docs/adr/0622 §2): its unit's scales
/// with the current one, then Ölçek yaz…; the annotations at the general height follow.
pub(crate) fn plot_scale_menu(
    current: f64,
    unit: kentos_commands::DrawingUnit,
    summary: &[kentos_interaction::scale_summary::ScaleRow],
) -> kentos_ui::widget::Menu<Message> {
    let menu = kentos_project::wizard::project_scales(true, unit, current)
        .into_iter()
        .fold(
            kentos_ui::widget::Menu::new().header(TITLE),
            |menu, scale| {
                menu.radio(
                    scale_text(scale),
                    current == scale,
                    Message::RibbonPanel(crate::ribbon_panels::Event::Scale(scale)),
                )
            },
        )
        .separator()
        .item("Ölçek yaz…", event(Event::Open));
    with_summary(menu, summary)
}

/// Ölçeklerin özeti ▸ under a scale menu (plan/map-cad.md MAP-02, docs/adr/1231): each scale a row of its own (pressed,
/// its value is copied), its value beside its name and what it does and does not change under it; nothing for a project
/// without a coordinate system (a building's).
pub(crate) fn with_summary(
    menu: kentos_ui::widget::Menu<Message>,
    summary: &[kentos_interaction::scale_summary::ScaleRow],
) -> kentos_ui::widget::Menu<Message> {
    if summary.is_empty() {
        return menu;
    }
    // A submenu: the scale menu stays short (the owner wants no space-hungry stacks).
    menu.separator()
        .submenu("Ölçeklerin özeti", summary_menu(summary))
}

/// The summary's own menu: a row for each scale, what it does under it; a row pressed copies its value.
pub(crate) fn summary_menu(
    summary: &[kentos_interaction::scale_summary::ScaleRow],
) -> kentos_ui::widget::Menu<Message> {
    summary.iter().fold(
        kentos_ui::widget::Menu::new().header("Ölçeklerin özeti"),
        |menu, r| {
            // Pressed, the value goes to the clipboard (a factor to paste into a calculation); it changes nothing.
            let number = r.value.split(" (").next().unwrap_or(&r.value).to_owned();
            menu.item(
                format!("{}: {}", r.label, r.value),
                event(Event::CopyValue(r.label.to_owned(), number)),
            )
            .detail(r.detail.clone())
        },
    )
}

impl App {
    /// The annotations at the old general height given the new one, in one
    /// step; how many followed and how many a locked layer kept are said.
    pub(crate) fn follow_annotations(&mut self, change: ScaleChange) {
        let Some(doc) = &mut self.document else {
            return;
        };
        let followed = follow_annotation_change(&mut doc.model, &change);
        if let Some(why) = followed.refused {
            self.say(Level::Warn, why);
        }
        self.said_followed(
            change.from_scale,
            change.to_scale,
            followed.written,
            followed.locked,
        );
    }

    /// How many annotations took the new height, and how many a locked layer kept.
    fn said_followed(&mut self, from: f64, to: f64, written: usize, locked: usize) {
        if written > 0 {
            let place = if from == to {
                String::new()
            } else {
                format!(" ({} → {})", scale_text(from), scale_text(to))
            };
            self.say(
                Level::Success,
                format!("Yazı yükseklikleri uyduruldu{place}: {written} nesne yeni boyunda."),
            );
        }
        if locked > 0 {
            self.say(
                Level::Warn,
                format!(
                    "Kilitli katmanlardaki {locked} nesnenin yüksekliği değişmedi; kilidi açıp ölçeği yeniden seçebilirsiniz."
                ),
            );
        }
    }

    /// The project's plot scale set to `scale` (the ribbon's Ölçek, Ölçek
    /// yaz…): with the annotations that follow it one undo step “Çizim
    /// ölçeği”; when none follows, an edit of the project and no undo step.
    pub fn set_plot_scale(&mut self, scale: f64) {
        let Some(doc) = &mut self.document else {
            return;
        };
        let from = doc.settings().plot_scale;
        if !(scale.is_finite() && scale > 0.0) || from == scale {
            return;
        }
        // Through `cad.settings.set` (docs/adr/0248 §5), which makes the annotations follow too.
        let input = SettingsSet {
            plot_scale: Some(scale),
            ..SettingsSet::default()
        };
        match settings_set::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, .. } => self.said_followed(
                from,
                scale,
                output.followed as usize,
                output.locked as usize,
            ),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => self.warn(error.message),
            CommandResult::Queued { .. } | CommandResult::Cancelled => {}
        }
    }

    pub(crate) fn plot_scale_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::CopyValue(label, value) => {
                self.say(Level::Info, format!("{label} panoya kopyalandı: {value}"));
                return iced::clipboard::write(value);
            }
            Event::Open => {
                let Some(doc) = &self.document else {
                    self.output("Açık çizim yok.");
                    return Task::none();
                };
                self.plot_scale_field = Some(kentos_processing::text::js_number(
                    doc.settings().plot_scale,
                ));
                self.show(&WINDOW);
                return Task::batch([
                    operation::focus(Id::new(FIELD)),
                    operation::select_all(Id::new(FIELD)),
                ]);
            }
            Event::Edit(t) => self.plot_scale_field = Some(t),
            Event::Submit => {
                let typed = self.plot_scale_field.as_deref().and_then(typed_plot_scale);
                if let Some(n) = typed {
                    self.plot_scale_field = None;
                    self.dialog = None;
                    self.set_plot_scale(n);
                }
            }
            Event::Close => {
                self.plot_scale_field = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    /// Ölçek yaz…'s window: 1: and the denominator, and what it will do.
    pub(crate) fn plot_scale_view(&self) -> Element<'_, Message> {
        let text = self.plot_scale_field.as_deref().unwrap_or_default();
        let now = self
            .document
            .as_ref()
            .map_or(1000.0, |d| d.settings().plot_scale);
        let typed = typed_plot_scale(text);
        let field = kentos_ui::widget::text_field("N", text)
            .id(Id::new(FIELD))
            .on_input(|t| event(Event::Edit(t)))
            .on_submit(event(Event::Submit))
            .font(typography::mono())
            .width(typography::from_default(200.0))
            .style(style::field::validated(typed.is_none()));
        let status = match typed {
            None => format!(
                "1 ile {} arasında bir tam sayı yazın.",
                crate::view::thousands(MAX_PLOT_SCALE)
            ),
            Some(n) if n == now => format!("Şimdi {}.", scale_text(now)),
            Some(n) => format!(
                "{} → {}: genel boydaki yazılar yeni ölçeğe uyar.",
                scale_text(now),
                scale_text(n)
            ),
        };
        Frame::new(TITLE)
                .push(
                    column![
                        label::caption("Model gerçek boyutunda kalır. Bu ayar yazıları ve ölçüleri boyutlandırır; pafta ölçeği ayrıdır.")
                            .style(style::text::muted),
                        row![label::mono("1:"), field]
                            .spacing(8)
                            .align_y(Center),
                        label::caption(status).style(style::text::muted),
                    ]
                    .spacing(10),
                )
                .action(words::secondary("Vazgeç", Some(event(Event::Close))))
                .action(words::primary(
                    "Tamam",
                    typed.is_some().then(|| event(Event::Submit)),
                ))
                .width(380.0)
.modal(event(Event::Close))
    }
}

#[cfg(test)]
mod tests {
    use crate::files_testing::{app_with_drawing, make_cad};

    /// 1:100 → 1:50 → undo → redo: the scale and the text that follows it go together, and the status bar's scale
    /// with them.
    #[test]
    fn undo_gives_back_the_scale_with_the_annotations_that_followed_it() {
        let mut app = app_with_drawing();
        make_cad(&mut app);
        app.set_plot_scale(100.0);
        let model = &mut app.document.as_mut().expect("a drawing").model;
        let layer = model.layers().active().to_owned();
        let text = model
            .add(
                serde_json::from_value(serde_json::json!({
                    "kind":"text","id":0,"layerId":layer,"attrs":{},"p":{"x":500.,"y":500.},"text":"T","height":0.25,"rotation":0
                }))
                .expect("a text"),
            )
            .expect("added");
        let read = |app: &crate::app::App| {
            let m = &app.document.as_ref().expect("a drawing").model;
            let h = match m.get(text) {
                Some(kentos_commands::Entity::Text(t)) => t.height,
                _ => f64::NAN,
            };
            (m.settings().plot_scale, h)
        };
        assert_eq!(read(&app), (100.0, 0.25));
        app.set_plot_scale(50.0);
        assert_eq!(read(&app), (50.0, 0.125));
        app.undo();
        assert_eq!(read(&app), (100.0, 0.25), "the scale back with the text");
        assert!(crate::files_testing::last_said(&app).contains("Çizim ölçeği"));
        app.step_history(false);
        assert_eq!(read(&app), (50.0, 0.125), "and again together");
    }
}
