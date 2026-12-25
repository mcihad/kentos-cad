//! Paketle (docs/adr/0506, 2780): the window asks which open formats the package delivers its project in too (Devir
//! dosyaları, each read back and its losses reported); then the folder is asked, and `file.package` runs on a copy of
//! the drawing off the interface's thread: the project file, the files it uses and `devir/` with the open files; what
//! was left said one by one.

use std::path::PathBuf;

use iced::widget::Column;
use iced::{Element, Task};
use kentos_commands::{
    CommandWarning, ExchangeFormat, ExchangeMatrix, PackageProject, ProjectPackaged,
};
use kentos_interaction::Level;
use kentos_ui::widget::{Dialog, overlay};

use super::words::{self, Kind as Line};
use super::{Event as Exchange, Window, message, off_thread};
use crate::app::{App, Message, Picker};

#[derive(Debug)]
pub struct State {
    /// Devir dosyaları (docs/adr/2780): the open formats ticked, in their order; none when the window opens.
    pub formats: Vec<ExchangeFormat>,
    /// What the package takes and what stays out, as `file.package`'s plan says
    /// (docs/adr/9342): asked when the window opens.
    pub preview: Option<Result<Preview, String>>,
}

/// The plan's lists: each file copied (its place in the package and where it comes from) and each link left as it is
/// (its place and why).
#[derive(Debug, Clone, Default)]
pub struct Preview {
    pub files: Vec<(String, String)>,
    pub left: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// An open format ticked in or out (docs/adr/2780).
    Format(ExchangeFormat),
    /// Paketle…: the folder asked for.
    Pack,
    /// The folder to make; none when the dialog was cancelled.
    Picked(Option<PathBuf>),
    /// Packed, or why not.
    Done(Result<Box<(ProjectPackaged, Vec<CommandWarning>)>, String>),
    /// The plan's lists for the window (docs/adr/9342).
    Previewed(Result<Preview, String>),
}

fn event(e: Event) -> Message {
    message(Exchange::Package(e))
}

impl App {
    /// Paketle: its window (the open files, and what goes in).
    pub(super) fn package_open(&mut self) -> Task<Message> {
        if self.document.is_none() {
            return Task::none();
        }
        self.open_window(Window::Package(State {
            formats: Vec::new(),
            preview: None,
        }));
        self.package_preview()
    }

    /// The plan's lists asked off the interface's thread: a folder that is not there stands for the package's.
    fn package_preview(&mut self) -> Task<Message> {
        let place =
            std::env::temp_dir().join(format!("kentos-paket-onizleme-{}", std::process::id()));
        let (Some(doc), Some(mut input)) = (&self.document, self.package_input(&place)) else {
            return Task::none();
        };
        // The open files are not made for a preview.
        input.exchange = None;
        let model = doc.model.clone();
        off_thread(
            move || {
                kentos_headless::package::plan_reading(&model, &input, false)
                    .map(|p| preview_of(&p.output))
                    .map_err(|e| e.message)
            },
            |r| Exchange::Package(Event::Previewed(r)),
        )
    }

    pub(super) fn package_pick(&mut self) -> Task<Message> {
        if let Picker::File(path) = &self.picker {
            return Task::done(event(Event::Picked(Some(path.clone()))));
        }
        let name = self
            .document
            .as_ref()
            .map_or_else(|| "proje".to_owned(), |d| format!("{}-paket", d.name()));
        Task::perform(
            async move {
                let file = rfd::AsyncFileDialog::new()
                    .set_title("Paketle: paketin klasörü")
                    .set_file_name(name)
                    .save_file()
                    .await?;
                Some(file.path().to_path_buf())
            },
            |p| event(Event::Picked(p)),
        )
    }

    /// The package's input for the folder `path`: the window's open formats.
    pub(crate) fn package_input(&self, path: &std::path::Path) -> Option<PackageProject> {
        let doc = self.document.as_ref()?;
        let mut input = PackageProject {
            path: path.display().to_string(),
            from: doc
                .path
                .as_ref()
                .and_then(|p| p.parent())
                .map(|p| p.display().to_string()),
            ..Default::default()
        };
        if let Some(Window::Package(s)) = &self.exchange {
            // The open formats, in the matrix's order (docs/adr/2780).
            if !s.formats.is_empty() {
                let formats = ExchangeFormat::ALL
                    .into_iter()
                    .filter(|f| s.formats.contains(f))
                    .collect();
                input.exchange = Some(ExchangeMatrix {
                    formats,
                    ..Default::default()
                });
            }
        }
        Some(input)
    }

