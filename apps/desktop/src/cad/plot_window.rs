//! Yazdır (`file.print`, docs/adr/9508): the drawing on one page without a sheet. The user says what prints (the
//! view, the whole drawing or a window picked on it), the paper, its side and the scale; the page is drawn beside the
//! form as it will come out. Yazdır opens the PDF in the system's viewer to print from there, as the sheets' own
//! Yazdır does; with PDF dosyası it is written where the user says. The page is made by `kentos_plot::model_plot`, the
//! one `file.export.pdf` writes for scripts and agents. With a sheet in front the sheet's own window opens.

use std::fmt;
use std::path::PathBuf;
use std::sync::Arc;

use iced::futures::channel::oneshot;
use iced::widget::canvas::{self, Frame};
use iced::{Element, Fill, Point, Rectangle, Renderer, Size, Task, Theme, mouse};
use kentos_commands::{ModelPlot, ModelPlotted, PlotWindow, Vec2};
use kentos_interaction::Level;
use kentos_interaction::capture::{Capture, Kind, Shape};
use kentos_plot::model_plot;
use kentos_ui::theme::Tokens;
use kentos_ui::widget::{Banner, Choice, Form, NumberInput, Segmented, Select, Switch};

use crate::app::{App, Message, Picker};
use crate::command_rows::{CommandRow, command_row};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words;
use crate::form_dialog::FormDialog;
use crate::traces::Control;

pub const TITLE: &str = "Yazdır";
const PRINT: &str = "Yazdır";
const WRITE: &str = "PDF yaz";
const CLOSE: &str = "Kapat";
const PICK: &str = "Pencereyi göster";
/// The preview's longer side, pixels.
const PREVIEW_PX: f64 = 2400.0;
/// Fits the paper, first in the scale list.
const FIT: &str = "Kâğıda sığdır";
/// A scale of the user's own, last in the list.
const OWN: &str = "Başka ölçek";

/// Where the page goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    #[default]
    Printer,
    Pdf,
}

impl fmt::Display for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Printer => "Yazıcı",
            Self::Pdf => "PDF dosyası",
        })
    }
}

/// What of the drawing prints.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Area {
    /// What the drawing area shows when the window opens.
    #[default]
    Display,
    /// Every object of the shown, printed layers.
    Extents,
    /// A rectangle picked on the drawing.
    Window,
}

impl fmt::Display for Area {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Display => "Görünen",
            Self::Extents => "Tümü",
            Self::Window => "Pencere",
        })
    }
}

/// The paper's side.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Turn {
    /// The way the part comes out larger.
    #[default]
    Auto,
    Upright,
    Side,
}

impl fmt::Display for Turn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Auto => "Otomatik",
            Self::Upright => "Dikey",
            Self::Side => "Yatay",
        })
    }
}

/// How large it prints.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Scale {
    #[default]
    Fit,
    /// A denominator of the list.
    Listed(u32),
    Own(f64),
}

/// The page drawn: its picture in tiles small enough to be on the GPU in the frame that first shows them.
#[derive(Clone, Debug)]
pub struct Sheet {
    size: Size,
    tiles: Vec<(iced::advanced::image::Handle, Rectangle)>,
    pub plotted: ModelPlotted,
}

/// A page made, or why it could not be.
pub type Made = Result<Arc<Sheet>, String>;

/// The window's choices, kept for the next time it opens in this run of the program, and the page as they make it.
#[derive(Debug, Default)]
pub struct State {
    pub device: Device,
    pub area: Area,
    /// What the drawing area showed when the window opened.
    display: Option<PlotWindow>,
    /// The rectangle picked, for this drawing.
    pub window: Option<PlotWindow>,
    /// The drawing `window` was picked on.
    session: u64,
    paper: usize,
    pub turn: Turn,
    pub scale: Scale,
    pub black: bool,
    /// The page as drawn; none before it is made.
    pub page: Option<Made>,
    /// The preview asked for last: an older one coming late is not shown.
    asked: u64,
    /// A rectangle is being picked on the drawing.
    picking: bool,
    /// The page is drawn again after this message (a rectangle was picked).
    again: bool,
    /// The page is being written.
    writing: bool,
}

