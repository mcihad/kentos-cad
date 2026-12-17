//! Plan analizi (docs/adr/9255 §15, plan/imar.md §4.9): a zoning plan's analysis in the dock, as `cad.zoning.analysis`
//! reads it, read again only when the drawing's revision or the selection changes. With decision areas selected, those
//! alone; else the whole plan. Its sections: the area table (the groups and their uses, the areas without a use, the
//! roads' share), the population and its densities, EK-2's rows (required, provided, the difference), the green a
//! person has and its public share, the walking distances, the DOP estimate. Each section says its formula and source;
//! a shortfall or an excess is in the warning colour; the dwellings beyond a walking distance and those without KAKS are
//! selected and shown by their row's button. Its first section, Planın ayarları, changes the plan's corner rule (a ready
//! one), the floor area a person is given and the district's population through `cad.zoning.design.set` (§25). The
//! panel computes nothing itself.

use crate::map;
use crate::map::MapState;
use std::cell::RefCell;
use std::collections::HashSet;

use iced::widget::{button, column, container, row};
use iced::{Center, Element, Fill, Task};
use kentos_commands::{
    CommandResult, PlanCornerPreset, PopulationBasis, WalkingMeasure, ZoningAnalysis,
    ZoningAnalysisMark, ZoningAnalyzed, ZoningDesignSet,
};
use kentos_interaction::Level;
use kentos_native_application::{
    ExecutionContext, zoning_analysis, zoning_design, zoning_marks, zoning_uses,
};
use kentos_ui::label;
use kentos_ui::widget::property_grid::{self, PropertySheet};
use kentos_ui::widget::{EditCell, Menu};

use crate::app::{App, Message, Panel};
use crate::map_survey_panel::MapSurveyPanelApp;

/// The analysis as last read: the drawing's revision, the areas it was of, and the answer.
type Read = (String, Vec<String>, CommandResult<ZoningAnalyzed>);

/// The panel's state: what it read, and the sections closed.
#[derive(Default)]
pub(crate) struct PanelState {
    pub(crate) read: RefCell<Option<Read>>,
    pub(crate) closed: HashSet<&'static str>,
    /// How the walking distances are measured (docs/adr/9255 §30): the panel's choice, not the drawing's.
    pub(crate) walking: WalkingMeasure,
}

#[derive(Clone, Debug)]
pub enum Event {
    /// A section opened or closed.
    Toggle(&'static str),
    /// These areas selected and shown.
    Select(Vec<String>),
    /// The plan's corner rule made a ready one.
    Corners(PlanCornerPreset),
    /// The floor area a person is given, as typed.
    PersonArea(String),
    /// The district's population, as typed; empty takes it away.
    District(String),
    /// A plan note at its place given a text (the next place: a new note; empty: taken away).
    Note(usize, String),
    /// The walking distances measured so.
    Walking(WalkingMeasure),
    /// The dwellings the analysis leaves outside marked in the drawing (`cad.zoning.marks.write`).
    Mark,
}

pub(crate) fn msg(e: Event) -> Message {
    Message::from(map::Event::PlanAnalysis(e))
}

/// The sections, by their keys.
const AREAS: &str = "alan";
const PEOPLE: &str = "nufus";
const STANDARDS: &str = "donati";
const GREEN: &str = "yesil";
const WALKING: &str = "yurume";
const DOP: &str = "dop";
const SETTINGS: &str = "ayar";

/// A share in per cent, two decimals: `23.52 %`.
fn percent(f: &kentos_interaction::Format, share: f64) -> String {
    format!("% {}", f.percent(share * 100.0))
}

/// A whole number with no decimals (people, a density).
fn whole(v: f64) -> String {
    kentos_domain::format::fixed(v, 0)
}

/// The module's `App` methods of this file, as an extension trait (docs/adr/9199 §3.5).
pub(crate) trait PlanAnalysisPanelApp {
    fn plan_analysis_read(&self) -> Option<CommandResult<ZoningAnalyzed>>;
    fn show_plan_analysis(&mut self);
    fn plan_analysis_event(&mut self, event: Event) -> Task<Message>;
    fn plan_analysis_view(&self) -> Element<'_, Message>;
}

impl PlanAnalysisPanelApp for App {
    /// The analysis as the drawing is now: of the decision areas selected, else of the whole plan.
    fn plan_analysis_read(&self) -> Option<CommandResult<ZoningAnalyzed>> {
        let doc = self.document.as_ref()?;
        let model = &doc.model;
        let chosen: Vec<String> = self
            .selection
            .ids()
            .iter()
            .filter(|s| {
                model
                    .get(**s)
                    .is_some_and(|e| zoning_uses::is_decision(model, e))
            })
            .filter_map(|s| model.uid(*s).map(|u| u.to_string()))
            .collect();
        let revision = model.revision().to_string();
        let mut kept = self.modules.map().plan_analysis.read.borrow_mut();
        if let Some((r, c, answer)) = kept.as_ref()
            && *r == revision
            && *c == chosen
        {
            return Some(answer.clone());
        }
        let input = ZoningAnalysis {
            uids: (!chosen.is_empty()).then(|| chosen.clone()),
            person_area: None,
            district_population: None,
            walking: Some(self.modules.map().plan_analysis.walking),
        };
        let answer = zoning_analysis::run(model, &input);
        *kept = Some((revision, chosen, answer.clone()));
        Some(answer)
    }

