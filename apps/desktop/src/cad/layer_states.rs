//! Katman durumları (docs/adr/0177 §4; the web's `app/layerStates.ts` and
//! `ui/layers/LayerStatesDialog.ts`): named records of the layers'
//! visibility, and when asked their locks and styles, kept in the project's
//! settings (`layer_states`, KCAD schema 19), by the shared rules
//! (`kentos_domain::layer_states`).
//!
//! Every change goes through `cad.layers.states` (docs/adr/0248 §3), as
//! Python's and MCP's do. Saving, updating, renaming and removing one change
//! the project's settings:
//! an edit, not an undo step; refused where the project's settings may not
//! change (a cloud project without `project.edit`). Applying one changes the
//! visibility and locks as the eye and the lock do (the tree's own changes,
//! the user's own) and the styles in one undo step “Katman durumu: <ad>”.
//!
//! The window lists the states, each with what it keeps and a mark when the
//! layers are in it now. A state is chosen by a click (its name and parts
//! come into the fields below), applied with Uygula, saved again from the
//! layers as they are with Güncelle, removed with Sil. Yeni durum kaydet saves
//! the layers as a new state under the name in Ad; Yeniden adlandır gives the
//! chosen state that name. Dışa aktar… writes the states to a file (each
//! node with its path), İçe aktar… adds a file's states, a node found by its
//! id or its path, a state whose name the project has skipped
//! (docs/adr/0311 §3). The window stays open; Kapat closes it.

use iced::widget::{Column, button, container, row};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{LayerState, LayerStatesOperation, LayersStates};
use kentos_domain::layer_states::{self, LayerStateParts};
use kentos_interaction::Level;
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Dialog as Frame, Elided};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Katman durumları, Kullanılmayanları temizle and Katman listesi (docs/adr/0177 §4–§6).
    command_row!("layer.states", |app, _id| app.open_layer_states()),
    command_row!("layer.stateSave", |app, _id| {
        app.quick_save_layer_state();
    }),
];

/// The window's title, which a trace names it by.
pub const STATES_TITLE: &str = "Katman durumları";
/// Why the layer states may not change here, as the web says it.
pub const STATES_LOCKED: &str = "Bu projede katman durumlarını değiştirme yetkiniz yok (project.edit); proje sahibinden ya da yöneticisinden isteyin.";
const NAME: &str = "Ad";
const LOCKS: &str = "Kilitler";
const STYLES: &str = "Stiller";
const APPLY: &str = "Uygula";
const UPDATE: &str = "Güncelle";
const REMOVE: &str = "Sil";
const SAVE: &str = "Yeni durum kaydet";
const RENAME: &str = "Yeniden adlandır";
const CLOSE: &str = "Kapat";
const EXPORT: &str = "Dışa aktar…";
const IMPORT: &str = "İçe aktar…";

/// What a state keeps, in words: “görünürlük”, “görünürlük ve stil”,
/// “görünürlük, kilit ve stil”.
pub fn parts_text(parts: LayerStateParts) -> String {
    let mut words = vec!["görünürlük"];
    if parts.locks {
        words.push("kilit");
    }
    if parts.styles {
        words.push("stil");
    }
    match words.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} ve {last}", rest.join(", ")),
        _ => words.join(""),
    }
}

/// The first “Durum n” no state is named (the shared rule).
pub use kentos_domain::layer_states::next_state_name;

/// The window: the chosen state and the fields below the list.
#[derive(Debug, Clone)]
pub struct Window {
    chosen: Option<String>,
    name: String,
    locks: bool,
    styles: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// A state's row: it is chosen.
    Choose(String),
    /// Applies a state: the window's Uygula, or a state of Katman durumları ▾.
    Apply(String),
    Update,
    Remove,
    Save,
    Rename,
    Name(String),
    Locks(bool),
    Styles(bool),
    /// Dışa aktar… and İçe aktar… (docs/adr/0311 §3), then the file chosen.
    Export,
    Exported(Option<std::path::PathBuf>),
    Import,
    Imported(Option<std::path::PathBuf>),
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct LayerStatesWindow;
pub static WINDOW: LayerStatesWindow = LayerStatesWindow;

impl DialogWindow for LayerStatesWindow {
    fn id(&self) -> &'static str {
        "layer_states"
    }