#[derive(Clone, Debug)]
pub enum Event {
    Device(Device),
    Area(Area),
    Pick,
    Paper(usize),
    Turn(Turn),
    Scale(Scale),
    Black(bool),
    /// The preview made for the request of this number.
    Drawn(u64, Made),
    Go,
    /// Where the PDF goes; none: the user gave up.
    To(Option<PathBuf>),
    /// The page written there, or opened to print, or why not.
    Done(Result<PathBuf, String>),
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct Plot;
pub static WINDOW: Plot = Plot;

impl DialogWindow for Plot {
    fn id(&self) -> &'static str {
        "plot"
    }

    fn state(&self) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(State::default()))
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.plot_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        match event.take::<Event>() {
            Some(event) => app.plot_event(event),
            None => Task::none(),
        }
    }

    fn control(&self, _app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(PRINT | WRITE) => Some(msg(Event::Go)),
            Control::Press(PICK) => Some(msg(Event::Pick)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    command_row!("file.print", |app, _id| app.open_plot(None))
        .enabled(|app, _id| app.document.is_some()),
    command_row!("file.export.pdf", |app, _id| app
        .open_plot(Some(Device::Pdf)))
    .enabled(|app, _id| app.document.is_some()),
];

impl State {
    /// What the window's choices ask of the plotter; none while no rectangle was picked for Pencere.
    pub fn plot(&self) -> Option<ModelPlot> {
        Some(ModelPlot {
            window: match self.area {
                Area::Display => Some(self.display?),
                Area::Extents => None,
                Area::Window => Some(self.window?),
            },
            paper: model_plot::papers()
                .get(self.paper)
                .map(|(id, _)| (*id).to_owned()),
            landscape: match self.turn {
                Turn::Auto => None,
                Turn::Upright => Some(false),
                Turn::Side => Some(true),
            },
            scale: match self.scale {
                Scale::Fit => None,
                Scale::Listed(n) => Some(f64::from(n)),
                Scale::Own(n) => Some(n),
            },
            margin: None,
            monochrome: self.black,
        })
    }
}

/// The denominators the list offers: the architect's scales first, then the paper table's.
fn listed_scales() -> Vec<u32> {
    let mut all: Vec<u32> = vec![1, 2, 5, 10, 20, 25, 50, 75];
    all.extend(kentos_sheet::paper::standard_scales());
    all.sort_unstable();
    all.dedup();
    all
}

/// The page's picture cut in tiles.
fn tiled(image: &kentos_plot::preview::PageImage, plotted: ModelPlotted) -> Sheet {
    const TILE: u32 = 512;
    let (width, height) = (image.width, image.height);
    let mut tiles = Vec::new();
    if image.rgba.len() == width as usize * height as usize * 4 {
        for y in (0..height).step_by(TILE as usize) {
            for x in (0..width).step_by(TILE as usize) {
                let (w, h) = ((width - x).min(TILE), (height - y).min(TILE));
                let mut pixels = Vec::with_capacity((w * h * 4) as usize);
                for line in y..y + h {
                    let start = ((line * width + x) * 4) as usize;
                    pixels.extend_from_slice(&image.rgba[start..start + (w * 4) as usize]);
                }
                tiles.push((
                    iced::advanced::image::Handle::from_rgba(w, h, pixels),
                    Rectangle::new(
                        Point::new(x as f32, y as f32),
                        Size::new(w as f32, h as f32),
                    ),
                ));
            }
        }
    }
    Sheet {
        size: Size::new(width as f32, height as f32),
        tiles,
        plotted,
    }
}

/// What making a page takes from the program, on any thread.
struct Job {
    doc: kentos_domain::Document,
    plot: ModelPlot,
    drawing: Option<String>,
}

impl Job {
    fn preview(&self) -> Made {
        let landscape_side = model_plot::page(&self.doc, &self.plot).map_err(|e| e.message)?;
        let long_mm = kentos_sheet::paper::paper_sizes()
            .iter()
            .find(|p| p.id.id() == landscape_side.plotted.paper)
            .map_or(297.0, |p| f64::from(p.width.max(p.height)) / 1000.0);
        let dpi = (PREVIEW_PX / (long_mm / 25.4)).floor().clamp(36.0, 300.0) as u16;
        let (image, plotted) = model_plot::picture(
            &self.doc,
            &self.plot,
            &kentos_plot::book::current_user(),
            &kentos_plot::book::today(),
            self.drawing.as_deref(),
            dpi,
        )
        .map_err(|e| e.message)?;
        Ok(Arc::new(tiled(&image, plotted)))
    }

    /// The PDF written to `path`, whole or not at all.
    fn write(&self, path: &std::path::Path) -> Result<PathBuf, String> {
        let (made, _) = model_plot::pdf(
            &self.doc,
            &self.plot,
            &kentos_plot::book::current_user(),
            &kentos_plot::book::today(),
            self.drawing.as_deref(),
        )
        .map_err(|e| e.message)?;
        kentos_headless::files::write_bytes(&made.bytes, path).map_err(|e| e.message)?;
        Ok(path.to_owned())
    }
}

/// `work` off the UI thread, its result as `then`'s message; in a test here and now.
fn aside<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    then: impl FnOnce(Result<T, String>) -> Event + Send + 'static,
) -> Task<Message> {
    if cfg!(any(test, feature = "testing")) {
        return Task::done(msg(then(work())));
    }
    let (done, wait) = oneshot::channel();
    std::thread::spawn(move || {
        let _ = done.send(work());
    });
    Task::perform(wait, move |made| {
        msg(then(made.unwrap_or_else(|_| {
            Err("Sayfa hazırlanırken iş yarıda kaldı; yeniden deneyin.".to_owned())
        })))
    })
}

