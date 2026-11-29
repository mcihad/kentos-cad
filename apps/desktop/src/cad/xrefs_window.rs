//! Dış başvurular (docs/adr/0348 §5; `xref.attach`, `xref.manager`): another drawing file attached as a reference
//! through `cad.xrefs.edit`, and the drawing's references listed with their state through `cad.xrefs.list` —
//! Yeniden yükle, Boşalt, Yolu değiştir…, Kaldır, Bağla ▾. A changed or missing source is said when the drawing opens;
//! nothing is taken in without a command.

use std::path::{Path, PathBuf};

use iced::widget::{Column, Row, button, container, row};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{
    AssetKind, AssetState, AssetStatus, AssetVia, AssetsCheck, CommandResult, CommandWarning, Vec2,
    XrefBindMode, XrefInfo, XrefKind, XrefState, XrefsEdit, XrefsEdited, XrefsList, XrefsOperation,
};
use kentos_interaction::pick::PickPoint;
use kentos_native_application::{ExecutionContext, xrefs_edit, xrefs_list};
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::widget::{Dialog as Frame, NumberInput, Segmented};
use kentos_ui::{label, style};

use crate::app::{App, Message, Picker};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind};
use crate::traces::Control;
use kentos_interaction::Level;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    command_row!("xref.manager", |app, _id| app.open_xrefs()),
    command_row!("xref.attach", |app, _id| app.start_xref_attach()),
];

/// The window as the shell knows it (dialogs.rs).
pub static XREF_ATTACH: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("xref_attach", "XrefAttach", App::xref_attach_view)
        .titled(|_| crate::xrefs_window::ATTACH_TITLE.to_owned())
        .answered(App::xrefs_control)
        .closing(|app| {
            app.cad.xrefs = Default::default();
        });

/// The window as the shell knows it (dialogs.rs).
pub static XREFS: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("xrefs", "Xrefs", App::xrefs_view)
        .titled(|_| crate::xrefs_window::TITLE.to_owned())
        .answered(App::xrefs_control)
        .closing(|app| {
            app.cad.xrefs = Default::default();
        });

/// The windows' titles, which a trace names them by.
pub const TITLE: &str = "Dış başvurular";
pub const ATTACH_TITLE: &str = "Dış başvuru ekle";
const CLOSE: &str = "Kapat";
const RELOAD: &str = "Yeniden yükle";
const UNLOAD: &str = "Boşalt";
const REPATH: &str = "Yolu değiştir…";
const DETACH: &str = "Kaldır";
const OPEN_SOURCE: &str = "Kaynağı aç";
const BIND: &str = "Bağla";
const BIND_INSERT: &str = "Bağla, katmanları birleştir";
const ADD: &str = "Ekle…";
const ADD_PATH: &str = "Klasör ekle…";
const IN_PLACE: &str = "Yerinde ekle";
const ON_SCREEN: &str = "Noktayı seç";
const CANCEL: &str = "Vazgeç";
const RESET_LAYERS: &str = "Katmanları sıfırla";

/// Ekle or Bindir, as the segmented choice shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Attach,
    Overlay,
}

impl std::fmt::Display for Mode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Attach => "Ekle",
            Self::Overlay => "Bindir",
        })
    }
}

const MODES: [Mode; 2] = [Mode::Attach, Mode::Overlay];

/// The window's parts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    References,
    Paths,
    Others,
}

impl std::fmt::Display for Section {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::References => "Dış başvurular",
            Self::Paths => "Arama yolları",
            Self::Others => "Diğer bağlı dosyalar",
        })
    }
}

const SECTIONS: [Section; 3] = [Section::References, Section::Paths, Section::Others];

/// Dış başvuru ekle's choices, before the point.
#[derive(Clone, Debug)]
pub struct Attach {
    pub path: PathBuf,
    pub name: String,
    pub mode: Mode,
    pub scale: f64,
    /// Degrees, counterclockwise.
    pub rotation: f64,
    /// A PDF's page (docs/adr/0351 §2), from 1; none for a drawing.
    pub page: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct State {
    /// The list, as `cad.xrefs.list` gave it when the window opened or after a command.
    pub listed: Option<Vec<XrefInfo>>,
    /// The row chosen.
    pub chosen: Option<usize>,
    /// Bağla ▾ open.
    pub bind_menu: bool,
    /// Dış başvuru ekle's window, or its choices while the point is picked on the drawing.
    pub attach: Option<Attach>,
    pub picking: bool,
    /// The project's search paths (docs/adr/0349 §1).
    pub paths: Vec<String>,
    /// The drawing's other linked files: pictures, rasters, point clouds, tables, attachments, sources.
    pub others: Vec<AssetStatus>,
    pub section: Section,
    /// A reload or a repath previewed (docs/adr/1060 §9), written only on Uygula.
    pub pending: Option<crate::xrefs_review_view::Pending>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Attach,
    Repath,
    /// Yeniden bağla for the picture in this slot (docs/adr/0350 §1).
    Image(kentos_domain::Slot),
}

#[derive(Clone, Debug)]
pub enum Event {
    Picked(Purpose, Option<PathBuf>),
    Name(String),
    Mode(Mode),
    Scale(f64),
    Rotation(f64),
    InPlace,
    OnScreen,
    CancelAttach,
    Choose(usize),
    Reload,
    Unload,
    Repath,
    Detach,
    BindMenu,
    Bind(XrefBindMode),
    Add,
    Section(Section),
    AddPath,
    PathPicked(Option<PathBuf>),
    RemovePath(usize),
    /// Öznitelikler's Yeniden bağla… for a picture.
    RelinkImage(kentos_domain::Slot),
    /// Dış başvuru ekle's page of a PDF (docs/adr/0351 §2).
    Page(f64),
    /// The chosen PDF underlay's look: Soldur, Tek renk, Yazdır.
    Fade(f64),
    Monochrome(bool),
    Plot(bool),
    /// Kaynağı aç: the chosen reference's drawing in a tab of its own, to edit (docs/adr/0351 §5).
    OpenSource,
    /// Bu dosyaya bağla… for the chosen reference's candidate (docs/adr/1060 §2): its repath previewed.
    Candidate(usize),
    /// The previewed reload or repath written (Uygula), or let go (Vazgeç).
    Apply,
    Discard,
    /// Katmanları sıfırla: the reference's layers as its source has them (docs/adr/1060 §5).
    ResetLayers,
    Close,
}

fn msg(e: Event) -> Message {
    Message::Cad(crate::cad::Event::Xrefs(e))
}

fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

fn state_words(s: XrefState) -> (&'static str, Kind) {
    match s {
        XrefState::Loaded => ("Yüklü", Kind::Ok),
        XrefState::Unloaded => ("Boşaltıldı", Kind::Info),
        XrefState::Missing => ("Bulunamadı", Kind::Error),
        XrefState::Changed => ("Değişti", Kind::Warn),
    }
}

impl App {
    /// The open drawing's file, for the references' relative paths and the cycle check.
    pub(crate) fn drawing_path(&self) -> Option<String> {
        self.document
            .as_ref()?
            .path
            .as_ref()
            .map(|p| p.display().to_string())
    }

