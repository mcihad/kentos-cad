//! Şablonlar (the web's `ui/templates/TemplatesPanel.ts`, docs/adr/0176 §4):
//! the style library's object templates in the dock's upper slot, a tab
//! beside Katmanlar, İşlemler and Bloklar. The templates are grouped by their
//! categories (`object_template::listed`, the web's `listTemplates`), each row
//! its picture, its name and what it draws where (“Kapalı alan · Kadastro /
//! Parsel”); the last used ones come first while nothing is searched, and the
//! one being drawn with is marked. A press draws with the template
//! (templates.rs); ↓ in the search gives the list the keys, ↑ ↓ choose and
//! Enter draws. The drawing then has the keyboard. A group's row opens and
//! closes it. The row's menu draws, shows the template in the Stil
//! yöneticisi, copies it to Kitaplığım or the project and deletes it from an
//! editable source, asked first: the library keeps no undo.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use iced::keyboard::key::Named;
use iced::widget::{Column, button, column, container, row, text, tooltip};
use iced::{Center, Element, Fill, Task, Theme};
use kentos_native_style::library::{ItemKind, Source};
use kentos_native_style::object_template::{listed, tool_label};
use kentos_ui::icon::{Icon, icon};
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{ContextMenu, Menu, SearchBox, Tip, VirtualList, tip};
use kentos_ui::{label, style};
use serde_json::{Value, json};

use crate::app::{App, Dialog, Message, Panel};
use crate::command_rows::{CommandRow, command_row};
use crate::keys::KeyPress;
use crate::style::manager::details::symbol_of_item;
use crate::style::thumbs::Look;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Şablonla çiz without a template: the Şablonlar panel, to choose one (templates_panel.rs).
    command_row!("template.draw", |app, _id| app.show_templates_panel()),
    command_row!("template.panel", |app, _id| app.show_templates_panel()),
    command_row!("template.apply", |app, _id| app.show_templates_panel()),
];

/// The search box's id.
const SEARCH: &str = "sablon-ara";
/// A row's height and a picture's side, at the body text's size (the web's 40 and 30 px).
const ROW: f32 = 40.0;
const THUMB: f32 = 30.0;
/// How many last used templates the panel shows first.
pub(crate) const RECENT: usize = 5;
/// The recent group's key: no category path joins to it.
const RECENT_KEY: &str = "\u{1}son";
const FAVORITES_KEY: &str = "\u{1}favoriler";
const PERSONAL_FILE: &str = "sablon-paleti.json";
const FAVORITE_LIMIT: usize = 100;

/// The user's palette choices. Keys include the library source, and project
/// templates include the project id so another drawing cannot reuse its id.
#[derive(Debug, Default)]
struct Personal {
    path: Option<PathBuf>,
    favorites: Vec<String>,
    recent: Vec<String>,
}

impl Personal {
    fn open(folder: &Path) -> (Self, Option<String>) {
        let path = folder.join(PERSONAL_FILE);
        let (favorites, recent) = match std::fs::read_to_string(&path) {
            Ok(text) => {
                if serde_json::from_str::<Value>(&text)
                    .ok()
                    .and_then(|value| value.get("version").and_then(Value::as_u64))
                    != Some(1)
                {
                    return (
                        Self::default(),
                        Some(format!(
                            "Şablon paleti okunamadı: {}. Dosya korunuyor; bu oturumdaki favoriler kaydedilmeyecek.",
                            path.display()
                        )),
                    );
                }
                Self::read(&text)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (Vec::new(), Vec::new()),
            Err(error) => {
                return (
                    Self::default(),
                    Some(format!(
                        "Şablon paleti okunamadı: {}: {error}. Dosya korunuyor; bu oturumdaki favoriler kaydedilmeyecek.",
                        path.display()
                    )),
                );
            }
        };
        (
            Self {
                path: Some(path),
                favorites,
                recent,
            },
            None,
        )
    }

    fn read(text: &str) -> (Vec<String>, Vec<String>) {
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            return (Vec::new(), Vec::new());
        };
        if value.get("version").and_then(Value::as_u64) != Some(1) {
            return (Vec::new(), Vec::new());
        }
        let ids = |key: &str, limit: usize| {
            let mut found = BTreeSet::new();
            value
                .get(key)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|id| !id.is_empty() && id.len() <= 512)
                .filter(|id| found.insert((*id).to_owned()))
                .take(limit)
                .map(str::to_owned)
                .collect()
        };
        (ids("favorites", FAVORITE_LIMIT), ids("recent", RECENT))
    }

    fn save(&self) -> std::io::Result<()> {
        let Some(path) = &self.path else {
            return Ok(());
        };
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let partial = path.with_extension("json.yaziliyor");
        let content = serde_json::to_vec_pretty(&json!({
            "version": 1,
            "favorites": self.favorites,
            "recent": self.recent,
        }))?;
        std::fs::write(&partial, content)?;
        std::fs::rename(partial, path)
    }

    fn used(&mut self, id: &str) -> std::io::Result<()> {
        self.recent.retain(|old| old != id);
        self.recent.insert(0, id.to_owned());
        self.recent.truncate(RECENT);
        self.save()
    }

    fn toggle(&mut self, id: &str) -> std::io::Result<()> {
        if self.favorites.iter().any(|old| old == id) {
            self.favorites.retain(|old| old != id);
        } else {
            if self.favorites.len() >= FAVORITE_LIMIT {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "En fazla 100 şablon favoriye eklenebilir",
                ));
            }
            self.favorites.push(id.to_owned());
        }
        self.save()
    }
}