    pub(super) fn package_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::Previewed(r) => {
                if let Some(Window::Package(s)) = &mut self.exchange {
                    s.preview = Some(r);
                }
                Task::none()
            }
            Event::Format(f) => {
                if let Some(Window::Package(s)) = &mut self.exchange {
                    if let Some(at) = s.formats.iter().position(|x| *x == f) {
                        s.formats.remove(at);
                    } else {
                        s.formats.push(f);
                    }
                }
                Task::none()
            }
            Event::Pack => self.package_pick(),
            Event::Picked(None) => Task::none(),
            Event::Picked(Some(path)) => {
                let (Some(doc), Some(input)) = (&self.document, self.package_input(&path)) else {
                    return Task::none();
                };
                let model = doc.model.clone();
                self.close_exchange();
                self.output(format!("{} paketleniyor…", path.display()));
                off_thread(
                    move || {
                        let planned = kentos_headless::package::plan(&model, &input)
                            .map_err(|e| e.message)?;
                        kentos_headless::package::write(&planned).map_err(|e| e.message)?;
                        Ok(Box::new((planned.output, planned.warnings)))
                    },
                    |r| Exchange::Package(Event::Done(r)),
                )
            }
            Event::Done(Ok(done)) => {
                let (out, warnings) = *done;
                let mb = out.bytes as f64 / (1024.0 * 1024.0);
                let count = |f: &dyn Fn(&kentos_commands::PackagedFile) -> bool| {
                    out.files.iter().filter(|x| f(x)).count()
                };
                let mut extra = String::new();
                match count(&|f| f.kind == kentos_commands::PackagedKind::Xref) {
                    0 => {}
                    n => extra += &format!(", {n} dış başvuru kaynağı"),
                }
                match count(&|f| f.kind == kentos_commands::PackagedKind::WorkFile) {
                    0 => {}
                    n => extra += &format!(", {n} harita işi dosyası"),
                }
                match count(&|f| {
                    matches!(
                        f.kind,
                        kentos_commands::PackagedKind::Profile
                            | kentos_commands::PackagedKind::Mapping
                    )
                }) {
                    0 => {}
                    n => extra += &format!(", {n} profil ve eşleme dosyası"),
                }
                // docs/adr/3180: the grids the project names, their notes not counted.
                match count(&|f| f.kind == kentos_commands::PackagedKind::Grid && f.links > 0) {
                    0 => {}
                    n => extra += &format!(", {n} ızgara"),
                }
                // The open files (docs/adr/2780): the formats and where their losses are.
                if let Some(m) = &out.exchange {
                    let names: Vec<&str> = m.checks.iter().map(|c| c.format.title()).collect();
                    extra += &format!(
                        ", {} devir dosyası: {}; kayıpları {}/{}'de",
                        names.len(),
                        names.join(", "),
                        kentos_headless::package_exchange::FOLDER,
                        kentos_headless::package_exchange::REPORT
                    );
                }
                let mut embedded = String::new();
                // The resources' report (docs/adr/1111): how many, and the findings among them.
                let findings = out
                    .resources
                    .iter()
                    .filter(|r| {
                        matches!(
                            r.how,
                            kentos_commands::PackageResourceHow::Missing
                                | kentos_commands::PackageResourceHow::Carried
                        )
                    })
                    .count();
                if !out.resources.is_empty() {
                    embedded += &format!(
                        " Yazı tipi, SHX, çizgi tipi, tarama deseni ve baskı stili raporu: {} kaynak{}.",
                        out.resources.len(),
                        match findings {
                            0 => String::new(),
                            n => format!(", {n} tanesi pakette tanımlı değil"),
                        }
                    );
                }
                // The links whose files did not come (GIS-046): not there, or not readable. The package is whole only
                // without them; each is said with what keeps it and how to bind it again.
                let missing: Vec<&kentos_commands::PackageLeft> = out
                    .left
                    .iter()
                    .filter(|l| {
                        matches!(
                            l.why,
                            kentos_commands::LeftWhy::Missing
                                | kentos_commands::LeftWhy::Unreadable
                        )
                    })
                    .collect();
                let whole = if missing.is_empty() {
                    " Klasör başka bilgisayarda açılınca dış başvurular, bağlı dosyalar ve katmanlar kaynaklarını bulur.".to_owned()
                } else {
                    format!(
                        " Paket eksik: {} bağlı dosya bulunamadığı ya da okunamadığı için girmedi; aşağıda tek tek.",
                        missing.len()
                    )
                };
                self.announce(
                    if out.left.is_empty() && findings == 0 { Level::Success } else { Level::Warn },
                    format!(
                        "Paket yapıldı: {} ve {} dosya ({mb:.1} MB{extra}); içindekiler paket.json'da.{embedded}{whole}",
                        out.project,
                        out.files.len(),
                    ),
                );
                for l in &missing {
                    let why = if l.why == kentos_commands::LeftWhy::Missing {
                        "bulunamadı"
                    } else {
                        "okunamadı"
                    };
                    let who = self.package_holder(&l.at);
                    self.say(
                        Level::Warn,
                        format!(
                            "Eksik: “{}” {why}{who}. Dosyayı o yola koyun ya da bağlantıyı Öznitelikler'deki ekten yeniden bağlayın, sonra Paketle'yi yeniden çalıştırın.",
                            l.path
                        ),
                    );
                }
                for w in warnings {
                    self.say(Level::Warn, w.message);
                }
                Task::none()
            }
            Event::Done(Err(why)) => {
                self.announce(Level::Error, format!("Paket yapılamadı. {why}"));
                Task::none()
            }
        }
    }

    /// What keeps a link left out, as the user knows it (GIS-046): “ (“P-5” nesnesinde, Parsel katmanı)” for an object
    /// by its lasting id, the reference otherwise; empty when it is not found.
    fn package_holder(&self, at: &str) -> String {
        let Some(doc) = &self.document else {
            return String::new();
        };
        let object = kentos_domain::Uuid::parse_str(at)
            .ok()
            .and_then(|u| doc.model.slot_of(u))
            .and_then(|s| doc.model.get(s));
        match object {
            Some(e) => {
                let label = e
                    .base()
                    .label
                    .as_deref()
                    .map(str::trim)
                    .filter(|l| !l.is_empty());
                let layer = doc
                    .model
                    .layers()
                    .get(&e.base().layer_id)
                    .map(|l| l.name.clone())
                    .unwrap_or_default();
                match label {
                    Some(l) => format!(" (“{l}” nesnesinde, {layer} katmanı)"),
                    None => format!(" ({layer} katmanındaki bir nesnede)"),
                }
            }
            None if at.is_empty() => String::new(),
            None => format!(" ({at})"),
        }
    }

    pub(super) fn package_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let mut body = Column::new().spacing(12);
        // Devir dosyaları (docs/adr/2780): the open formats, three to a row.
        let mut formats = Column::new().spacing(4);
        for three in ExchangeFormat::ALL.chunks(3) {
            let mut line = iced::widget::Row::new().spacing(16);
            for &f in three {
                line = line.push(
                    iced::widget::container(words::check(
                        s.formats.contains(&f),
                        f.title(),
                        Some(event(Event::Format(f))),
                    ))
                    .width(kentos_ui::theme::typography::scaled(120.0)),
                );
            }
            formats = formats.push(line);
        }
        body = body.push(words::field(
            "Devir dosyaları",
            formats,
            Some(format!(
                "İşaretli biçimlerde projenin açık kopyası {}/ altına yazılır, KentOS'un okuyucusuyla geri okunur; neyin korunup neyin kaybolduğu paket.json'da ve {}/{}'de. Proje dosyası kaynaktır.",
                kentos_headless::package_exchange::FOLDER,
                kentos_headless::package_exchange::FOLDER,
                kentos_headless::package_exchange::REPORT
            )),
        ));
        let mut lines = Vec::new();
        lines.push(words::text_line(
            Line::Info,
            match s.formats.len() {
                0 => "Devir dosyası yok: proje dosyası ve kullandığı dosyalar.".to_owned(),
                n => format!(
                    "{n} biçimde devir dosyası: {}.",
                    ExchangeFormat::ALL
                        .into_iter()
                        .filter(|f| s.formats.contains(f))
                        .map(|f| f.title())
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
            },
        ));
        body = body.push(words::summary(lines));
        if let Some(list) = package_preview_view(s) {
            body = body.push(list);
        }
        overlay::blocking(
            Dialog::new("Paketle")
                .scroll(body)
                .action(words::secondary("Vazgeç", Some(message(Exchange::Close))))
                .action(words::primary("Klasör seç…", Some(event(Event::Pack))))
                .width(600.0)
                .max_height(720.0)
                .on_close(Some(message(Exchange::Close))),
        )
    }
}