    fn xrefs_listed(&self) -> Option<Vec<XrefInfo>> {
        let doc = self.document.as_ref()?;
        // The window reviews the network (docs/adr/1060 §1): revisions, depth, sheets, layer states, candidates.
        let input = XrefsList {
            drawing: self.drawing_path(),
            affected: true,
            review: true,
        };
        match xrefs_list::plan(&ExecutionContext::new(&mut doc.model.clone()), &input) {
            CommandResult::Completed { output, .. } => Some(nested_under(output.xrefs)),
            _ => None,
        }
    }

    /// The other linked files (Diğer bağlı dosyalar) and the search paths, as the drawing has them now.
    fn xrefs_others(&mut self) {
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let drawing = self.drawing_path();
        // Pictures, tables and attachments with their SHA-256 where one is kept; a bound layer's source (a large file) only
        // looked for.
        let near = AssetsCheck {
            drawing: drawing.clone(),
            kinds: Some(vec![
                AssetKind::Image,
                AssetKind::Raster,
                AssetKind::PointCloud,
                AssetKind::Table,
                AssetKind::Attachment,
            ]),
            digests: Some(true),
        };
        let sources = AssetsCheck {
            drawing,
            kinds: Some(vec![AssetKind::Source]),
            digests: Some(false),
        };
        let mut others =
            kentos_native_application::assets_check::check_in(&doc.model, &near).assets;
        others
            .extend(kentos_native_application::assets_check::check_in(&doc.model, &sources).assets);
        self.cad.xrefs.others = others;
        self.cad.xrefs.paths = doc.model.settings().xref_paths.clone();
    }

    /// Dış başvurular (`xref.manager`).
    pub(crate) fn open_xrefs(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return;
        }
        self.cad.xrefs.listed = self.xrefs_listed();
        self.cad.xrefs.chosen = self
            .cad
            .xrefs
            .listed
            .as_ref()
            .filter(|l| !l.is_empty())
            .map(|_| 0);
        self.cad.xrefs.bind_menu = false;
        self.xrefs_others();
        self.show(&XREFS);
    }

    /// Dış başvuru ekle… (`xref.attach`): the source drawing asked for, then its window.
    pub(crate) fn start_xref_attach(&mut self) -> Task<Message> {
        if self.document.is_none() {
            self.output("Açık çizim yok.");
            return Task::none();
        }
        self.pick_xref_file(Purpose::Attach)
    }