impl App {
    /// Yazdır, or PDF… with the file chosen as the target; the sheet's own window while a sheet is in front.
    pub(crate) fn open_plot(&mut self, device: Option<Device>) -> Task<Message> {
        if self.sheets.is_active() {
            return self.run(if device == Some(Device::Pdf) {
                "sheet.export.pdf"
            } else {
                "sheet.print"
            });
        }
        let Some(doc) = &self.document else {
            self.output("Yazdırılacak çizim yok.");
            return Task::none();
        };
        let session = doc.session;
        // The symbols of Kitaplığım the drawing uses print as the screen draws them (docs/adr/9317).
        self.take_along_styles();
        let b = self.viewport.camera.visible_bounds();
        let Some(state) = self.dialogs.get_mut::<State>() else {
            return Task::none();
        };
        if state.session != session {
            state.session = session;
            state.window = None;
            if state.area == Area::Window {
                state.area = Area::Display;
            }
        }
        state.device = device.unwrap_or(state.device);
        state.display = Some(PlotWindow {
            a: Vec2 {
                x: b.min_x,
                y: b.min_y,
            },
            b: Vec2 {
                x: b.max_x,
                y: b.max_y,
            },
        });
        state.writing = false;
        state.picking = false;
        if state.page.is_none() && state.asked == 0 {
            // The first time: A4.
            state.paper = model_plot::papers()
                .iter()
                .position(|(id, _)| *id == "a4")
                .unwrap_or(0);
        }
        self.show(&WINDOW);
        self.plot_drawn_again()
    }

    /// The page the choices make, drawn again beside the form.
    fn plot_drawn_again(&mut self) -> Task<Message> {
        let Some(job) = self.plot_job() else {
            if let Some(state) = self.dialogs.get_mut::<State>() {
                state.page = None;
            }
            return Task::none();
        };
        let Some(state) = self.dialogs.get_mut::<State>() else {
            return Task::none();
        };
        state.asked += 1;
        let asked = state.asked;
        aside(move || job.preview(), move |made| Event::Drawn(asked, made))
    }

