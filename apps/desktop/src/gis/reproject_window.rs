//! Katmanın koordinatlarını dönüştür, previewed (plan/map-cad.md MAP-02, docs/adr/2500): a layer's Koordinat sistemi
//! ▸ Dönüştür ▸, or the command line's Koordinatları dönüştür from the active layer's record, opens it on
//! `cad.layers.reproject`'s plan — the way and its accuracy, the chain's verdict and its reasons, every point's shift
//! summed up, the objects whose points fall outside an EPSG area of use, and each object's shift in the kit's table
//! (those with a note first). Uygula writes the move as one undo step; Vazgeç writes nothing. A layer some of whose
//! objects do not move says why, each reason counted, and Nesneleri seç selects them. A layer with Zs offers what they
//! are (Nesnelerin kotları) and, when their vertical datum changes or is not known while the datum shifts, the answer
//! the command asks for (Z'ler: Çevrilsin, Bırakılsın; docs/adr/9407 decision 32); each choice plans the move again.

use crate::gis;
use iced::widget::{Column, container, row};
use iced::{Element, Fill, Task};
use kentos_commands::{
    ChainStatus, CommandResult, CommandWarning, HeightKind, HeightReference, LayersReproject,
    LayersReprojected, ZMove, ZWay, ZsMoved,
};
use kentos_domain::{Slot, Uuid};
use kentos_interaction::Level;
use kentos_native_application::ExecutionContext;
use kentos_native_application::layers_crs::reproject;
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::select::{Choice, Select};

use crate::app::{App, Dialog, Message};
use crate::exchange::words::{self, Kind};
use crate::road_dialog::{col, num, sheet};
use crate::traces::Control;

pub const TITLE: &str = "Katmanın koordinatlarını dönüştür";
const APPLY: &str = "Uygula";
const CANCEL: &str = "Vazgeç";
const SELECT: &str = "Nesneleri seç";
pub const HEIGHTS: &str = "Nesnelerin kotları";
pub const ZS: &str = "Z'ler";
pub const TURN: &str = "Çevrilsin";
pub const DROP: &str = "Bırakılsın";
const UNSAID: &str = "Belirtilmemiş";
const ELLIPSOIDAL: &str = "Elipsoit yüksekliği";
const AS_PROJECT: &str = "Projeninkiyle aynı";

/// The refusals of the heights' rule (docs/adr/9407 decision 32): the window then offers what the Zs are and the
/// answer.
const Z_CODES: [&str; 6] = [
    "vertical_datum",
    "heights_unknown",
    "geoid_required",
    "geoid_missing",
    "vertical_unsupported",
    "invalid_heights",
];

/// The window: the layer, the system its objects are in (none: its record's), what their Zs are and the answer
/// (docs/adr/9407 decision 32), and the plan or why it is refused.
#[derive(Clone, Debug, Default)]
pub struct State {
    pub layer: String,
    pub name: String,
    pub from: Option<u32>,
    pub heights: Option<HeightReference>,
    pub z: Option<ZMove>,
    pub plan: Option<Result<(LayersReprojected, Vec<CommandWarning>), Refused>>,
}

/// Why the layer does not move (the command's code and words), and the objects that do not.
#[derive(Clone, Debug, PartialEq)]
pub struct Refused {
    pub code: String,
    pub message: String,
    pub uids: Vec<String>,
}

#[derive(Clone, Debug)]
pub enum Event {
    Apply,
    Select,
    Close,
    /// The n-th of Nesnelerin kotları's choices.
    Heights(usize),
    Z(ZMove),
}

fn msg(e: Event) -> Message {
    Message::Gis(gis::Event::Reproject(e))
}

/// A note as the table's Kullanım alanı dışı column says it: whose area of use the object's points leave.
fn note_word(note: &str) -> &'static str {
    match note {
        "outside_source_area" => "kaynak",
        "outside_operation_area" => "dönüşüm",
        _ => "proje",
    }
}

/// What Nesnelerin kotları offers: not said, ellipsoidal heights, and the project's own when they are orthometric
/// (the Zs then pass as they are).
pub fn height_choices(project: Option<&HeightReference>) -> Vec<(String, Option<HeightReference>)> {
    let mut out = vec![
        (UNSAID.to_owned(), None),
        (
            ELLIPSOIDAL.to_owned(),
            Some(HeightReference {
                kind: HeightKind::Ellipsoidal,
                vertical_srid: None,
                geoid: None,
            }),
        ),
    ];
    if let Some(p) = project.filter(|p| p.kind == HeightKind::Orthometric) {
        out.push((format!("{AS_PROJECT}: {}", p.title()), Some(p.clone())));
    }
    out
}