/// What the panel keeps while the app runs.
#[derive(Debug, Default)]
pub struct PanelState {
    query: String,
    /// The row the keys chose, by its key (`group\0id`).
    focused: Option<String>,
    /// Groups closed by hand, by key.
    closed: BTreeSet<String>,
    /// The template Sil asks about: its id and name (`Dialog::RemoveTemplate`).
    pub(crate) deleting: Option<(String, String)>,
    /// Whether the list has the keyboard (↓ in the search).
    pub(crate) keyboard: bool,
    personal: Personal,
}

impl PanelState {
    /// The search's text.
    pub(crate) fn query(&self) -> &str {
        &self.query
    }

    pub(crate) fn open_personal(&mut self, folder: &Path) -> Option<String> {
        let (personal, problem) = Personal::open(folder);
        self.personal = personal;
        problem
    }

    pub(crate) fn used(&mut self, id: &str) -> std::io::Result<()> {
        self.personal.used(id)
    }

    pub(crate) fn recent(&self) -> &[String] {
        &self.personal.recent
    }

    pub(crate) fn favorites(&self) -> &[String] {
        &self.personal.favorites
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Search(String),
    /// ↓ in the search: the list takes the keys, its first template chosen.
    Down,
    /// A group's row: opens or closes it.
    Toggle(String),
    /// A template's row pressed: draws with it.
    Draw(String),
    /// Stil yöneticisinde göster.
    Show(String),
    /// Düzenle (a system template's copy): Şablon düzenleyici (template_editor.rs).
    Edit(String),
    Copy(String, Source),
    Remove(String),
    Favorite(String),
    /// An office palette's tool pressed, by its key (docs/adr/1014); a user's own by `kendi:<i>`.
    Tool(String),
    /// ★ on an office tool (docs/adr/1016).
    ToolFavorite(String),
    /// Son komutu araç yap (docs/adr/1016).
    ToolFromLast,
}

fn msg(event: Event) -> Message {
    Message::Cad(crate::cad::Event::TemplateWork(
        crate::template_work::Event::TemplatesPanel(event),
    ))
}

/// A listed row: a group, or a template under one.
enum Line {
    Group {
        key: String,
        label: String,
        count: usize,
        open: bool,
    },
    Template {
        key: String,
        id: String,
    },
}

/// What a template draws where: “Kapalı alan · Kadastro / Parsel”.
pub(crate) fn template_where(template: &Value) -> String {
    let tool = template.get("tool").and_then(Value::as_str).unwrap_or("");
    let layer = template.get("layer");
    let mut parts: Vec<&str> = layer
        .and_then(|l| l.get("path"))
        .and_then(Value::as_array)
        .map(|p| p.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if let Some(name) = layer.and_then(|l| l.get("name")).and_then(Value::as_str) {
        parts.push(name);
    }
    format!("{} · {}", tool_label(tool), parts.join(" / "))
}

/// Where an item lives, as the Stil yöneticisi says it.
fn source_text(source: Source) -> &'static str {
    match source {
        Source::System => "Sistem",
        Source::User => "Kitaplığım",
        Source::Project => "Proje",
    }
}

impl App {
    /// Stable key for a template in its source. A project template is scoped
    /// to the persistent drawing id, even when the file moves on disk.
    pub(crate) fn personal_template_key(&self, id: &str) -> Option<String> {
        let (item, source) = self.cad.styles.library.get(id)?;
        if item.kind() != ItemKind::Template {
            return None;
        }
        Some(match source {
            Source::System => format!("system:{id}"),
            Source::User => format!("user:{id}"),
            Source::Project => format!(
                "project:{}:{id}",
                self.document.as_ref()?.model.project_id()?
            ),
        })
    }