    /// `map.planAnalysis`: the panel in front.
    fn show_plan_analysis(&mut self) {
        if !self.open_panel(Panel::PlanAnalysis) {
            return;
        }
        if !self.right_panel_shown() {
            self.toggle_right_panel();
        }
        self.docks
            .update(kentos_ui::widget::docking::Event::Selected(
                Panel::PlanAnalysis,
            ));
    }

    fn plan_analysis_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Toggle(key) => {
                let closed = &mut self.modules.map_mut().plan_analysis.closed;
                if !closed.remove(key) {
                    closed.insert(key);
                }
            }
            Event::Select(uids) => self.select_uids(&uids),
            Event::Note(at, text) => crate::plan_notes_view::set(self, at, text),
            Event::Mark => plan_marks(self),
            Event::Walking(measure) => {
                let state = &mut self.modules.map_mut().plan_analysis;
                state.walking = measure;
                // Read again: the answer kept was measured the other way.
                *state.read.borrow_mut() = None;
            }
            Event::Corners(preset) => plan_design_set(
                self,
                ZoningDesignSet {
                    preset: Some(preset),
                    ..design_input()
                },
            ),
            Event::PersonArea(text) => match text.trim().replace(',', ".").parse::<f64>() {
                Ok(a) => plan_design_set(
                    self,
                    ZoningDesignSet {
                        person_area: Some(a),
                        ..design_input()
                    },
                ),
                Err(_) => self.say(
                    Level::Warn,
                    "Kişi başına inşaat alanı bir sayı olmalı (35 gibi, m²).",
                ),
            },
            Event::District(text) => {
                // Digits only: “150.000” and “150 000” are a hundred and fifty thousand; empty takes it away.
                let digits: String = text
                    .chars()
                    .filter(|c| !matches!(c, '.' | ' ' | '\u{a0}'))
                    .collect();
                match if digits.is_empty() {
                    Ok(0)
                } else {
                    digits.parse::<u32>()
                } {
                    Ok(n) => plan_design_set(
                        self,
                        ZoningDesignSet {
                            district_population: Some(n),
                            ..design_input()
                        },
                    ),
                    Err(_) => self.say(
                        Level::Warn,
                        "İlçe nüfusu tam sayı olmalı (150.000 gibi); boş bırakılırsa kalkar.",
                    ),
                }
            }
        }
        Task::none()
    }

    fn plan_analysis_view(&self) -> Element<'_, Message> {
        let f = self.format();
        let Some(read) = self.plan_analysis_read() else {
            return container(label::caption("Açık çizim yok."))
                .padding([8, 12])
                .into();
        };
        // The step list first, on an empty plan too: there it is the way in (§26).
        let (a, warnings) = match read {
            CommandResult::Completed { output, warnings } => (output, warnings),
            CommandResult::Failed { error } => {
                return column![
                    crate::plan_steps_view::view(self, None),
                    container(label::caption(error.message).style(kentos_ui::style::text::muted))
                        .padding([4, 12])
                        .width(Fill),
                ]
                .width(Fill)
                .into();
            }
            _ => {
                return column![
                    crate::plan_steps_view::view(self, None),
                    container(label::caption("Analiz yapılamadı.")).padding([4, 12]),
                ]
                .width(Fill)
                .into();
            }
        };
        let closed = &self.modules.map().plan_analysis.closed;
        let open = |key: &str| !closed.contains(key);
        let level = match a.level.as_str() {
            "uip" => "Uygulama imar planı",
            "nip" => "Nazım imar planı",
            other => other,
        };
        let scope = match a.scope {
            kentos_commands::AnalysisScope::Plan => format!("Bütün plan · {} karar alanı", a.areas),
            kentos_commands::AnalysisScope::Selection => format!("Seçilen {} karar alanı", a.areas),
        };
        let mut head = column![
            label::strong(scope),
            label::caption(format!("{level} · {}", f.area(a.plan_area)))
                .style(kentos_ui::style::text::muted),
        ]
        .spacing(2);
        for w in &warnings {
            head =
                head.push(label::caption(w.message.clone()).style(kentos_ui::style::text::warning));
        }
        let note = |text: &str| {
            label::caption(text.to_owned())
                .style(kentos_ui::style::text::muted)
                .width(Fill)
        };
        let pick = |words: String, uids: Vec<String>| -> Element<'_, Message> {
            button(label::caption(words))
                .style(kentos_ui::style::button::subtle)
                .padding([2, 6])
                .on_press(msg(Event::Select(uids)))
                .into()
        };
        let unit = f.area_unit_label();
        // An area with its share of the plan: “14500.00 m² · % 24.17”.
        let area_share = |area: f64, share: f64| {
            (
                f.area_bare(area),
                format!("{unit} · {}", percent(&f, share)),
            )
        };
        // The plan's assumptions first: they decide what the sections below say.
        let mut sheet = plan_settings_rows(self, PropertySheet::new(), open(SETTINGS));
        sheet = crate::plan_notes_view::rows(self, sheet, open(crate::plan_notes_view::NOTES));
        // The area table.
        sheet = sheet.section("Alan dağılımı", open(AREAS), msg(Event::Toggle(AREAS)));
        if open(AREAS) {
            sheet = sheet.note(note(
                "Pay plan alanının. Yol, plan sınırında karar alanlarının bıraktığı yer ile yol kullanımlı alanlardır; köşe kırıkları yoldadır.",
            ));
            for g in &a.groups {
                if g.uses.is_empty() {
                    continue;
                }
                let (v, u) = area_share(g.area, g.share);
                sheet = sheet.measurement(g.label.to_uppercase(), v, u);
                for use_ in &g.uses {
                    let (v, u) = area_share(use_.area, use_.share);
                    sheet = sheet.measurement(use_.label.clone(), v, u);
                }
            }
            if a.unassigned.areas > 0 {
                let (v, u) = area_share(a.unassigned.area, a.unassigned.share);
                sheet = sheet.measurement_marked(
                    format!("Kullanımsız ({} alan)", a.unassigned.areas),
                    v,
                    u,
                    true,
                );
            }
            if let Some(share) = a.road_share {
                sheet = sheet.measurement("Yol payı".into(), f.percent(share * 100.0), "%".into());
            }
        }
        // Population.
        let p = &a.population;
        sheet = sheet.section(
            "Nüfus ve yoğunluk",
            open(PEOPLE),
            msg(Event::Toggle(PEOPLE)),
        );
        if open(PEOPLE) {
            sheet = sheet
                .note(note(
                    "Nüfus = Σ ada alanı × KAKS × konut payı ÷ kişi başına inşaat alanı (plan raporlarının yolu; MPYY formül vermez). KAKS yoksa TAKS × kat (PAİY 5/6); karma kullanımın konut payı 0,30 (MPYY m.21/10).",
                ))
                .measurement("Nüfus".into(), whole(p.people), "kişi".into())
                .measurement(
                    "Kişi başına inşaat alanı".into(),
                    f.area_bare(p.person_area),
                    format!("{unit}, planın kabulü"),
                )
                .measurement("Konut inşaat alanı".into(), f.area_bare(p.floor_area), unit.into());
            if let Some(d) = p.net_density {
                sheet = sheet.measurement("Net yoğunluk".into(), whole(d), "kişi/ha".into());
            }
            if let Some(d) = p.gross_density {
                sheet = sheet.measurement("Brüt yoğunluk".into(), whole(d), "kişi/ha".into());
            }
            if !p.without_far.is_empty() {
                sheet = sheet.row(
                    "KAKS'ı olmayan",
                    pick(
                        format!("{} konut alanı nüfusa katılmadı; seç", p.without_far.len()),
                        p.without_far.clone(),
                    ),
                );
            }
        }
        // EK-2.
        let s = &a.standards;
        sheet = sheet.section(
            "Donatı (EK-2)",
            open(STANDARDS),
            msg(Event::Toggle(STANDARDS)),
        );
        if open(STANDARDS) {
            let basis = match s.basis {
                PopulationBasis::District => "ilçe nüfusu",
                PopulationBasis::Plan => "planın nüfusu; ilçe nüfusu verilmedi",
            };
            sheet = sheet.note(note(&format!(
                "Sütun {} ({basis}, {} kişi). Ayrılan / gereken; gereken = nüfus × m²/kişi, ayrılan = satırın kullanımlarının alanı.",
                s.column,
                whole(s.population)
            )));
            for r in &s.rows {
                sheet = sheet.measurement_marked(
                    format!("{} ({} m²/kişi)", r.label, f.percent(r.per_person)),
                    f.area_bare(r.provided),
                    format!("/ {} {unit}", f.area_bare(r.required)),
                    r.difference < 0.0,
                );
            }
        }
        // Green.
        let g = &a.green;
        sheet = sheet.section("Açık ve yeşil alan", open(GREEN), msg(Event::Toggle(GREEN)));
        if open(GREEN) {
            sheet = sheet
                .note(note(
                    "İlçe ölçeğinde kişi başına en az 10 m²; bunun en az %75'i kamuya ait, DOP'a tabi çocuk bahçesi, park, meydan ve semt spor alanı (EK-2 açıklama 9). Genel yeşil alan ve pasif yeşil sayılmaz.",
                ))
                .measurement("Yeşil alan".into(), f.area_bare(g.area), unit.into());
            if let Some(pp) = g.per_person {
                sheet = sheet.measurement_marked(
                    "Kişi başına".into(),
                    f.percent(pp),
                    "m²/kişi (en az 10)".into(),
                    pp < 10.0,
                );
            }
            if let (Some(share), Some(ok)) = (g.public_share, g.public_ok) {
                sheet = sheet.measurement_marked(
                    "Kamuya ait pay".into(),
                    f.percent(share * 100.0),
                    "% (en az 75)".into(),
                    !ok,
                );
            }
            if g.province_area > 0.0 {
                sheet = sheet.measurement(
                    "İl bütününün eki".into(),
                    f.area_bare(g.province_area),
                    unit.into(),
                );
            }
        }
        // Walking.
        sheet = sheet.section(
            "Yürüme mesafesi",
            open(WALKING),
            msg(Event::Toggle(WALKING)),
        );
        if open(WALKING) {
            let network = a.walking_measure == WalkingMeasure::Network;
            sheet = sheet
                .row(
                    "Ölçü",
                    property_grid::choice(
                        if network {
                            "Yol ağı üstünden"
                        } else {
                            "Kuş uçuşu"
                        },
                        None,
                        || {
                            Menu::new()
                                .item("Kuş uçuşu", msg(Event::Walking(WalkingMeasure::Straight)))
                                .item(
                                    "Yol ağı üstünden",
                                    msg(Event::Walking(WalkingMeasure::Network)),
                                )
                        },
                    ),
                )
                .note(note(if network {
                    "Konut alanının ağırlık merkezinden en yakın yola, yollar boyunca, donatı alanının cephe aldığı yoldan alana (MPYY m.12; metin “takriben” der). Pay konut alanının alanıyla; düğme dışarıda kalanları seçer."
                } else {
                    "Konut alanının ağırlık merkezinden donatı alanına kuş uçuşu (MPYY m.12; metin “takriben” der). Pay konut alanının alanıyla; düğme dışarıda kalanları seçer."
                }));
            sheet = sheet
                .row(
                    "Çizimde",
                    button(label::caption("Dışarıda kalanları işaretle"))
                        .style(kentos_ui::style::button::subtle)
                        .padding([2, 6])
                        .on_press(msg(Event::Mark)),
                )
                .note(note(
                    "Yürüme mesafesinin dışında kalan ve KAKS'ı olmayan konut alanlarını, sınırları ve eksikleriyle Plan notları katmanına kalıcı olarak yazar; yeniden işaretlenince eskiler kalkar.",
                ));
            for w in &a.walking {
                let name = format!("{} ({})", w.label, f.length(w.distance));
                sheet = match (w.served, w.facilities) {
                    (None, _) => sheet.measurement(name, "—".into(), "konut yok".into()),
                    (Some(_), 0) => sheet.row(
                        name,
                        pick("planda yok; konutları seç".to_owned(), w.unserved.clone()),
                    ),
                    (Some(share), _) if !w.unserved.is_empty() => sheet.row(
                        name,
                        pick(
                            format!(
                                "% {} · {} alan dışarıda; seç",
                                f.percent(share * 100.0),
                                w.unserved.len()
                            ),
                            w.unserved.clone(),
                        ),
                    ),
                    (Some(share), _) => {
                        sheet.measurement(name, f.percent(share * 100.0), "%".into())
                    }
                };
            }
        }
        // DOP.
        if let Some(d) = &a.dop {
            sheet = sheet.section("DOP tahmini", open(DOP), msg(Event::Toggle(DOP)));
            if open(DOP) {
                sheet = sheet
                    .note(note(
                        "Yol ve AADHY m.14/2'nin kullanımları ÷ plan alanı; en çok %45 (3194 m.18). Tahmindir: gerçek DOPO kadastro parselleriyle hesaplanır.",
                    ))
                    .measurement_marked(
                        "DOP'a giren".into(),
                        f.area_bare(d.area),
                        format!("{unit} · % {} (en çok 45)", f.percent(d.share * 100.0)),
                        d.over,
                    );
            }
        }
        column![
            crate::plan_steps_view::view(self, Some(&a)),
            container(head).padding([8, 12]).width(Fill),
            row![sheet].align_y(Center),
        ]
        .width(Fill)
        .into()
    }
}