    fn pick_xref_file(&mut self, purpose: Purpose) -> Task<Message> {
        if let Picker::File(path) = &self.picker {
            return Task::done(msg(Event::Picked(purpose, Some(path.clone()))));
        }
        let title = match purpose {
            Purpose::Attach => ATTACH_TITLE,
            Purpose::Repath => "Dış başvurunun yeni yolu",
            Purpose::Image(_) => "Resmin yeni dosyası",
        };
        let (kind, extensions): (&str, &[&str]) = match purpose {
            Purpose::Image(_) => ("PNG ya da JPEG resmi", &["png", "jpg", "jpeg"]),
            _ => ("KentOS çizimi (.kcad) ya da PDF", &["kcad", "pdf"]),
        };
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title(title)
                    .add_filter(kind, extensions)
                    .pick_file()
                    .await?;
                Some(file.path().to_path_buf())
            },
            move |path| msg(Event::Picked(purpose, path)),
        )
    }

    /// Runs `operation` as one step; the answer said, the list read again.
    pub(crate) fn xref_run(&mut self, operation: XrefsOperation) -> Option<XrefsEdited> {
        self.xref_run_with(operation, false)
    }

    /// A reload or a repath planned with its diff (docs/adr/1060 §4): the preview card, nothing written.
    pub(crate) fn xref_preview(&mut self, operation: XrefsOperation, title: String) {
        let drawing = self.drawing_path();
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let input = XrefsEdit {
            operation: operation.clone(),
            drawing,
            expected_revision: None,
            diff: true,
        };
        match xrefs_edit::plan(&ExecutionContext::new(&mut doc.model), &input) {
            CommandResult::Completed { output, warnings } => {
                self.cad.xrefs.pending = Some(crate::xrefs_review_view::Pending {
                    operation,
                    title,
                    output,
                    warnings,
                });
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.cad.xrefs.pending = None;
                self.warn(format!("{TITLE}: {}", error.message));
            }
            _ => {}
        }
    }

    fn xref_run_with(&mut self, operation: XrefsOperation, diff: bool) -> Option<XrefsEdited> {
        let locked = self.tree_locked();
        let drawing = self.drawing_path();
        let doc = self.document.as_mut()?;
        let input = XrefsEdit {
            operation,
            drawing,
            expected_revision: None,
            diff,
        };
        // A project whose layer tree is not ours to change takes no new layer.
        if let Some(locked) = locked
            && let CommandResult::Completed { output, .. } =
                xrefs_edit::plan(&ExecutionContext::new(&mut doc.model), &input)
            && !output.layers.is_empty()
        {
            self.warn(format!("{TITLE}: {locked}"));
            return None;
        }
        let (output, warnings) =
            match xrefs_edit::execute(&mut ExecutionContext::new(&mut doc.model), input) {
                CommandResult::Completed { output, warnings } => (output, warnings),
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => {
                    self.warn(format!("{TITLE}: {}", error.message));
                    return None;
                }
                _ => return None,
            };
        self.say_warnings(&warnings);
        if self.shows(&XREFS) {
            self.cad.xrefs.listed = self.xrefs_listed();
            let n = self.cad.xrefs.listed.as_ref().map_or(0, Vec::len);
            self.cad.xrefs.chosen = self
                .cad
                .xrefs
                .chosen
                .filter(|k| *k < n)
                .or((n > 0).then_some(0));
            self.xrefs_others();
        }
        // A command answered: the files as they are now are the ones seen.
        self.xref_watch_seen();
        Some(output)
    }

    /// Yeniden bağla: the picture at `slot` shows `path` (`cad.images.edit`), one step.
    fn image_relinked(&mut self, slot: kentos_domain::Slot, path: &Path) {
        let drawing = self.document.as_ref().and_then(|d| d.path.clone());
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let Some(uid) = doc.model.uid(slot) else {
            return;
        };
        let operation = kentos_commands::ImagesOperation::Relink {
            uids: vec![uid.to_string()],
            file: path.display().to_string(),
        };
        // The frame as it was and the new file's pixels: another shape is stretched into the frame, said.
        let frame = match doc.model.get(slot) {
            Some(kentos_commands::Entity::Image(i)) => Some((i.image.width, i.image.height)),
            _ => None,
        };
        let pixels = std::fs::read(path).ok().and_then(|bytes| {
            let item = crate::pictures::library_item(&file_name(path), &bytes)
                .ok()?
                .1;
            let size = |k: &str| item.get(k).and_then(serde_json::Value::as_f64);
            Some((size("width")?, size("height")?))
        });
        let said = crate::pictures::edit(&mut doc.model, operation, drawing.as_deref());
        if said.is_empty() {
            self.say(
                Level::Success,
                format!("Resim artık {} dosyasını gösteriyor.", file_name(path)),
            );
            if let (Some((w, h)), Some((pw, ph))) = (frame, pixels)
                && let Some(note) = crate::pictures::stretch_note(w, h, pw, ph)
            {
                self.warn(note);
            }
        }
        for s in said {
            self.warn(format!("Resmin kaynağı: {s}"));
        }
    }

    pub(crate) fn say_warnings(&mut self, warnings: &[CommandWarning]) {
        for w in warnings {
            self.warn(format!("{TITLE}: {}", w.message));
        }
    }

    fn attach_now(&mut self, at: Option<Vec2>) {
        let Some(a) = self.cad.xrefs.attach.take() else {
            return;
        };
        let layer = self
            .document
            .as_ref()
            .map(|d| d.model.layers().active().to_owned())
            .unwrap_or_default();
        let operation = XrefsOperation::Attach {
            path: a.path.display().to_string(),
            mode: match a.mode {
                Mode::Attach => XrefKind::Attach,
                Mode::Overlay => XrefKind::Overlay,
            },
            name: Some(a.name.clone()).filter(|n| !n.trim().is_empty()),
            at,
            scale: Some(a.scale),
            rotation: Some(a.rotation),
            layer_id: layer,
            page: a.page,
        };
        if let Some(done) = self.xref_run(operation) {
            let mut parts = vec![format!("{} nesne", done.objects)];
            if !done.layers.is_empty() {
                parts.push(format!("{} yeni katman", done.layers.len()));
            }
            if !done.nested.is_empty() {
                parts.push(format!(
                    "{} iç blok ya da iç içe dış başvuru",
                    done.nested.len()
                ));
            }
            self.say(
                Level::Success,
                format!(
                    "“{}” dış başvuru olarak eklendi: “{}”, {}; katmanları “Dış başvuru: {}” grubunda (tek adımda geri alınır).",
                    file_name(&a.path),
                    done.name,
                    parts.join(", "),
                    done.name
                ),
            );
        }
    }

    /// The point Dış başvuru ekle asked for (input.rs); false when it asked none.
    pub(crate) fn xrefs_picked(&mut self, p: Option<kentos_interaction::Vec2>) -> bool {
        if !std::mem::take(&mut self.cad.xrefs.picking) {
            return false;
        }
        match p {
            Some(p) => self.attach_now(Some(Vec2 { x: p.x, y: p.y })),
            None => {
                // Esc: the window comes back with its choices.
                self.show(&XREF_ATTACH);
            }
        }
        true
    }

    /// The search paths written (a setting): the list and its states read again.
    fn xrefs_paths(&mut self, paths: Vec<String>) {
        if let Some(done) = self.xref_run(XrefsOperation::Paths { paths }) {
            self.say(
                Level::Success,
                if done.paths.is_empty() {
                    "Dış başvuruların arama yolu yok.".to_owned()
                } else {
                    format!("Dış başvuruların arama yolları: {}.", done.paths.join("; "))
                },
            );
        }
        self.open_xrefs();
    }

    /// The chosen PDF underlay's look written, one step.
    fn underlay_look(&mut self, fade: Option<u8>, monochrome: Option<bool>, plot: Option<bool>) {
        let Some(name) = self.chosen_name() else {
            return;
        };
        if self
            .xref_run(XrefsOperation::Underlay {
                name,
                fade,
                monochrome,
                plot,
            })
            .is_some()
        {
            self.xrefs_others();
        }
    }

    /// Kaynağı aç (docs/adr/0351 §5): the chosen reference's source drawing in a tab of its own. Its edits are that
    /// file's, saved there with their own undo; this drawing takes them on Yeniden yükle.
    fn open_xref_source(&mut self) -> Task<Message> {
        let listed = self.cad.xrefs.listed.as_deref().unwrap_or_default();
        let Some(x) = self.cad.xrefs.chosen.and_then(|k| listed.get(k)).cloned() else {
            return Task::none();
        };
        if x.page.is_some() {
            self.warn(
                "Bir PDF altlığının kaynağı çizim değil, PDF dosyasıdır; KentOS'ta düzenlenmez.",
            );
            return Task::none();
        }
        let search = self
            .document
            .as_ref()
            .map(|d| d.model.settings().xref_paths.clone())
            .unwrap_or_default();
        let drawing = self.drawing_path();
        // The source as every face finds it (docs/adr/1060 §6): a fallback of the same name is opened only when its
        // bytes are the ones loaded, never another drawing that shares the name.
        let kept = self
            .document
            .as_ref()
            .and_then(|d| d.model.block(x.block))
            .and_then(|b| b.xref.clone());
        let Some(kept) = kept else {
            return Task::none();
        };
        let found = kentos_native_application::xrefs::found_source(
            &kept.path,
            kept.relative.as_deref(),
            &kept.digest,
            drawing.as_deref(),
            &search,
        );
        let Some(at) = found.at else {
            self.warn(format!(
                "“{}” kaynağı bulunamadı; önce Yolu değiştir… ile bağlayın.",
                x.name
            ));
            return Task::none();
        };
        if drawing.as_deref().is_some_and(|d| Path::new(d) == at) {
            self.warn("Kaynak açık çizimin kendisi.");
            return Task::none();
        }
        if self.document.is_some()
            && let Some(why) = self.tabs_held()
        {
            self.warn(why);
            return Task::none();
        }
        self.dialog = None;
        self.say(
            Level::Info,
            format!(
                "“{}” kaynağı yeni sekmede açılıyor; değişiklikleri o dosyaya kaydedilir, kendi geri almasıyla. Bu çizim onları Yeniden yükle ile alır.",
                x.name
            ),
        );
        self.start_opening(at, crate::opening::Purpose::Tab)
    }

    fn chosen_name(&self) -> Option<String> {
        let listed = self.cad.xrefs.listed.as_ref()?;
        listed.get(self.cad.xrefs.chosen?).map(|x| x.name.clone())
    }

    pub(crate) fn xrefs_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Picked(_, None) => {}
            Event::Picked(Purpose::Attach, Some(path)) => {
                let name = path
                    .file_stem()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned());
                // A PDF is an underlay of one of its pages (docs/adr/0351 §2).
                let pdf = std::fs::read(&path).is_ok_and(|b| kentos_formats::pdf::is_pdf(&b));
                self.cad.xrefs.attach = Some(Attach {
                    path,
                    name,
                    mode: Mode::Attach,
                    scale: 1.0,
                    rotation: 0.0,
                    page: pdf.then_some(1),
                });
                self.show(&XREF_ATTACH);
            }
            Event::Picked(Purpose::Image(slot), Some(path)) => self.image_relinked(slot, &path),
            Event::RelinkImage(slot) => return self.pick_xref_file(Purpose::Image(slot)),
            Event::Picked(Purpose::Repath, Some(path)) => {
                if let Some(name) = self.chosen_name() {
                    let title = format!("Yolu değiştir: {name} → {}", file_name(&path));
                    let path = path.display().to_string();
                    self.xref_preview(XrefsOperation::Repath { name, path }, title);
                }
            }
            Event::Candidate(k) => {
                let listed = self.cad.xrefs.listed.as_deref().unwrap_or_default();
                let picked = self
                    .cad
                    .xrefs
                    .chosen
                    .and_then(|c| listed.get(c))
                    .and_then(|x| {
                        x.candidates
                            .get(k)
                            .map(|c| (x.name.clone(), c.path.clone()))
                    });
                if let Some((name, path)) = picked {
                    let title = format!("Yolu değiştir: {name} → {}", file_name(Path::new(&path)));
                    self.xref_preview(XrefsOperation::Repath { name, path }, title);
                }
            }
            Event::Apply => {
                if let Some(p) = self.cad.xrefs.pending.take()
                    && let Some(done) = self.xref_run_with(p.operation, true)
                {
                    let changed = done
                        .diff
                        .as_ref()
                        .map_or(0, |d| d.changed + d.added + d.removed);
                    self.say(
                        Level::Success,
                        format!(
                            "{}: {} nesne, {changed} parça değişti (tek adımda geri alınır).",
                            p.title, done.objects
                        ),
                    );
                }
            }
            Event::Discard => self.cad.xrefs.pending = None,
            Event::ResetLayers => {
                if let Some(name) = self.chosen_name()
                    && let Some(done) = self.xref_run(XrefsOperation::ResetLayers { name })
                {
                    self.say(
                        Level::Success,
                        if done.reset.is_empty() {
                            format!("“{}” katmanları zaten kaynağınki gibi.", done.name)
                        } else {
                            format!(
                                "“{}” katmanları kaynağa döndü: {}. Katman durumları ve pafta pencerelerinin kendi ezmeleri değişmedi.",
                                done.name,
                                done.reset.join(", ")
                            )
                        },
                    );
                }
            }
            Event::Name(t) => {
                if let Some(a) = self.cad.xrefs.attach.as_mut() {
                    a.name = t;
                }
            }
            Event::Mode(m) => {
                if let Some(a) = self.cad.xrefs.attach.as_mut() {
                    a.mode = m;
                }
            }
            Event::Scale(v) => {
                if let Some(a) = self.cad.xrefs.attach.as_mut() {
                    a.scale = v;
                }
            }
            Event::Rotation(v) => {
                if let Some(a) = self.cad.xrefs.attach.as_mut() {
                    a.rotation = v;
                }
            }
            Event::Page(v) => {
                if let Some(a) = self.cad.xrefs.attach.as_mut().filter(|a| a.page.is_some()) {
                    a.page = Some(v.round().clamp(1.0, f64::from(u32::MAX)) as u32);
                }
            }
            Event::Fade(v) => {
                self.underlay_look(Some(v.round().clamp(0.0, 80.0) as u8), None, None)
            }
            Event::Monochrome(on) => self.underlay_look(None, Some(on), None),
            Event::Plot(on) => self.underlay_look(None, None, Some(on)),
            Event::OpenSource => return self.open_xref_source(),
            Event::InPlace => {
                self.dialog = None;
                self.attach_now(None);
            }
            Event::OnScreen => {
                self.dialog = None;
                self.cad.xrefs.picking = true;
                self.say(Level::Command, ATTACH_TITLE.to_owned());
                self.field = None;
                self.snap = None;
                self.session.run(Box::new(PickPoint::new(
                    "",
                    "Dış başvurunun yeri (kaynağın 0,0 noktası)",
                )));
                self.with_tool(|s, cx| s.activate(cx));
            }
            Event::CancelAttach => {
                self.cad.xrefs.attach = None;
                self.dialog = None;
            }
            Event::Choose(k) => {
                self.cad.xrefs.chosen = Some(k);
                self.cad.xrefs.bind_menu = false;
                self.cad.xrefs.pending = None;
            }
            Event::Reload => {
                // Previewed first (docs/adr/1060 §4): Uygula writes it.
                if let Some(name) = self.chosen_name() {
                    let title = format!("Yeniden yükle: {name}");
                    self.xref_preview(XrefsOperation::Reload { name }, title);
                }
            }
            Event::Unload => {
                if let Some(name) = self.chosen_name()
                    && let Some(done) = self.xref_run(XrefsOperation::Unload { name })
                {
                    self.say(Level::Success, format!("“{}” boşaltıldı; yerleştirmeleri kaldı, Yeniden yükle içeriğini getirir.", done.name));
                }
            }
            Event::Repath => return self.pick_xref_file(Purpose::Repath),
            Event::Detach => {
                if let Some(name) = self.chosen_name()
                    && let Some(done) = self.xref_run(XrefsOperation::Detach { name })
                {
                    self.say(
                        Level::Success,
                        format!(
                            "“{}” kaldırıldı: {} yerleştirmesiyle (tek adımda geri alınır).",
                            done.name, done.removed
                        ),
                    );
                }
            }
            Event::BindMenu => self.cad.xrefs.bind_menu = !self.cad.xrefs.bind_menu,
            Event::Bind(mode) => {
                self.cad.xrefs.bind_menu = false;
                if let Some(name) = self.chosen_name()
                    && let Some(done) = self.xref_run(XrefsOperation::Bind { name, mode })
                {
                    let merged = if done.merged.is_empty() {
                        String::new()
                    } else {
                        format!("; birleşen katmanlar: {}", done.merged.join(", "))
                    };
                    self.say(
                        Level::Success,
                        format!("“{}” sıradan blok oldu{merged}.", done.name),
                    );
                }
            }
            Event::Add => {
                self.dialog = None;
                return self.start_xref_attach();
            }
            Event::AddPath => {
                if let Picker::File(path) = &self.picker {
                    let folder = path.parent().map(Path::to_path_buf);
                    return Task::done(msg(Event::PathPicked(folder)));
                }
                return Task::perform(
                    async {
                        let folder = rfd::AsyncFileDialog::new()
                            .set_title("Arama yolu")
                            .pick_folder()
                            .await?;
                        Some(folder.path().to_path_buf())
                    },
                    |folder| msg(Event::PathPicked(folder)),
                );
            }
            Event::Section(s) => self.cad.xrefs.section = s,
            Event::PathPicked(None) => {}
            Event::PathPicked(Some(folder)) => {
                let mut paths = self.cad.xrefs.paths.clone();
                paths.push(folder.display().to_string());
                self.xrefs_paths(paths);
            }
            Event::RemovePath(k) => {
                let mut paths = self.cad.xrefs.paths.clone();
                if k < paths.len() {
                    paths.remove(k);
                    self.xrefs_paths(paths);
                }
            }
            Event::Close => {
                self.cad.xrefs = State::default();
                self.dialog = None;
            }
        }
        Task::none()
    }

    pub(crate) fn xrefs_view(&self) -> Element<'_, Message> {
        let listed = self.cad.xrefs.listed.as_deref().unwrap_or_default();
        let chosen = self.cad.xrefs.chosen.and_then(|k| listed.get(k));
        let counts = |s: XrefState| listed.iter().filter(|x| x.state == s).count();
        let line = if listed.is_empty() {
            words::text_line(
                Kind::Info,
                "Bu çizimde dış başvuru yok. Ekle… ile başka bir çizimi kaynağına bağlı ekleyin.",
            )
        } else if counts(XrefState::Changed) + counts(XrefState::Missing) > 0 {
            words::text_line(
                Kind::Warn,
                format!(
                    "{} dış başvuru; {} değişti, {} bulunamadı. Çizim onların son yüklenen hâlini gösterir.",
                    listed.len(),
                    counts(XrefState::Changed),
                    counts(XrefState::Missing)
                ),
            )
        } else if counts(XrefState::Unloaded) > 0 {
            // Unloaded is not "as its source" (UR2-027): the drawing holds none of its content until Yeniden yükle.
            let unloaded = counts(XrefState::Unloaded);
            let rest = listed.len() - unloaded;
            words::text_line(
                Kind::Info,
                if rest == 0 {
                    format!(
                        "{unloaded} başvuru boşaltıldı: çizimde içeriği yok; Yeniden yükle ile geri gelir."
                    )
                } else {
                    format!(
                        "{} dış başvuru; {unloaded} boşaltıldı (çizimde içeriği yok), {rest} kaynağıyla aynı.",
                        listed.len()
                    )
                },
            )
        } else {
            words::text_line(
                Kind::Ok,
                format!("{} dış başvuru, hepsi kaynağıyla aynı.", listed.len()),
            )
        };
        let mut list = Column::new().spacing(4);
        for (k, x) in listed.iter().enumerate() {
            let (state, kind) = state_words(x.state);
            let mut meta = vec![
                match x.kind {
                    XrefKind::Attach => "Ekle".to_owned(),
                    XrefKind::Overlay => "Bindir".to_owned(),
                },
                format!("{} nesne", x.objects),
            ];
            match &x.parent {
                Some(p) => meta.push(format!("“{p}” getirdi")),
                None => meta.push(format!("{} yerleştirme", x.inserts)),
            }
            if let Some(d) = &x.digest {
                meta.push(format!("rev. {}", crate::xrefs_review_view::short(d)));
            }
            if x.content == Some(kentos_commands::XrefContent::Cached) {
                meta.push("son yüklenen kopya".to_owned());
            }
            let ambiguous = x.tried.iter().find(|p| p.contains("içerik özeti farklı"));
            let place = if let Some(candidate) = ambiguous {
                let path = candidate.split(" (").next().unwrap_or(candidate);
                format!(
                    "Aynı adlı farklı dosya: {path}. Otomatik bağlanmadı; onaylamak için {REPATH} seçin."
                )
            } else {
                match x.via {
                    AssetVia::SearchPath => format!("{} · arama yolundan bulundu", x.path),
                    AssetVia::Relative => format!("{} · göreli yolundan bulundu", x.path),
                    _ if !x.tried.is_empty() => format!("Denenen: {}", x.tried.join("; ")),
                    _ => x.path.clone(),
                }
            };
            let text = Column::new()
                .spacing(2)
                .push(label::body(x.name.clone()).wrapping(iced::widget::text::Wrapping::None))
                .push(label::caption(meta.join(" · ")))
                .push(label::caption(place).wrapping(iced::widget::text::Wrapping::WordOrGlyph));
            let glyph = match x.state {
                XrefState::Loaded => "xrefAttach",
                XrefState::Unloaded => "xrefManager",
                XrefState::Missing | XrefState::Changed => "warning",
            };
            let face = row![
                container(icon(crate::icons::from_web(Some(glyph))).size(18.0)).padding(
                    iced::Padding {
                        // As deep as it is in the network (docs/adr/1060 §1).
                        left: 18.0
                            * x.depth
                                .map_or(if x.parent.is_some() { 1.0 } else { 0.0 }, f64::from)
                                as f32,
                        ..Default::default()
                    }
                ),
                container(text).width(Fill).clip(true),
                state_chip(kind, state),
            ]
            .spacing(10)
            .align_y(Center);
            list = list.push(
                button(face)
                    .on_press(msg(Event::Choose(k)))
                    .padding([6, 10])
                    .width(Fill)
                    .style(style::button::row(self.cad.xrefs.chosen == Some(k))),
            );
        }
        let top = chosen.is_some_and(|x| x.parent.is_none());
        let on = |e: Event| top.then(|| msg(e));
        let mut actions = Row::new()
            .spacing(8)
            .push(words::secondary(RELOAD, on(Event::Reload)))
            .push(words::secondary(UNLOAD, on(Event::Unload)))
            .push(words::secondary(REPATH, on(Event::Repath)))
            .push(words::secondary(DETACH, on(Event::Detach)))
            .push(words::secondary(OPEN_SOURCE, on(Event::OpenSource)))
            .push(words::secondary(RESET_LAYERS, on(Event::ResetLayers)))
            .push(words::secondary(
                if self.cad.xrefs.bind_menu {
                    "Bağla ▴"
                } else {
                    "Bağla ▾"
                },
                on(Event::BindMenu),
            ));
        if chosen.is_some_and(|x| x.parent.is_some()) {
            actions = actions.push(label::caption("İç içe olanı onu getiren değiştirir."));
        }
        let sections = Segmented::new(SECTIONS, self.cad.xrefs.section, |s| msg(Event::Section(s)));
        let mut body = Column::new().spacing(12).push(sections);
        match self.cad.xrefs.section {
            Section::References => {
                // The list shorter when the review below it shows (the window fits 1100 × 650).
                let below: Option<Element<'_, Message>> = match (&self.cad.xrefs.pending, chosen) {
                    (Some(p), _) => Some(self.xref_pending_view(p)),
                    (None, Some(x)) => Some(self.xref_detail_view(x)),
                    (None, None) => None,
                };
                body = body.push(words::summary(vec![line])).push(
                    iced::widget::scrollable(list.padding(iced::Padding {
                        right: 14.0,
                        ..Default::default()
                    }))
                    .height(if below.is_some() { 150.0 } else { 300.0 }),
                );
                if let Some(b) = below {
                    body = body.push(iced::widget::scrollable(b).height(150.0));
                }
                body = body.push(actions);
                // A PDF underlay's look (docs/adr/0351 §2).
                if let Some(x) = chosen.filter(|x| top && x.page.is_some()) {
                    let look = x.underlay.clone().unwrap_or_default();
                    body = body.push(
                        row![
                            words::field(
                                "Soldur (%)",
                                NumberInput::new(f64::from(look.fade), |v| msg(Event::Fade(v)))
                                    .range(0.0..=80.0)
                                    .step(10.0)
                                    .decimals(0)
                                    .width(90),
                                None,
                            ),
                            kentos_ui::widget::Switch::new(look.monochrome, |on| msg(
                                Event::Monochrome(on)
                            ))
                            .label("Tek renk"),
                            kentos_ui::widget::Switch::new(look.plot, |on| msg(Event::Plot(on)))
                                .label("Yazdır"),
                        ]
                        .spacing(16)
                        .align_y(Center),
                    );
                }
            }
            Section::Paths => body = body.push(self.xref_paths_view()),
            Section::Others => body = body.push(self.xref_others_view()),
        }
        if self.cad.xrefs.bind_menu && top && self.cad.xrefs.section == Section::References {
            body = body.push(
                container(
                    Column::new()
                        .spacing(2)
                        .push(menu_item(
                            BIND,
                            "Sıradan blok olur; katmanları “Dış başvuru” grubunda kalır.",
                            Event::Bind(XrefBindMode::Bind),
                        ))
                        .push(menu_item(
                            BIND_INSERT,
                            "Katmanları bu çizimin aynı yoldaki katmanlarıyla birleşir.",
                            Event::Bind(XrefBindMode::Insert),
                        )),
                )
                .padding(4)
                .style(style::container::field_box),
            );
        }
        Frame::new(TITLE)
            .push(body)
            .aside(words::ghost(ADD, Some(msg(Event::Add))))
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(860.0)
            .modal(msg(Event::Close))
    }

    /// Arama yolları: the project's folders in order, each removable, and Klasör ekle….
    fn xref_paths_view(&self) -> Element<'_, Message> {
        let line = words::text_line(
            Kind::Info,
            "Kaynak kayıtlı yolunda ve açık çizimin klasöründeki göreli yolunda yoksa bu klasörlerde, sırasıyla aranır: önce göreli yoluyla, sonra dosyanın adıyla. Göreli klasör projenin dosyasının klasöründendir. Arama yolları projenin ayarıdır.",
        );
        let mut list = Column::new().spacing(4);
        if self.cad.xrefs.paths.is_empty() {
            list = list.push(label::caption("Arama yolu yok."));
        }
        for (k, p) in self.cad.xrefs.paths.iter().enumerate() {
            list = list.push(
                container(
                    row![
                        icon(Icon::Folder).size(16.0).tone(Tone::Muted),
                        container(
                            label::body(p.clone()).wrapping(iced::widget::text::Wrapping::None)
                        )
                        .width(Fill)
                        .clip(true),
                        button(icon(Icon::Close).size(12.0).tone(Tone::Muted))
                            .on_press(msg(Event::RemovePath(k)))
                            .padding(kentos_ui::theme::metrics::icon_small(12.0))
                            .style(style::button::ghost),
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .padding([4, 10])
                .style(style::container::field_box)
                .width(Fill),
            );
        }
        Column::new()
            .spacing(12)
            .push(words::summary(vec![line]))
            .push(iced::widget::scrollable(list).height(260.0))
            .push(Row::new().push(words::secondary(ADD_PATH, Some(msg(Event::AddPath)))))
            .into()
    }

    /// Diğer bağlı dosyalar: the drawing's pictures, rasters, point clouds, tables, attachments and sources, read-only.
    fn xref_others_view(&self) -> Element<'_, Message> {
        let others = &self.cad.xrefs.others;
        let bad = others
            .iter()
            .filter(|a| matches!(a.state, AssetState::Missing | AssetState::Changed))
            .count();
        let line = if others.is_empty() {
            words::text_line(
                Kind::Info,
                "Çizimin başka bağlı dosyası yok: resimler ve rasterler gömülü ya da hiç yok.",
            )
        } else if bad > 0 {
            words::text_line(
                Kind::Warn,
                format!(
                    "{} bağlı dosyanın {bad} tanesi bulunamadı ya da değişti.",
                    others.len()
                ),
            )
        } else {
            words::text_line(
                Kind::Ok,
                format!("{} bağlı dosya, hepsi yerinde.", others.len()),
            )
        };
        let mut list = Column::new().spacing(4);
        for a in others {
            let what = match a.kind {
                AssetKind::Image => "Resim",
                AssetKind::Raster => "Raster",
                AssetKind::PointCloud => "Nokta bulutu",
                AssetKind::Table => "Tablo",
                AssetKind::Attachment => "Ek",
                AssetKind::Source => "Bağlı katman",
                AssetKind::Xref => "Dış başvuru",
                AssetKind::WorkFile => "Harita işi dosyası",
            };
            let (state, kind) = match a.state {
                AssetState::Ok => ("Yerinde", Kind::Ok),
                AssetState::Changed => ("Değişti", Kind::Warn),
                AssetState::Missing => ("Bulunamadı", Kind::Error),
                AssetState::Unloaded => ("Boşaltıldı", Kind::Info),
                AssetState::Remote => ("Adres", Kind::Info),
                AssetState::Database => ("Veritabanı", Kind::Info),
            };
            let place = match (&a.found, a.via) {
                (Some(f), AssetVia::Relative) => format!("{f} · göreli yolundan"),
                (Some(f), _) => f.clone(),
                (None, _) if !a.tried.is_empty() => format!("Denenen: {}", a.tried.join("; ")),
                (None, _) => a.path.clone(),
            };
            let text = Column::new()
                .spacing(2)
                .push(
                    label::body(format!("{what} · {}", a.name))
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .push(label::caption(place).wrapping(iced::widget::text::Wrapping::None));
            list = list.push(
                container(
                    row![
                        container(text).width(Fill).clip(true),
                        state_chip(kind, state)
                    ]
                    .spacing(10)
                    .align_y(Center),
                )
                .padding([6, 10])
                .width(Fill),
            );
        }
        Column::new()
            .spacing(12)
            .push(words::summary(vec![line]))
            .push(iced::widget::scrollable(list).height(300.0))
            .into()
    }

    pub(crate) fn xref_attach_view(&self) -> Element<'_, Message> {
        let Some(a) = &self.cad.xrefs.attach else {
            return iced::widget::text("").into();
        };
        let line = words::text_line(
            Kind::Info,
            format!(
                "“{}” bu çizime kaynağına bağlı bir blok olarak eklenir; katmanları “Dış başvuru: ad” grubunda gelir. Kaynak değişince Dış başvurular söyler, Yeniden yükle alır.",
                file_name(&a.path)
            ),
        );
        let name = kentos_ui::widget::text_field("Dosyanın adı", &a.name)
            .on_input(|t| msg(Event::Name(t)));
        let numbers = row![
            words::field(
                "Ölçek",
                NumberInput::new(a.scale, |v| msg(Event::Scale(v)))
                    .range(0.000_001..=1_000_000.0)
                    .step(0.5)
                    .decimals(3)
                    .point()
                    .width(120),
                None
            ),
            words::field(
                "Dönüş (°)",
                NumberInput::new(a.rotation, |v| msg(Event::Rotation(v)))
                    .step(15.0)
                    .decimals(2)
                    .point()
                    .width(120),
                None
            ),
        ]
        .spacing(16);
        let numbers = match a.page {
            Some(page) => numbers.push(words::field(
                "Sayfa",
                NumberInput::new(f64::from(page), |v| msg(Event::Page(v)))
                    .range(1.0..=100_000.0)
                    .step(1.0)
                    .decimals(0)
                    .width(90),
                None,
            )),
            None => numbers,
        };
        let line = match a.page {
            Some(_) => words::text_line(
                Kind::Info,
                "PDF'in sayfası altlık olur: çizgileri, dolguları ve yazıları kâğıt boyunda (1 mm kâğıt 1 mm çizim), sol alt köşesi eklenen noktada. Resimler alınmaz; altlıktan alınan ölçü kâğıttandır.",
            ),
            None => line,
        };
        let body = Column::new()
            .spacing(12)
            .push(words::summary(vec![line]))
            .push(words::file_line(
                &file_name(&a.path),
                a.path
                    .parent()
                    .map_or_else(String::new, |p| p.display().to_string()),
            ))
            .push(words::field("Ad", name, None))
            .push(words::field(
                "Tür",
                Segmented::new(MODES, a.mode, |m| msg(Event::Mode(m))),
                Some(match a.mode {
                    Mode::Attach => {
                        "Bu çizimi dış başvuru olarak alan çizimde de görünür.".to_owned()
                    }
                    Mode::Overlay => {
                        "Yalnız bu çizimde görünür; bu çizimi alan çizime gelmez.".to_owned()
                    }
                }),
            ))
            .push(numbers);
        Frame::new(ATTACH_TITLE)
            .push(body)
            .aside(words::ghost(CANCEL, Some(msg(Event::CancelAttach))))
            .action(words::secondary(ON_SCREEN, Some(msg(Event::OnScreen))))
            .action(words::primary(IN_PLACE, Some(msg(Event::InPlace))))
            .width(560.0)
            .modal(msg(Event::CancelAttach))
    }

    /// The windows' buttons by their words (a trace's `dialog` step).
    pub(crate) fn xrefs_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(RELOAD) => Some(msg(Event::Reload)),
            Control::Press(UNLOAD) => Some(msg(Event::Unload)),
            Control::Press(DETACH) => Some(msg(Event::Detach)),
            Control::Press(OPEN_SOURCE) => Some(msg(Event::OpenSource)),
            Control::Press(BIND) => Some(msg(Event::Bind(XrefBindMode::Bind))),
            Control::Press(BIND_INSERT) => Some(msg(Event::Bind(XrefBindMode::Insert))),
            Control::Press(IN_PLACE) => Some(msg(Event::InPlace)),
            Control::Press(ON_SCREEN) => Some(msg(Event::OnScreen)),
            Control::Press(CANCEL) if self.cad.xrefs.pending.is_some() => Some(msg(Event::Discard)),
            Control::Press(CANCEL) => Some(msg(Event::CancelAttach)),
            Control::Press(crate::xrefs_review_view::APPLY) => Some(msg(Event::Apply)),
            Control::Press(RESET_LAYERS) => Some(msg(Event::ResetLayers)),
            Control::Press(ADD_PATH) => Some(msg(Event::AddPath)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

/// The references each followed by those it brought (and theirs), as the list shows them.
fn nested_under(all: Vec<XrefInfo>) -> Vec<XrefInfo> {
    fn take(name: Option<&str>, all: &mut Vec<Option<XrefInfo>>, out: &mut Vec<XrefInfo>) {
        let here: Vec<usize> = (0..all.len())
            .filter(|k| {
                all[*k]
                    .as_ref()
                    .is_some_and(|x| x.parent.as_deref() == name)
            })
            .collect();
        for k in here {
            if let Some(x) = all[k].take() {
                let n = x.name.clone();
                out.push(x);
                take(Some(&n), all, out);
            }
        }
    }
    let mut slots: Vec<Option<XrefInfo>> = all.into_iter().map(Some).collect();
    let mut out = Vec::with_capacity(slots.len());
    take(None, &mut slots, &mut out);
    // One whose parent is not listed stays, at the end.
    out.extend(slots.into_iter().flatten());
    out
}

/// A reference's state: its mark and word, at the row's end.
pub(crate) fn state_chip<'a>(kind: Kind, words: &'a str) -> Element<'a, Message> {
    let (glyph, tone) = match kind {
        Kind::Ok => (Icon::Success, Tone::Success),
        Kind::Warn => (Icon::Warning, Tone::Warning),
        Kind::Info => (Icon::Info, Tone::Muted),
        Kind::Error => (Icon::Error, Tone::Danger),
    };
    row![icon(glyph).size(14.0).tone(tone), label::caption(words)]
        .spacing(4)
        .align_y(Center)
        .into()
}

fn menu_item<'a>(title: &'a str, about: &'a str, e: Event) -> Element<'a, Message> {
    button(
        Column::new()
            .spacing(2)
            .push(label::body(title))
            .push(label::caption(about)),
    )
    .on_press(msg(e))
    .padding([6, 10])
    .width(Fill)
    .style(style::button::subtle)
    .into()
}
