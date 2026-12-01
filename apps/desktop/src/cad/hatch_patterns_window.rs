//! Tarama desenleri (docs/adr/0331 §1; the PAT file format): the project's own hatch patterns, each with its name,
//! unit, source and a sample of its families drawn by the core's pattern pieces; PAT'tan yükle… (the file's numbers in
//! the unit chosen above the list), Dışa aktar… (a PAT file) and Sil. Every write goes through
//! `cad.hatchpatterns.edit`: the table is a project setting, no undo step. Tarama's Desen menu offers them after the
//! library's.

use iced::widget::canvas::{self, Frame, Geometry, Path, Stroke};
use iced::widget::{Canvas, Column, button, container, row, text};
use iced::{Center, Element, Fill, Point, Rectangle, Renderer, Task, Theme, mouse};
use kentos_commands::{
    CommandResult, HatchPattern, HatchPatternDef, HatchPatternType, HatchPatternUnit,
    HatchPatternsEdit, HatchPatternsEdited, HatchPatternsOperation,
};
use kentos_geometry_core::Vec2;
use kentos_geometry_core::geom::hatch_pattern::pattern_pieces;
use kentos_interaction::Level;
use kentos_native_application::geometry::core_pattern;
use kentos_native_application::{ExecutionContext, hatch_patterns_edit};
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::{Dialog as Frame2, Elided, Segmented};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("hatchPatterns.manage", |app, _id| app.open_hatch_patterns())];

/// The window's title, which a trace names it by.
pub const HATCH_PATTERNS_TITLE: &str = "Tarama desenleri";
const LOAD: &str = "PAT'tan yükle…";
const EXPORT: &str = "Dışa aktar…";
const REMOVE: &str = "Sil";
/// The library's pattern chosen copied into the project, where it can be changed (G30-37, docs/adr/9372).
const COPY: &str = "Projeye kopyala";
/// The pattern designer (G30-35, docs/adr/9373).
const NEW: &str = "Yeni desen…";
const EDIT: &str = "Düzenle…";
const COPY_EDIT: &str = "Kopyala ve düzenle…";
/// A pattern from the line work selected in the drawing (G30-35, docs/adr/9387).
const FROM_SELECTION: &str = "Seçimden desen oluştur…";
const SAVE: &str = "Kaydet";
const CANCEL: &str = "Vazgeç";
const CLOSE: &str = "Kapat";
const ROW: f32 = 40.0;

/// What a PAT file's numbers are in, as the window offers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit(pub HatchPatternUnit);

impl std::fmt::Display for Unit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(unit_words(self.0))
    }
}

/// A pattern's size in words: its families, or its tile's kind (docs/adr/9388).
pub(crate) fn pattern_size_words(d: &HatchPatternDef) -> String {
    match d.tile.as_ref().map(|t| t.kind) {
        Some(kentos_commands::PatternTileKind::Svg) => "SVG karo".to_owned(),
        Some(kentos_commands::PatternTileKind::Raster) => "görüntü karo".to_owned(),
        None => format!("{} aile", d.lines.len()),
    }
}

pub(crate) fn unit_words(u: HatchPatternUnit) -> &'static str {
    match u {
        HatchPatternUnit::Mm => "mm (kâğıtta)",
        HatchPatternUnit::Inch => "inç (kâğıtta)",
        HatchPatternUnit::Drawing => "çizim birimi",
    }
}

#[derive(Debug, Clone)]
pub struct Window {
    /// The pattern chosen in the list, by name.
    pub chosen: Option<String>,
    /// What a file loaded next is in.
    pub unit: HatchPatternUnit,
    /// What the last write said, shown under the list.
    pub(crate) said: Option<(Kind, String)>,
    /// The library's pattern chosen in its list, by name (docs/adr/9372).
    pub library_chosen: Option<String>,
    /// The pattern designer while it is open (docs/adr/9373).
    pub editor: Option<crate::hatch_pattern_editor::Editor>,
    /// The list under the project's: KentOS's library or the personal one (docs/adr/9389).
    pub lower: Lower,
    /// The personal library's patterns as read when the window opened, or why its file does not read.
    pub personal: Result<Vec<HatchPatternDef>, String>,
    /// The personal pattern chosen in its list, by name.
    pub personal_chosen: Option<String>,
}

/// The list under the project's patterns (docs/adr/9389).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lower {
    Library,
    Personal,
}