/// The dwellings the plan's analysis leaves outside marked on the plan's notes layer (the active layer when the drawing
/// has none), measured as the panel measures, said in the status bar.
fn plan_marks(app: &mut App) {
    let walking = app.modules.map().plan_analysis.walking;
    let Some(doc) = app.document.as_mut() else {
        return;
    };
    let layer_id = kentos_native_application::zoning_roads::class_layer(&doc.model, "plan-notu")
        .unwrap_or_else(|| doc.model.layers().active().to_owned());
    let input = ZoningAnalysisMark {
        layer_id,
        height: None,
        walking: Some(walking),
        expected_revision: None,
    };
    let result = zoning_marks::execute(&mut ExecutionContext::new(&mut doc.model), input);
    if let Some(done) = app.answered(result) {
        let said = match (done.marks.len(), done.removed.is_empty()) {
            (0, true) => "Dışarıda kalan konut alanı yok; işaretlenecek bir şey yok.".to_owned(),
            (0, false) => "Dışarıda kalan konut alanı yok; eski işaretler kaldırıldı.".to_owned(),
            (n, _) => format!("{n} konut alanı eksikleriyle işaretlendi."),
        };
        app.say(Level::Success, said);
    }
}

/// `map.planRoadAreas`: the plan's sidewalks and medians drawn as closed areas on its road layer (the active layer when
/// the drawing has none), said in the status bar.
pub(crate) fn plan_road_areas(app: &mut App) {
    let Some(doc) = app.document.as_mut() else {
        return;
    };
    let layer_id = kentos_native_application::zoning_roads::class_layer(&doc.model, "yol-aksi")
        .unwrap_or_else(|| doc.model.layers().active().to_owned());
    let input = kentos_commands::ZoningRoadAreas {
        layer_id,
        expected_revision: None,
    };
    let result = kentos_native_application::zoning_road_areas::execute(
        &mut ExecutionContext::new(&mut doc.model),
        input,
    );
    if let Some(done) = app.answered(result) {
        let said = if done.sidewalks + done.medians == 0 {
            "Planın yollarında kaldırım ve refüj yok; Yol düzenle'de Kaldırım ve Refüj verin."
                .to_owned()
        } else {
            format!(
                "Yol alanları çizildi: {} kaldırım, {} refüj.",
                done.sidewalks, done.medians
            )
        };
        app.say(Level::Success, said);
    }
}

