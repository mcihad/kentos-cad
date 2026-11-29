//! Senaryo ölçüleri (docs/adr/1440; `scenario.impact`; “Alternatif etkisi” until 2026-11-07): a scenario beside the field state it
//! replaces, by `cad.scenarios.impact`, read only. The scenario chosen on one line; the summary says the base's
//! stamp (stale when it changed since the report last saved this session), the data's gaps and the assumptions; a
//! choice shows the measures, the areas by use or the decisions that changed. Raporu kaydet writes them all as CSV
//! with the stamp and keeps the stamp for the next comparison; Erişimi çizimde göster leaves the scenario's access on
//! the drawing (impact_reach_marks.rs, docs/adr/2260). No score picks a plan. docs/adr/4260: the terrain slope on a
//! surface of the project, with the user's steep threshold. Docs/adr/5060: the access along a network of the project
//! (Erişim ağı, with the user's leg to it); Eğimi çizimde göster leaves the scenario's slope classes on the drawing;
//! Ölçüleri çizime yaz writes the comparison as a table on “Senaryo ölçüleri” (`cad.scenarios.record`, one undo step)
//! and the summary says, for each table of the scenario in the drawing, whether it still holds.

use crate::gis;
use std::collections::BTreeMap;
use std::path::PathBuf;

use iced::widget::container;
use iced::{Element, Task};
use kentos_commands::{
    CommandResult, ImpactAccess, ImpactInfrastructure, ImpactSlope, LayerNode, LayerNodeType,
    ScenariosImpact, ScenariosImpacted,
};
use kentos_interaction::Level;
use kentos_native_application::{ExecutionContext, scenarios_impact};
use kentos_ui::widget::{Dialog as Frame, Form, Segmented};

use crate::app::{App, Dialog, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind};
use crate::road_dialog::{col, num, sheet};
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("scenario.impact", |app, _id| app.open_impact())];

pub const TITLE: &str = "Senaryo ölçüleri";
/// The window's first line: what it does, in a sentence (the owner's wording, 2026-11-07).
pub const LEAD: &str = "Seçilen senaryoyu mevcut durumla sayılarla karşılaştırır.";
const CLOSE: &str = "Kapat";
const SAVE: &str = "Raporu kaydet…";
pub const SHOW_ACCESS: &str = "Erişimi çizimde göster";
/// Altyapıyı çizimde göster (docs/adr/3060).
pub const SHOW_NEAR: &str = "Altyapıyı çizimde göster";
/// Eğimi çizimde göster and Ölçüleri çizime yaz (docs/adr/5060), and the layer the table goes on.
pub const SHOW_SLOPE: &str = "Eğimi çizimde göster";
pub const RECORD: &str = "Ölçüleri çizime yaz";
pub const RECORD_LAYER: &str = "Senaryo ölçüleri";

/// What the table shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Measures,
    Uses,
    Changes,
}

impl std::fmt::Display for View {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            View::Measures => "Ölçüler",
            View::Uses => "Kullanımlar",
            View::Changes => "Değişen kararlar",
        })
    }
}

/// Which measure's values the form shows: one group at a time, so the window stays short on a small screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Group {
    #[default]
    Access,
    Infra,
    Slope,
    Shares,
}

impl std::fmt::Display for Group {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Group::Access => "Erişim",
            Group::Infra => "Altyapı",
            Group::Slope => "Eğim",
            Group::Shares => "Geçirimsizlik",
        })
    }
}

#[derive(Clone, Debug, Default)]
pub struct State {
    /// The scenarios: id and name.
    pub scenarios: Vec<(String, String)>,
    pub scenario: String,
    pub view: View,
    /// The measure whose values the form shows.
    pub group: Group,
    pub answer: Option<Result<ScenariosImpacted, String>>,
    /// docs/adr/2040, the user's values: the impervious shares (“konut 0,6; park 0,1”), the access's uses and distance.
    pub shares: String,
    pub from: String,
    pub to: String,
    pub distance: String,
    /// docs/adr/2660, the user's values: the infrastructure layer (its id; empty: not asked), the distance and the uses.
    pub infra_layer: String,
    pub infra_distance: String,
    pub infra_from: String,
    /// The layers to choose from: id and name (“—” first, none).
    pub layers: Vec<(String, String)>,
    /// docs/adr/4260, the user's values: the terrain surface (its id; empty: not asked), the steep threshold (percent)
    /// and the uses.
    pub slope_surface: String,
    pub slope_threshold: String,
    pub slope_from: String,
    /// docs/adr/4660, the user's: the slope class breaks (“5; 15; 30”, percent) and whether the areas by aspect are
    /// asked.
    pub slope_classes: String,
    pub slope_aspect: bool,
    /// The project's terrain surfaces: id and name (“—” first, none).
    pub surfaces: Vec<(String, String)>,
    /// Docs/adr/5060, the user's: the network the access runs along (its id; empty: straight) and the most a centroid
    /// may be from it (m); the project's networks: id and name (“düz uzaklık” first).
    pub network: String,
    pub connect: String,
    pub networks: Vec<(String, String)>,
}