    fn title(&self, _app: &App) -> String {
        STATES_TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.layer_states_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.layer_states_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.layer_states_control(control)
    }

    fn closed(&self, app: &mut App) {
        app.cad.layer_states_window = None;
    }
}

impl App {
    /// Why the layer states may not change in the open drawing, or none.
    pub(crate) fn states_locked(&self) -> Option<&'static str> {
        self.tree_locked().map(|_| STATES_LOCKED)
    }

    /// The open drawing's layer states.
    pub(crate) fn layer_states(&self) -> &[LayerState] {
        self.document
            .as_ref()
            .map_or(&[], |d| d.model.settings().layer_states.as_slice())
    }

    /// Whether the drawing's layers are in the state now (the menu's mark).
    pub(crate) fn state_matches(&self, state: &LayerState) -> bool {
        self.document
            .as_ref()
            .is_some_and(|d| layer_states::matches(d.model.layers().nodes(), state))
    }

    /// Dışa aktar…: every state to `path`, through `cad.layers.states`' export.
    pub(crate) fn export_layer_states(&mut self, path: &std::path::Path) {
        let input = LayersStates::new(LayerStatesOperation::Export, None);
        let Some(done) = self.layer_states_command(input) else {
            return;
        };
        let Some(file) = done.file else {
            return;
        };
        let text = match serde_json::to_string_pretty(&file) {
            Ok(text) => text + "\n",
            Err(e) => {
                self.warn(format!("Katman durumları yazılamadı ({e})."));
                return;
            }
        };
        match std::fs::write(path, text) {
            Ok(()) => self.say(
                Level::Success,
                format!(
                    "{} katman durumu dışa aktarıldı: {}.",
                    file.states.len(),
                    path.file_name()
                        .map_or_else(String::new, |f| f.to_string_lossy().into_owned())
                ),
            ),
            Err(e) => self.warn(format!(
                "Katman durumları kaydedilemedi ({e}); başka bir klasör seçip yeniden deneyin."
            )),
        }
    }

    /// İçe aktar…: a file's states added through `cad.layers.states`' import;
    /// a state whose name the project has is skipped (said).
    pub(crate) fn import_layer_states(&mut self, path: &std::path::Path) {
        if let Some(locked) = self.states_locked() {
            self.warn(locked);
            return;
        }
        let file: kentos_commands::LayerStatesFile = match std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        {
            Ok(file) => file,
            Err(e) => {
                self.warn(format!(
                    "Dosya katman durumları dosyası olarak okunamadı ({e}). KentOS'un Dışa aktar… ile yazdığı bir .json seçin."
                ));
                return;
            }
        };
        let mut input = LayersStates::new(LayerStatesOperation::Import, None);
        input.file = Some(file);
        let Some(done) = self.layer_states_command(input) else {
            return;
        };
        let skipped = if done.skipped > 0 {
            format!(
                " Projede aynı adlı {} durum vardı; onlar atlandı.",
                done.skipped
            )
        } else {
            String::new()
        };
        let level = if done.added > 0 {
            Level::Success
        } else {
            Level::Info
        };
        self.say(
            level,
            format!("{} katman durumu içe aktarıldı.{skipped}", done.added),
        );
    }

    /// Saves the tree as a new state named `name` keeping `parts`; its id, or
    /// none when refused (said). Through `cad.layers.states` (docs/adr/0248 §3).
    pub(crate) fn save_layer_state(
        &mut self,
        name: &str,
        parts: LayerStateParts,
    ) -> Option<String> {
        if let Some(locked) = self.states_locked() {
            self.warn(locked);
            return None;
        }
        let mut input = LayersStates::new(LayerStatesOperation::Save, None);
        input.name = Some(name.trim().to_owned());
        input.locks = Some(parts.locks);
        input.styles = Some(parts.styles);
        let done = self.layer_states_command(input)?;
        self.say(
            Level::Success,
            format!(
                "“{}” katman durumu kaydedildi: {}.",
                name.trim(),
                parts_text(parts)
            ),
        );
        Some(done.state)
    }

    /// Saves the tree at once as “Durum n” with its visibility and styles
    /// (`layer.stateSave`, the panel's Yeni durum kaydet).
    pub(crate) fn quick_save_layer_state(&mut self) -> Option<String> {
        let name = next_state_name(self.layer_states());
        self.save_layer_state(
            &name,
            LayerStateParts {
                locks: false,
                styles: true,
            },
        )
    }

    /// The state `id` saved again from the tree as it is now, keeping `parts`.
    fn update_layer_state(&mut self, id: &str, parts: LayerStateParts) -> bool {
        if let Some(locked) = self.states_locked() {
            self.warn(locked);
            return false;
        }
        let Some(name) = self
            .layer_states()
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
        else {
            return false;
        };
        let mut input = LayersStates::new(LayerStatesOperation::Update, Some(id.to_owned()));
        input.locks = Some(parts.locks);
        input.styles = Some(parts.styles);
        if self.layer_states_command(input).is_none() {
            return false;
        }
        self.say(
            Level::Success,
            format!(
                "“{name}” katman durumu şimdiki hâlle güncellendi: {}.",
                parts_text(parts)
            ),
        );
        true
    }

    /// The state `id` named `name`.
    fn rename_layer_state(&mut self, id: &str, name: &str) -> bool {
        if let Some(locked) = self.states_locked() {
            self.warn(locked);
            return false;
        }
        let Some(old) = self
            .layer_states()
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
        else {
            return false;
        };
        let name = name.trim();
        if name == old {
            return true;
        }
        let mut input = LayersStates::new(LayerStatesOperation::Rename, Some(id.to_owned()));
        input.name = Some(name.to_owned());
        if self.layer_states_command(input).is_none() {
            return false;
        }
        self.say(
            Level::Success,
            format!("“{old}” katman durumunun adı “{name}” oldu."),
        );
        true
    }

    /// Removes the state `id`.
    fn remove_layer_state(&mut self, id: &str) -> bool {
        if let Some(locked) = self.states_locked() {
            self.warn(locked);
            return false;
        }
        let Some(old) = self
            .layer_states()
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
        else {
            return false;
        };
        let input = LayersStates::new(LayerStatesOperation::Remove, Some(id.to_owned()));
        if self.layer_states_command(input).is_none() {
            return false;
        }
        self.say(Level::Success, format!("“{old}” katman durumu silindi."));
        true
    }

    /// Applies the state `id`: the visibility and locks of the nodes it names
    /// that the tree still has become what it kept (the tree's own changes),
    /// their styles too in one undo step “Katman durumu: <ad>”; what it
    /// changed is said, and its nodes the drawing no longer has.
    pub(crate) fn apply_layer_state(&mut self, id: &str) {
        let Some(name) = self
            .layer_states()
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.name.clone())
        else {
            return;
        };
        let input = LayersStates::new(LayerStatesOperation::Apply, Some(id.to_owned()));
        let Some(c) = self.layer_states_command(input) else {
            return;
        };
        let mut parts = Vec::new();
        if c.visible > 0 {
            parts.push(format!("{} görünürlük", c.visible));
        }
        if c.locked > 0 {
            parts.push(format!("{} kilit", c.locked));
        }
        if c.styles > 0 {
            parts.push(format!("{} stil", c.styles));
        }
        if parts.is_empty() {
            self.say(Level::Info, format!("Katmanlar zaten “{name}” durumunda."));
        } else {
            self.say(
                Level::Success,
                format!(
                    "“{name}” katman durumu uygulandı: {} değişti.",
                    parts.join(", ")
                ),
            );
        }
        if c.missing > 0 {
            self.say(
                Level::Info,
                format!(
                    "Durumdaki {} katman ya da grup artık çizimde yok; atlandı.",
                    c.missing
                ),
            );
        }
    }

    /// Katman durumları (`layer.states`): the window.
    pub(crate) fn open_layer_states(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        self.cad.layer_states_window = Some(Window {
            chosen: None,
            name: next_state_name(self.layer_states()),
            locks: false,
            styles: true,
        });
        self.show(&WINDOW);
    }

    /// Chooses the state `id`: its name and parts come into the fields.
    fn choose_state(&mut self, id: Option<String>) {
        let state = id
            .as_deref()
            .and_then(|id| self.layer_states().iter().find(|s| s.id == id))
            .cloned();
        let Some(w) = self.cad.layer_states_window.as_mut() else {
            return;
        };
        if let Some(state) = state {
            let parts = layer_states::parts_of(&state);
            w.name = state.name;
            w.locks = parts.locks;
            w.styles = parts.styles;
        }
        w.chosen = id;
    }

    pub(crate) fn layer_states_event(&mut self, event: Event) -> Task<Message> {
        let parts = self
            .cad
            .layer_states_window
            .as_ref()
            .map(|w| LayerStateParts {
                locks: w.locks,
                styles: w.styles,
            });
        let chosen = self
            .cad
            .layer_states_window
            .as_ref()
            .and_then(|w| w.chosen.clone());
        match event {
            Event::Choose(id) => self.choose_state(Some(id)),
            Event::Apply(id) => self.apply_layer_state(&id),
            Event::Update => {
                if let (Some(id), Some(parts)) = (chosen, parts) {
                    self.update_layer_state(&id, parts);
                }
            }
            Event::Remove => {
                if let Some(id) = chosen
                    && self.remove_layer_state(&id)
                {
                    let name = next_state_name(self.layer_states());
                    if let Some(w) = self.cad.layer_states_window.as_mut() {
                        w.chosen = None;
                        w.name = name;
                    }
                }
            }
            Event::Save => {
                let name = self
                    .cad
                    .layer_states_window
                    .as_ref()
                    .map(|w| w.name.clone())
                    .unwrap_or_default();
                if let Some(parts) = parts
                    && let Some(id) = self.save_layer_state(&name, parts)
                {
                    self.choose_state(Some(id));
                }
            }
            Event::Rename => {
                let name = self
                    .cad
                    .layer_states_window
                    .as_ref()
                    .map(|w| w.name.clone())
                    .unwrap_or_default();
                if let Some(id) = chosen {
                    self.rename_layer_state(&id, &name);
                }
            }
            Event::Name(name) => {
                if let Some(w) = self.cad.layer_states_window.as_mut() {
                    w.name = name;
                }
            }
            Event::Locks(on) => {
                if let Some(w) = self.cad.layer_states_window.as_mut() {
                    w.locks = on;
                }
            }
            Event::Styles(on) => {
                if let Some(w) = self.cad.layer_states_window.as_mut() {
                    w.styles = on;
                }
            }
            Event::Export => {
                let name = self
                    .document
                    .as_ref()
                    .map_or_else(|| "cizim".to_owned(), |d| d.model.name().to_owned());
                return Task::perform(
                    async move {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Katman durumlarını dışa aktar")
                            .add_filter("Katman durumları (.json)", &["json"])
                            .set_file_name(format!("{name}-katman-durumlari.json"))
                            .save_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    |path| msg(Event::Exported(path)),
                );
            }
            Event::Exported(None) | Event::Imported(None) => {}
            Event::Exported(Some(path)) => self.export_layer_states(&path),
            Event::Import => {
                return Task::perform(
                    async move {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Katman durumlarını içe aktar")
                            .add_filter("Katman durumları (.json)", &["json"])
                            .pick_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    |path| msg(Event::Imported(path)),
                );
            }
            Event::Imported(Some(path)) => self.import_layer_states(&path),
            Event::Close => {
                self.cad.layer_states_window = None;
                self.dialog = None;
            }
        }
        // A state the window had chosen and that is gone (removed elsewhere) is chosen no more.
        let gone = self
            .cad
            .layer_states_window
            .as_ref()
            .and_then(|w| w.chosen.clone())
            .is_some_and(|id| !self.layer_states().iter().any(|s| s.id == id));
        if gone && let Some(w) = self.cad.layer_states_window.as_mut() {
            w.chosen = None;
        }
        Task::none()
    }

    pub(crate) fn layer_states_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.cad.layer_states_window else {
            return iced::widget::text("").into();
        };
        let locked = self.states_locked();
        let chosen = w.chosen.as_deref();
        let mut list = Column::new().spacing(1).padding(2);
        if self.layer_states().is_empty() {
            list = list.push(
                container(label::caption(
                    "Kayıtlı durum yok. Aşağıya bir ad yazıp Yeni durum kaydet’e basın.",
                ))
                .padding(10),
            );
        }
        for state in self.layer_states() {
            let now = self.state_matches(state);
            let mark: Element<'_, Message> = if now {
                icon(Icon::Check).size(14.0).tone(Tone::Accent).into()
            } else {
                iced::widget::text("").into()
            };
            let name = Elided::new(state.name.clone())
                .size(typography::body())
                .font(typography::ui())
                .width(Fill);
            let parts = label::caption(parts_text(layer_states::parts_of(state))).style(
                |theme: &iced::Theme| iced::widget::text::Style {
                    color: Some(Tokens::of(theme).muted),
                },
            );
            let face = row![container(mark).width(typography::scaled(18.0)), name, parts]
                .spacing(6)
                .align_y(Center);
            list = list.push(
                button(face)
                    .on_press(msg(Event::Choose(state.id.clone())))
                    .padding([4, 8])
                    .width(Fill)
                    .style(style::button::row(chosen == Some(state.id.as_str()))),
            );
        }
        let list = container(iced::widget::scrollable(list).height(typography::scaled(180.0)))
            .style(style::container::field_box)
            .width(Fill);
        let editable = locked.is_none();
        let actions = row![
            words::secondary(APPLY, chosen.map(|id| msg(Event::Apply(id.to_owned())))),
            words::secondary(
                UPDATE,
                chosen.filter(|_| editable).map(|_| msg(Event::Update))
            ),
            words::secondary(
                REMOVE,
                chosen.filter(|_| editable).map(|_| msg(Event::Remove))
            ),
            iced::widget::Space::new().width(Fill),
            words::secondary(
                EXPORT,
                (!self.layer_states().is_empty()).then(|| msg(Event::Export))
            ),
            words::secondary(IMPORT, editable.then(|| msg(Event::Import))),
        ]
        .spacing(8);
        let name =
            kentos_ui::widget::text_field("Durumun adı", &w.name).on_input(|t| msg(Event::Name(t)));
        let checks = row![
            words::check(w.locks, LOCKS, Some(msg(Event::Locks(!w.locks)))),
            words::check(w.styles, STYLES, Some(msg(Event::Styles(!w.styles)))),
        ]
        .spacing(18);
        let saving = row![
            words::primary(SAVE, editable.then(|| msg(Event::Save))),
            words::secondary(
                RENAME,
                chosen.filter(|_| editable).map(|_| msg(Event::Rename))
            ),
        ]
        .spacing(8);
        let mut body = Column::new().spacing(12);
        if let Some(why) = locked {
            body = body.push(words::summary(vec![words::text_line(Kind::Warn, why)]));
        }
        let body = body
            .push(words::field("Kayıtlı durumlar", list, None))
            .push(actions)
            .push(words::field(NAME, name, None))
            .push(words::field(
                "Kaydedilecekler",
                checks,
                Some("Görünürlük, dondurma ve yazdırma her durumda kaydedilir.".to_owned()),
            ))
            .push(saving);
        Frame::new(STATES_TITLE)
            .push(body)
            .action(words::secondary(CLOSE, Some(msg(Event::Close))))
            .width(520.0)
            .modal(msg(Event::Close))
    }

    /// The window's controls by their words (a trace's `dialog` step): a
    /// state's row by its name, Ad, Kilitler, Stiller and the buttons.
    pub(crate) fn layer_states_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.cad.layer_states_window else {
            return Err(format!("{STATES_TITLE} penceresi açık değil"));
        };
        let editable = self.states_locked().is_none();
        let chosen = w.chosen.clone();
        Ok(match control {
            Control::Fill(NAME, text) => Some(msg(Event::Name(text.to_owned()))),
            Control::Check(LOCKS, on) => (w.locks != on).then(|| msg(Event::Locks(on))),
            Control::Check(STYLES, on) => (w.styles != on).then(|| msg(Event::Styles(on))),
            Control::Press(APPLY) => chosen.map(|id| msg(Event::Apply(id))),
            Control::Press(UPDATE) => chosen.filter(|_| editable).map(|_| msg(Event::Update)),
            Control::Press(REMOVE) => chosen.filter(|_| editable).map(|_| msg(Event::Remove)),
            Control::Press(SAVE) => editable.then(|| msg(Event::Save)),
            Control::Press(RENAME) => chosen.filter(|_| editable).map(|_| msg(Event::Rename)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(EXPORT) => Some(msg(Event::Export)),
            Control::Press(IMPORT) => editable.then(|| msg(Event::Import)),
            Control::Press(words) => match self.layer_states().iter().find(|s| s.name == words) {
                Some(s) => Some(msg(Event::Choose(s.id.clone()))),
                None => {
                    return Err(format!(
                        "“{STATES_TITLE}” penceresinde “{words}” düğmesi yok"
                    ));
                }
            },
            other => return Err(format!("“{STATES_TITLE}” penceresinde {other} yok")),
        })
    }
}

