//! Koridor (plan/road.md Y7, `corridor.editor`): a road project's corridors, as Civil 3D's corridor properties and
//! OpenRoads' corridor with its template drops make them: on an alignment, its profile, surface and superelevation
//! schedule, the swath searched, how often it is sampled (the tangent and curve intervals, a chord tolerance, the
//! profile's points, the critical stations, the stations written) and its regions each with a template. The corridor
//! is built as it is typed (`kentos.corridor/1`): the plan shows its top surface and feature lines, the stretches not
//! solved and where the sections fold; the warnings say why before anything is saved.
//!
//! ```text
//! ┌ Koridor ────────────────────────────────────────────────────────────────────────────────────┐
//! │ Koridorlar          │ Ad [Ana koridor] Aks [▾] Boykesit [▾] Yüzey [▾] Dever [▾]              │
//! │ ● Ana koridor       │ Sol [30] Sağ [30] Aliyman [25] Kurp [10] Sapma [ ] ☑ profil ☐ kritik  │
//! │                     │ Düşey kiriş [ ] Plan sapması [0,05] Kot sapması [0,05] En kısa adım [0,5] │
//! │ [Yeni koridor]      │ ┌───────────────────────────────────────────────────────────────────┐ │
//! │                     │ │  plan: top surface, feature lines, stretches not solved            │ │
//! │                     │ └───────────────────────────────────────────────────────────────────┘ │
//! │                     │ Baş  Son  Tip kesit  ○        [Bölge ekle] [Bölgeyi sil]              │
//! │ Şevli plan  Katman [▾]  Tarama [5]  [Şevli plan çiz]                                         │
//! │ [Sil] [Aksa yeniden bağla]                                               [Vazgeç] [Kaydet] │
//! └─────────────────────────────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! The window edits a copy of the corridors; Kaydet writes what changed through `road.corridors.edit` (removes, then
//! sets), each one undo step, and closes. Aksa yeniden bağla rebinds a saved, stale one; Şevli plan çiz draws a saved
//! corridor's slope plan (`road.corridors.draw`). The intervals and the regions are the user's: nothing is filled in.
//! The sampling check (docs/adr/0939) is asked by writing its least step: the plan draws each section across, the
//! ones the check added in purple, and a sentence says what was measured and the largest strays before and after.

use crate::road;
use crate::road::RoadState;
use iced::widget::canvas::{self, Path, Stroke, Text};
use iced::widget::{Column, column, container, row, scrollable, space};
use iced::{Center, Color, Element, Fill, Pixels, Point, Rectangle, Renderer, Task, Theme, mouse};
use kentos_commands::{
    CommandWarning, CorridorDef, CorridorRefineDef, CorridorRegionDef, CorridorReport,
    CorridorsDraw, CorridorsEdit, RoadEditOperation,
};
use kentos_interaction::Level;
use kentos_native_application::{
    ExecutionContext, road_corridors, road_corridors_draw, road_corridors_edit,
};
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Dialog as Frame, Elided};
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::exchange::words;
use crate::road_dialog;
use crate::traces::Control;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "corridor_window/drawings.rs"]
mod drawings;
use drawings::*;

/// The window's title, which a trace names it by.
pub const TITLE: &str = "Koridor";
const SAVE: &str = "Kaydet";
const CANCEL: &str = "Vazgeç";
const NEW: &str = "Yeni koridor";
const REMOVE: &str = "Sil";
const REBIND: &str = "Aksa yeniden bağla";
const ADD: &str = "Bölge ekle";
const REMOVE_ROW: &str = "Bölgeyi sil";
const DRAW: &str = "Şevli plan çiz";
/// The picture's two views and the daylight check's threshold (docs/adr/0951).
pub(crate) const VIEWS: [&str; 4] = ["Plan", "Şev uçları", "Korunan alanlar", "Ön denetim"];
/// The preflight's margin (docs/adr/0956): crosses below it are told too.
pub(crate) const MARGIN: &str = "İstenen pay (1 + κ·o)";
/// The protected areas' layer (docs/adr/0952).
pub(crate) const PROTECTED_LAYER: &str = "Korunan alan katmanı";
pub(crate) const SENSITIVE: &str = "Duyarlılık sınırı (m/m)";