    /// Resolve a saved key only in its original source. Old unscoped entries
    /// can follow system/user templates, never an ambiguous project item.
    pub(crate) fn personal_template_id<'a>(&self, key: &'a str) -> Option<&'a str> {
        let id = if let Some(id) = key
            .strip_prefix("system:")
            .or_else(|| key.strip_prefix("user:"))
        {
            id
        } else if let Some(rest) = key.strip_prefix("project:") {
            rest.split_once(':')?.1
        } else {
            let (item, source) = self.cad.styles.library.get(key)?;
            return (source != Source::Project && item.kind() == ItemKind::Template).then_some(key);
        };
        (self.personal_template_key(id).as_deref() == Some(key)).then_some(id)
    }

    /// The rows as listed now: the last used templates while nothing is
    /// searched, then the groups the library's list gives, each followed by
    /// its templates when it is open.
    fn template_lines(&self) -> Vec<Line> {
        let lib = &self.cad.styles.library;
        let state = &self.cad.template_work.templates_panel;
        let mut lines = Vec::new();
        let mut push = |key: String, label: String, ids: Vec<String>| {
            let open = !state.closed.contains(&key);
            lines.push(Line::Group {
                key: key.clone(),
                label,
                count: ids.len(),
                open,
            });
            if open {
                lines.extend(ids.into_iter().map(|id| Line::Template {
                    key: format!("{key}\0{id}"),
                    id,
                }));
            }
        };
        if state.query.trim().is_empty() {
            let favorites: Vec<String> = state
                .personal
                .favorites
                .iter()
                .filter_map(|key| self.personal_template_id(key).map(str::to_owned))
                .collect();
            if !favorites.is_empty() {
                push(FAVORITES_KEY.to_owned(), "Favoriler".to_owned(), favorites);
            }
            let recent: Vec<String> = state
                .personal
                .recent
                .iter()
                .filter_map(|key| self.personal_template_id(key).map(str::to_owned))
                .collect();
            if !recent.is_empty() {
                push(
                    RECENT_KEY.to_owned(),
                    "Son kullanılanlar".to_owned(),
                    recent,
                );
            }
        }
        for group in listed(lib, &state.query) {
            let key = group.path.join("\0");
            let label = if group.path.is_empty() {
                "Kategorisiz".to_owned()
            } else {
                group.path.join(" / ")
            };
            push(
                key,
                label,
                group.items.into_iter().map(|(id, _)| id).collect(),
            );
        }
        lines
    }

    /// `template.panel`: the dock shows the Şablonlar tab.
    pub(crate) fn show_templates_panel(&mut self) -> Task<Message> {
        // The bound standards' palettes, read as the panel opens (docs/adr/1014).
        self.read_office_palettes();
        if !self.right_panel_shown() {
            self.toggle_right_panel();
        }
        self.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::Templates,
            ));
        iced::widget::operation::focus(SEARCH)
    }

    pub(crate) fn templates_panel_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Search(text) => {
                self.cad.template_work.templates_panel.query = text;
                self.cad.template_work.templates_panel.keyboard = false;
            }
            Event::Down => {
                let first = self.template_lines().into_iter().find_map(|l| match l {
                    Line::Template { key, .. } => Some(key),
                    Line::Group { .. } => None,
                });
                if let Some(key) = first {
                    self.cad.template_work.templates_panel.focused = Some(key);
                    self.cad.template_work.templates_panel.keyboard = true;
                    self.layers_keyboard = false;
                    self.cad.blocks_panel.keyboard = false;
                    self.cad.vertices.keyboard = false;
                    return crate::input::release_keyboard();
                }
            }
            Event::Toggle(key) => {
                if !self.cad.template_work.templates_panel.closed.remove(&key) {
                    self.cad.template_work.templates_panel.closed.insert(key);
                }
            }
            Event::Draw(id) => return self.template_pressed(&id),
            Event::Show(id) => return self.open_style_manager(None, Some(id)),
            Event::Edit(id) => return self.open_template_editor(Some(&id), None),
            Event::Copy(id, to) => self.copy_template(&id, to),
            Event::Remove(id) => self.ask_remove_template(&id),
            Event::Tool(key) => return self.run_palette_tool(&key),
            Event::ToolFavorite(key) => self.toggle_tool_favorite(&key),
            Event::ToolFromLast => self.tool_from_last_call(),
            Event::Favorite(id) => {
                if let Some(key) = self.personal_template_key(&id)
                    && let Err(error) = self.cad.template_work.templates_panel.personal.toggle(&key)
                {
                    self.warn(format!("Şablon favorileri kaydedilemedi: {error}"));
                }
            }
        }
        Task::none()
    }

    /// A template's row pressed, or Enter on it: the drawing takes the keys.
    fn template_pressed(&mut self, id: &str) -> Task<Message> {
        self.cad.template_work.templates_panel.keyboard = false;
        let task = self.draw_template(id);
        if self.session.is_running() {
            return Task::batch([task, crate::input::release_keyboard()]);
        }
        task
    }

    fn copy_template(&mut self, id: &str, to: Source) {
        if to == Source::Project && self.document.is_none() {
            return self
                .warn("Açık çizim yok: proje kitaplığına ancak bir çizim açıkken kopyalanır.");
        }
        let name = self
            .cad
            .styles
            .library
            .get(id)
            .map_or_else(String::new, |(i, _)| i.name().to_owned());
        match self.cad.styles.library.copy(id, to, None, None) {
            Ok(_) => {
                self.library_changed(to);
                let whose = if to == Source::User {
                    "Kitaplığım"
                } else {
                    "Proje"
                };
                self.output(format!("“{name}” {whose} kitaplığına kopyalandı."));
            }
            Err(e) => self.warn(e),
        }
    }

    /// Sil (and Delete on a row): asked first, the library keeping no undo.
    fn ask_remove_template(&mut self, id: &str) {
        let Some((item, source)) = self.cad.styles.library.get(id) else {
            return;
        };
        if !source.editable() {
            return self
                .warn("Sistem şablonu silinmez; kopyasını Kitaplığım’a alıp onu düzenleyin.");
        }
        self.cad.template_work.templates_panel.deleting =
            Some((id.to_owned(), item.name().to_owned()));
        self.dialog = Some(Dialog::Cad(crate::cad::CadDialogKind::TemplateWork(
            crate::template_work::TemplateDialogKind::RemoveTemplate,
        )));
    }

    /// The question's Sil: the template goes from its library.
    pub(crate) fn remove_template(&mut self) {
        let Some((id, name)) = self.cad.template_work.templates_panel.deleting.take() else {
            return;
        };
        match self.cad.styles.library.remove(&id) {
            Ok(source) => {
                self.library_changed(source);
                self.output(format!("“{name}” silindi."));
            }
            Err(e) => self.warn(e),
        }
    }

    /// The question Sil asks.
    pub(crate) fn remove_template_question(&self) -> Element<'_, Message> {
        let (id, name) = self
            .cad
            .template_work
            .templates_panel
            .deleting
            .clone()
            .unwrap_or_default();
        let whose = match self.cad.styles.library.get(&id).map(|(_, s)| s) {
            Some(Source::Project) => "projenin kitaplığından",
            _ => "Kitaplığım’dan",
        };
        kentos_ui::widget::overlay::modal(
            kentos_ui::widget::Confirm::new(
                "Kitaplıktan sil",
                Message::DialogConfirmed,
                Message::DialogClosed,
            )
            .message(format!("“{name}” {whose} silinsin mi? Bu geri alınamaz."))
            .confirm("Sil")
            .destructive(),
            Message::DialogClosed,
        )
    }

    /// The list's keys while it has the keyboard: ↑ ↓ choose, Enter draws,
    /// Delete deletes, Esc gives the keyboard back to the drawing.
    pub(crate) fn templates_key(&mut self, press: &KeyPress) -> Option<Task<Message>> {
        let rows: Vec<(String, String)> = self
            .template_lines()
            .into_iter()
            .filter_map(|l| match l {
                Line::Template { key, id } => Some((key, id)),
                Line::Group { .. } => None,
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        let at = rows.iter().position(|(key, _)| {
            Some(key) == self.cad.template_work.templates_panel.focused.as_ref()
        });
        let mut step = |d: isize| {
            let n = rows.len() as isize;
            let i = at.map_or(0, |i| i as isize + d).clamp(0, n - 1);
            self.cad.template_work.templates_panel.focused =
                rows.get(i as usize).map(|(key, _)| key.clone());
        };
        let id = at.map(|i| rows[i].1.clone());
        match press.named()? {
            Named::ArrowDown => step(1),
            Named::ArrowUp => step(-1),
            Named::Enter => return id.map(|id| self.template_pressed(&id)),
            Named::Delete => {
                if let Some(id) = id {
                    self.ask_remove_template(&id);
                }
            }
            Named::Escape => self.cad.template_work.templates_panel.keyboard = false,
            _ => return None,
        }
        Some(Task::none())
    }

    /// The header's meta: how many templates the library has (the head holds the dock's tabs).
    pub(crate) fn templates_panel_actions(&self) -> Element<'_, Message> {
        let count = self
            .cad
            .styles
            .library
            .items(None)
            .iter()
            .filter(|(item, _)| item.kind() == ItemKind::Template)
            .count();
        let meta = if count > 0 {
            format!("{count} şablon")
        } else {
            String::new()
        };
        label::caption(meta).into()
    }

    /// The panel's body: the search with Stil yöneticisi beside it, and the list.
    pub(crate) fn templates_panel_view(&self) -> Element<'_, Message> {
        let search = SearchBox::new(
            self.cad.template_work.templates_panel.query.clone(),
            "Şablon ara",
            |t| msg(Event::Search(t)),
        )
        .id(SEARCH)
        .on_down(msg(Event::Down))
        .fill();
        // Yeni şablon, Seçili nesneden şablon and Stil yöneticisi beside the search (the web's toolbar).
        let search = container(
            row![
                search,
                self.templates_button("template.new"),
                self.templates_button("template.fromSelection"),
                self.templates_button("style.manager"),
            ]
            .spacing(2)
            .align_y(Center),
        )
        .padding([6, 8])
        .width(Fill);
        let lines = self.template_lines();
        if lines.is_empty() {
            let words = if self
                .cad
                .template_work
                .templates_panel
                .query
                .trim()
                .is_empty()
            {
                "Kitaplıkta nesne şablonu yok. Şablonlar Stil yöneticisinde ya da bir .kstil dosyasıyla gelir."
            } else {
                "Aramayla eşleşen şablon yok. Başka bir ad deneyin."
            };
            let empty = container(label::caption(words))
                .padding([8, 12])
                .width(Fill);
            return match self.office_palettes_view() {
                Some(office) => column![search, office, empty].into(),
                None => column![search, empty].into(),
            };
        }
        let focused = self.cad.template_work.templates_panel.focused.clone();
        let reveal = lines.iter().position(|l| match l {
            Line::Template { key, .. } => Some(key) == focused.as_ref(),
            Line::Group { .. } => false,
        });
        let drawing = self
            .cad
            .template_work
            .template
            .as_ref()
            .map(|run| run.id.clone());
        let palette = self.style_palette();
        let list = VirtualList::new(
            lines.len(),
            typography::scaled(ROW),
            move |i| match &lines[i] {
                Line::Group {
                    key,
                    label,
                    count,
                    open,
                } => group_row(key, label, *count, *open),
                Line::Template { key, id } => {
                    let look = Look {
                        palette: &palette,
                        library: &self.cad.styles.library,
                        images: &self.cad.styles.images,
                    };
                    self.template_row(
                        id,
                        &look,
                        drawing.as_deref() == Some(id.as_str()),
                        focused.as_deref() == Some(key.as_str()),
                    )
                }
            },
        )
        .reveal(reveal)
        .height(Fill);
        match self.office_palettes_view() {
            Some(office) => column![search, office, list].into(),
            None => column![search, list].into(),
        }
    }

    /// A button beside the search: the command's icon, its title in the tip.
    fn templates_button(&self, id: &'static str) -> Element<'_, Message> {
        let command = crate::catalog::catalog().get(id);
        let title = command.map_or(id, |c| c.title);
        let glyph = command.map_or(Icon::Button, |c| c.icon);
        tip(
            button(icon(glyph).size(16.0))
                .on_press_maybe(self.available(id).then_some(Message::Run(id)))
                .padding(kentos_ui::theme::metrics::icon_small(16.0))
                .style(style::button::ghost),
            Tip::new(title.to_owned()),
            tooltip::Position::Bottom,
        )
    }

    /// One template: the picture, the name over what it draws where.
    fn template_row<'a>(
        &'a self,
        id: &str,
        look: &Look<'_>,
        drawing: bool,
        focused: bool,
    ) -> Element<'a, Message> {
        let lib = &self.cad.styles.library;
        let Some((item, source)) = lib.get(id) else {
            return iced::widget::space().into();
        };
        let side = typography::scaled(THUMB);
        let symbol = symbol_of_item(item, lib);
        let picture = container(self.cad.styles.thumbs.picture(
            &symbol,
            None,
            (side, side),
            None,
            look,
        ))
        .padding(1)
        .style(move |theme: &Theme| thumb_tile(theme, drawing));
        let font = if drawing {
            typography::ui_strong()
        } else {
            typography::ui()
        };
        let template = item.template().cloned().unwrap_or(Value::Null);
        let where_ = template_where(&template);
        let words = Column::new()
            .spacing(1)
            .width(Fill)
            .push(
                text(item.name().to_owned())
                    .font(font)
                    .size(typography::body())
                    .wrapping(text::Wrapping::None),
            )
            .push(
                label::caption(where_.clone())
                    .wrapping(text::Wrapping::None)
                    .style(|t: &Theme| text::Style {
                        color: Some(Tokens::of(t).faint),
                    }),
            );
        let favorite = self.personal_template_key(id).is_some_and(|key| {
            self.cad
                .template_work
                .templates_panel
                .favorites()
                .contains(&key)
        });
        let mut face = row![picture, words];
        if favorite {
            face = face.push(icon(crate::icons::from_web(Some("starOn"))).size(14.0));
        }
        let face = face.spacing(8).padding([0, 8]).align_y(Center).height(Fill);
        let owned = id.to_owned();
        let face = button(face)
            .on_press(msg(Event::Draw(owned.clone())))
            .padding(0)
            .width(Fill)
            .height(Fill)
            .style(style::button::row(focused));
        let body = [
            item.text("description").map(str::to_owned),
            Some(where_),
            Some(source_text(source).to_owned()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join("\n");
        let face = tip(
            face,
            Tip::new(item.name().to_owned()).body(body),
            tooltip::Position::Left,
        );
        ContextMenu::new(face, move |_| self.template_menu(&owned)).into()
    }

    /// The row's menu (the web's `menuFor`).
    fn template_menu(&self, id: &str) -> Menu<Message> {
        let editable = self.cad.styles.library.can_edit(id);
        let project_open = self.document.is_some();
        let owned = id.to_owned();
        let selected = !self.selection.is_empty();
        let mut menu = Menu::new()
            .item("Şablonla çiz", msg(Event::Draw(owned.clone())))
            .icon(crate::icons::from_web(Some("templateDraw")))
            .shortcut("Enter")
            // Şablonu uygula (docs/adr/0176 §6): the selected objects of its kind take its layer and look.
            .item(
                "Seçili nesnelere uygula",
                selected.then(|| Message::ApplyTemplate(owned.clone())),
            )
            .icon(crate::icons::from_web(Some("templateApply")));
        if !selected {
            menu = menu.detail("Önce çizimde nesne seçin.");
        }
        let favorite = self.personal_template_key(id).is_some_and(|key| {
            self.cad
                .template_work
                .templates_panel
                .favorites()
                .contains(&key)
        });
        menu = menu
            .item(
                if favorite {
                    "Favorilerden çıkar"
                } else {
                    "Favorilere ekle"
                },
                msg(Event::Favorite(owned.clone())),
            )
            .icon(crate::icons::from_web(Some(if favorite {
                "starOn"
            } else {
                "star"
            })))
            .separator()
            .item(
                if editable {
                    "Düzenle…"
                } else {
                    "Kopyasını düzenle…"
                },
                msg(Event::Edit(owned.clone())),
            )
            .icon(crate::icons::from_web(Some("edit")));
        if !editable {
            menu = menu.detail("Sistem şablonu değişmez; kopyası Kitaplığım’a kaydedilir.");
        }
        menu = menu
            .item("Stil yöneticisinde göster", msg(Event::Show(owned.clone())))
            .icon(crate::icons::from_web(Some("styles")))
            .separator()
            .item(
                "Kitaplığıma kopyala",
                msg(Event::Copy(owned.clone(), Source::User)),
            )
            .icon(crate::icons::from_web(Some("copy")))
            .detail("Bu bilgisayarda, bütün çizimlerde")
            .item(
                "Projeye kopyala",
                project_open.then(|| msg(Event::Copy(owned.clone(), Source::Project))),
            )
            .icon(crate::icons::from_web(Some("save")))
            .detail(if project_open {
                "Proje dosyasında; projeyi açan herkes görür"
            } else {
                "Açık çizim yok."
            })
            .separator()
            .item("Sil", editable.then(|| msg(Event::Remove(owned))))
            .icon(crate::icons::from_web(Some("trash")))
            .shortcut("Delete");
        if !editable {
            menu = menu.detail("Sistem şablonu silinmez; kopyası düzenlenir.");
        }
        menu
    }
}