/// A command's words as the window says them: its inputs by the window's choices.
fn window_words(text: &str) -> String {
    text.replace("(z: drop)", &format!("({ZS} › {DROP})"))
        .replace("(z: geoid", &format!("({ZS} › {TURN}"))
        .replace("fromHeights", &format!("“{HEIGHTS}”"))
}

/// What the move does to the Zs, before the move.
fn z_line(z: ZsMoved) -> Option<String> {
    let n = z.objects;
    Some(match z.how {
        ZWay::Kept => format!("{n} nesnenin Z'si olduğu gibi kalır: düşey datum değişmiyor."),
        ZWay::Unit => {
            format!("{n} nesnenin Z'si projenin kot birimine çevrilir: düşey datum aynı.")
        }
        ZWay::Geoid => format!(
            "{n} nesnenin Z'si çevrilir: ortometrik kot geoit modeliyle, elipsoit yüksekliği datum kaymasıyla."
        ),
        // The command's warning says it.
        ZWay::Dropped => return None,
    })
}

impl App {
    fn reproject_input(&self) -> LayersReproject {
        let s = &self.gis.reproject;
        LayersReproject {
            layer: s.layer.clone(),
            from: s.from,
            from_heights: s.heights.clone(),
            z: s.z,
            expected_revision: None,
        }
    }

    /// The command's plan for the window's choices, nothing written.
    fn reproject_replan(&mut self) {
        let input = self.reproject_input();
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        self.gis.reproject.plan = Some(
            match reproject::plan(&ExecutionContext::new(&mut doc.model), &input) {
                CommandResult::Completed { output, warnings } => Ok((output, warnings)),
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => Err(Refused {
                    code: error.code,
                    message: error.message,
                    uids: error.uids,
                }),
                _ => Err(Refused {
                    code: String::new(),
                    message: "Önizleme alınamadı.".to_owned(),
                    uids: Vec::new(),
                }),
            },
        );
    }

    /// Whether the layer's objects have Zs the window asks about: the plan says what becomes of them, or the heights'
    /// rule refuses.
    fn reproject_asks_z(&self) -> bool {
        match &self.gis.reproject.plan {
            Some(Ok((out, _))) => out.z.is_some(),
            Some(Err(r)) => Z_CODES.contains(&r.code.as_str()),
            None => false,
        }
    }