impl std::fmt::Display for Lower {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Lower::Library => "KentOS kitaplığı",
            Lower::Personal => "Kişisel kitaplık",
        })
    }
}

#[derive(Debug, Clone)]
pub enum Event {
    Choose(String),
    Unit(HatchPatternUnit),
    Load,
    Loaded(Option<(String, String)>),
    Export,
    Exported(Option<std::path::PathBuf>),
    Remove,
    Close,
    /// A library pattern chosen in its list.
    ChooseLibrary(String),
    /// Projeye kopyala: the library's pattern chosen becomes the project's, by its name (it then stands for the
    /// library's in Desen, docs/adr/0331 §1).
    CopyLibrary,
    /// The designer (docs/adr/9373): a new pattern, the project's chosen one, the library's chosen one as a copy.
    NewPattern,
    EditPattern,
    CopyEdit,
    /// Seçimden desen oluştur (docs/adr/9387): the pattern the selected line work makes, opened in the designer.
    FromSelection,
    /// KentOS kitaplığı or Kişisel kitaplık under the project's list (docs/adr/9389).
    Lower(Lower),
    /// The personal library's choices and buttons (docs/adr/9389).
    Personal(crate::hatch_patterns_personal::Personal),
    Editor(crate::hatch_pattern_editor::Edit),
    SaveEditor,
    CancelEditor,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct HatchPatternsWindow;
pub static WINDOW: HatchPatternsWindow = HatchPatternsWindow;

impl DialogWindow for HatchPatternsWindow {
    fn id(&self) -> &'static str {
        "hatch_patterns"
    }

    fn title(&self, _app: &App) -> String {
        HATCH_PATTERNS_TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.hatch_patterns_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.hatch_patterns_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        app.hatch_patterns_control(control)
    }
}

/// A pattern's sample: its families cut to the box by the core (`pattern_pieces`), the widest apart about seven pixels in
/// a list's row, a tile's width in the designer's preview.
pub(crate) struct Sample {
    pattern: kentos_geometry_core::entity::HatchPattern,
}

impl Sample {
    pub(crate) fn of(def: &HatchPatternDef) -> Self {
        Self::spaced(def, 7.0)
    }

    /// The sample with its widest family's lines `pixels` apart.
    fn spaced(def: &HatchPatternDef, pixels: f64) -> Self {
        let widest = def
            .lines
            .iter()
            .map(|l| l.offset[1].abs())
            .fold(0.0_f64, f64::max);
        let k = if widest > 0.0 { pixels / widest } else { 1.0 };
        let pattern = HatchPattern {
            kind: HatchPatternType::Pattern,
            angle: 0.0,
            spacing: 1.0,
            name: Some(def.name.clone()),
            scale: Some(k),
            lines: Some(def.lines.clone()),
            gradient: None,
            origin: None,
            tile: None,
        };
        Self {
            pattern: core_pattern(&pattern),
        }
    }
}

impl<M> canvas::Program<M> for Sample {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let tokens = Tokens::of(theme);
        let (w, h) = (f64::from(bounds.width), f64::from(bounds.height));
        let ring = [
            Vec2::new(0.0, 0.0),
            Vec2::new(w, 0.0),
            Vec2::new(w, h),
            Vec2::new(0.0, h),
        ];
        let pieces = pattern_pieces(&ring, &[], &self.pattern, 4000);
        let ink = Stroke::default().with_color(tokens.text).with_width(1.0);
        // The pattern's y goes up; the canvas's down.
        let at = |p: Vec2| Point::new(p.x as f32, (h - p.y) as f32);
        for [a, b] in &pieces.segments {
            frame.stroke(&Path::line(at(*a), at(*b)), ink);
        }
        for d in &pieces.dots {
            frame.fill(&Path::circle(at(*d), 0.9), tokens.text);
        }
        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            Stroke::default().with_color(tokens.border).with_width(1.0),
        );
        vec![frame.into_geometry()]
    }
}

impl App {
    /// Tarama desenleri (`hatchPatterns.manage`).
    pub(crate) fn open_hatch_patterns(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        self.cad.hatch_patterns_window = Some(Window {
            chosen: None,
            unit: HatchPatternUnit::Mm,
            said: None,
            library_chosen: None,
            editor: None,
            lower: Lower::Library,
            personal: crate::hatch_patterns_personal::read_personal(
                self.cad.personal_patterns.as_deref(),
            ),
            personal_chosen: None,
        });
        self.show(&WINDOW);
    }