/// A group's row: its caret, its category and how many templates it has; a press opens or closes it.
fn group_row<'a>(key: &str, label: &str, count: usize, open: bool) -> Element<'a, Message> {
    let caret = icon(if open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    })
    .size(12.0);
    let face = row![
        caret,
        text(label.to_owned())
            .font(typography::ui_strong())
            .size(typography::body())
            .width(Fill)
            .wrapping(text::Wrapping::None)
            .style(|t: &Theme| text::Style {
                color: Some(Tokens::of(t).muted),
            }),
        label::caption(count.to_string()),
    ]
    .spacing(6)
    .padding([0, 8])
    .align_y(Center)
    .height(Fill);
    button(face)
        .on_press(msg(Event::Toggle(key.to_owned())))
        .padding(0)
        .width(Fill)
        .height(Fill)
        .style(style::button::row(false))
        .into()
}

/// The picture's tile: its edge the accent on the template being drawn with (Bloklar's).
fn thumb_tile(theme: &Theme, drawing: bool) -> container::Style {
    let t = Tokens::of(theme);
    container::Style {
        border: iced::Border {
            color: if drawing { t.accent } else { t.border },
            width: 1.0,
            radius: style::button::radius().into(),
        },
        ..container::Style::default()
    }
}

#[cfg(test)]
mod tests {
    //! The Şablonlar panel as the user works it: its rows, the search, a
    //! group closed, a press that draws, the recent ones, the keys, a copy
    //! and Sil asked first.