/// The plan's files and links, in words: “veri/qa.gpkg ← /iş/qa.gpkg”, “Ortofoto.tif: yerinde yok”.
fn preview_of(out: &ProjectPackaged) -> Preview {
    let kind = |k: kentos_commands::PackagedKind| match k {
        kentos_commands::PackagedKind::Source => "kaynak",
        kentos_commands::PackagedKind::Picture => "resim ya da raster",
        kentos_commands::PackagedKind::Sidecar => "raster yanı",
        kentos_commands::PackagedKind::Table => "tablo",
        kentos_commands::PackagedKind::Attachment => "ek",
        kentos_commands::PackagedKind::Xref => "dış başvuru",
        kentos_commands::PackagedKind::Font => "yazı tipi",
        kentos_commands::PackagedKind::Profile | kentos_commands::PackagedKind::Mapping => "profil",
        kentos_commands::PackagedKind::WorkFile => "harita işi",
        _ => "dosya",
    };
    let why = |w: kentos_commands::LeftWhy| match w {
        kentos_commands::LeftWhy::Missing => "yerinde yok",
        kentos_commands::LeftWhy::Database => "veritabanına bağlı kalır",
        kentos_commands::LeftWhy::Address => "adres",
        kentos_commands::LeftWhy::Substituted => "yerine başka yüz",
        kentos_commands::LeftWhy::Unreadable => "okunamadı",
        kentos_commands::LeftWhy::Kept => "bağlı kalır",
        kentos_commands::LeftWhy::Excluded => "dışarıda bırakıldı",
    };
    Preview {
        files: out
            .files
            .iter()
            .map(|f| (f.path.clone(), format!("{} · {}", kind(f.kind), f.from)))
            .collect(),
        left: out
            .left
            .iter()
            .map(|l| (l.path.clone(), why(l.why).to_owned()))
            .collect(),
    }
}

