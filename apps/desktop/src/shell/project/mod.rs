//! Yeni proje (new.rs) and Proje ayarları (settings.rs). A new project replaces the drawing on screen; unsaved work is
//! asked about first. Project settings are assigned to the drawing: an edit, not an undo step, and a new coordinate
//! system is assigned, never a transformation of the coordinates (CLAUDE.md §5).

pub mod arch;
pub mod new;
pub mod plan_notes;
mod scale;
pub mod settings;
mod unit_change;
mod variables;

use iced::widget::{Column, column, container, row, text};
use iced::{Center, Element, Fill, Task};
use kentos_ui::label;
use kentos_ui::theme::typography;

use crate::app::{App, Message};

/// The window as the shell knows it (dialogs.rs).
pub static PROJECT: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("project", "Project", App::project_view)
        .closing(|app| app.project_dismissed());

/// The open project window.
#[derive(Debug)]
pub enum Window {
    Settings(Box<settings::State>),
}

#[derive(Debug, Clone)]
pub enum Event {
    Settings(settings::Event),
    Close,
}

fn message(event: Event) -> Message {
    Message::Project(Box::new(event))
}

pub use settings::Event as SettingsEvent;

/// A Proje ayarları event as the app's message.
pub fn settings_message(e: SettingsEvent) -> Message {
    message(Event::Settings(e))
}

/// The web command ids this module runs; Koordinat sistemi… is Proje
/// ayarları on its coordinate system page (the web's `openProjectSettings('crs')`).
pub const COMMANDS: [&str; 4] = ["file.new", "file.settings", "crs.set", "arch.settings"];
/// Their rows: this file's dispatcher takes each (command_rows.rs).
pub(crate) static ROWS: [crate::command_rows::CommandRow; COMMANDS.len()] =
    crate::command_rows::all(&COMMANDS, |app, id| app.project_command(id));

impl App {
    pub fn project_command(&mut self, id: &'static str) -> Task<Message> {
        match id {
            "file.new" => return self.new_project(),
            "file.settings" | "crs.set" | "arch.settings" => match &self.document {
                Some(doc) => {
                    let mut state = settings::State::new(doc);
                    if id == "crs.set" {
                        state.section = settings::Section::Crs;
                    }
                    // Katlar: Mimari's page (docs/adr/0339 §6).
                    if id == "arch.settings" {
                        state.section = settings::Section::Arch;
                    }
                    self.open_project_window(Window::Settings(Box::new(state)));
                }
                None => self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O)."),
            },
            _ => self.no_handler(id),
        }
        Task::none()
    }

    fn open_project_window(&mut self, window: Window) {
        self.project = Some(window);
        self.show(&PROJECT);
    }

    pub(crate) fn project_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Settings(e) => self.project_settings_event(e),
            Event::Close => {
                self.close_project_window();
                Task::none()
            }
        }
    }

    pub(crate) fn close_project_window(&mut self) {
        self.project = None;
        if self.shows(&PROJECT) {
            self.dialog = None;
        }
    }

    /// Esc or × closed the project window (its state goes): the question over Proje ayarları closes first.
    pub(crate) fn project_dismissed(&mut self) {
        if let Some(Window::Settings(s)) = &mut self.project
            && s.dismiss_inner()
        {
            self.show(&PROJECT);
            return;
        }
        self.project = None;
    }

    pub(crate) fn project_view(&self) -> Element<'_, Message> {
        match &self.project {
            Some(Window::Settings(s)) => self.project_settings_view(s),
            None => text("").into(),
        }
    }
}

/// A drawing typeface's name; a project that names none draws in Barlow.
pub fn font_label(font: Option<kentos_commands::DrawingFont>) -> &'static str {
    font.unwrap_or(kentos_commands::DrawingFont::Barlow).label()
}

/// A plot scale as every readout writes it (docs/adr/9365): `1:1000`, `1:25 000`.
pub fn scale_label(scale: f64) -> String {
    kentos_project::scales::scale_text(scale.round())
}

/// A titled group of a window.
fn group<'a, M: 'a>(title: &'a str, content: impl Into<Element<'a, M>>) -> Element<'a, M> {
    column![
        text(title)
            .font(typography::ui_strong())
            .size(typography::body()),
        content.into()
    ]
    .spacing(8)
    .into()
}