    pub(crate) fn hatch_patterns(&self) -> Vec<HatchPatternDef> {
        self.document
            .as_ref()
            .map(|d| d.model.settings().hatch_patterns.clone())
            .unwrap_or_default()
    }

    /// The designer's Kaydet (docs/adr/9373): the pattern added, the edited one replaced; a renamed one added and its old
    /// name taken away. The window goes back to the lists with it chosen.
    fn save_pattern_editor(&mut self) -> Task<Message> {
        let Some(editor) = self
            .cad
            .hatch_patterns_window
            .as_ref()
            .and_then(|w| w.editor.clone())
        else {
            return Task::none();
        };
        let def = match editor.read() {
            Ok(def) => def,
            Err(why) => {
                self.warn(why);
                return Task::none();
            }
        };
        let name = def.name.clone();
        let same = editor
            .original
            .as_deref()
            .is_some_and(|o| kentos_commands::same_hatch_pattern_name(o, &name));
        let mut add = Self::request(HatchPatternsOperation::Add);
        add.pattern = Some(def);
        add.replace = same;
        if self.edit_hatch_patterns(add).is_none() {
            return Task::none();
        }
        if let (Some(old), false) = (editor.original.as_deref(), same) {
            let mut remove = Self::request(HatchPatternsOperation::Remove);
            remove.name = Some(old.to_owned());
            let _ = self.edit_hatch_patterns(remove);
        }
        let words =
            format!("“{name}” deseni kaydedildi: Tarama'nın Desen menüsünde Proje'nin altında.");
        if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
            w.editor = None;
            w.chosen = Some(name);
            w.said = Some((Kind::Ok, words.clone()));
        }
        self.say(Level::Success, words);
        Task::none()
    }

    /// Seçimden desen oluştur (docs/adr/9387): `cad.hatchpatterns.edit`'s fromObjects on a reading copy with the
    /// selected objects, the pattern it makes opened in the designer as a new one (KARO1, KARO2 …), written only by its
    /// Kaydet; what the command refused or warned said in the window.
    fn hatch_pattern_from_selection(&mut self) {
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let uids: Vec<String> = self
            .selection
            .ids()
            .iter()
            .filter_map(|s| doc.model.uid(*s))
            .map(|u| u.to_string())
            .collect();
        let taken = &doc.model.settings().hatch_patterns;
        let name = (1..)
            .map(|n| format!("KARO{n}"))
            .find(|n| {
                !taken
                    .iter()
                    .any(|d| kentos_commands::same_hatch_pattern_name(&d.name, n))
            })
            .unwrap_or_default();
        let input = HatchPatternsEdit {
            name: Some(name.clone()),
            uids: Some(uids),
            unit: Some(HatchPatternUnit::Drawing),
            ..Self::request(HatchPatternsOperation::FromObjects)
        };
        let mut copy = doc.model.reading_copy();
        let said = match hatch_patterns_edit::execute(&mut ExecutionContext::new(&mut copy), input)
        {
            CommandResult::Completed { warnings, .. } => {
                let def = copy
                    .settings()
                    .hatch_patterns
                    .iter()
                    .find(|d| d.name == name)
                    .cloned();
                if let (Some(def), Some(w)) = (def, self.cad.hatch_patterns_window.as_mut()) {
                    w.editor = Some(crate::hatch_pattern_editor::Editor::of(&def, None));
                }
                warnings.first().map(|w| (Kind::Warn, w.message.clone()))
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => Some((Kind::Warn, error.message)),
            _ => None,
        };
        if let Some((kind, words)) = said {
            if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                w.said = Some((kind, words.clone()));
            }
            self.warn(words);
        }
    }

    /// The library drawings a tile of `kind` may take (docs/adr/9388): the project's own first, then KentOS's; SVG
    /// drawings for an SVG tile, PNG and JPEG images for a raster one.
    fn tile_assets(
        &self,
        kind: crate::hatch_pattern_editor::Kind,
    ) -> Vec<crate::hatch_pattern_editor::AssetChoice> {
        use crate::hatch_pattern_editor::{AssetChoice, Kind};
        let fits = |format: Option<&str>| match kind {
            Kind::Svg => format == Some("svg"),
            Kind::Raster => matches!(format, Some("png" | "jpeg")),
            Kind::Lines => false,
        };
        let mut out = Vec::new();
        for i in self
            .document
            .as_ref()
            .map(|d| d.model.styles().items.as_slice())
            .unwrap_or_default()
        {
            let field = |k: &str| i.get(k).and_then(serde_json::Value::as_str);
            if field("kind") == Some("asset") && fits(field("format")) {
                out.push(AssetChoice {
                    id: field("id").unwrap_or_default().to_owned(),
                    label: format!("{} · Proje", field("name").unwrap_or_default()),
                });
            }
        }
        for i in kentos_native_style::system::items() {
            if i.kind() == kentos_native_style::library::ItemKind::Asset && fits(i.format()) {
                out.push(AssetChoice {
                    id: i.id().to_owned(),
                    label: format!("{} · {}", i.name(), i.path().join(" › ")),
                });
            }
        }
        out
    }

    /// A tile pattern's preview (docs/adr/9388): its drawing in a few rows, an SVG's marks at their spacing in the
    /// text's colour, every other row shifted when it is staggered; a raster image edge to edge.
    fn tile_preview(&self, tile: &kentos_commands::PatternTile) -> Element<'_, Message> {
        let item = self
            .document
            .as_ref()
            .and_then(|d| {
                d.model
                    .styles()
                    .items
                    .iter()
                    .find(|i| {
                        i.get("id").and_then(serde_json::Value::as_str) == Some(tile.asset.as_str())
                    })
                    .cloned()
            })
            .or_else(|| kentos_native_style::system::item(&tile.asset).map(|i| i.value().clone()));
        let data = item
            .as_ref()
            .and_then(|i| i.get("data"))
            .and_then(serde_json::Value::as_str)
            .unwrap_or_default();
        let [sx, sy] = tile.spacing.unwrap_or([tile.size, tile.size]);
        // About three rows in the box.
        let k = 36.0 / sx.max(sy).max(tile.size);
        let px = (tile.size * k) as f32;
        let mut rows = Column::new();
        match tile.kind {
            kentos_commands::PatternTileKind::Svg => {
                let bytes = data.as_bytes().to_vec();
                for j in 0..4 {
                    let shift = if tile.stagger && j % 2 == 1 {
                        sx * k / 2.0
                    } else {
                        0.0
                    };
                    let mut line = iced::widget::Row::new()
                        .spacing(((sx - tile.size) * k).max(0.0) as f32)
                        .padding(iced::Padding::ZERO.left(shift as f32));
                    for _ in 0..14 {
                        line = line.push(
                            iced::widget::svg(iced::widget::svg::Handle::from_memory(
                                bytes.clone(),
                            ))
                            .width(px)
                            .height(px)
                            .style(|t: &Theme, _| {
                                iced::widget::svg::Style {
                                    color: Some(Tokens::of(t).text),
                                }
                            }),
                        );
                    }
                    rows = rows.push(line.height(((sy * k) as f32).max(px)));
                }
            }
            kentos_commands::PatternTileKind::Raster => {
                let picture =
                    kentos_native_style::bitmap::data_url(data).and_then(|(mime, bytes)| {
                        if mime.contains("jpeg") {
                            kentos_native_style::bitmap::jpeg(&bytes)
                        } else {
                            kentos_native_style::bitmap::png(&bytes)
                        }
                    });
                if let Some(kentos_native_style::picture::Picture::Bitmap {
                    width,
                    height,
                    rgba,
                }) = picture
                {
                    let handle = iced::widget::image::Handle::from_rgba(width, height, rgba);
                    let tall = px * height as f32 / width.max(1) as f32;
                    for _ in 0..4 {
                        let mut line = iced::widget::Row::new();
                        for _ in 0..14 {
                            line = line
                                .push(iced::widget::image(handle.clone()).width(px).height(tall));
                        }
                        rows = rows.push(line);
                    }
                }
            }
        }
        container(rows.clip(true))
            .width(Fill)
            .height(Fill)
            .clip(true)
            .padding(4)
            .into()
    }

    /// Runs the command, says what it refused; what it did.
    pub(crate) fn edit_hatch_patterns(
        &mut self,
        input: HatchPatternsEdit,
    ) -> Option<HatchPatternsEdited> {
        let doc = self.document.as_mut()?;
        match hatch_patterns_edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
            CommandResult::Completed { output, .. } => Some(output),
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.said = Some((Kind::Warn, error.message.clone()));
                }
                self.warn(error.message);
                None
            }
            _ => None,
        }
    }

    pub(crate) fn request(operation: HatchPatternsOperation) -> HatchPatternsEdit {
        HatchPatternsEdit {
            operation,
            pat: None,
            unit: None,
            source: None,
            names: None,
            replace: false,
            pattern: None,
            name: None,
            uids: None,
            tile: None,
            expected_revision: None,
        }
    }

    pub(crate) fn hatch_patterns_event(&mut self, event: Event) -> Task<Message> {
        if self.cad.hatch_patterns_window.is_none() {
            return Task::none();
        }
        match event {
            Event::NewPattern => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.editor = Some(crate::hatch_pattern_editor::Editor::new());
                }
            }
            Event::FromSelection => self.hatch_pattern_from_selection(),
            Event::Lower(lower) => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.lower = lower;
                }
            }
            Event::Personal(e) => self.hatch_personal_event(e),
            Event::EditPattern => {
                let chosen = self
                    .cad
                    .hatch_patterns_window
                    .as_ref()
                    .and_then(|w| w.chosen.clone());
                let def = chosen.and_then(|n| {
                    self.hatch_patterns()
                        .into_iter()
                        .find(|d| kentos_commands::same_hatch_pattern_name(&d.name, &n))
                });
                if let (Some(def), Some(w)) = (def, self.cad.hatch_patterns_window.as_mut()) {
                    w.editor = Some(crate::hatch_pattern_editor::Editor::of(
                        &def,
                        Some(def.name.clone()),
                    ));
                }
            }
            Event::CopyEdit => {
                let def = self
                    .cad
                    .hatch_patterns_window
                    .as_ref()
                    .and_then(|w| w.library_chosen.as_deref())
                    .and_then(library_def);
                if let (Some(def), Some(w)) = (def, self.cad.hatch_patterns_window.as_mut()) {
                    w.editor = Some(crate::hatch_pattern_editor::Editor::of(&def, None));
                }
            }
            Event::Editor(edit) => {
                if let Some(e) = self
                    .cad
                    .hatch_patterns_window
                    .as_mut()
                    .and_then(|w| w.editor.as_mut())
                {
                    e.edit(edit);
                }
            }
            Event::CancelEditor => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.editor = None;
                }
            }
            Event::SaveEditor => return self.save_pattern_editor(),
            Event::ChooseLibrary(name) => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.library_chosen = Some(name);
                }
            }
            Event::CopyLibrary => {
                let Some(name) = self
                    .cad
                    .hatch_patterns_window
                    .as_ref()
                    .and_then(|w| w.library_chosen.clone())
                else {
                    return Task::none();
                };
                let Some(def) = library_def(&name) else {
                    return Task::none();
                };
                let mut input = Self::request(HatchPatternsOperation::Add);
                input.pattern = Some(def);
                if self.edit_hatch_patterns(input).is_some() {
                    let words = format!(
                        "{name} projeye kopyalandı: Desen menüsünde Proje'nin altında; kitaplığınkinin yerine geçer."
                    );
                    if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                        w.chosen = Some(name);
                        w.said = Some((Kind::Ok, words.clone()));
                    }
                    self.say(Level::Success, words);
                }
            }
            Event::Choose(name) => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.chosen = Some(name);
                }
            }
            Event::Unit(u) => {
                if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                    w.unit = u;
                }
            }
            Event::Load => {
                return Task::perform(
                    async move {
                        let file = rfd::AsyncFileDialog::new()
                            .set_title("Tarama desenlerini PAT dosyasından yükle")
                            .add_filter("Tarama deseni dosyası (.pat)", &["pat", "PAT"])
                            .pick_file()
                            .await?;
                        let bytes = file.read().await;
                        Some((
                            file.file_name(),
                            String::from_utf8_lossy(&bytes).into_owned(),
                        ))
                    },
                    |read| msg(Event::Loaded(read)),
                );
            }
            Event::Loaded(None) | Event::Exported(None) => {}
            Event::Loaded(Some((name, text))) => {
                let unit = self.cad.hatch_patterns_window.as_ref().map(|w| w.unit);
                let input = HatchPatternsEdit {
                    pat: Some(text),
                    unit,
                    source: Some(name.clone()),
                    ..Self::request(HatchPatternsOperation::Load)
                };
                if let Some(done) = self.edit_hatch_patterns(input) {
                    let words = loaded_words(&name, &done);
                    let kind = if done.problems.is_empty() {
                        Kind::Ok
                    } else {
                        Kind::Warn
                    };
                    self.say(Level::Info, words.clone());
                    if let Some(w) = self.cad.hatch_patterns_window.as_mut() {
                        w.said = Some((kind, words));
                    }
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
                            .set_title("Tarama desenlerini dışa aktar")
                            .add_filter("Tarama deseni dosyası (.pat)", &["pat"])
                            .set_file_name(format!("{name}.pat"))
                            .save_file()
                            .await?;
                        Some(file.path().to_path_buf())
                    },
                    |path| msg(Event::Exported(path)),
                );
            }
            Event::Exported(Some(path)) => {
                let input = Self::request(HatchPatternsOperation::Export);
                if let Some(text) = self.edit_hatch_patterns(input).and_then(|d| d.pat) {
                    match std::fs::write(&path, text) {
                        Ok(()) => self.say(
                            Level::Success,
                            format!("Tarama desenleri {} dosyasına yazıldı.", path.display()),
                        ),
                        Err(e) => self.warn(format!(
                            "{} yazılamadı: {e}. Başka bir klasör seçin.",
                            path.display()
                        )),
                    }
                }
            }
            Event::Remove => {
                let Some(name) = self
                    .cad
                    .hatch_patterns_window
                    .as_ref()
                    .and_then(|w| w.chosen.clone())
                else {
                    return Task::none();
                };
                let input = HatchPatternsEdit {
                    name: Some(name.clone()),
                    ..Self::request(HatchPatternsOperation::Remove)
                };
                if self.edit_hatch_patterns(input).is_some()
                    && let Some(w) = self.cad.hatch_patterns_window.as_mut()
                {
                    w.chosen = None;
                    w.said = Some((
                        Kind::Ok,
                        format!(
                            "“{name}” silindi; onunla çizilmiş taramalar kendi tanımlarını taşır, değişmez."
                        ),
                    ));
                }
            }
            Event::Close => {
                self.cad.hatch_patterns_window = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    pub(crate) fn hatch_patterns_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.cad.hatch_patterns_window else {
            return text("").into();
        };
        // The designer over the lists (docs/adr/9373).
        if let Some(e) = &w.editor {
            let body = crate::hatch_pattern_editor::view(
                e,
                |edit| msg(Event::Editor(edit)),
                // A few repeats of a tile's pattern in sight (docs/adr/9387): the widest family 28 pixels apart; a tile
                // pattern its drawing in rows (docs/adr/9388).
                |def| match &def.tile {
                    Some(tile) => self.tile_preview(tile),
                    None => Canvas::new(Sample::spaced(def, 28.0))
                        .width(Fill)
                        .height(Fill)
                        .into(),
                },
                self.tile_assets(e.kind),
            );
            let title = if e.original.is_some() {
                "Tarama desenini düzenle"
            } else {
                "Yeni tarama deseni"
            };
            return Frame2::new(title)
                .push(body)
                .action(words::secondary(CANCEL, Some(msg(Event::CancelEditor))))
                .action(words::primary(
                    SAVE,
                    e.read().is_ok().then(|| msg(Event::SaveEditor)),
                ))
                .width(900.0)
                .modal(msg(Event::CancelEditor));
        }
        let defs = self.hatch_patterns();
        let mut list = Column::new().spacing(1).padding(2);
        if defs.is_empty() {
            // As many as Desen offers, counted from the library (G30-37).
            let offered = kentos_geometry_core::tools::hatch::choices().len();
            list = list.push(
                container(label::caption(format!(
                    "Projede kendi tarama deseni yok. PAT'tan yükle… ile bir PAT dosyasının desenlerini alın ya da aşağıda kitaplıktan birini projeye kopyalayın; Desen menüsünde kitaplığın {offered} seçeneği her zaman vardır."
                )))
                .padding(10),
            );
        }
        for d in &defs {
            let families = pattern_size_words(d);
            let meta = [
                d.category.as_deref().unwrap_or(""),
                unit_words(d.unit),
                d.source.as_deref().unwrap_or(""),
                families.as_str(),
            ]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · ");
            let name = Elided::new(d.name.clone())
                .size(typography::body())
                .font(typography::ui())
                .width(typography::scaled(110.0));
            let description = column_of(d.description.clone(), meta);
            let picture = container(
                Canvas::new(Sample::of(d))
                    .width(Fill)
                    .height(typography::scaled(28.0)),
            )
            .width(typography::scaled(120.0));
            let chosen = w.chosen.as_deref() == Some(d.name.as_str());
            let face = row![name, description, picture]
                .spacing(10)
                .align_y(Center)
                .height(typography::scaled(ROW));
            list = list.push(
                button(face)
                    .on_press(msg(Event::Choose(d.name.clone())))
                    .padding([2, 8])
                    .width(Fill)
                    .style(style::button::row(chosen)),
            );
        }
        let table = container(iced::widget::scrollable(list).height(typography::scaled(150.0)))
            .style(style::container::field_box)
            .width(Fill);
        let unit = Segmented::new(
            [
                Unit(HatchPatternUnit::Mm),
                Unit(HatchPatternUnit::Inch),
                Unit(HatchPatternUnit::Drawing),
            ],
            Unit(w.unit),
            |u: Unit| msg(Event::Unit(u.0)),
        );
        let actions = row![
            words::secondary(NEW, Some(msg(Event::NewPattern))),
            words::secondary(EDIT, w.chosen.is_some().then(|| msg(Event::EditPattern))),
            words::secondary(LOAD, Some(msg(Event::Load))),
            words::secondary(EXPORT, (!defs.is_empty()).then(|| msg(Event::Export))),
            words::secondary(REMOVE, w.chosen.is_some().then(|| msg(Event::Remove))),
        ]
        .spacing(8);
        // Seçimden desen oluştur (docs/adr/9387): the selected line work, drawn in its tile's box.
        let selected = self.selection.ids().len();
        let from_selection = row![
            words::secondary(FROM_SELECTION, (selected > 0).then(|| msg(Event::FromSelection))),
            label::caption(if selected > 0 {
                format!("{selected} nesne seçili: karonun kutusu seçimdeki dikdörtgen, yoksa seçimin kutusu.")
            } else {
                "Karoyu çizin (kutusu bir dikdörtgen, içinde doğrular ve noktalar), seçin, sonra buraya gelin.".to_owned()
            }),
        ]
        .spacing(8)
        .align_y(Center);
        // The library's PAT patterns (docs/adr/9372): each with its group and sample, Projeye kopyala.
        let library = kentos_geometry_core::geom::hatch_pattern::library();
        let mut lib = Column::new().spacing(1).padding(2);
        for p in library {
            let Some(def) = library_def(p.name) else {
                continue;
            };
            let meta = format!(
                "{} · {} aile",
                kentos_geometry_core::tools::hatch::group_title(p.group),
                p.lines.len()
            );
            let chosen = w.library_chosen.as_deref() == Some(p.name);
            let face = row![
                Elided::new(p.name.to_owned())
                    .size(typography::body())
                    .font(typography::ui())
                    .width(typography::scaled(110.0)),
                column_of(p.description.to_owned(), meta),
                container(
                    Canvas::new(Sample::of(&def))
                        .width(Fill)
                        .height(typography::scaled(28.0)),
                )
                .width(typography::scaled(120.0)),
            ]
            .spacing(10)
            .align_y(Center)
            .height(typography::scaled(ROW));
            lib = lib.push(
                button(face)
                    .on_press(msg(Event::ChooseLibrary(p.name.to_owned())))
                    .padding([2, 8])
                    .width(Fill)
                    .style(style::button::row(chosen)),
            );
        }
        let library_table =
            container(iced::widget::scrollable(lib).height(typography::scaled(150.0)))
                .style(style::container::field_box)
                .width(Fill);
        let mut body = Column::new()
            .spacing(12)
            .push(words::field(
                "Projenin tarama desenleri",
                table,
                Some("Tarama'nın Desen menüsünde kitaplığın desenlerinden sonra gelir; aynı adlı desen kitaplığınkinin yerine geçer.".to_owned()),
            ))
            .push(words::field(
                "PAT dosyasının birimi",
                Element::from(unit),
                Some("PAT dosyası birim söylemez: metrik dosyalar mm, inç dosyaları inçtir; çizim birimiyle yazılmış dosya çizimin uzunluklarındadır.".to_owned()),
            ))
            .push(actions)
            .push(from_selection)
            // KentOS's library or the personal one (docs/adr/9389).
            .push(Element::from(Segmented::new(
                [Lower::Library, Lower::Personal],
                w.lower,
                |l: Lower| msg(Event::Lower(l)),
            )));
        body = match w.lower {
            Lower::Library => body
                .push(words::field(
                    "Kitaplığın desenleri",
                    library_table,
                    Some(format!(
                        "{} desen. Projeye kopyalanan desen projenin olur ve Desen menüsünde kitaplığınkinin yerine geçer; Çizgili, Çapraz, Dolu ve degradeler desen değil, menünün kendi seçenekleridir.",
                        library.len()
                    )),
                ))
                .push(
                    row![
                        words::secondary(COPY, w.library_chosen.is_some().then(|| msg(Event::CopyLibrary))),
                        words::secondary(COPY_EDIT, w.library_chosen.is_some().then(|| msg(Event::CopyEdit))),
                    ]
                    .spacing(8),
                ),
            Lower::Personal => body.push(self.personal_section(w)),
        };
        if let Some((kind, said)) = &w.said {
            body = body.push(words::summary(vec![words::text_line(*kind, said.clone())]));
        }
        Frame2::new(HATCH_PATTERNS_TITLE)
            .push(body)
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(640.0)
            .modal(msg(Event::Close))
    }

    /// The window's controls by their words (a trace's `dialog` step).
    pub(crate) fn hatch_patterns_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        if self.cad.hatch_patterns_window.is_none() {
            return Err(format!("{HATCH_PATTERNS_TITLE} penceresi açık değil"));
        }
        Ok(match control {
            Control::Press(REMOVE) => Some(msg(Event::Remove)),
            Control::Press(COPY) => Some(msg(Event::CopyLibrary)),
            Control::Press(NEW) => Some(msg(Event::NewPattern)),
            Control::Press(EDIT) => Some(msg(Event::EditPattern)),
            Control::Press(COPY_EDIT) => Some(msg(Event::CopyEdit)),
            Control::Press(FROM_SELECTION) => Some(msg(Event::FromSelection)),
            Control::Press(SAVE) => Some(msg(Event::SaveEditor)),
            Control::Press(CANCEL) => Some(msg(Event::CancelEditor)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            other => return Err(format!("“{HATCH_PATTERNS_TITLE}” penceresinde {other} yok")),
        })
    }
}