#[derive(Clone, Debug)]
pub enum Event {
    Scenario(String),
    View(View),
    Group(Group),
    Shares(String),
    From(String),
    To(String),
    Distance(String),
    /// Altyapıya yakınlık (docs/adr/2660).
    InfraLayer(String),
    InfraDistance(String),
    InfraFrom(String),
    /// Arazi eğimi (docs/adr/4260).
    SlopeSurface(String),
    SlopeThreshold(String),
    SlopeFrom(String),
    /// docs/adr/4660: the class breaks and Bakı.
    SlopeClasses(String),
    SlopeAspect(bool),
    Save,
    Saved(Option<PathBuf>),
    /// Erişimi çizimde göster (docs/adr/2260).
    DrawAccess,
    /// Altyapıyı çizimde göster (docs/adr/3060).
    DrawNear,
    /// Docs/adr/5060: the access's network and leg; Eğimi çizimde göster; Ölçüleri çizime yaz.
    Network(String),
    Connect(String),
    DrawSlope,
    Record,
    Close,
}

fn msg(e: Event) -> Message {
    Message::Gis(gis::Event::Impact(e))
}

/// A change in words.
fn change_word(c: &str) -> &'static str {
    match c {
        "added" => "Eklendi",
        "removed" => "Kaldırıldı",
        "geometry" => "Sınırı değişti",
        "decision" => "Kararı değişti",
        "both" => "Sınırı ve kararı değişti",
        _ => "—",
    }
}

fn unit_word(u: &str) -> &'static str {
    match u {
        "m2" => "m²",
        "m" => "m",
        "%" => "%",
        _ => "adet",
    }
}

/// The impervious shares as typed, “konut 0,6; park 0,1”: each use and its share; none when empty.
pub fn shares_of(text: &str) -> Result<Option<BTreeMap<String, f64>>, String> {
    let mut out = BTreeMap::new();
    for part in text.split(';').map(str::trim).filter(|p| !p.is_empty()) {
        let (code, value) = part.rsplit_once(char::is_whitespace).ok_or_else(|| {
            format!("Geçirimsizlik payı “{part}” okunamadı; “konut 0,6; park 0,1” gibi kullanım ve pay yazın.")
        })?;
        let v = value
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| format!("“{value}” bir sayı değil (geçirimsizlik payı)."))?;
        out.insert(code.trim().to_owned(), v);
    }
    Ok((!out.is_empty()).then_some(out))
}

/// The drawing's layers as a choice: “—” (none) first, then every layer by its path, groups left out.
pub fn layer_choices(nodes: &[LayerNode]) -> Vec<(String, String)> {
    fn walk(nodes: &[LayerNode], path: &str, out: &mut Vec<(String, String)>) {
        for n in nodes {
            let name = if path.is_empty() {
                n.name.clone()
            } else {
                format!("{path} › {}", n.name)
            };
            if n.kind == LayerNodeType::Group {
                walk(&n.children, &name, out);
            } else {
                out.push((n.id.clone(), name));
            }
        }
    }
    let mut out = vec![(String::new(), "—".to_owned())];
    walk(nodes, "", &mut out);
    out
}

/// The uses as typed, “park, yesil”.
fn uses_of(text: &str) -> Vec<String> {
    text.split([',', ';'])
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned)
        .collect()
}

/// The report as CSV: the stamp, the measures, the uses, the changes, the gaps and the assumptions (numbers as
/// computed, not rounded).
pub fn csv(r: &ScenariosImpacted) -> String {
    let mut out = format!(
        "Senaryo;{};Taban damgası;{}\n\nÖlçü;Birim;Mevcut durum;Senaryo;Fark;Yöntem\n",
        r.name, r.stamp
    );
    for m in &r.measures {
        out.push_str(&format!(
            "{};{};{};{};{};{}\n",
            m.label, m.unit, m.base, m.alternative, m.difference, m.method
        ));
    }
    out.push_str("\nKullanım;Mevcut durum (m²);Senaryo (m²);Fark (m²)\n");
    for u in &r.uses {
        out.push_str(&format!(
            "{};{};{};{}\n",
            u.code, u.base, u.alternative, u.difference
        ));
    }
    out.push_str("\nKarar;Değişim;Önce kullanım;Sonra kullanım;Önce alan;Sonra alan;Önce inşaat alanı;Sonra inşaat alanı\n");
    let o = |v: Option<f64>| v.map(|x| x.to_string()).unwrap_or_default();
    for c in &r.changes {
        out.push_str(&format!(
            "{};{};{};{};{};{};{};{}\n",
            c.key,
            change_word(&c.change),
            c.base_use.as_deref().unwrap_or(""),
            c.alternative_use.as_deref().unwrap_or(""),
            o(c.base_area),
            o(c.alternative_area),
            o(c.base_capacity),
            o(c.alternative_capacity)
        ));
    }
    out.push_str("\nVeri eksikleri\n");
    for g in &r.gaps {
        out.push_str(&format!("{g}\n"));
    }
    out.push_str("\nVarsayımlar\n");
    for a in &r.assumptions {
        out.push_str(&format!("{a}\n"));
    }
    out
}