    use iced::keyboard::key::{Named, NativeCode, Physical};
    use iced::keyboard::{Key, Modifiers};
    use kentos_commands::ProjectStyles;
    use kentos_native_style::library::Source;
    use serde_json::json;

    use super::{Event, Line, Personal};
    use crate::app::{App, Dialog, Message};
    use crate::files_testing::app_with_drawing;
    use crate::keys::KeyPress;

    /// The sample drawing with three project templates: two in Kadastro, one without a category.
    fn app() -> App {
        let mut app = app_with_drawing();
        let template = |id: &str, name: &str, path: &[&str], template: serde_json::Value| json!({ "kind": "template", "id": id, "name": name, "path": path, "template": template });
        let styles = ProjectStyles {
            items: vec![
                template(
                    "p-parsel",
                    "Parsel sınırı",
                    &["Kadastro"],
                    json!({ "tool": "polygon", "layer": { "path": ["Kadastro"], "name": "Parsel" } }),
                ),
                template(
                    "p-ada",
                    "Ada sınırı",
                    &["Kadastro"],
                    json!({ "tool": "polyline", "layer": { "path": ["Kadastro"], "name": "Ada" } }),
                ),
                template(
                    "p-nokta",
                    "Poligon noktası",
                    &[],
                    json!({ "tool": "point", "layer": { "path": [], "name": "Nokta" } }),
                ),
            ],
            categories: vec![json!({ "path": ["Kadastro"] })],
        };
        app.document
            .as_mut()
            .expect("a drawing")
            .model
            .set_styles(styles);
        let _ = app.update(Message::Swallowed);
        app
    }