    fn plot_job(&self) -> Option<Job> {
        let plot = self.dialogs.get::<State>()?.plot()?;
        let doc = self.document.as_ref()?;
        Some(Job {
            doc: doc.model.reading_copy(),
            plot,
            drawing: doc.path.as_ref().map(|p| p.to_string_lossy().into_owned()),
        })
    }

    /// The rectangle drawn on the drawing for Pencere (or Esc): the window opens again with it. False when this
    /// window asked for none.
    pub(crate) fn plot_window_drawn(&mut self, shape: Option<&Shape>) -> bool {
        let Some(state) = self.dialogs.get_mut::<State>() else {
            return false;
        };
        if !std::mem::take(&mut state.picking) {
            return false;
        }
        if let Some(Shape::Polygon(corners)) = shape
            && let (Some(a), Some(b)) = (corners.first(), corners.get(2))
        {
            state.window = Some(PlotWindow {
                a: Vec2 { x: a.x, y: a.y },
                b: Vec2 { x: b.x, y: b.y },
            });
            state.area = Area::Window;
        }
        state.again = true;
        self.show(&WINDOW);
        true
    }

    /// After every message (after_list.rs): the page drawn again once a rectangle was picked for it.
    pub(crate) fn plot_tasks(&mut self) -> Task<Message> {
        let again = self
            .dialogs
            .get_mut::<State>()
            .is_some_and(|state| std::mem::take(&mut state.again));
        if again {
            self.plot_drawn_again()
        } else {
            Task::none()
        }
    }

    /// The PDF's name and folder: the drawing's.
    fn plot_file(&self) -> (Option<PathBuf>, String) {
        let Some(doc) = &self.document else {
            return (None, "Çizim.pdf".to_owned());
        };
        let (folder, name) = doc.suggested_file();
        let stem = std::path::Path::new(&name)
            .file_stem()
            .map_or_else(|| "Çizim".to_owned(), |s| s.to_string_lossy().into_owned());
        (folder, format!("{stem}.pdf"))
    }

    fn plot_event(&mut self, event: Event) -> Task<Message> {
        let Some(state) = self.dialogs.get_mut::<State>() else {
            return Task::none();
        };
        match event {
            Event::Device(device) => {
                state.device = device;
                return Task::none();
            }
            Event::Area(area) => {
                state.area = area;
                if area == Area::Window && state.window.is_none() {
                    return self.plot_pick();
                }
            }
            Event::Pick => return self.plot_pick(),
            Event::Paper(at) => state.paper = at,
            Event::Turn(turn) => state.turn = turn,
            Event::Scale(scale) => state.scale = scale,
            Event::Black(on) => state.black = on,
            Event::Drawn(asked, made) => {
                if asked == state.asked {
                    state.page = Some(made);
                }
                return Task::none();
            }
            Event::Go => return self.plot_go(),
            Event::To(None) => {
                state.writing = false;
                return Task::none();
            }
            Event::To(Some(path)) => {
                let Some(job) = self.plot_job() else {
                    return Task::none();
                };
                let path = with_pdf(path);
                return aside(move || job.write(&path), Event::Done);
            }
            Event::Done(done) => {
                state.writing = false;
                let printer = state.device == Device::Printer;
                self.plot_done(done, printer);
                return Task::none();
            }
            Event::Close => {
                self.dialog = None;
                return Task::none();
            }
        }
        self.plot_drawn_again()
    }

    /// Pencere: the window steps aside and a rectangle is drawn on the drawing.
    fn plot_pick(&mut self) -> Task<Message> {
        if let Some(state) = self.dialogs.get_mut::<State>() {
            state.picking = true;
        }
        self.dialog = None;
        self.session.run(Box::new(Capture::new(
            "Yazdırılacak pencere",
            Kind::Rectangle,
        )));
        self.with_tool(|s, cx| s.activate(cx));
        Task::none()
    }