/// An input of Planın ayarları that changes nothing yet.
fn design_input() -> ZoningDesignSet {
    ZoningDesignSet {
        preset: None,
        corners: None,
        person_area: None,
        district_population: None,
        expected_revision: None,
    }
}

/// The plan's settings changed through `cad.zoning.design.set`, said in the status bar.
fn plan_design_set(app: &mut App, input: ZoningDesignSet) {
    let Some(doc) = app.document.as_mut() else {
        return;
    };
    let result = zoning_design::execute(&mut ExecutionContext::new(&mut doc.model), input);
    if let Some(done) = app.answered(result) {
        let rule = done.preset.map_or("planın kuralı", PlanCornerPreset::label);
        app.say(
            Level::Success,
            format!(
                "Planın ayarları yazıldı: köşe kuralı {rule}; {} ada yeniden kırıldı.",
                done.changed_blocks
            ),
        );
    }
}

/// Planın ayarları: the corner rule, the floor area a person is given and the district's population, each changed in
/// place.
fn plan_settings_rows<'a>(
    app: &'a App,
    sheet: PropertySheet<'a, Message>,
    open: bool,
) -> PropertySheet<'a, Message> {
    let Some(design) = app
        .document
        .as_ref()
        .and_then(|d| d.model.zoning_plan())
        .and_then(|z| z.design.as_ref())
    else {
        return sheet;
    };
    let sheet = sheet.section("Planın ayarları", open, msg(Event::Toggle(SETTINGS)));
    if !open {
        return sheet;
    }
    let shown =
        PlanCornerPreset::of(&design.corners).map_or("Planın kuralı", PlanCornerPreset::label);
    sheet
        .row(
            "Köşe kuralı",
            property_grid::choice(shown, None, || {
                PlanCornerPreset::ALL.iter().fold(Menu::new(), |menu, p| {
                    menu.item(p.label(), msg(Event::Corners(*p)))
                })
            }),
        )
        .row(
            "Kişi başına alan (m²)",
            EditCell::new(kentos_domain::format::fixed(design.person_area, 0), |v| {
                msg(Event::PersonArea(v))
            }),
        )
        .row(
            "İlçe nüfusu",
            EditCell::new(
                design
                    .district_population
                    .map(|n| whole(f64::from(n)))
                    .unwrap_or_default(),
                |v| msg(Event::District(v)),
            ),
        )
        .note(
            label::caption(
                "Köşe kuralı yolların kavşağındaki ada köşelerini kırar (gelişme alanı: 20 m'den dar yola bakan kenar 5 m, öbürü 7 m); değişince adalar yeniden kırılır. İlçe nüfusu EK-2'nin sütununu seçer; boşsa planın kendi nüfusu seçer.",
            )
            .style(kentos_ui::style::text::muted)
            .width(Fill),
        )
}