    fn send(app: &mut App, event: Event) {
        let _ = app.update(Message::Cad(crate::cad::Event::TemplateWork(
            crate::template_work::Event::TemplatesPanel(event),
        )));
    }

    /// The rows as words: “» group (n)” and the templates' ids.
    fn rows(app: &App) -> Vec<String> {
        app.template_lines()
            .into_iter()
            .map(|l| match l {
                Line::Group { label, count, .. } => format!("» {label} ({count})"),
                Line::Template { id, .. } => id,
            })
            .collect()
    }

    #[test]
    fn the_rows_are_the_groups_with_their_templates_and_the_search_finds_names() {
        let mut app = app();
        assert_eq!(
            rows(&app),
            [
                "» Kadastro (2)",
                "p-ada",
                "p-parsel",
                "» Kategorisiz (1)",
                "p-nokta"
            ]
        );
        send(&mut app, Event::Search("POLİGON".into()));
        assert_eq!(rows(&app), ["» Kategorisiz (1)", "p-nokta"]);
        // The tool's name is found too: Çoklu çizgi.
        send(&mut app, Event::Search("çoklu".into()));
        assert_eq!(rows(&app), ["» Kadastro (1)", "p-ada"]);
        send(&mut app, Event::Search(String::new()));
        // A group's row closes and opens it.
        send(&mut app, Event::Toggle("Kadastro".into()));
        assert_eq!(
            rows(&app),
            ["» Kadastro (2)", "» Kategorisiz (1)", "p-nokta"]
        );
        send(&mut app, Event::Toggle("Kadastro".into()));
        assert_eq!(rows(&app).len(), 5);
    }