fn trimmed(v: f64) -> String {
    let s = format!("{v:.6}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// The superelevation's own stations among the sampled ones (docs/adr/0972; ROAD-DEVER-07): its critical stations,
/// where the widening starts or reaches its target, where an inside- or outside-edge pivot changes sides. None when
/// there is none. Where two fall on one station the stronger reason is said once.
pub(crate) fn superelevation_words(
    stations: &[kentos_commands::CorridorStation],
) -> Option<String> {
    let count = |w: &str| stations.iter().filter(|s| s.why == w).count();
    let parts: Vec<String> = [
        ("critical", "kritik"),
        ("widening", "genişleme"),
        ("pivot", "dönme ekseni yan değiştirir"),
    ]
    .iter()
    .filter_map(|(w, words)| match count(w) {
        0 => None,
        n => Some(format!("{n} {words}")),
    })
    .collect();
    (!parts.is_empty()).then(|| format!("Dever km'leri: {}", parts.join(" · ")))
}

fn comma(v: f64, digits: usize) -> String {
    format!("{v:.digits$}").replace('.', ",")
}

fn number(text: &str) -> Result<Option<f64>, ()> {
    let t = text.trim().replace(',', ".");
    if t.is_empty() {
        return Ok(None);
    }
    t.parse::<f64>().map(Some).map_err(|_| ())
}

fn need(text: &str, what: &str) -> Result<f64, String> {
    match number(text) {
        Ok(Some(v)) => Ok(v),
        _ => Err(format!("{what} bir sayı olmalı.")),
    }
}

/// A corridor as typed.
#[derive(Debug, Clone, Default)]
pub struct Row {
    pub(crate) id: String,
    pub(crate) name: String,
    revision: u32,
    alignment: String,
    alignment_revision: u32,
    profile: Option<String>,
    surface: Option<String>,
    superelevation: Option<String>,
    /// Left, right, tangent, curve, sag; the vertical chord height; the sampling check's plan and height tolerances
    /// and least step (docs/adr/0939); the stations written ("; " between).
    fields: [String; 9],
    stations: String,
    profile_points: bool,
    critical: bool,
    /// From, to and the template's id.
    /// Each region's start, end, template and slope transition (m, docs/adr/0960; empty: none).
    regions: Vec<(String, String, Option<String>, String)>,
}

impl Row {
    fn of(d: &CorridorDef) -> Self {
        Self {
            id: d.id.clone(),
            name: d.name.clone(),
            revision: d.revision,
            alignment: d.alignment.clone(),
            alignment_revision: d.alignment_revision,
            profile: Some(d.profile.clone()),
            surface: Some(d.surface.clone()),
            superelevation: d.superelevation.clone(),
            fields: [
                trimmed(d.left),
                trimmed(d.right),
                trimmed(d.tangent),
                trimmed(d.curve),
                d.sag.map(trimmed).unwrap_or_default(),
                d.vertical_sag.map(trimmed).unwrap_or_default(),
                d.refine
                    .as_ref()
                    .and_then(|r| r.plan)
                    .map(trimmed)
                    .unwrap_or_default(),
                d.refine
                    .as_ref()
                    .and_then(|r| r.height)
                    .map(trimmed)
                    .unwrap_or_default(),
                d.refine
                    .as_ref()
                    .map(|r| trimmed(r.least))
                    .unwrap_or_default(),
            ],
            stations: d
                .stations
                .iter()
                .map(|s| trimmed(*s))
                .collect::<Vec<_>>()
                .join("; "),
            profile_points: d.profile_points,
            critical: d.critical,
            regions: d
                .regions
                .iter()
                .map(|r| {
                    (
                        trimmed(r.from),
                        trimmed(r.to),
                        Some(r.template.clone()),
                        r.transition.map_or_else(String::new, trimmed),
                    )
                })
                .collect(),
        }
    }

    fn def(&self) -> Result<CorridorDef, String> {
        let profile = self
            .profile
            .clone()
            .ok_or("Bir boykesit seçin: koridor eksen kotunu ondan alır.")?;
        let surface = self
            .surface
            .clone()
            .ok_or("Bir yüzey seçin: şev araziyle onda buluşur.")?;
        let mut stations = Vec::new();
        for (i, t) in self
            .stations
            .split(';')
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .enumerate()
        {
            stations.push(need(t, &format!("{}. km", i + 1))?);
        }
        let mut regions = Vec::new();
        for (i, (a, b, t, l)) in self.regions.iter().enumerate() {
            let n = i + 1;
            regions.push(CorridorRegionDef {
                from: need(a, &format!("{n}. bölgenin başı"))?,
                to: need(b, &format!("{n}. bölgenin sonu"))?,
                template: t
                    .clone()
                    .ok_or(format!("{n}. bölgenin tip kesitini seçin."))?,
                transition: number(l)
                    .map_err(|_| format!("{n}. bölgenin şev geçişi bir sayı olmalı."))?,
            });
        }
        if regions.is_empty() {
            return Err("Bölge ekle ile en az bir bölge verin.".into());
        }
        // The sampling check (docs/adr/0939 §2): asked when its least step is written.
        let tolerance = |k: usize, what: &str| {
            number(&self.fields[k]).map_err(|_| format!("{what} bir sayı olmalı."))
        };
        let (plan, height) = (tolerance(6, "Plan sapması")?, tolerance(7, "Kot sapması")?);
        let refine = match tolerance(8, "En kısa adım")? {
            Some(least) => Some(CorridorRefineDef {
                plan,
                height,
                least,
            }),
            None if plan.is_some() || height.is_some() => {
                return Err("Kesitleri denetlemek için en kısa adımı da yazın.".into());
            }
            None => None,
        };
        Ok(CorridorDef {
            id: self.id.clone(),
            name: self.name.clone(),
            alignment: self.alignment.clone(),
            alignment_revision: self.alignment_revision,
            revision: self.revision,
            profile,
            surface,
            superelevation: self.superelevation.clone(),
            left: need(&self.fields[0], "Sol arama genişliği")?,
            right: need(&self.fields[1], "Sağ arama genişliği")?,
            tangent: need(&self.fields[2], "Aliyman aralığı")?,
            curve: need(&self.fields[3], "Kurp aralığı")?,
            sag: number(&self.fields[4])
                .map_err(|_| "Sapma toleransı bir sayı olmalı.".to_owned())?,
            profile_points: self.profile_points,
            critical: self.critical,
            stations,
            regions,
            vertical_sag: number(&self.fields[5])
                .map_err(|_| "Düşey kiriş yüksekliği bir sayı olmalı.".to_owned())?,
            refine,
        })
    }
}

/// The chosen corridor as last built: its report, the top surface and the warnings, or why it does not build.
#[derive(Debug, Clone, Default)]
pub(crate) struct Preview {
    pub(crate) report: Option<CorridorReport>,
    pub(crate) triangles: Vec<[[f64; 3]; 3]>,
    pub(crate) warnings: Vec<CommandWarning>,
    pub(crate) why: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct Window {
    pub(crate) rows: Vec<Row>,
    kept: Vec<CorridorDef>,
    pub(crate) chosen: Option<usize>,
    line: Option<usize>,
    pub(crate) preview: Preview,
    layer: Option<String>,
    tick: String,
    /// The daylights shown in place of the plan (docs/adr/0951), the threshold written and the daylights read.
    pub(crate) daylight: bool,
    pub(crate) sensitive: String,
    pub(crate) daylights:
        Option<Result<(kentos_commands::CorridorDaylights, Vec<CommandWarning>), String>>,
    /// The protected areas shown over the plan (docs/adr/0952): the layer and the footprint read against it.
    pub(crate) protecting: bool,
    pub(crate) protected_layer: Option<String>,
    pub(crate) protected:
        Option<Result<(kentos_commands::CorridorProtected, Vec<CommandWarning>), String>>,
    /// The preflight shown over the plan (docs/adr/0956): the margin written and the check read.
    pub(crate) checking: bool,
    pub(crate) margin: String,
    pub(crate) preflight:
        Option<Result<(kentos_commands::CorridorPreflight, Vec<CommandWarning>), String>>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Choose(usize),
    New,
    Remove,
    Rebind,
    Name(String),
    Alignment(String),
    Profile(Option<String>),
    Surface(Option<String>),
    Superelevation(Option<String>),
    /// 0 left, 1 right, 2 tangent, 3 curve, 4 sag, 5 vertical chord height, 6 plan and 7 height tolerance, 8 least step.
    Field(usize, String),
    Stations(String),
    ProfilePoints,
    Critical,
    /// A region's from (0) or to (1).
    Region(usize, usize, String),
    Template(usize, Option<String>),
    Line(usize),
    Add,
    RemoveRow,
    DrawLayer(String),
    Tick(String),
    /// The picture's view: the plan or the daylights.
    Daylight(bool),
    Sensitive(String),
    /// The protected areas' view and layer.
    Protected(bool),
    ProtectedLayer(String),
    /// The preflight's view and margin.
    Check(bool),
    Margin(String),
    Draw,
    Save,
    Cancel,
}

fn msg(event: Event) -> Message {
    Message::from(road::Event::Corridors(event))
}

/// The chosen corridor's row.
fn chosen_row(w: &mut Window) -> Option<&mut Row> {
    w.chosen.and_then(|i| w.rows.get_mut(i))
}

type Named = Vec<(String, String)>;
/// The project's alignments (id, name, revision), profiles and schedules (id, name, alignment), surfaces and templates.
type Names = (
    Vec<(String, String, u32)>,
    Vec<(String, String, String)>,
    Named,
    Vec<(String, String, String)>,
    Named,
);

/// The module's `App` methods of this file, as an extension trait (docs/adr/9199 §3.5).
pub(crate) trait CorridorWindowApp {
    fn open_corridors(&mut self);
    fn new_corridor(&mut self);
    fn corridor_slope_plan(&mut self);
    fn refresh_corridor(&mut self);
    fn corridor_names(&self) -> Names;
    fn corridor_event(&mut self, event: Event) -> Task<Message>;
    fn blank_corridor_edit(operation: RoadEditOperation, id: &str) -> CorridorsEdit;
    fn corridor_write(&mut self, edit: CorridorsEdit) -> bool;
    fn chosen_saved_corridor(&mut self, what: &str) -> Option<CorridorDef>;
    fn reload_corridors(&mut self);
    fn rebind_corridor(&mut self) -> Task<Message>;
    fn draw_corridor(&mut self) -> Task<Message>;
    fn save_corridors(&mut self) -> Task<Message>;
    fn road_corridor_view(&self) -> Element<'_, Message>;
    fn corridor_editor<'a>(
        &'a self,
        w: &'a Window,
        r: &'a Row,
        stale: bool,
    ) -> Element<'a, Message>;
    fn corridor_control(&self, control: Control<'_>) -> Result<Option<Message>, String>;
}

impl CorridorWindowApp for App {
    /// Koridor: the window on the road project's corridors.
    fn open_corridors(&mut self) {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return;
        };
        if doc.model.settings().cad_work != Some(kentos_commands::CadWork::Road) {
            self.warn("Koridor yalnız yol projesinde (KentOS Yol) olur.".to_owned());
            return;
        }
        let kept = doc.model.road_corridors().to_vec();
        let layer = self.relation_layers().into_iter().next().map(|(id, _)| id);
        self.modules.road_mut().corridor_window = Some(Box::new(Window {
            chosen: (!kept.is_empty()).then_some(0),
            rows: kept.iter().map(Row::of).collect(),
            kept,
            layer,
            tick: "5".into(),
            ..Window::default()
        }));
        self.dialog = Some(crate::road::dialog(road::RoadDialogKind::Corridors));
        self.refresh_corridor();
    }

    /// Koridor oluştur from the ribbon: the window with a new corridor on the first alignment.
    fn new_corridor(&mut self) {
        self.open_corridors();
        if self.modules.road().corridor_window.is_some() {
            let _ = self.corridor_event(Event::New);
        }
    }

    /// Şevli plan from the ribbon: the window on the first corridor, to draw it.
    fn corridor_slope_plan(&mut self) {
        self.open_corridors();
    }

    fn refresh_corridor(&mut self) {
        let Some(doc) = &self.document else { return };
        let Some(w) = self.modules.road_mut().corridor_window.as_mut() else {
            return;
        };
        let Some(r) = w.chosen.and_then(|i| w.rows.get(i)) else {
            w.preview = Preview::default();
            return;
        };
        w.preview = match r.def() {
            Err(e) => Preview {
                why: Some(e),
                ..Preview::default()
            },
            Ok(def) => {
                match road_corridors::preview(&doc.model, &def, doc.model.road_templates()) {
                    Err(e) => Preview {
                        why: Some(e),
                        ..Preview::default()
                    },
                    Ok((report, built, warnings)) => Preview {
                        report: Some(report),
                        triangles: built.triangles,
                        warnings,
                        why: None,
                    },
                }
            }
        };
        // The protected areas while shown: the corridor as saved against the layer's areas.
        w.protected = match (
            w.protecting,
            &w.protected_layer,
            w.kept.iter().find(|k| k.id == r.id),
        ) {
            (true, Some(layer), Some(_)) => Some(
                kentos_native_application::road_corridors_protected::preview(
                    &doc.model,
                    &kentos_commands::CorridorsProtected {
                        corridor: r.id.clone(),
                        layers: vec![layer.clone()],
                    },
                ),
            ),
            (true, None, _) => Some(Err("Korunan alanların katmanını seçin.".into())),
            (true, _, None) => Some(Err(
                "Korunan alanlar kaydedilmiş koridorla okunur; önce koridoru kaydedin.".into(),
            )),
            _ => None,
        };
        // The preflight while shown: the corridor as typed (docs/adr/0956), so that a slope transition typed shows
        // what it does to the seam before it is saved (docs/adr/0960).
        w.preflight = match (w.checking, r.def()) {
            (true, Ok(def)) => Some(match number(&w.margin) {
                Err(()) => Err(format!("{MARGIN} bir sayı olmalı.")),
                Ok(m) => kentos_native_application::road_corridors_preflight::preview_of(
                    &doc.model, &def, m,
                ),
            }),
            (true, Err(e)) => Some(Err(e)),
            _ => None,
        };
        // The daylights while shown: the corridor as typed is built once more.
        w.daylights = match (w.daylight, r.def()) {
            (true, Ok(def)) => Some(match number(&w.sensitive) {
                Err(()) => Err(format!("{SENSITIVE} bir sayı olmalı.")),
                Ok(t) => kentos_native_application::road_corridors_daylights::preview_of(
                    &doc.model, &def, t,
                ),
            }),
            _ => None,
        };
    }

    fn corridor_names(&self) -> Names {
        self.document.as_ref().map_or_else(Default::default, |d| {
            let m = &d.model;
            (
                m.road_alignments()
                    .iter()
                    .filter(|a| a.offset_of.is_none())
                    .map(|a| (a.id.clone(), a.name.clone(), a.revision))
                    .collect(),
                m.road_profiles()
                    .iter()
                    .map(|p| (p.id.clone(), p.name.clone(), p.alignment.clone()))
                    .collect(),
                m.settings().road.as_ref().map_or_else(Vec::new, |r| {
                    r.surfaces
                        .iter()
                        .map(|s| (s.id.clone(), s.name.clone()))
                        .collect()
                }),
                m.road_superelevations()
                    .iter()
                    .map(|s| (s.id.clone(), s.name.clone(), s.alignment.clone()))
                    .collect(),
                m.road_templates()
                    .iter()
                    .map(|t| (t.id.clone(), t.name.clone()))
                    .collect(),
            )
        })
    }

    fn corridor_event(&mut self, event: Event) -> Task<Message> {
        let (alignments, profiles, surfaces, _, templates) = self.corridor_names();
        let Some(w) = self.modules.road_mut().corridor_window.as_mut() else {
            return Task::none();
        };
        let mut warning = None;
        match event {
            Event::Choose(i) => {
                w.chosen = Some(i);
                w.line = None;
            }
            Event::New => match alignments.first() {
                None => {
                    warning = Some(
                        "Koridor bir aksın üstünde kurulur: önce Güzergâh'ta bir aks oluşturun.",
                    )
                }
                Some((id, _, rev)) => {
                    let taken: Vec<String> = w.rows.iter().map(|r| r.id.clone()).collect();
                    let new_id = (1..)
                        .map(|n| format!("c-{n}"))
                        .find(|x| !taken.contains(x))
                        .unwrap_or_default();
                    let n = w.rows.len() + 1;
                    // The sources picked on the alignment; the swath, intervals and regions are the user's.
                    w.rows.push(Row {
                        id: new_id,
                        name: if n == 1 {
                            "Koridor".to_owned()
                        } else {
                            format!("Koridor {n}")
                        },
                        alignment: id.clone(),
                        alignment_revision: *rev,
                        profile: profiles.iter().find(|p| p.2 == *id).map(|p| p.0.clone()),
                        surface: surfaces.first().map(|s| s.0.clone()),
                        ..Row::default()
                    });
                    w.chosen = Some(w.rows.len() - 1);
                    w.line = None;
                }
            },
            Event::Remove => {
                if let Some(i) = w.chosen.filter(|i| *i < w.rows.len()) {
                    w.rows.remove(i);
                    w.chosen =
                        (!w.rows.is_empty()).then_some(i.min(w.rows.len().saturating_sub(1)));
                }
            }
            Event::Rebind => return self.rebind_corridor(),
            Event::Draw => return self.draw_corridor(),
            Event::Name(t) => {
                if let Some(r) = chosen_row(w) {
                    r.name = t;
                }
            }
            Event::Alignment(id) => {
                let saved = w
                    .chosen
                    .and_then(|i| w.rows.get(i))
                    .is_some_and(|r| w.kept.iter().any(|k| k.id == r.id));
                if saved {
                    warning =
                        Some("Kaydedilmiş koridorun aksı değişmez; yeni bir koridor oluşturun.");
                } else if let Some(r) = chosen_row(w) {
                    r.alignment_revision = alignments.iter().find(|a| a.0 == id).map_or(0, |a| a.2);
                    r.profile = profiles.iter().find(|p| p.2 == id).map(|p| p.0.clone());
                    r.superelevation = None;
                    r.alignment = id;
                }
            }
            Event::Profile(p) => {
                if let Some(r) = chosen_row(w) {
                    r.profile = p;
                }
            }
            Event::Surface(s) => {
                if let Some(r) = chosen_row(w) {
                    r.surface = s;
                }
            }
            Event::Superelevation(s) => {
                if let Some(r) = chosen_row(w) {
                    r.superelevation = s;
                }
            }
            Event::Field(k, t) => {
                if let Some(r) = chosen_row(w) {
                    r.fields[k.min(8)] = t;
                }
            }
            Event::Stations(t) => {
                if let Some(r) = chosen_row(w) {
                    r.stations = t;
                }
            }
            Event::ProfilePoints => {
                if let Some(r) = chosen_row(w) {
                    r.profile_points = !r.profile_points;
                }
            }
            Event::Critical => {
                if let Some(r) = chosen_row(w) {
                    r.critical = !r.critical;
                }
            }
            Event::Region(j, k, t) => {
                if let Some(x) = chosen_row(w).and_then(|r| r.regions.get_mut(j)) {
                    match k {
                        0 => x.0 = t,
                        1 => x.1 = t,
                        _ => x.3 = t,
                    }
                }
                w.line = Some(j);
            }
            Event::Template(j, t) => {
                if let Some(x) = chosen_row(w).and_then(|r| r.regions.get_mut(j)) {
                    x.2 = t;
                }
                w.line = Some(j);
            }
            Event::Line(j) => w.line = Some(j),
            Event::Add => {
                let first = templates.first().map(|t| t.0.clone());
                if let Some(r) = chosen_row(w) {
                    // A new region starts where the last ends; its end is the user's.
                    let from = r
                        .regions
                        .last()
                        .map(|x| x.1.clone())
                        .unwrap_or_else(|| "0".into());
                    r.regions.push((from, String::new(), first, String::new()));
                    let n = r.regions.len() - 1;
                    w.line = Some(n);
                }
            }
            Event::RemoveRow => {
                if let Some(j) = w.line {
                    if let Some(r) = chosen_row(w).filter(|r| j < r.regions.len()) {
                        r.regions.remove(j);
                    }
                    w.line = None;
                }
            }
            Event::DrawLayer(l) => w.layer = Some(l),
            Event::Tick(t) => w.tick = t,
            // The plan (false) or the daylights (true): either way not the protected areas.
            Event::Daylight(on) => {
                w.daylight = on;
                w.protecting = false;
                w.checking = false;
            }
            Event::Protected(on) => {
                w.protecting = on;
                w.daylight &= !on;
                w.checking &= !on;
            }
            Event::Check(on) => {
                w.checking = on;
                w.daylight &= !on;
                w.protecting &= !on;
            }
            Event::Margin(t) => w.margin = t,
            Event::ProtectedLayer(l) => w.protected_layer = Some(l),
            Event::Sensitive(t) => w.sensitive = t,
            Event::Cancel => {
                self.modules.road_mut().corridor_window = None;
                self.dialog = None;
                return Task::none();
            }
            Event::Save => return self.save_corridors(),
        }
        if let Some(words) = warning {
            self.warn(words.to_owned());
        }
        self.refresh_corridor();
        Task::none()
    }

    fn blank_corridor_edit(operation: RoadEditOperation, id: &str) -> CorridorsEdit {
        CorridorsEdit {
            operation,
            corridor: Some(id.to_owned()),
            name: None,
            alignment: None,
            profile: None,
            surface: None,
            superelevation: None,
            left: None,
            right: None,
            tangent: None,
            curve: None,
            sag: None,
            vertical_sag: None,
            refine: None,
            profile_points: None,
            critical: None,
            stations: None,
            regions: None,
            expected_revision: None,
        }
    }

    fn corridor_write(&mut self, edit: CorridorsEdit) -> bool {
        let Some(doc) = self.document.as_mut() else {
            return false;
        };
        let result = road_corridors_edit::execute(&mut ExecutionContext::new(&mut doc.model), edit);
        self.answered(result).is_some()
    }

    /// The chosen corridor, saved as it is typed; else a warning and none.
    fn chosen_saved_corridor(&mut self, what: &str) -> Option<CorridorDef> {
        let w = self.modules.road().corridor_window.as_ref()?;
        let r = w.chosen.and_then(|i| w.rows.get(i))?;
        let def = r.def().ok();
        match def.filter(|d| w.kept.contains(d)) {
            Some(d) => Some(d),
            None => {
                self.warn(format!(
                    "Önce koridoru kaydedin; kaydedilmiş koridor {what}."
                ));
                None
            }
        }
    }

    fn reload_corridors(&mut self) {
        let Some(doc) = &self.document else { return };
        let kept = doc.model.road_corridors().to_vec();
        if let Some(w) = self.modules.road_mut().corridor_window.as_mut() {
            w.rows = kept.iter().map(Row::of).collect();
            w.kept = kept;
        }
        self.refresh_corridor();
    }

    fn rebind_corridor(&mut self) -> Task<Message> {
        let Some(d) = self.chosen_saved_corridor("yeniden bağlanır") else {
            return Task::none();
        };
        if self.corridor_write(Self::blank_corridor_edit(RoadEditOperation::Rebind, &d.id)) {
            self.reload_corridors();
            self.say(Level::Success, "Koridor aksın bugünkü hâline bağlandı.");
        }
        Task::none()
    }

    fn draw_corridor(&mut self) -> Task<Message> {
        let Some(d) = self.chosen_saved_corridor("çizilir") else {
            return Task::none();
        };
        let Some(w) = &self.modules.road().corridor_window else {
            return Task::none();
        };
        let Some(layer) = w.layer.clone() else {
            self.warn("Şevli planın çizileceği katmanı seçin.".to_owned());
            return Task::none();
        };
        let tick = match number(&w.tick) {
            Ok(v) => v,
            Err(()) => {
                self.warn("Şev taramasının aralığı bir sayı olmalı.".to_owned());
                return Task::none();
            }
        };
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let input = CorridorsDraw {
            corridor: d.id.clone(),
            layer_id: layer,
            tick,
            height: None,
            expected_revision: None,
        };
        let result =
            road_corridors_draw::execute(&mut ExecutionContext::new(&mut doc.model), input);
        if let Some(out) = self.answered(result) {
            self.say(
                Level::Success,
                format!(
                    "“{}” şevli planı çizildi: {} çizgi, {} şev çizgisi, {} kot.",
                    d.name, out.lines, out.ticks, out.elevations
                ),
            );
        }
        Task::none()
    }

    fn save_corridors(&mut self) -> Task<Message> {
        let Some(w) = self.modules.road().corridor_window.clone() else {
            return Task::none();
        };
        let mut defs = Vec::new();
        for r in &w.rows {
            match r.def() {
                Ok(d) => defs.push(d),
                Err(e) => {
                    self.warn(format!("“{}”: {e}", r.name));
                    return Task::none();
                }
            }
        }
        for k in w.kept.iter().filter(|k| defs.iter().all(|d| d.id != k.id)) {
            if !self.corridor_write(Self::blank_corridor_edit(RoadEditOperation::Remove, &k.id)) {
                return Task::none();
            }
        }
        for d in &defs {
            let kept = w.kept.iter().find(|k| k.id == d.id);
            if kept == Some(d) {
                continue;
            }
            let edit = CorridorsEdit {
                name: Some(d.name.clone()),
                alignment: kept
                    .is_none_or(|k| k.alignment != d.alignment)
                    .then(|| d.alignment.clone()),
                profile: Some(d.profile.clone()),
                surface: Some(d.surface.clone()),
                superelevation: Some(d.superelevation.clone().unwrap_or_default()),
                left: Some(d.left),
                right: Some(d.right),
                tangent: Some(d.tangent),
                curve: Some(d.curve),
                sag: Some(d.sag.unwrap_or(0.0)),
                vertical_sag: Some(d.vertical_sag.unwrap_or(0.0)),
                refine: Some(d.refine.clone().unwrap_or(CorridorRefineDef {
                    plan: None,
                    height: None,
                    least: 0.0,
                })),
                profile_points: Some(d.profile_points),
                critical: Some(d.critical),
                stations: Some(d.stations.clone()),
                regions: Some(d.regions.clone()),
                ..Self::blank_corridor_edit(RoadEditOperation::Set, &d.id)
            };
            if !self.corridor_write(edit) {
                return Task::none();
            }
        }
        self.modules.road_mut().corridor_window = None;
        self.dialog = None;
        self.say(Level::Success, "Koridorlar kaydedildi.");
        Task::none()
    }

    fn road_corridor_view(&self) -> Element<'_, Message> {
        let Some(w) = &self.modules.road().corridor_window else {
            return iced::widget::text("").into();
        };
        let muted = |t: &Theme| iced::widget::text::Style {
            color: Some(Tokens::of(t).muted),
        };
        let (alignments, ..) = self.corridor_names();
        let stale_of = |r: &Row| {
            w.kept.iter().any(|k| k.id == r.id)
                && alignments
                    .iter()
                    .find(|a| a.0 == r.alignment)
                    .is_some_and(|a| a.2 != r.alignment_revision)
        };
        let mut list = Column::new().spacing(1).padding(2);
        for (i, r) in w.rows.iter().enumerate() {
            let on = alignments
                .iter()
                .find(|a| a.0 == r.alignment)
                .map_or(r.alignment.clone(), |a| a.1.clone());
            let kind = if stale_of(r) {
                format!("{on} · eski")
            } else {
                format!("{on} · {} bölge", r.regions.len())
            };
            let face = column![
                Elided::new(r.name.clone())
                    .size(typography::body())
                    .font(typography::ui())
                    .width(Fill),
                label::caption(kind).style(muted),
            ]
            .spacing(1);
            list = list.push(
                iced::widget::button(face)
                    .on_press(msg(Event::Choose(i)))
                    .padding([4, 8])
                    .width(Fill)
                    .style(style::button::row(w.chosen == Some(i))),
            );
        }
        if w.rows.is_empty() {
            list = list.push(
                label::caption(
                    "Koridor yok. Yeni koridor ile bir aksın bölgelerine tip kesit verin.",
                )
                .style(muted),
            );
        }
        let left = column![
            label::strong("Koridorlar"),
            container(scrollable(list).height(typography::scaled(300.0)))
                .style(style::container::field_box)
                .width(Fill),
            words::secondary(NEW, Some(msg(Event::New))),
        ]
        .spacing(8);
        let chosen = w.chosen.and_then(|i| w.rows.get(i));
        let right: Element<'_, Message> = match chosen {
            None => container(label::caption(
                "Bir koridor seçin ya da yeni bir koridor oluşturun.",
            ))
            .padding(12)
            .into(),
            Some(r) => self.corridor_editor(w, r, stale_of(r)),
        };
        let saved = chosen.is_some_and(|r| r.def().ok().is_some_and(|d| w.kept.contains(&d)));
        let layers = self.relation_layers();
        let ids: Vec<String> = layers.iter().map(|l| l.0.clone()).collect();
        let layer = Select::new(
            layers.iter().map(|l| Choice::new(l.1.clone())),
            w.layer
                .as_ref()
                .and_then(|l| ids.iter().position(|i| i == l)),
            move |i| msg(Event::DrawLayer(ids[i].clone())),
        );
        let draw = row![
            label::strong("Şevli plan"),
            words::field("Katman", container(layer).width(200), None),
            words::field(
                "Tarama (m)",
                kentos_ui::widget::text_field("5", &w.tick)
                    .on_input(|t| msg(Event::Tick(t)))
                    .width(70),
                None
            ),
            words::secondary(DRAW, saved.then(|| msg(Event::Draw))),
        ]
        .spacing(10)
        .align_y(iced::alignment::Vertical::Bottom);
        // The editor scrolls with the body (resized or full screen it grows); the drawing row stays above the footer.
        let body = row![container(left).width(220), container(right).width(Fill)].spacing(16);
        // The buttons are the dialog's footer: resized or full screen they sit on its bottom edge (ADR 0746 eki).
        let footer = row![
            words::ghost(REMOVE, w.chosen.map(|_| msg(Event::Remove))),
            words::secondary(
                REBIND,
                (saved && chosen.is_some_and(stale_of)).then(|| msg(Event::Rebind))
            ),
            space::horizontal().width(Fill),
            words::secondary(CANCEL, Some(msg(Event::Cancel))),
            words::primary(SAVE, Some(msg(Event::Save))),
        ]
        .spacing(8)
        .align_y(Center);
        Frame::new(TITLE)
            .scroll(body)
            .push(draw)
            .footer(footer)
            .width(1120.0)
            .modal(msg(Event::Cancel))
    }

    fn corridor_editor<'a>(
        &'a self,
        w: &'a Window,
        r: &'a Row,
        stale: bool,
    ) -> Element<'a, Message> {
        let muted = |t: &Theme| iced::widget::text::Style {
            color: Some(Tokens::of(t).muted),
        };
        let warn = |t: &Theme| iced::widget::text::Style {
            color: Some(Tokens::of(t).warning),
        };
        let danger = |t: &Theme| iced::widget::text::Style {
            color: Some(Tokens::of(t).danger),
        };
        let (alignments, profiles, surfaces, supers, templates) = self.corridor_names();
        let pick =
            |list: Named, now: Option<&String>, none: bool, make: fn(Option<String>) -> Event| {
                let ids: Vec<String> = list.iter().map(|(id, _)| id.clone()).collect();
                let at = now.and_then(|n| ids.iter().position(|id| id == n));
                let choices: Vec<Choice> = if none {
                    std::iter::once(Choice::new("Yok".to_owned()))
                        .chain(list.iter().map(|(_, n)| Choice::new(n.clone())))
                        .collect()
                } else {
                    list.iter().map(|(_, n)| Choice::new(n.clone())).collect()
                };
                let shown = if none {
                    Some(at.map_or(0, |i| i + 1))
                } else {
                    at
                };
                Select::new(choices, shown, move |i| {
                    msg(make(if none {
                        (i > 0).then(|| ids[i - 1].clone())
                    } else {
                        Some(ids[i].clone())
                    }))
                })
            };
        let on_alignment = pick(
            alignments
                .iter()
                .map(|a| (a.0.clone(), a.1.clone()))
                .collect(),
            Some(&r.alignment),
            false,
            |id| Event::Alignment(id.unwrap_or_default()),
        );
        let on_profile = pick(
            profiles
                .into_iter()
                .filter(|p| p.2 == r.alignment)
                .map(|p| (p.0, p.1))
                .collect(),
            r.profile.as_ref(),
            false,
            Event::Profile,
        );
        let on_surface = pick(surfaces, r.surface.as_ref(), false, Event::Surface);
        let on_super = pick(
            supers
                .into_iter()
                .filter(|s| s.2 == r.alignment)
                .map(|s| (s.0, s.1))
                .collect(),
            r.superelevation.as_ref(),
            true,
            Event::Superelevation,
        );
        let field = |hint: &'a str, k: usize, width: f32| {
            kentos_ui::widget::text_field(hint, &r.fields[k])
                .on_input(move |t| msg(Event::Field(k, t)))
                .width(width)
        };
        // The picture takes what a resized or full screen window has over (docs/adr/0937 §2).
        let mut col = kentos_ui::widget::grow::Grows::new().spacing(10.0);
        col = col.push(
            row![
                words::field(
                    "Ad",
                    kentos_ui::widget::text_field("Koridorun adı", &r.name)
                        .on_input(|t| msg(Event::Name(t))),
                    None
                ),
                words::field("Aks", on_alignment, None),
                words::field("Boykesit", on_profile, None),
                words::field("Yüzey", on_surface, None),
                words::field("Dever", on_super, None),
            ]
            .spacing(10),
        );
        col = col.push(
            row![
                words::field("Sol (m)", field("30", 0, 64.0), None),
                words::field("Sağ (m)", field("30", 1, 64.0), None),
                words::field("Aliyman (m)", field("20", 2, 70.0), None),
                words::field("Kurp (m)", field("10", 3, 70.0), None),
                words::field("Sapma (m)", field("", 4, 70.0), None),
                words::field(
                    "Km'ler (m; ile)",
                    kentos_ui::widget::text_field("", &r.stations)
                        .on_input(|t| msg(Event::Stations(t)))
                        .width(150),
                    None,
                ),
                words::check(
                    r.profile_points,
                    "Profil noktaları",
                    Some(msg(Event::ProfilePoints))
                ),
                words::check(r.critical, "Kritik km'ler", Some(msg(Event::Critical))),
            ]
            .spacing(10)
            .align_y(iced::alignment::Vertical::Bottom),
        );
        // How the sampling is densified and checked (docs/adr/0939): the vertical curves by their chord height, the
        // sections between measured against the join of their neighbours.
        col = col.push(
            row![
                words::field("Düşey kiriş (m)", field("", 5, 96.0), None),
                words::field("Plan sapması (m)", field("", 6, 104.0), None),
                words::field("Kot sapması (m)", field("", 7, 104.0), None),
                words::field("En kısa adım (m)", field("", 8, 104.0), None),
                label::caption(
                    "Aradaki kesit ölçülür; toleransı aşan aralık en kısa adıma dek ikiye bölünür."
                )
                .style(muted),
            ]
            .spacing(10)
            .align_y(iced::alignment::Vertical::Bottom),
        );
        // The picture: the corridor in plan, or its daylights along the stations (docs/adr/0951).
        let shown_view = if w.checking {
            3
        } else if w.protecting {
            2
        } else {
            usize::from(w.daylight)
        };
        let on_view = Select::new(VIEWS.map(Choice::new), Some(shown_view), |i| match i {
            3 => msg(Event::Check(true)),
            2 => msg(Event::Protected(true)),
            i => msg(Event::Daylight(i == 1)),
        });
        let mut views = row![words::field("Görünüş", container(on_view).width(140), None)]
            .spacing(10)
            .align_y(iced::alignment::Vertical::Bottom);
        if w.daylight {
            views = views.push(words::field(
                SENSITIVE,
                kentos_ui::widget::text_field("yok", &w.sensitive)
                    .on_input(|t| msg(Event::Sensitive(t)))
                    .width(120),
                None,
            ));
            views = views.push(
                label::caption("Şev ucu, arazinin her metre kot hatasıyla 1/|m − g| metre kayar; sınır projenindir.").style(muted),
            );
        }
        if w.protecting {
            let layers = self.relation_layers();
            let ids: Vec<String> = layers.iter().map(|l| l.0.clone()).collect();
            let on_layer = Select::new(
                layers.iter().map(|l| Choice::new(l.1.clone())),
                w.protected_layer
                    .as_ref()
                    .and_then(|l| ids.iter().position(|i| i == l)),
                move |i| msg(Event::ProtectedLayer(ids[i].clone())),
            )
            .placeholder("Katman");
            views = views.push(words::field(
                PROTECTED_LAYER,
                container(on_layer).width(200),
                None,
            ));
            views = views.push(label::caption("Katmandaki alan nesneleri (bina parseli, sit alanı, dere yatağı) koridorun izine karşı.").style(muted));
        }
        if w.checking {
            views = views.push(words::field(
                MARGIN,
                kentos_ui::widget::text_field("0 (yalnız katlanan)", &w.margin)
                    .on_input(|t| msg(Event::Margin(t)))
                    .width(150),
                None,
            ));
            views = views.push(
                label::caption("Kesit noktası P = C + o·N: dP/ds = (1 + κ·o)·T. İç taraftaki nokta yarıçapı aşınca pay 0'ın altına iner, koridor katlanır.")
                    .style(muted),
            );
        }
        col = col.push(views);
        let read = w
            .daylights
            .as_ref()
            .and_then(|d| d.as_ref().ok())
            .filter(|_| w.daylight);
        let zones = w
            .protected
            .as_ref()
            .and_then(|d| d.as_ref().ok())
            .filter(|_| w.protecting)
            .map(|(z, _)| z);
        let check = w
            .preflight
            .as_ref()
            .and_then(|d| d.as_ref().ok())
            .filter(|_| w.checking)
            .map(|(c, _)| c);
        col = match read {
            Some((d, _)) => col.push_grow(
                crate::picture::picture(
                    iced::widget::canvas(Daylights { read: d })
                        .width(Fill)
                        .height(Fill),
                    "Şev uçları",
                ),
                typography::scaled(190.0),
            ),
            None => col.push_grow(
                crate::picture::picture(
                    iced::widget::canvas(Plan {
                        preview: &w.preview,
                        zones,
                        check,
                    })
                    .width(Fill)
                    .height(Fill),
                    "Koridor",
                ),
                typography::scaled(190.0),
            ),
        };
        if w.protecting {
            match &w.protected {
                Some(Err(e)) => col = col.push(label::caption(e.clone()).style(danger)),
                Some(Ok((z, _))) => {
                    col = col.push(label::caption(protected_words(z)));
                    col = col.push(protected_table(z));
                }
                None => {}
            }
        }
        if w.checking {
            match &w.preflight {
                Some(Err(e)) => col = col.push(label::caption(e.clone()).style(danger)),
                Some(Ok((c, warnings))) => {
                    col = col.push(label::caption(preflight_words(c)));
                    for wn in warnings.iter().filter(|x| {
                        [
                            "corridor_tight",
                            "corridor_overlap",
                            "corridor_seam",
                            "corridor_folded",
                        ]
                        .contains(&x.code.as_str())
                    }) {
                        col = col.push(label::caption(wn.message.clone()).style(warn));
                    }
                    if !c.clear || !c.seams.is_empty() {
                        col = col.push(preflight_table(c));
                    }
                }
                None => {}
            }
        }
        if w.daylight {
            match &w.daylights {
                Some(Err(e)) => col = col.push(label::caption(e.clone()).style(danger)),
                Some(Ok((d, warnings))) => {
                    col = col.push(label::caption(daylight_words(d)));
                    for wn in warnings
                        .iter()
                        .filter(|x| x.code.starts_with("corridor_daylight"))
                    {
                        col = col.push(label::caption(wn.message.clone()).style(warn));
                    }
                    col = col.push(daylight_table(d));
                }
                None => {}
            }
        }
        match (&w.preview.why, &w.preview.report) {
            (Some(e), _) => col = col.push(label::caption(e.clone()).style(danger)),
            (None, Some(rep)) => {
                col = col.push(label::caption(format!(
                    "{} km · {} öznitelik çizgisi · {} üçgen · üst yüzey {} m² · çözülmeyen {} aralık",
                    rep.stations.len(),
                    rep.features.len(),
                    rep.triangles,
                    comma(rep.area, 0),
                    rep.unsolved.len()
                )));
                if let Some(sm) = &rep.sampling {
                    col = col.push(label::caption(sampling_words(sm)));
                }
                if let Some(said) = superelevation_words(&rep.stations) {
                    col = col.push(label::caption(said));
                }
                for wn in w
                    .preview
                    .warnings
                    .iter()
                    .filter(|x| x.code != "corridor_stale")
                {
                    col = col.push(label::caption(wn.message.clone()).style(warn));
                }
            }
            _ => {}
        }
        if stale {
            col = col.push(
                label::caption("Aks değişti: bölgeleri denetleyip aksa yeniden bağlayın.")
                    .style(warn),
            );
        }
        let tids: Vec<String> = templates.iter().map(|t| t.0.clone()).collect();
        let names: Vec<String> = templates.iter().map(|t| t.1.clone()).collect();
        let regions = &r.regions;
        let table = road_dialog::edit_table(
            vec![
                road_dialog::Col {
                    title: "Baş (m)",
                    width: None,
                    number: true,
                },
                road_dialog::Col {
                    title: "Son (m)",
                    width: None,
                    number: true,
                },
                road_dialog::Col {
                    title: "Tip kesit",
                    width: None,
                    number: false,
                },
                road_dialog::Col {
                    title: "Şev geçişi (m)",
                    width: None,
                    number: true,
                },
            ],
            regions.len(),
            move |j, k| {
                let (a, b, t, l) = &regions[j];
                match k {
                    0 => road_dialog::edit(a, true, move |v| msg(Event::Region(j, 0, v))),
                    1 => road_dialog::edit(b, true, move |v| msg(Event::Region(j, 1, v))),
                    3 => road_dialog::edit(l, true, move |v| msg(Event::Region(j, 2, v))),
                    _ => {
                        let ids = tids.clone();
                        road_dialog::pick(
                            names.clone(),
                            t.as_ref().and_then(|t| tids.iter().position(|i| i == t)),
                            move |i| msg(Event::Template(j, Some(ids[i].clone()))),
                        )
                    }
                }
            },
            w.line,
            |j| msg(Event::Line(j)),
            "Bölge yok",
        );
        col = col.push(words::field("Bölgeler", table, None)).push(
            row![
                words::secondary(ADD, Some(msg(Event::Add))),
                words::ghost(REMOVE_ROW, w.line.map(|_| msg(Event::RemoveRow)))
            ]
            .spacing(8),
        );
        col = col.push(
            label::caption("Aralıklar ve bölgeler projeden yazılır; KentOS öntanımlı sayı vermez. Bölgeler kesişmez, aralarında boşluk kalabilir. Şev geçişi: bölgenin başından o kadar metre boyunca şevler önceki bölgeninkinden bu bölgeninkine geçer.")
                .style(muted),
        );
        container(col)
            .padding(iced::Padding::default().right(14))
            .into()
    }

    fn corridor_control(&self, control: Control<'_>) -> Result<Option<Message>, String> {
        let Some(w) = &self.modules.road().corridor_window else {
            return Err(format!("{TITLE} penceresi açık değil"));
        };
        Ok(match control {
            Control::Press(SAVE) => Some(msg(Event::Save)),
            Control::Press(CANCEL) => Some(msg(Event::Cancel)),
            Control::Press(NEW) => Some(msg(Event::New)),
            Control::Press(REMOVE) => Some(msg(Event::Remove)),
            Control::Press(REBIND) => Some(msg(Event::Rebind)),
            Control::Press(ADD) => Some(msg(Event::Add)),
            Control::Press(REMOVE_ROW) => Some(msg(Event::RemoveRow)),
            Control::Press(DRAW) => Some(msg(Event::Draw)),
            Control::Press(words) => match w.rows.iter().position(|r| r.name == words) {
                Some(i) => Some(msg(Event::Choose(i))),
                None => return Err(format!("“{TITLE}” penceresinde “{words}” düğmesi yok")),
            },
            Control::Fill("Ad", text) => Some(msg(Event::Name(text.to_owned()))),
            Control::Fill("Sol (m)", text) => Some(msg(Event::Field(0, text.to_owned()))),
            Control::Fill("Sağ (m)", text) => Some(msg(Event::Field(1, text.to_owned()))),
            Control::Fill("Aliyman (m)", text) => Some(msg(Event::Field(2, text.to_owned()))),
            Control::Fill("Kurp (m)", text) => Some(msg(Event::Field(3, text.to_owned()))),
            Control::Fill("Sapma (m)", text) => Some(msg(Event::Field(4, text.to_owned()))),
            Control::Fill("Tarama (m)", text) => Some(msg(Event::Tick(text.to_owned()))),
            Control::Fill(SENSITIVE, text) => Some(msg(Event::Sensitive(text.to_owned()))),
            Control::Pick("Görünüş", words) if words == VIEWS[2] => {
                Some(msg(Event::Protected(true)))
            }
            Control::Pick("Görünüş", words) if words == VIEWS[3] => {
                Some(msg(Event::Check(true)))
            }
            Control::Fill(MARGIN, text) => Some(msg(Event::Margin(text.to_owned()))),
            Control::Pick("Görünüş", words) => Some(msg(Event::Daylight(words == VIEWS[1]))),
            Control::Pick(PROTECTED_LAYER, words) => {
                let id = self
                    .relation_layers()
                    .into_iter()
                    .find(|l| l.1 == words)
                    .map(|l| l.0)
                    .ok_or_else(|| format!("“{words}” diye bir katman yok"))?;
                Some(msg(Event::ProtectedLayer(id)))
            }
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

/// The corridor in plan: its top surface, its feature lines and the stretches not solved, fitted to the canvas.
struct Plan<'a> {
    preview: &'a Preview,
    /// The protected areas over the plan (docs/adr/0952): covered ones in red, the others in grey.
    zones: Option<&'a kentos_commands::CorridorProtected>,
    /// The preflight over the plan (docs/adr/0956): folds red, tight stretches orange, overlaps violet, seams marked.
    check: Option<&'a kentos_commands::CorridorPreflight>,
}