    /// A layer's coordinates moved from `from` (none: its record's), previewed: the command's plan, nothing written.
    pub(crate) fn open_reproject(&mut self, layer: String, from: Option<u32>) -> Task<Message> {
        let Some(doc) = self.document.as_mut() else {
            self.output("Açık çizim yok.");
            return Task::none();
        };
        let name = doc
            .model
            .layers()
            .get(&layer)
            .map_or_else(|| layer.clone(), |n| n.name.clone());
        self.gis.reproject = State {
            layer,
            name,
            from,
            ..State::default()
        };
        self.reproject_replan();
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::Reproject));
        Task::none()
    }

    pub(crate) fn reproject_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Apply => {
                let input = self.reproject_input();
                let name = self.gis.reproject.name.clone();
                let Some(doc) = self.document.as_mut() else {
                    return Task::none();
                };
                match reproject::execute(&mut ExecutionContext::new(&mut doc.model), input) {
                    // The warnings were the preview's; the window says them before the move.
                    CommandResult::Completed { output: out, .. } => {
                        self.say(
                            Level::Success,
                            format!(
                                "“{name}” katmanının {} nesnesi EPSG:{}'den projenin sistemine (EPSG:{}) çevrildi{} (tek adımda geri alınır).",
                                out.moved,
                                out.from,
                                out.to,
                                if out.via.is_empty() { String::new() } else { format!(": {}", out.via) }
                            ),
                        );
                        self.gis.reproject = State::default();
                        self.dialog = None;
                    }
                    CommandResult::Failed { error }
                    | CommandResult::Conflict { error }
                    | CommandResult::NeedsInput { error } => {
                        self.warn(format!("{TITLE}: {}", error.message))
                    }
                    _ => {}
                }
            }
            Event::Select => {
                let uids = match &self.gis.reproject.plan {
                    Some(Err(r)) => r.uids.clone(),
                    _ => Vec::new(),
                };
                let Some(doc) = self.document.as_ref() else {
                    return Task::none();
                };
                let slots: Vec<Slot> = uids
                    .iter()
                    .filter_map(|u| Uuid::parse_str(u).ok())
                    .filter_map(|u| doc.model.slot_of(u))
                    .collect();
                let ids: Vec<f64> = slots.iter().map(|s| f64::from(s.0)).collect();
                self.selection.set(slots);
                self.gis.reproject = State::default();
                self.dialog = None;
                if !ids.is_empty() {
                    self.navigating(|app| app.zoom_to_objects(&ids));
                }
            }
            Event::Close => {
                self.gis.reproject = State::default();
                self.dialog = None;
            }
            Event::Heights(i) => {
                let project = self
                    .document
                    .as_ref()
                    .and_then(|d| d.settings().heights.clone());
                if let Some((_, h)) = height_choices(project.as_ref()).into_iter().nth(i) {
                    self.gis.reproject.heights = h;
                    self.reproject_replan();
                }
            }
            Event::Z(z) => {
                self.gis.reproject.z = Some(z);
                self.reproject_replan();
            }
        }
        Task::none()
    }

    /// Nesnelerin kotları and Z'ler, side by side.
    fn reproject_zs(&self) -> Element<'_, Message> {
        let s = &self.gis.reproject;
        let project = self
            .document
            .as_ref()
            .and_then(|d| d.settings().heights.clone());
        let choices = height_choices(project.as_ref());
        let at = choices.iter().position(|(_, h)| *h == s.heights);
        let heights = Select::new(
            choices.iter().map(|(words, _)| Choice::new(words.clone())),
            at,
            |i| msg(Event::Heights(i)),
        )
        .searchable(false);
        let z = Select::new(
            [Choice::new(TURN), Choice::new(DROP)],
            s.z.map(|z| match z {
                ZMove::Geoid => 0,
                ZMove::Drop => 1,
            }),
            |i| msg(Event::Z(if i == 0 { ZMove::Geoid } else { ZMove::Drop })),
        )
        .placeholder("Seçin")
        .searchable(false);
        row![
            container(words::field(
                HEIGHTS,
                heights,
                Some(
                    "Z'lerin ölçüldüğü yüzey; projeninkiyle aynıysa Z'ler olduğu gibi geçer.".to_owned()
                )
            ))
            .width(Fill),
            container(words::field(
                ZS,
                z,
                Some(
                    "Düşey datum değişirken: geoit modeliyle ve datum kaymasıyla çevrilsin ya da bırakılsın."
                        .to_owned()
                )
            ))
            .width(Fill),
        ]
        .spacing(16)
        .into()
    }

    /// The lines over the table and its rows.
    fn reproject_lines(&self) -> (Vec<Element<'_, Message>>, Vec<Vec<String>>) {
        let s = &self.gis.reproject;
        let f = self.format();
        let mut lines = Vec::new();
        let mut rows = Vec::new();
        let (out, warnings) = match &s.plan {
            Some(Ok(p)) => p,
            Some(Err(r)) => {
                lines.push(words::text_line(Kind::Warn, window_words(&r.message)));
                if !r.uids.is_empty() {
                    lines.push(words::text_line(
                        Kind::Info,
                        "Katmanın Koordinat sistemi ▸ Dönüştür ▸ menüsünden başka bir sistem seçin ya da Nesneleri seç ile çevrilemeyenleri seçip başka bir katmana alın.",
                    ));
                }
                return (lines, rows);
            }
            None => {
                lines.push(words::text_line(Kind::Info, "Önizleme yok."));
                return (lines, rows);
            }
        };
        let project = kentos_project::crs::system(out.to).map_or_else(
            || format!("EPSG:{}", out.to),
            |p| format!("{}, EPSG:{}", p.name, out.to),
        );
        lines.push(words::text_line(
            Kind::Info,
            format!(
                "“{}” katmanının nesneleri {} (EPSG:{}) sisteminden projenin sistemine ({project}) çevrilir. Önizleme çizime hiçbir şey yazmaz; Uygula tek geri alma adımıdır.",
                s.name, out.crs.name, out.from
            ),
        ));
        lines.push(words::text_line(
            Kind::Info,
            if out.via.is_empty() {
                "Katmanda çevrilecek nesne yok; yalnız kaynak sistemi kaydı yazılır.".to_owned()
            } else {
                format!("Yol: {}.", out.via)
            },
        ));
        if let Some(z) = out.z.and_then(z_line) {
            lines.push(words::text_line(Kind::Info, z));
        }
        // A limited chain says its reasons in its warning, below.
        if out.status == Some(ChainStatus::Complete) {
            lines.push(words::text_line(
                Kind::Info,
                "Dönüşüm zinciri tam: adımların doğruluğu söylenmiş, epok ve datum belirli.",
            ));
        }
        for w in warnings {
            lines.push(words::text_line(Kind::Warn, window_words(&w.message)));
        }
        if let (Some(mx), Some(my), Some(lo), Some(hi)) =
            (out.mean_dx, out.mean_dy, out.least, out.most)
        {
            lines.push(words::text_line(
                Kind::Info,
                format!(
                    "{} nesne, {} nokta kayar: ortalama kayma d{} {}, d{} {}; en küçüğü {}, en büyüğü {}.",
                    out.moved,
                    out.points,
                    f.east_label(),
                    f.coord(mx),
                    f.north_label(),
                    f.coord(my),
                    f.coord(lo),
                    f.coord(hi)
                ),
            ));
        }
        if out.shifts.len() < out.moved as usize {
            lines.push(words::text_line(
                Kind::Info,
                format!(
                    "Tabloda {} nesne var (notlular önce); hepsi sayıldı.",
                    out.shifts.len()
                ),
            ));
        }
        for r in &out.shifts {
            rows.push(vec![
                crate::selecting::kind_title(&r.kind).to_owned(),
                r.points.to_string(),
                f.coord(r.before.x),
                f.coord(r.before.y),
                f.coord(r.dx),
                f.coord(r.dy),
                f.coord(r.shift),
                f.coord(r.most),
                r.notes
                    .iter()
                    .map(|n| note_word(n))
                    .collect::<Vec<_>>()
                    .join(", "),
            ]);
        }
        (lines, rows)
    }

    pub(crate) fn reproject_view(&self) -> Element<'_, Message> {
        let s = &self.gis.reproject;
        let f = self.format();
        let (lines, rows) = self.reproject_lines();
        let (east, north) = (f.east_label(), f.north_label());
        // The shift's columns by the axes' names (Y, X in a CBS project; X, Y in a CAD one).
        let shift = |axis: &str| if axis == "Y" { "dY" } else { "dX" };
        let refused = matches!(&s.plan, Some(Err(r)) if !r.uids.is_empty());
        let mut body = Column::new().spacing(12).push(words::summary(lines));
        if self.reproject_asks_z() {
            body = body.push(self.reproject_zs());
        }
        // A refused layer has no shifts: its reasons and Nesneleri seç say what to do.
        if !matches!(s.plan, Some(Err(_))) {
            body = body.push(sheet(
                vec![
                    col("Nesne", 90.0),
                    num("Nokta", 45.0),
                    num(east, 100.0),
                    num(north, 105.0),
                    num(shift(east), 75.0),
                    num(shift(north), 75.0),
                    num("Kayma", 75.0),
                    num("En büyük", 75.0),
                    col("Kullanım alanı dışı", 150.0),
                ],
                rows,
                "Kayacak nesne yok.",
                260.0,
            ));
        }
        let ready = matches!(s.plan, Some(Ok(_)));
        let mut frame = Frame::new(TITLE).push(body);
        if refused {
            frame = frame.aside(words::secondary(SELECT, Some(msg(Event::Select))));
        }
        frame
            .aside(words::ghost(CANCEL, Some(msg(Event::Close))))
            .action(words::primary(APPLY, ready.then(|| msg(Event::Apply))))
            .width(1000.0)
            .modal(msg(Event::Close))
    }

    pub(crate) fn reproject_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(APPLY) => Some(msg(Event::Apply)),
            Control::Press(CANCEL) => Some(msg(Event::Close)),
            Control::Press(SELECT) => Some(msg(Event::Select)),
            Control::Pick(HEIGHTS, item) if self.reproject_asks_z() => {
                let project = self
                    .document
                    .as_ref()
                    .and_then(|d| d.settings().heights.clone());
                let at = height_choices(project.as_ref())
                    .iter()
                    .position(|(words, _)| words == item || words.split(':').next() == Some(item))
                    .ok_or_else(|| format!("“{HEIGHTS}” listesinde “{item}” yok"))?;
                Some(msg(Event::Heights(at)))
            }
            Control::Pick(ZS, TURN) if self.reproject_asks_z() => Some(msg(Event::Z(ZMove::Geoid))),
            Control::Pick(ZS, DROP) if self.reproject_asks_z() => Some(msg(Event::Z(ZMove::Drop))),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}