/// A labelled row: the name and what it does on the left, the control on the right.
fn setting<'a, M: 'a>(
    name: &'a str,
    hint: Option<&'a str>,
    control: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let mut words = Column::new().spacing(2).push(label::body(name));
    if let Some(hint) = hint {
        words = words.push(label::caption(hint));
    }
    row![container(words).width(Fill), control.into()]
        .spacing(16)
        .align_y(Center)
        .into()
}

#[cfg(test)]
mod tests {
    use kentos_commands::{AreaUnit, DrawingUnit};

    use super::Event;
    use super::settings::Event as Settings;
    use crate::app::{App, Dialog, Message};
    use crate::files_testing::{app_with_drawing, last_said};

    fn send(app: &mut App, event: Event) {
        let _ = app.update(Message::Project(Box::new(event)));
    }

    /// Made on the start screen, before the drawing area has its size, a new
    /// project opens on its sheet at its scale once the area has it (it
    /// opened at about 1:500 000, docs/adr/0165 §3).
    #[test]
    fn a_new_project_made_before_the_area_has_its_size_opens_at_its_scale() {
        use iced::{Point, Rectangle, Size};

        let (mut app, _) = App::boot(None);
        let _ = app.update(Message::Run("file.new"));
        assert!(app.document.is_some());
        let _ = app.update(Message::Viewport(crate::viewport::Event::Resized(
            Rectangle::new(Point::ORIGIN, Size::new(1000.0, 750.0)),
        )));
        // An A3 sheet at 1:100 (42 × 29.7 m) fills the area inside its 48 px margins: 904 px across, 42 m.
        let scale = app.viewport.camera.scale;
        assert!((scale - 904.0 / 42.0).abs() < 1e-9, "{scale}");
    }

    #[test]
    fn unsaved_work_is_asked_about_before_a_new_project() {
        let mut app = app_with_drawing();
        let layer = app.document.as_ref().expect("open").layers()[0].id.clone();
        let _ = app.update(Message::LayerLocked(layer));
        assert!(app.document.as_ref().expect("open").dirty());
        let _ = app.update(Message::Run("file.new"));
        assert!(matches!(app.dialog, Some(Dialog::Unsaved(_))));
        let _ = app.update(Message::DialogClosed);
        assert_eq!(app.dialog, None);
        let name = |app: &App| app.document.as_ref().expect("open").name().to_owned();
        assert_eq!(name(&app), "Örnek pafta.kcad");
        // Asked again, and this time the work is left.
        let _ = app.update(Message::Run("file.new"));
        let _ = app.update(Message::DialogConfirmed);
        assert_eq!(name(&app), "Yeni proje");
        assert_eq!(app.shown_tab(), "arch");
    }

    /// Pictures of the windows for the owner, dark and light, written to
    /// `.run/shots` (never committed); not run by default:
    ///
    /// ```text
    /// cargo test -p kentos-desktop project::tests::screens -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        use iced::Size;
        use kentos_ui::snapshot::Snapshot;