impl App {
    /// The comparison's input as the form says, or why it does not read.
    fn impact_input(&self) -> Result<ScenariosImpact, String> {
        let since = self
            .gis
            .impact_stamps
            .get(&self.gis.impact.scenario)
            .cloned();
        let s = &self.gis.impact;
        let impervious = shares_of(&s.shares)?;
        let access = if s.distance.trim().is_empty() {
            None
        } else {
            // Docs/adr/5060: along the chosen network, the leg the user allows.
            let (network, connect) = if s.network.is_empty() {
                (None, None)
            } else {
                match s.connect.trim().replace(',', ".").parse::<f64>() {
                    Ok(c) => (Some(s.network.clone()), Some(c)),
                    Err(_) if s.connect.trim().is_empty() => (Some(s.network.clone()), None),
                    Err(_) => {
                        return Err(format!(
                            "Ağa bağlanma uzaklığı “{}” bir sayı değil.",
                            s.connect.trim()
                        ));
                    }
                }
            };
            match s.distance.trim().replace(',', ".").parse::<f64>() {
                Ok(distance) => Some(ImpactAccess {
                    distance,
                    from: uses_of(&s.from),
                    to: uses_of(&s.to),
                    network,
                    connect,
                }),
                Err(_) => {
                    return Err(format!(
                        "Erişim uzaklığı “{}” bir sayı değil.",
                        s.distance.trim()
                    ));
                }
            }
        };
        // docs/adr/2660: asked once a layer and a distance are given.
        let infrastructure = if s.infra_layer.is_empty() || s.infra_distance.trim().is_empty() {
            None
        } else {
            match s.infra_distance.trim().replace(',', ".").parse::<f64>() {
                Ok(distance) => Some(ImpactInfrastructure {
                    layer: s.infra_layer.clone(),
                    distance,
                    from: uses_of(&s.infra_from),
                }),
                Err(_) => {
                    return Err(format!(
                        "Altyapı uzaklığı “{}” bir sayı değil.",
                        s.infra_distance.trim()
                    ));
                }
            }
        };
        // docs/adr/4260: asked once a surface and a threshold are given.
        let slope = if s.slope_surface.is_empty() || s.slope_threshold.trim().is_empty() {
            None
        } else {
            // docs/adr/4660: the breaks between semicolons (a comma is a decimal point).
            let mut classes = Vec::new();
            for part in s
                .slope_classes
                .split(';')
                .map(str::trim)
                .filter(|p| !p.is_empty())
            {
                match part.replace(',', ".").parse::<f64>() {
                    Ok(v) => classes.push(v),
                    Err(_) => {
                        return Err(format!(
                            "Eğim sınıfı sınırı “{part}” bir sayı değil; sınırları noktalı virgülle ayırın (5; 15; 30)."
                        ));
                    }
                }
            }
            match s.slope_threshold.trim().replace(',', ".").parse::<f64>() {
                Ok(threshold) => Some(ImpactSlope {
                    surface: s.slope_surface.clone(),
                    threshold,
                    from: uses_of(&s.slope_from),
                    classes,
                    aspect: s.slope_aspect,
                    map: false,
                }),
                Err(_) => {
                    return Err(format!(
                        "Dik eğim eşiği “{}” bir sayı değil.",
                        s.slope_threshold.trim()
                    ));
                }
            }
        };
        Ok(ScenariosImpact {
            scenario: s.scenario.clone(),
            since,
            impervious,
            access,
            infrastructure,
            slope,
            ..ScenariosImpact::default()
        })
    }

    fn impact_run(&mut self) {
        let input = match self.impact_input() {
            Ok(input) => input,
            Err(why) => {
                self.gis.impact.answer = Some(Err(why));
                return;
            }
        };
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        self.gis.impact.answer = Some(
            match scenarios_impact::plan(&ExecutionContext::new(&mut doc.model), &input) {
                CommandResult::Completed { output, .. } => Ok(output),
                CommandResult::Failed { error }
                | CommandResult::Conflict { error }
                | CommandResult::NeedsInput { error } => Err(error.message),
                _ => Err("Karşılaştırma yapılamadı.".to_owned()),
            },
        );
    }