#[cfg(test)]
mod tests {
    use kentos_domain::layer_states::LayerStateParts;

    use crate::files_testing::{app_with_drawing, last_said};

    #[test]
    fn the_parts_are_said_as_the_web_says_them() {
        let text = |locks, styles| super::parts_text(LayerStateParts { locks, styles });
        assert_eq!(text(false, false), "görünürlük");
        assert_eq!(text(false, true), "görünürlük ve stil");
        assert_eq!(text(true, false), "görünürlük ve kilit");
        assert_eq!(text(true, true), "görünürlük, kilit ve stil");
    }

    /// The sample drawing: Kadastro / Parsel (active), Kadastro / Bina
    /// (locked), Çizim (hidden).
    #[test]
    fn a_state_keeps_the_styles_and_gives_them_back_in_one_undo_step() {
        let mut app = app_with_drawing();
        let parts = LayerStateParts {
            locks: true,
            styles: true,
        };
        let id = app.save_layer_state("İlk hâl", parts).expect("saved");
        assert_eq!(
            last_said(&app),
            "“İlk hâl” katman durumu kaydedildi: görünürlük, kilit ve stil."
        );
        let doc = &mut app.document.as_mut().expect("a drawing").model;
        let parsel = doc.layers().nodes()[0].children[0].id.clone();
        let mut style = doc.layers().get(&parsel).expect("Parsel").style.clone();
        let before = style.clone();
        style.color = "#4F8EF7".to_owned();
        doc.set_layer_style(&parsel, style, "Katman stili");
        doc.toggle_layer_locked(&parsel);
        let _ = app.update(crate::layer_states::msg(super::Event::Apply(id)));
        assert_eq!(
            last_said(&app),
            "“İlk hâl” katman durumu uygulandı: 1 kilit, 1 stil değişti."
        );
        let doc = &mut app.document.as_mut().expect("a drawing").model;
        assert_eq!(doc.layers().get(&parsel).expect("Parsel").style, before);
        assert!(!doc.layers().get(&parsel).expect("Parsel").locked);
        // The styles came back in one undo step of the state's name.
        assert_eq!(doc.undo().as_deref(), Some("Katman durumu: İlk hâl"));
        // The name may not be taken twice.
        assert!(app.save_layer_state(" İlk hâl ", parts).is_none());
        assert_eq!(
            last_said(&app),
            "“İlk hâl” adında bir katman durumu var; başka bir ad yazın ya da o durumu seçip Güncelle'ye basın."
        );
    }
}