        use super::settings::Section;

        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        let picture = |app: &mut App, name: &str| {
            let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(app, App::view, &mut update);
            let _ = snapshot.render(app.view(), &app.theme());
            let file = out.join(format!("{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        };
        for mode in ["dark", "light"] {
            let mut app = app_with_drawing();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
            app.apply_settings();
            let _ = app.update(Message::Run("file.settings"));
            picture(&mut app, &format!("proje-{mode}-2-ayarlar-genel"));
            send(&mut app, Event::Settings(Settings::Section(Section::Crs)));
            send(&mut app, Event::Settings(Settings::Crs(2322)));
            picture(&mut app, &format!("proje-{mode}-3-ayarlar-sistem"));
            send(&mut app, Event::Settings(Settings::Section(Section::Units)));
            send(
                &mut app,
                Event::Settings(Settings::AreaUnit(AreaUnit::Donum)),
            );
            picture(&mut app, &format!("proje-{mode}-4-ayarlar-birimler"));
            send(&mut app, Event::Close);
            // A new project turned to millimetres, then a plate 120 × 80 mm with a hole, selected.
            let _ = app.update(Message::Run("file.new"));
            if matches!(app.dialog, Some(Dialog::Unsaved(_))) {
                let _ = app.update(Message::DialogConfirmed);
            }
            let _ = app.update(Message::Run("file.settings"));
            send(&mut app, Event::Settings(Settings::Section(Section::Units)));
            send(
                &mut app,
                Event::Settings(Settings::DrawingUnit(DrawingUnit::Mm)),
            );
            picture(&mut app, &format!("proje-{mode}-6-yerel-birim"));
            send(&mut app, Event::Settings(Settings::Save));
            let plate = local_plate(&mut app);
            app.selection.set(vec![plate]);
            let _ = app.update(Message::Run("view.zoomSelection"));
            // Genel closed, so that the plate's measures show.
            let _ = app.update(Message::Cad(crate::cad::Event::Properties(
                crate::properties::Event::Toggle("general"),
            )));
            picture(&mut app, &format!("proje-{mode}-7-yerel-cizim"));
        }
    }

    /// A plate 120 × 80 mm with a hole of 25 mm radius at the origin of a
    /// local drawing (kept in metres); the plate's slot.
    fn local_plate(app: &mut App) -> kentos_domain::Slot {
        use kentos_commands::{CircleEntity, Entity, EntityBase, PathEntity, Vec2};
        let base = || EntityBase {
            look: Default::default(),
            id: 0,
            layer_id: app
                .document
                .as_ref()
                .expect("open")
                .model
                .layers()
                .active()
                .to_owned(),
            color: None,
            attrs: Default::default(),
            label: None,
            symbol: None,
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        };
        let pts = [(0.0, 0.0), (0.12, 0.0), (0.12, 0.08), (0.0, 0.08)];
        let plate = Entity::Polygon(PathEntity {
            space_separator: None,
            ms: None,
            base: base(),
            pts: pts.iter().map(|&(x, y)| Vec2 { x, y }).collect(),
            bulges: None,
            holes: None,
            zs: None,
            parts: None,
            closed: false,
            widths: None,
        });
        let hole = Entity::Circle(CircleEntity {
            base: base(),
            c: Vec2 { x: 0.06, y: 0.04 },
            r: 0.025,
            z: None,
        });
        let model = &mut app.document.as_mut().expect("open").model;
        let slot = model.add(plate).expect("a slot");
        model.add(hole).expect("a slot");
        slot
    }

    #[test]
    fn project_settings_work_on_a_draft_and_kaydet_assigns_them() {
        let mut app = app_with_drawing();
        let before = app.document.as_ref().expect("open").settings().clone();
        let _ = app.update(Message::Run("file.settings"));
        send(&mut app, Event::Settings(Settings::Name("Pafta 12".into())));
        send(
            &mut app,
            Event::Settings(Settings::AreaUnit(AreaUnit::Donum)),
        );
        send(&mut app, Event::Settings(Settings::Crs(5255)));
        assert_eq!(
            app.document.as_ref().expect("open").settings(),
            &before,
            "nothing before Kaydet"
        );
        send(&mut app, Event::Close);
        assert_eq!(
            app.document.as_ref().expect("open").settings(),
            &before,
            "Vazgeç changes nothing"
        );

        let _ = app.update(Message::Run("file.settings"));
        send(&mut app, Event::Settings(Settings::Name("Pafta 12".into())));
        send(
            &mut app,
            Event::Settings(Settings::AreaUnit(AreaUnit::Donum)),
        );
        send(&mut app, Event::Settings(Settings::Crs(5255)));
        send(&mut app, Event::Settings(Settings::Save));
        let doc = app.document.as_ref().expect("open");
        assert_eq!(doc.name(), "Pafta 12");
        assert_eq!(doc.settings().area_unit, AreaUnit::Donum);
        assert_eq!(doc.settings().srid, 5255);
        assert!(doc.dirty() && !doc.model.can_undo());
        assert_eq!(
            last_said(&app),
            "Proje ayarları kaydedildi. Proje dosyasıyla birlikte saklanacak."
        );
        assert!(app.log.lines().any(|l| l.text
            == "Proje koordinat sistemi TUREF / TM33 (EPSG:5255) olarak atandı. Koordinat değerleri değiştirilmedi."));
    }
}