    /// Senaryo ölçüleri (`scenario.impact`): the scenario at hand, else the first.
    pub(crate) fn open_impact(&mut self) -> Task<Message> {
        let Some(doc) = self.document.as_ref() else {
            self.output("Açık çizim yok.");
            return Task::none();
        };
        let scenarios: Vec<(String, String)> =
            crate::temporal::scenario_groups(doc.model.layers().nodes())
                .into_iter()
                .map(|n| (n.id.clone(), n.name.clone()))
                .collect();
        let Some(first) = self
            .scenario_at_hand()
            .or_else(|| scenarios.first().map(|(id, _)| id.clone()))
        else {
            self.warn("Projede senaryo yok; önce Senaryo oluştur ile tasarım katmanlarından bir senaryo kurun.");
            return Task::none();
        };
        let layers = layer_choices(doc.model.layers().nodes());
        // docs/adr/4260: the project's terrain surfaces, “—” first (the slope not asked).
        let surfaces = std::iter::once((String::new(), "—".to_owned()))
            .chain(
                doc.model
                    .settings()
                    .road
                    .iter()
                    .flat_map(|r| r.surfaces.iter())
                    .map(|s| (s.id.clone(), s.name.clone())),
            )
            .collect();
        // Docs/adr/5060: the project's networks, straight first.
        let networks = std::iter::once((String::new(), "düz uzaklık".to_owned()))
            .chain(
                doc.model
                    .settings()
                    .networks
                    .iter()
                    .map(|n| (n.id.clone(), n.name.clone())),
            )
            .collect();
        self.gis.impact = State {
            scenarios,
            scenario: first,
            layers,
            surfaces,
            networks,
            ..State::default()
        };
        self.impact_run();
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::Impact));
        Task::none()
    }

    /// The report written to `path` as CSV, its stamp kept for the next comparison of this scenario (a test or a trace
    /// gives the path here, the picker in the app).
    pub(crate) fn impact_save(&mut self, path: PathBuf) {
        let Some(Ok(r)) = &self.gis.impact.answer else {
            return;
        };
        let (text, scenario, stamp) = (csv(r), r.scenario.clone(), r.stamp.clone());
        match std::fs::write(&path, text) {
            Ok(()) => {
                self.gis.impact_stamps.insert(scenario, stamp);
                self.say(
                    Level::Success,
                    format!(
                        "{TITLE}: rapor {} dosyasına yazıldı; taban damgası saklandı.",
                        path.display()
                    ),
                );
                self.impact_run();
            }
            Err(e) => self.warn(format!(
                "{TITLE}: {} yazılamadı: {e}. Başka bir klasör seçin.",
                path.display()
            )),
        }
    }

    pub(crate) fn impact_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Scenario(id) => {
                self.gis.impact.scenario = id;
                self.impact_run();
            }
            Event::View(v) => self.gis.impact.view = v,
            Event::Group(g) => self.gis.impact.group = g,
            Event::Shares(v) => {
                self.gis.impact.shares = v;
                self.impact_run();
            }
            Event::From(v) => {
                self.gis.impact.from = v;
                self.impact_run();
            }
            Event::To(v) => {
                self.gis.impact.to = v;
                self.impact_run();
            }
            Event::Distance(v) => {
                self.gis.impact.distance = v;
                self.impact_run();
            }
            Event::InfraLayer(v) => {
                self.gis.impact.infra_layer = v;
                self.impact_run();
            }
            Event::InfraDistance(v) => {
                self.gis.impact.infra_distance = v;
                self.impact_run();
            }
            Event::InfraFrom(v) => {
                self.gis.impact.infra_from = v;
                self.impact_run();
            }
            Event::SlopeSurface(v) => {
                self.gis.impact.slope_surface = v;
                self.impact_run();
            }
            Event::SlopeThreshold(v) => {
                self.gis.impact.slope_threshold = v;
                self.impact_run();
            }
            Event::SlopeFrom(v) => {
                self.gis.impact.slope_from = v;
                self.impact_run();
            }
            Event::SlopeClasses(v) => {
                self.gis.impact.slope_classes = v;
                self.impact_run();
            }
            Event::SlopeAspect(on) => {
                self.gis.impact.slope_aspect = on;
                self.impact_run();
            }
            Event::Save => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title(TITLE)
                            .set_file_name("senaryo-olculeri.csv")
                            .add_filter("CSV", &["csv"])
                            .save_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    |p| msg(Event::Saved(p)),
                );
            }
            Event::Saved(Some(path)) => self.impact_save(path),
            Event::Saved(None) => {}
            Event::DrawAccess => {
                let (Some(Ok(answer)), Ok(input)) = (&self.gis.impact.answer, self.impact_input())
                else {
                    return Task::none();
                };
                let Some(reach) = answer.reach.clone() else {
                    return Task::none();
                };
                let Some(doc) = self.document.as_ref() else {
                    return Task::none();
                };
                let marks = crate::impact_reach_marks::ReachMarks::of(&doc.model, &reach);
                let (yes, no) = (
                    reach.alternative_reached.len(),
                    reach.alternative_unreached.len(),
                );
                self.gis.impact_reach =
                    Some(crate::impact_reach_marks::Shown::new(doc.session, input));
                self.gis.impact = State::default();
                self.dialog = None;
                // The view on the scenario's areas, a tenth wider each way.
                if let Some([x0, y0, x1, y1]) = marks.bounds() {
                    let (mx, my) = ((x1 - x0).max(1.0) * 0.1, (y1 - y0).max(1.0) * 0.1);
                    let b = kentos_commands::Bounds {
                        min_x: x0 - mx,
                        min_y: y0 - my,
                        max_x: x1 + mx,
                        max_y: y1 + my,
                    };
                    self.navigating(|app| app.zoom_to_bounds(&b));
                }
                self.say(
                    Level::Info,
                    format!(
                        "{TITLE}: senaryoda {yes} alan erişiyor (yeşil), {no} alan erişmiyor (kırmızı); hedefler kesikli çerçeveli. İşareti kaldır işaretleri siler."
                    ),
                );
            }
            Event::DrawNear => {
                let (Some(Ok(answer)), Ok(input)) = (&self.gis.impact.answer, self.impact_input())
                else {
                    return Task::none();
                };
                let Some(near) = answer.near.clone() else {
                    return Task::none();
                };
                let Some(doc) = self.document.as_ref() else {
                    return Task::none();
                };
                let marks = crate::impact_reach_marks::ReachMarks::of_near(
                    &doc.model,
                    &near,
                    &self.format(),
                );
                let (yes, no) = (near.alternative_near.len(), near.alternative_far.len());
                self.gis.impact_reach =
                    Some(crate::impact_reach_marks::Shown::near(doc.session, input));
                self.gis.impact = State::default();
                self.dialog = None;
                if let Some([x0, y0, x1, y1]) = marks.bounds() {
                    let (mx, my) = ((x1 - x0).max(1.0) * 0.1, (y1 - y0).max(1.0) * 0.1);
                    let b = kentos_commands::Bounds {
                        min_x: x0 - mx,
                        min_y: y0 - my,
                        max_x: x1 + mx,
                        max_y: y1 + my,
                    };
                    self.navigating(|app| app.zoom_to_bounds(&b));
                }
                self.say(
                    Level::Info,
                    format!(
                        "{TITLE}: senaryoda {yes} alan altyapıya yakın (yeşil), {no} alan uzak (kırmızı); altyapının hatları vurgulu, her alan en yakın hatta kesikli çizgiyle bağlı. Yakınlıktır, hattın kapasitesi ya da bağlantı hakkı değildir. İşareti kaldır işaretleri siler."
                    ),
                );
            }
            Event::Network(v) => {
                self.gis.impact.network = v;
                self.impact_run();
            }
            Event::Connect(v) => {
                self.gis.impact.connect = v;
                self.impact_run();
            }
            Event::DrawSlope => self.impact_draw_slope(),
            Event::Record => self.impact_record(),
            Event::Close => {
                self.gis.impact = State::default();
                self.dialog = None;
            }
        }
        Task::none()
    }

    /// Eğimi çizimde göster (docs/adr/5060): the window closes and the scenario's slope classes stay on the drawing,
    /// worked out again as it changes, until İşareti kaldır.
    fn impact_draw_slope(&mut self) {
        let (Some(Ok(answer)), Ok(input)) = (&self.gis.impact.answer, self.impact_input()) else {
            return;
        };
        if !answer.measures.iter().any(|m| m.id == "slopeMean") {
            return;
        }
        let Some(doc) = self.document.as_ref() else {
            return;
        };
        let shown = crate::impact_reach_marks::Shown::slope(doc.session, input);
        let marks = scenarios_impact::preview(&doc.model, &shown.input)
            .ok()
            .map(|a| crate::impact_reach_marks::ReachMarks::of_slope(&a, &self.format()));
        let classes = marks.as_ref().map_or(0, |m| m.key.len());
        self.gis.impact_reach = Some(shown);
        self.gis.impact = State::default();
        self.dialog = None;
        if let Some([x0, y0, x1, y1]) = marks.as_ref().and_then(|m| m.bounds()) {
            let (mx, my) = ((x1 - x0).max(1.0) * 0.1, (y1 - y0).max(1.0) * 0.1);
            let b = kentos_commands::Bounds {
                min_x: x0 - mx,
                min_y: y0 - my,
                max_x: x1 + mx,
                max_y: y1 + my,
            };
            self.navigating(|app| app.zoom_to_bounds(&b));
        }
        self.say(
            Level::Info,
            format!(
                "{TITLE}: senaryonun ölçülen alanları {classes} eğim sınıfına göre boyandı (yeşilden kırmızıya, dikleştikçe); alanlar sol alttaki anahtarda. İşareti kaldır işaretleri siler."
            ),
        );
    }

    /// Ölçüleri çizime yaz (docs/adr/5060): the comparison as a table on “Senaryo ölçüleri” (made when missing), right
    /// of the compared objects, one undo step; the window stays and reads the table back.
    pub(crate) fn impact_record(&mut self) {
        let Ok(impact) = self.impact_input() else {
            return;
        };
        let impact = ScenariosImpact {
            since: None,
            ..impact
        };
        let Some(doc) = self.document.as_mut() else {
            return;
        };
        let model = &mut doc.model;
        let step = model.begin_group(RECORD);
        let existing = model
            .layers()
            .leaves()
            .into_iter()
            .find(|l| l.name == RECORD_LAYER)
            .map(|l| l.id.clone());
        let layer = match existing {
            Some(id) => id,
            None => {
                match model.add_layer(kentos_domain::NewLayer::layer(RECORD_LAYER), None, false) {
                    Ok(id) => id,
                    Err(refused) => {
                        model.cancel_group(step);
                        self.warn(refused.to_string());
                        return;
                    }
                }
            }
        };
        let input = kentos_commands::ScenariosRecord {
            impact,
            layer_id: layer,
            at: None,
            expected_revision: None,
        };
        match kentos_native_application::scenarios_record::execute(
            &mut ExecutionContext::new(model),
            input,
        ) {
            CommandResult::Completed { output, .. } => {
                model.end_group(step);
                self.say(
                    Level::Success,
                    format!(
                        "{RECORD}: {} satırlık tablo “{RECORD_LAYER}” katmanına yazıldı, taban damgası {} (tek geri alma adımı).",
                        output.cells.len(),
                        output.stamp
                    ),
                );
                self.impact_run();
            }
            other => {
                model.cancel_group(step);
                let why = match other {
                    CommandResult::Failed { error }
                    | CommandResult::Conflict { error }
                    | CommandResult::NeedsInput { error } => error.message,
                    _ => "Ölçü tablosu yazılamadı.".to_owned(),
                };
                self.warn(why);
            }
        }
    }

    pub(crate) fn impact_view(&self) -> Element<'_, Message> {
        let s = &self.gis.impact;
        let f = self.format();
        let pick = crate::style::fields::select_owned(s.scenarios.clone(), &s.scenario, |id| {
            msg(Event::Scenario(id))
        });
        let text = |value: &str, hint: &str, on: fn(String) -> Event, width: f32| {
            container(
                crate::style::fields::input(None, hint, value, false, false)
                    .on_input(move |v| msg(on(v))),
            )
            .width(width)
        };
        // docs/adr/2040: the measures that take the user's values; empty ones are not computed. One measure's values at a
        // time, chosen above them, so the window stays short; the others keep theirs.
        let pair = |a: Element<'static, Message>,
                    b: Element<'static, Message>|
         -> Element<'static, Message> {
            iced::widget::row![a, b]
                .spacing(10)
                .align_y(iced::Center)
                .into()
        };
        let choice = |list: &[(String, String)],
                      value: &str,
                      on: fn(String) -> Event|
         -> Element<'static, Message> {
            container(crate::style::fields::select_owned(
                list.to_vec(),
                value,
                move |id| msg(on(id)),
            ))
            .width(290)
            .into()
        };
        let form = Form::new()
            .label_width(170.0)
            .field("Senaryo", container(pick).width(300));
        let groups = [Group::Access, Group::Infra, Group::Slope, Group::Shares];
        let tabs = Segmented::new(groups, s.group, |g| msg(Event::Group(g)));
        let values = match s.group {
            Group::Access => Form::new()
                .label_width(170.0)
                .field("Kimden / kime", pair(text(&s.from, "konut", Event::From, 205.0).into(), text(&s.to, "park, yesil", Event::To, 205.0).into()))
                .field("Uzaklık (m)", text(&s.distance, "—", Event::Distance, 120.0))
                // Docs/adr/5060: along a network of the project, the leg from a centroid to it.
                .field("Ağ / bağlanma (m)", pair(choice(&s.networks, &s.network, Event::Network), text(&s.connect, "m", Event::Connect, 120.0).into()))
                .help("Kullanımın ağırlık merkezinden en yakın hedef alana düz uzaklık; ağ seçilince ağ boyunca, merkezlerin ağa bağlanma uzaklığı dahil."),
            Group::Infra => Form::new()
                .label_width(170.0)
                .field("Katman / uzaklık (m)", pair(choice(&s.layers, &s.infra_layer, Event::InfraLayer), text(&s.infra_distance, "m", Event::InfraDistance, 120.0).into()))
                .field("Ölçülen kullanımlar", text(&s.infra_from, "boş: bütün alanlar", Event::InfraFrom, 420.0))
                .help("Alanın ağırlık merkezinden katmandaki en yakın nesneye düz uzaklık; hattın kapasitesi değildir."),
            // docs/adr/4260, 4660: the slope on a terrain surface (only Harita and Yol projects have surfaces); the areas by
            // slope class (the user's breaks) and by aspect.
            Group::Slope => Form::new()
                .label_width(170.0)
                .field("Yüzey / dik eşik (%)", pair(choice(&s.surfaces, &s.slope_surface, Event::SlopeSurface), text(&s.slope_threshold, "%", Event::SlopeThreshold, 120.0).into()))
                .field("Ölçülen kullanımlar", text(&s.slope_from, "boş: bütün alanlar", Event::SlopeFrom, 420.0))
                .field(
                    "Sınıflar (%) / bakı",
                    pair(
                        text(&s.slope_classes, "5; 15; 30", Event::SlopeClasses, 290.0).into(),
                        kentos_ui::widget::switch::Switch::new(s.slope_aspect, |on| msg(Event::SlopeAspect(on))).label("Bakıya göre alanlar").into(),
                    ),
                )
                .help("Alanın yüzey üçgenlerine düşen parçalarının alan ağırlıklı ortalaması; üçgenin eğimi düzleminden."),
            Group::Shares => Form::new()
                .label_width(170.0)
                .field("Geçirimsizlik payları", text(&s.shares, "konut 0,6; park 0,1; yesil 0,05", Event::Shares, 420.0))
                .help("Kullanım başına geçirimsiz pay; alanla çarpılıp toplanır."),
        };
        let mut lines = Vec::new();
        let mut table: Element<'_, Message> = words::empty("Karşılaştırma yok.");
        match &s.answer {
            Some(Ok(r)) => {
                let layers: Vec<&str> = r.layers.iter().map(|l| l.name.as_str()).collect();
                let (kind, stamp) = match r.stale {
                    Some(true) => (
                        Kind::Error,
                        format!(
                            "Taban, kaydedilen rapordan sonra değişti: senaryo eski tabana göre (damga {}). Senaryoyu gözden geçirin; kendiliğinden yeni veriye uymuş sayılmaz.",
                            r.stamp
                        ),
                    ),
                    Some(false) => (
                        Kind::Ok,
                        format!("Taban kaydedilen rapordan beri aynı (damga {}).", r.stamp),
                    ),
                    None => (
                        Kind::Info,
                        format!(
                            "Taban damgası {}; raporu kaydedince sonraki karşılaştırma tabanın değişip değişmediğini söyler.",
                            r.stamp
                        ),
                    ),
                };
                lines.push(words::text_line(
                    Kind::Info,
                    format!(
                        "Mevcut durumla karşılaştırılan katmanlar: {}.",
                        layers.join(", ")
                    ),
                ));
                lines.push(words::text_line(kind, stamp));
                // Docs/adr/5060: the scenario's tables in the drawing.
                for rec in &r.records {
                    let (kind, said) = match (rec.base_changed, rec.scenario_changed) {
                        (false, false) => (
                            Kind::Ok,
                            format!(
                                "Çizimdeki ölçü tablosu güncel (taban {}, senaryo {}).",
                                rec.stamp, rec.scenario_stamp
                            ),
                        ),
                        (b, a) => (
                            Kind::Error,
                            format!(
                                "Çizimdeki ölçü tablosu eskidi: {} yazıldıktan sonra değişti; sayıları bugünkü değil, kendiliğinden güncellenmez. {RECORD} ile yeniden yazın.",
                                match (b, a) {
                                    (true, true) => "taban ve senaryo",
                                    (true, false) => "taban",
                                    _ => "senaryo",
                                }
                            ),
                        ),
                    };
                    lines.push(words::text_line(kind, said));
                }
                for g in &r.gaps {
                    lines.push(words::text_line(Kind::Warn, g.clone()));
                }
                lines.push(words::text_line(Kind::Info, r.assumptions.join(" ")));
                let fmt = |unit: &str, v: f64| match unit {
                    "m2" => f.area(v),
                    "m" => f.length(v),
                    "%" => format!("{} %", kentos_num::text::comma(v, 1)),
                    _ => format!("{v}"),
                };
                let signed = |unit: &str, v: f64| {
                    if v > 0.0 {
                        format!("+{}", fmt(unit, v))
                    } else {
                        fmt(unit, v)
                    }
                };
                table = match s.view {
                    View::Measures => sheet(
                        vec![
                            col("Ölçü", 270.0),
                            num("Mevcut durum", 120.0),
                            num("Senaryo", 120.0),
                            num("Fark", 120.0),
                            col("Birim", 50.0),
                        ],
                        r.measures
                            .iter()
                            .map(|m| {
                                vec![
                                    m.label.clone(),
                                    fmt(&m.unit, m.base),
                                    fmt(&m.unit, m.alternative),
                                    signed(&m.unit, m.difference),
                                    unit_word(&m.unit).to_owned(),
                                ]
                            })
                            .collect(),
                        "Ölçü yok.",
                        260.0,
                    ),
                    View::Uses => sheet(
                        vec![
                            col("Kullanım", 190.0),
                            num("Mevcut durum", 120.0),
                            num("Senaryo", 120.0),
                            num("Fark", 120.0),
                        ],
                        r.uses
                            .iter()
                            .map(|u| {
                                vec![
                                    if u.code.is_empty() {
                                        "(yok)".to_owned()
                                    } else {
                                        u.code.clone()
                                    },
                                    f.area(u.base),
                                    f.area(u.alternative),
                                    signed("m2", u.difference),
                                ]
                            })
                            .collect(),
                        "Kullanım yok.",
                        260.0,
                    ),
                    View::Changes => sheet(
                        vec![
                            col("Karar", 50.0),
                            col("Değişim", 115.0),
                            col("Kullanım", 130.0),
                            num("Alan", 185.0),
                            num("İnşaat alanı", 185.0),
                        ],
                        r.changes
                            .iter()
                            .map(|c| {
                                let pair = |a: Option<String>, b: Option<String>| match (a, b) {
                                    (Some(a), Some(b)) if a == b => a,
                                    (a, b) => format!(
                                        "{} → {}",
                                        a.unwrap_or_else(|| "—".into()),
                                        b.unwrap_or_else(|| "—".into())
                                    ),
                                };
                                let area = |v: Option<f64>| v.map(|x| f.area(x));
                                vec![
                                    c.key.clone(),
                                    change_word(&c.change).to_owned(),
                                    pair(c.base_use.clone(), c.alternative_use.clone()),
                                    pair(area(c.base_area), area(c.alternative_area)),
                                    pair(area(c.base_capacity), area(c.alternative_capacity)),
                                ]
                            })
                            .collect(),
                        "Değişen karar yok.",
                        260.0,
                    ),
                };
            }
            Some(Err(why)) => lines.push(words::text_line(Kind::Error, why.clone())),
            None => {}
        }
        let views = [View::Measures, View::Uses, View::Changes];
        // The body scrolls and the table takes what is left, so the footer stays on a short window.
        let body = kentos_ui::widget::grow::Grows::new()
            .spacing(12.0)
            .width(iced::Fill)
            .push(kentos_ui::label::caption(LEAD))
            .push(form)
            .push(kentos_ui::label::caption(
                "Ölçülerin değerleri sizindir; boş bırakılan ölçü hesaplanmaz.",
            ))
            .push(tabs)
            .push(values)
            .push(words::summary(lines))
            .push(Segmented::new(views, s.view, |v| msg(Event::View(v))))
            .push_fit(table, kentos_ui::theme::typography::scaled(120.0));
        let ready = matches!(s.answer, Some(Ok(_)));
        let reached = matches!(&s.answer, Some(Ok(r)) if r.reach.is_some());
        let near = matches!(&s.answer, Some(Ok(r)) if r.near.is_some());
        let sloped =
            matches!(&s.answer, Some(Ok(r)) if r.measures.iter().any(|m| m.id == "slopeMean"));
        Frame::new(TITLE)
            .scroll(body)
            .aside(words::secondary(SAVE, ready.then(|| msg(Event::Save))))
            .aside(words::secondary(RECORD, ready.then(|| msg(Event::Record))))
            .aside(words::secondary(
                SHOW_ACCESS,
                reached.then(|| msg(Event::DrawAccess)),
            ))
            .aside(words::secondary(
                SHOW_NEAR,
                near.then(|| msg(Event::DrawNear)),
            ))
            .aside(words::secondary(
                SHOW_SLOPE,
                sloped.then(|| msg(Event::DrawSlope)),
            ))
            .action(words::primary(CLOSE, Some(msg(Event::Close))))
            .width(900.0)
            .modal(msg(Event::Close))
    }

    pub(crate) fn impact_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            Control::Press(SAVE) => Some(msg(Event::Save)),
            Control::Press(SHOW_ACCESS) => Some(msg(Event::DrawAccess)),
            Control::Press(SHOW_NEAR) => Some(msg(Event::DrawNear)),
            Control::Press(SHOW_SLOPE) => Some(msg(Event::DrawSlope)),
            Control::Press(RECORD) => Some(msg(Event::Record)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

/// The stamps kept this session, by scenario id (docs/adr/1440 §3); a table written in the drawing keeps its own
/// (docs/adr/5060).
pub type Stamps = BTreeMap<String, String>;