    #[test]
    fn a_press_draws_and_the_templates_drawn_with_come_first() {
        let mut app = app();
        send(&mut app, Event::Draw("p-parsel".into()));
        assert_eq!(app.session.tool_id(), "polygon");
        assert_eq!(
            app.cad
                .template_work
                .template
                .as_ref()
                .map(|r| r.id.as_str()),
            Some("p-parsel")
        );
        let _ = app.update(Message::Run("tool.cancel"));
        send(&mut app, Event::Draw("p-nokta".into()));
        let _ = app.update(Message::Run("tool.cancel"));
        assert_eq!(
            rows(&app)[..3],
            ["» Son kullanılanlar (2)", "p-nokta", "p-parsel"]
        );
        // While searching, not (“ada” alone is in Kadastro too).
        send(&mut app, Event::Search("ada sın".into()));
        assert_eq!(rows(&app), ["» Kadastro (1)", "p-ada"]);
    }

    #[test]
    fn favorites_group_is_personal_and_search_still_finds_library_items() {
        let mut app = app();
        send(&mut app, Event::Favorite("p-parsel".into()));
        assert_eq!(rows(&app)[..2], ["» Favoriler (1)", "p-parsel"]);
        let key = app.personal_template_key("p-parsel").unwrap();
        assert!(
            app.cad
                .template_work
                .templates_panel
                .favorites()
                .contains(&key)
        );
        send(&mut app, Event::Search("poligon".into()));
        assert_eq!(rows(&app), ["» Kategorisiz (1)", "p-nokta"]);
        send(&mut app, Event::Search(String::new()));
        send(&mut app, Event::Favorite("p-parsel".into()));
        assert!(app.cad.template_work.templates_panel.favorites().is_empty());
        assert_eq!(rows(&app)[0], "» Kadastro (2)");
        // An unknown id cannot be added through the UI event.
        send(&mut app, Event::Favorite("missing".into()));
        assert!(app.cad.template_work.templates_panel.favorites().is_empty());
    }