    /// Yazdır or PDF yaz: the page to a file of its own opened in the viewer, or to the file the user names.
    fn plot_go(&mut self) -> Task<Message> {
        let (folder, name) = self.plot_file();
        let Some(job) = self.plot_job() else {
            return Task::none();
        };
        let Some(state) = self.dialogs.get_mut::<State>() else {
            return Task::none();
        };
        if std::mem::replace(&mut state.writing, true) {
            return Task::none();
        }
        if state.device == Device::Printer {
            return aside(
                move || {
                    let dir = std::env::temp_dir().join("kentos-pafta");
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    job.write(&dir.join(&name))
                },
                Event::Done,
            );
        }
        if let Picker::File(path) = &self.picker {
            return Task::done(msg(Event::To(Some(path.clone()))));
        }
        Task::perform(
            async move {
                let mut dialog = rfd::AsyncFileDialog::new()
                    .set_title("PDF olarak yaz")
                    .set_file_name(&name)
                    .add_filter("PDF (.pdf)", &["pdf"]);
                if let Some(folder) = folder {
                    dialog = dialog.set_directory(folder);
                }
                Some(dialog.save_file().await?.path().to_path_buf())
            },
            |path| msg(Event::To(path)),
        )
    }

    fn plot_done(&mut self, done: Result<PathBuf, String>, printer: bool) {
        let path = match done {
            Ok(path) => path,
            Err(why) => {
                self.warn(format!("Yazdırılamadı: {why}"));
                return;
            }
        };
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !printer {
            self.say(Level::Success, format!("PDF yazıldı: {}.", path.display()));
        } else if let Err(e) = crate::sheet_pdf::open_with_viewer(&path) {
            self.warn(format!(
                "“{name}” yazıldı ama görüntüleyici açılamadı ({e}): {} dosyasını açıp yazdırın.",
                path.display()
            ));
        } else {
            self.output(format!(
                "“{name}” görüntüleyicide açıldı: oradan yazdırın ({}).",
                path.display()
            ));
        }
        self.dialog = None;
    }

    fn plot_view(&self) -> Element<'_, Message> {
        let Some(s) = self.dialogs.get::<State>() else {
            return iced::widget::space().into();
        };
        let scales = listed_scales();
        let mut choices = vec![Choice::new(FIT)];
        choices.extend(scales.iter().map(|n| Choice::new(format!("1/{n}"))));
        choices.push(Choice::new(OWN));
        let own = choices.len() - 1;
        let chosen = match s.scale {
            Scale::Fit => 0,
            Scale::Listed(n) => scales.iter().position(|x| *x == n).map_or(own, |i| i + 1),
            Scale::Own(_) => own,
        };
        // Başka ölçek starts from the scale the page has.
        let current = match &s.page {
            Some(Ok(p)) => p.plotted.scale.round().max(1.0),
            _ => 100.0,
        };
        let mut form = Form::new()
            .label_width(76.0)
            .section("Çıktı")
            .field(
                "Hedef",
                Segmented::new([Device::Printer, Device::Pdf], s.device, |d| {
                    msg(Event::Device(d))
                }),
            )
            .field(
                "Kâğıt",
                Select::new(
                    model_plot::papers()
                        .into_iter()
                        .map(|(_, name)| Choice::new(name)),
                    Some(s.paper),
                    |i| msg(Event::Paper(i)),
                )
                .searchable(false),
            )
            .field(
                "Yön",
                Segmented::new([Turn::Auto, Turn::Upright, Turn::Side], s.turn, |t| {
                    msg(Event::Turn(t))
                }),
            )
            .section("Yazdırılan alan")
            .field(
                "Alan",
                Segmented::new([Area::Display, Area::Extents, Area::Window], s.area, |a| {
                    msg(Event::Area(a))
                }),
            );
        if s.area == Area::Window {
            form = form.field("", words::secondary(PICK, Some(msg(Event::Pick))));
        }
        form = form.section("Ölçek ve renk").field(
            "Ölçek",
            Select::new(choices, Some(chosen), move |i| {
                msg(Event::Scale(match i {
                    0 => Scale::Fit,
                    i if i == own => Scale::Own(current),
                    i => Scale::Listed(scales[i - 1]),
                }))
            })
            .searchable(false),
        );
        if let Scale::Own(n) = s.scale {
            form = form.field(
                "1 /",
                NumberInput::new(n, |v| msg(Event::Scale(Scale::Own(v))))
                    .range(0.01..=1e6)
                    .decimals(2)
                    .point()
                    .width(120),
            );
        }
        form = form.field(
            "",
            Switch::new(s.black, |on| msg(Event::Black(on))).label("Her rengi siyah bas"),
        );