/// A library pattern as a project's: its name, its description, its families in paper millimetres.
fn library_def(name: &str) -> Option<HatchPatternDef> {
    let p = kentos_geometry_core::geom::hatch_pattern::library_pattern(name)?;
    let lines = p
        .lines
        .iter()
        .map(|l| kentos_commands::PatternLine {
            angle: l.angle,
            origin: l.origin,
            offset: l.offset,
            dashes: l.dashes.clone().unwrap_or_default(),
        })
        .collect();
    Some(HatchPatternDef {
        name: p.name.to_owned(),
        description: p.description.to_owned(),
        unit: HatchPatternUnit::Mm,
        lines,
        source: Some("KentOS kitaplığı".to_owned()),
        tile: None,
        category: None,
    })
}

pub(crate) fn column_of<'a>(description: String, meta: String) -> Element<'a, Message> {
    let mut c = Column::new().spacing(1).width(Fill);
    if !description.is_empty() {
        c = c.push(
            Elided::new(description)
                .size(typography::caption())
                .font(typography::ui())
                .width(Fill),
        );
    }
    c.push(
        Elided::new(meta)
            .size(typography::caption())
            .font(typography::ui())
            .width(Fill)
            .style(|theme: &Theme| iced::widget::text::Style {
                color: Some(Tokens::of(theme).muted),
            }),
    )
    .into()
}

/// What a load did, in a sentence.
fn loaded_words(file: &str, done: &HatchPatternsEdited) -> String {
    let mut parts = Vec::new();
    if !done.added.is_empty() {
        parts.push(format!("{} desen eklendi", done.added.len()));
    }
    if !done.replaced.is_empty() {
        parts.push(format!("{} desen değişti", done.replaced.len()));
    }
    if !done.skipped.is_empty() {
        parts.push(format!(
            "{} desen projede vardı, kaldı ({})",
            done.skipped.len(),
            done.skipped.join(", ")
        ));
    }
    if !done.problems.is_empty() {
        let first = &done.problems[0];
        parts.push(format!(
            "{} satır okunmadı (ilki {}. satır: {})",
            done.problems.len(),
            first.line,
            first.message
        ));
    }
    if parts.is_empty() {
        parts.push("alınacak desen yok".to_owned());
    }
    format!("{file}: {}.", parts.join("; "))
}