    #[test]
    fn personal_palette_round_trips_without_drawing_changes() {
        let folder = std::env::temp_dir().join(format!(
            "kentos-template-palette-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut app = app();
        app.cad.template_work.templates_panel.open_personal(&folder);
        let before = app.document.as_ref().unwrap().model.revision();
        send(&mut app, Event::Favorite("p-ada".into()));
        send(&mut app, Event::Draw("p-parsel".into()));
        assert_eq!(app.document.as_ref().unwrap().model.revision(), before);
        let (loaded, problem) = Personal::open(&folder);
        assert!(problem.is_none());
        assert_eq!(
            loaded.favorites,
            [app.personal_template_key("p-ada").unwrap()]
        );
        assert_eq!(
            loaded.recent,
            [app.personal_template_key("p-parsel").unwrap()]
        );
        assert_eq!(
            Personal::read(r#"{"version":1,"favorites":["a","a",3],"recent":["b"]}"#).0,
            ["a"]
        );
        assert_eq!(
            Personal::read(r#"{"version":2,"favorites":["a"]}"#).0,
            Vec::<String>::new()
        );
        std::fs::write(folder.join(super::PERSONAL_FILE), "invalid").unwrap();
        let (unreadable, problem) = Personal::open(&folder);
        assert!(unreadable.path.is_none());
        assert!(problem.is_some());
        assert_eq!(
            std::fs::read_to_string(folder.join(super::PERSONAL_FILE)).unwrap(),
            "invalid"
        );
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn project_favorite_never_follows_another_project_with_the_same_template_id() {
        let first = app();
        let key = first.personal_template_key("p-ada").unwrap();
        assert_eq!(first.personal_template_id(&key), Some("p-ada"));
        let mut second = app();
        let mut snapshot = second.document.as_ref().unwrap().model.to_snapshot_v2();
        snapshot.project_id = Some(kentos_commands::ProjectId([0x71; 16]));
        let other = crate::document::Document::from_v2(snapshot, None).unwrap();
        let _ = second.update(Message::Opened(Some(Ok(Box::new(other)))));
        assert_ne!(
            first.personal_template_key("p-ada"),
            second.personal_template_key("p-ada")
        );
        assert_eq!(second.personal_template_id(&key), None);
        assert_eq!(second.personal_template_id("p-ada"), None);
    }

    #[test]
    #[ignore = "writes a temporary drawing for real window QA"]
    fn palette_gui_fixture() {
        let mut app = app();
        crate::files_testing::make_cad(&mut app);
        let path = std::env::temp_dir().join("kentos-template-palette-qa.kcad");
        crate::document::write(&app.document.unwrap().model.to_snapshot_v2(), &path).unwrap();
        println!("{}", path.display());
    }

    /// A key pressed as the window sends it.
    fn key(app: &mut App, named: Named) {
        let _ = app.update(Message::Key(KeyPress {
            key: Key::Named(named),
            physical: Physical::Unidentified(NativeCode::Unidentified),
            modifiers: Modifiers::default(),
            text: None,
            repeat: false,
        }));
    }

    #[test]
    fn down_in_the_search_gives_the_keys_to_the_list_and_enter_draws() {
        let mut app = app();
        send(&mut app, Event::Down);
        assert!(app.cad.template_work.templates_panel.keyboard);
        key(&mut app, Named::ArrowDown);
        key(&mut app, Named::Enter);
        // Ada sınırı was first, Parsel sınırı next.
        assert_eq!(
            app.cad
                .template_work
                .template
                .as_ref()
                .map(|r| r.id.as_str()),
            Some("p-parsel")
        );
        assert!(!app.cad.template_work.templates_panel.keyboard);
    }

    #[test]
    fn a_copy_goes_to_kitapligim_and_sil_asks_first() {
        let mut app = app();
        let user_before = app.cad.styles.library.items(Some(Source::User)).len();
        send(&mut app, Event::Copy("p-ada".into(), Source::User));
        assert_eq!(
            app.cad.styles.library.items(Some(Source::User)).len(),
            user_before + 1
        );
        send(&mut app, Event::Remove("p-ada".into()));
        assert_eq!(
            app.dialog,
            Some(Dialog::Cad(crate::cad::CadDialogKind::TemplateWork(
                crate::template_work::TemplateDialogKind::RemoveTemplate
            )))
        );
        assert!(
            app.cad.styles.library.get("p-ada").is_some(),
            "asked, not gone"
        );
        let _ = app.update(Message::DialogConfirmed);
        assert!(app.cad.styles.library.get("p-ada").is_none());
        // The drawing's own part follows: the template is gone from the project file too.
        let doc = &app.document.as_ref().expect("a drawing").model;
        assert!(!doc.styles().items.iter().any(|i| i["id"] == "p-ada"));
    }

    /// The ribbon's Şablonlar panel (docs/adr/0176 §4c) before a template is
    /// drawn with, then with one and its menu open, light and dark at
    /// 1440 × 900 and dark at 1100 × 650; `.run/shots/sablon-serit-*` (the
    /// web's: `node apps/web/scripts/e2e/shots.mjs templates`):
    ///
    /// ```text
    /// cargo test -p kentos-desktop templates_panel::tests::ribbon_screens -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn ribbon_screens() {
        use iced::{Size, mouse};
        use kentos_ui::snapshot::Snapshot;

        use crate::files_testing::find_texts;

        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        kentos_ui::theme::motion::set_reduced(true);
        for (theme, w, h) in [
            ("light", 1440.0, 900.0),
            ("dark", 1440.0, 900.0),
            ("dark", 1100.0, 650.0),
        ] {
            let mut app = app();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(Size::new(w, h)));
            app.tab = "home";
            let mut snapshot = Snapshot::new(Size::new(w, h)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            let mut picture = |snapshot: &mut Snapshot, app: &mut App, name: &str| {
                snapshot.settle(app, App::view, &mut update);
                let file = out.join(format!("sablon-serit-{name}-{theme}-{w}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            };
            picture(&mut snapshot, &mut app, "bos");
            let _ = app.update(Message::DrawTemplate("p-ada".into()));
            let _ = app.update(Message::Run("tool.cancel"));
            let _ = app.update(Message::DrawTemplate("p-parsel".into()));
            picture(&mut snapshot, &mut app, "cizerken");
            // The field in the ribbon (the highest of the name's texts), or the
            // folded panel's button when the window is too narrow for it.
            let ribbon = |snapshot: &mut Snapshot, app: &App, caption: &str| {
                find_texts(snapshot, app, caption)
                    .into_iter()
                    .filter(|at| at.y < 160.0)
                    .min_by(|a, b| a.y.total_cmp(&b.y))
            };
            let at = ribbon(&mut snapshot, &app, "Parsel sınırı")
                .or_else(|| ribbon(&mut snapshot, &app, "Şablonlar"))
                .expect("the panel on the ribbon");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.step(
                &mut app,
                App::view,
                &mut update,
                &[
                    iced::Event::Mouse(mouse::Event::CursorMoved {
                        position: at.center(),
                    }),
                    iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ],
            );
            picture(&mut snapshot, &mut app, "menu");
        }
    }

    /// The Şablonlar panel's row menu with the drawing's objects selected:
    /// Seçili nesnelere uygula (docs/adr/0176 §6), light and dark at
    /// 1440 × 900 and dark at 1100 × 650; `.run/shots/sablon-panel-menu-*`
    /// (the web's: `node apps/web/scripts/e2e/shots.mjs templates --only panel-menu`):
    ///
    /// ```text
    /// cargo test -p kentos-desktop templates_panel::tests::panel_screens -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn panel_screens() {
        use iced::{Size, mouse};
        use kentos_ui::snapshot::Snapshot;

        use crate::files_testing::find_texts;

        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        kentos_ui::theme::motion::set_reduced(true);
        for (theme, w, h) in [
            ("light", 1440.0, 900.0),
            ("dark", 1440.0, 900.0),
            ("dark", 1100.0, 650.0),
        ] {
            let mut app = app();
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let _ = app.update(Message::WindowResized(Size::new(w, h)));
            let _ = app.update(Message::Run("edit.selectAll"));
            let _ = app.show_templates_panel();
            let mut snapshot = Snapshot::new(Size::new(w, h)).expect("a renderer");
            let mut update = |app: &mut App, message| {
                let _ = app.update(message);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            // The panel's row: the rightmost of the name's texts.
            let at = find_texts(&mut snapshot, &app, "Parsel sınırı")
                .into_iter()
                .max_by(|a, b| a.x.total_cmp(&b.x))
                .expect("the panel's row");
            snapshot.step(
                &mut app,
                App::view,
                &mut update,
                &[
                    iced::Event::Mouse(mouse::Event::CursorMoved {
                        position: at.center(),
                    }),
                    iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
                    iced::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
                ],
            );
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("sablon-panel-menu-{theme}-{w}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes the picture");
            println!("{}", file.display());
        }
    }
}