        let ready = matches!(s.page, Some(Ok(_))) && !s.writing;
        let caption = match s.device {
            Device::Printer => PRINT,
            Device::Pdf => WRITE,
        };
        let mut dialog = FormDialog::new(TITLE, form, msg(Event::Close))
            .width(960.0)
            .primary(caption, ready.then(|| msg(Event::Go)));
        match &s.page {
            Some(Ok(page)) => {
                let p = &page.plotted;
                dialog = dialog
                    .picture(
                        canvas::Canvas::new(PageView(page.clone()))
                            .width(Fill)
                            .height(Fill),
                        380.0,
                    )
                    .figure(
                        "Kâğıt",
                        format!(
                            "{} {}",
                            p.paper.to_uppercase(),
                            if p.landscape { "yatay" } else { "dikey" }
                        ),
                    )
                    .figure("Ölçek", format!("1/{}", self.plot_scale_words(p.scale)));
                if !p.fits {
                    dialog = dialog.note(Banner::warning(
                        "Alan bu ölçekte kâğıda sığmıyor: taşan kısmı basılmaz. Daha büyük kâğıt ya da daha küçük ölçek seçin.",
                    ));
                }
            }
            Some(Err(why)) => dialog = dialog.note(Banner::error(why.clone())),
            None => {
                dialog = dialog.empty(if s.area == Area::Window && s.window.is_none() {
                    "Pencereyi göster ile yazdırılacak dikdörtgeni çizimde gösterin."
                } else {
                    "Sayfa hazırlanıyor…"
                });
            }
        }
        if s.writing {
            dialog = dialog.status("Sayfa yazılıyor…");
        }
        dialog.view()
    }

    /// A denominator as the window says it: whole where it is, else two decimals.
    fn plot_scale_words(&self, scale: f64) -> String {
        let text = format!("{scale:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// The name with `.pdf` when the user typed it without.
fn with_pdf(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("pdf"))
    {
        return path;
    }
    let mut name = path.into_os_string();
    name.push(".pdf");
    PathBuf::from(name)
}

/// The page in the middle of its room, whole.
struct PageView(Arc<Sheet>);

impl canvas::Program<Message> for PageView {
    type State = ();

    fn draw(
        &self,
        (): &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let page = self.0.size;
        let room = Size::new(
            (bounds.width - 24.0).max(1.0),
            (bounds.height - 24.0).max(1.0),
        );
        let k = (room.width / page.width).min(room.height / page.height);
        let size = Size::new(page.width * k, page.height * k);
        let at = Point::new(
            (bounds.width - size.width) / 2.0,
            (bounds.height - size.height) / 2.0,
        );
        for (handle, r) in &self.0.tiles {
            frame.draw_image(
                Rectangle::new(
                    Point::new(at.x + r.x * k, at.y + r.y * k),
                    Size::new(r.width * k, r.height * k),
                ),
                canvas::Image::new(handle.clone()),
            );
        }
        frame.stroke_rectangle(
            at,
            size,
            canvas::Stroke::default()
                .with_width(1.0)
                .with_color(Tokens::of(theme).border),
        );
        vec![frame.into_geometry()]
    }
}

#[cfg(test)]
#[path = "plot_window_tests.rs"]
mod tests;