/// The plan's lists under the summary: what is copied into the package and what stays as it is; none before it
/// answers.
fn package_preview_view(s: &State) -> Option<Element<'_, Message>> {
    const SHOWN: usize = 10;
    let mut lines = Vec::new();
    match s.preview.as_ref()? {
        Err(why) => lines.push(words::text_line(
            Line::Warn,
            format!("Önizleme yapılamadı: {why}"),
        )),
        Ok(p) => {
            if p.files.is_empty() && p.left.is_empty() {
                lines.push(words::text_line(
                    Line::Info,
                    "Pakette yalnız proje dosyası olur: bağlı dosyası yok.",
                ));
            }
            for (path, from) in p.files.iter().take(SHOWN) {
                lines.push(words::text_line(Line::Ok, format!("{path} ← {from}")));
            }
            if p.files.len() > SHOWN {
                lines.push(words::text_line(
                    Line::Info,
                    format!("… {} dosya daha kopyalanır.", p.files.len() - SHOWN),
                ));
            }
            for (path, why) in p.left.iter().take(SHOWN) {
                lines.push(words::text_line(
                    Line::Warn,
                    format!("{path}: {why}, pakete kopyalanmaz."),
                ));
            }
            if p.left.len() > SHOWN {
                lines.push(words::text_line(
                    Line::Info,
                    format!("… {} bağ daha olduğu gibi kalır.", p.left.len() - SHOWN),
                ));
            }
        }
    }
    Some(words::field(
        "Pakete girecekler",
        words::summary(lines),
        Some("Devir dosyaları paketlenirken yazılır; burada sayılmaz.".to_owned()),
    ))
}
