//! Dosya → Proje ayarları:
//! stored in the project file, shared by everyone who opens it. The window
//! works on a draft: Kaydet assigns it (an edit, not an undo step), Vazgeç
//! leaves the drawing as it was. A new coordinate system is assigned, never
//! a transformation of the coordinates (CLAUDE.md §5).

use std::fmt;

use iced::widget::{Column, button, column, container, row, scrollable, text};
use iced::{Element, Fill, Task};
use kentos_commands::{
    AngleUnit, AreaUnit, CrsDefinition, DrawingFont, DrawingUnit, ProjectSettings,
};
use kentos_interaction::{Format, Level};
use kentos_ui::theme::typography;
use kentos_ui::widget::number::NumberInput;
use kentos_ui::widget::segmented::Segmented;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Dialog, overlay};
use kentos_ui::{label, style};

use kentos_num::text::shortest;
use kentos_project::variable_form;

use super::{Event as ProjectEvent, Window, group, message, setting};
use crate::app::{App, Message};
use crate::crs;
use crate::document::Document;
use crate::exchange::words;

#[path = "settings/pens.rs"]
pub(crate) mod pens;
#[path = "settings/units.rs"]
mod units;
#[path = "settings/working_elevation.rs"]
mod working_elevation;
use units::units;

/// The window's sections, as the web's navigation lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    General,
    Crs,
    /// Birim ve ölçek (docs/adr/0626 §4): the drawing's unit and decimals, its drawing scale and the
    /// annotations' heights on paper (docs/adr/0205 §1; scale.rs), the areas' and angles' units.
    Units,
    /// Değişkenler: the project's `@` values (docs/adr/0214 §4; variables.rs).
    Variables,
    /// Mimari: the levels and the walls' detail (docs/adr/0339 §3; arch.rs).
    Arch,
}

impl Section {
    /// Every section in the list's order.
    pub(crate) const ALL: [Section; 5] = [
        Section::General,
        Section::Units,
        Section::Crs,
        Section::Variables,
        Section::Arch,
    ];

    fn label(self) -> &'static str {
        match self {
            Section::General => "Genel",
            Section::Crs => "Koordinat sistemi",
            Section::Units => "Birim ve ölçek",
            Section::Variables => "Değişkenler",
            Section::Arch => "Mimari",
        }
    }

    /// Its icon in the list, as the web's.
    fn icon(self) -> kentos_ui::icon::Icon {
        use kentos_ui::icon::Icon;
        match self {
            Section::General => Icon::Properties,
            Section::Crs => Icon::Globe,
            Section::Units => crate::icons::from_web(Some("plotScale")),
            Section::Variables => crate::icons::from_web(Some("projectVariables")),
            Section::Arch => crate::icons::from_web(Some("archSettings")),
        }
    }

    fn lead(self) -> &'static str {
        match self {
            Section::General => "Projenin adı, seçimi ve çizimdeki yazıların yazı tipi.",
            Section::Crs => {
                "Bu projenin konum referansı. Koordinatlar bu sistemde saklanır, ölçülür ve dışa aktarılır."
            }
            Section::Units => {
                "Uzunlukların, alanların ve açıların nasıl yazılıp gösterileceği; çizim ölçeği ve yazıların kâğıttaki boyları. Değişen ölçeğe genel boydaki yazılar ve ölçüler uyar, elle değiştirilenler kalır."
            }
            Section::Arch => {
                "Katlar, mahal ad/kullanım listeleri, numara önekleri ve duvar ayrıntısı. Bu tercihler projeyle saklanır; mevcut mahal adları ve numaraları korunur."
            }
            Section::Variables => {
                "Projenin ifadelerde @ad olarak okunan değerleri: iş numarası, idare, katsayı, teslim tarihi … Projeyle saklanır, projeyi açan herkes aynısını okur."
            }
        }
    }
}

/// The drawing typefaces a project may name: KentOS's own, then the fonts folders' families (docs/adr/9313); the
/// project's own when the folders do not hold it.
fn fonts(current: DrawingFont) -> Vec<DrawingFont> {
    kentos_native_application::font_folders::choices(Some(current))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Area(AreaUnit);

impl fmt::Display for Area {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            AreaUnit::M2 => "m²",
            AreaUnit::Donum => "Dönüm",
            AreaUnit::Ha => "Hektar",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Angle(AngleUnit);

/// A drawing unit as the segmented control writes it (docs/adr/0165 §2).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Unit(DrawingUnit);

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0.mark())
    }
}

/// A length style as the segmented control writes it (docs/adr/0262 §2).
#[derive(Debug, Clone, Copy, PartialEq)]
struct Style(kentos_commands::LengthStyle);

impl fmt::Display for Style {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use kentos_commands::LengthStyle as L;
        f.write_str(match self.0 {
            L::Decimal => "Ondalık",
            L::Architectural => "Mimari",
            L::Engineering => "Mühendislik",
            L::Fractional => "Kesirli",
        })
    }
}

impl fmt::Display for Angle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            AngleUnit::Grad => "Grad",
            AngleUnit::Deg => "Derece",
        })
    }
}

#[derive(Debug)]
pub struct State {
    /// The page shown; Koordinat sistemi… opens on `Crs`.
    pub(super) section: Section,
    name: String,
    settings: ProjectSettings,
    initial_name: String,
    initial: ProjectSettings,
    query: String,
    /// The project's own definition (docs/adr/0168 §1), kept while another system is chosen: its row stays in the
    /// list until Kaydet, which keeps only the chosen.
    defined: Option<CrsDefinition>,
    /// Ölçek ve yazılar' scale denominator as typed (docs/adr/0205 §4).
    scale_typed: String,
    /// Değişkenler' rows as typed (docs/adr/0214 §4; variables.rs).
    variables: Vec<variable_form::Row>,
    /// Mimari's levels as typed and the walls' detail (docs/adr/0339 §3; arch.rs); Kaydet writes them through
    /// `cad.settings.set`.
    arch: Vec<super::arch::Row>,
    arch_detail: Option<kentos_commands::WallDetail>,
    /// Mimari: the spaces' measurement method (docs/adr/0342 §1).
    arch_method: Option<kentos_commands::SpaceMethod>,
    /// Mimari: the plan's cut height as typed, metres (docs/adr/8012); empty: 1.10.
    arch_cut: String,
    /// Mimari: how the plan's lines are weighted (docs/adr/8013); none: every object its own pen.
    arch_lines: Option<kentos_commands::LineGroups>,
    /// Mimari: the parcel's zoning as typed (docs/adr/8030).
    arch_zoning: super::arch::ZoningTexts,
    /// Kaydet's question when a local project's unit changes with a drawing
    /// in it (docs/adr/0256 §2; unit_change.rs), over this window.
    pub(super) unit_question: Option<super::unit_change::Question>,
    /// Araç katmanları' choices (UR-003): the drawing's layers, their ids and paths, in tree order.
    layers: Vec<(String, String)>,
    /// Kalem kalınlıkları as typed (docs/adr/9369; pens.rs); Kaydet writes them through `cad.settings.set`.
    pens: Vec<pens::Row>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Section(Section),
    Name(String),
    Scale(f64),
    /// The scale's denominator typed; one that holds is the draft's.
    ScaleTyped(String),
    /// A kind's height on paper, mm (docs/adr/0205 §1).
    Height(kentos_commands::AnnotationKind, f64),
    /// Varsayılanlara dön: every kind its default.
    ResetHeights,
    Font(DrawingFont),
    /// Otomatik seçim (docs/adr/0622 §5): any shown layer's objects selected, or the active layer's alone.
    AutoSelect(bool),
    Crs(u32),
    Search(String),
    LengthDecimals(u32),
    AreaDecimals(u32),
    AreaUnit(AreaUnit),
    AngleUnit(AngleUnit),
    /// A local project's drawing unit (docs/adr/0165 §2); metres are kept as none.
    DrawingUnit(DrawingUnit),
    /// How lengths are written in an inch or foot drawing (docs/adr/0262 §2); decimal is kept as none.
    LengthStyle(kentos_commands::LengthStyle),
    /// The project's own definition, chosen again.
    Defined,
    /// Değişkenler: a row changed (docs/adr/0214 §4).
    Variable(usize, super::variables::Edit),
    /// Kalem kalınlıkları' rows (docs/adr/9369).
    Pen(pens::Edit),
    /// Çalışma kotu typed (docs/adr/9407 §4): the elevation a vertex without a Z takes when the answer says so.
    WorkingElevation(f64),
    /// Değişken ekle: a new row, the keyboard to its name.
    AddVariable,
    /// Mimari: a level's row changed, Kat ekle, the walls' detail (docs/adr/0339 §3).
    Level(usize, super::arch::Edit),
    AddLevel,
    /// Nesneleri seç beside a level taken away that objects name (docs/adr/0720 §3): they are selected, the window
    /// closes as Vazgeç would, for them to be given another level.
    SelectLevelUsers,
    ArchDetail(Option<kentos_commands::WallDetail>),
    ArchMethod(Option<kentos_commands::SpaceMethod>),
    /// Mimari: the plan's cut height typed (docs/adr/8012).
    ArchCut(String),
    /// İmar durumu's field typed (docs/adr/8030).
    ArchZoning(super::arch::ZoningField, String),
    /// Mimari: Çizgi kalınlıkları chosen (docs/adr/8013).
    ArchLines(Option<kentos_commands::LineGroups>),
    /// İmar durumu's Yerel imar yönetmeliği chosen (docs/adr/8034).
    ArchLocalRules(Option<kentos_commands::LocalRules>),
    /// İmar durumu's Bölge chosen (docs/adr/8085).
    ArchZone(Option<kentos_commands::Zone>),
    /// İmar durumu's Yapı nizamı chosen (docs/adr/8141).
    ArchLayout(Option<kentos_commands::BuildingLayout>),
    /// Yangın güvenliği's sprinkler system switched (docs/adr/8035).
    ArchSprinklers(bool),
    /// Taşıyıcı sistem chosen (docs/adr/8094).
    ArchStructure(Option<kentos_commands::StructuralSystem>),
    /// Taşıyıcı sistem's Geleneksel mimari öğeler switched (docs/adr/8094).
    ArchTraditional(bool),
    /// Plan notları: a row changed or taken away, Plan notu ekle (docs/adr/8084).
    ArchPlanNote(usize, super::plan_notes::Edit),
    AddPlanNote,
    /// Araç katmanları (UR-003): the layer a tool's objects go to; none: the active layer.
    ToolLayer(kentos_commands::AnnotationTool, Option<String>),
    RoomChoices(super::arch::ChoiceEvent),
    /// The shown section's own values back to their defaults (the web's
    /// “Bu bölümü varsayılana döndür”).
    ResetSection,
    /// Uygulama ayarları over this window, which comes back when it closes.
    OpenApp,
    Save,
    /// The unit question's answer (docs/adr/0256 §2): the sizes or the
    /// numbers kept; none: Vazgeç, back to the window.
    UnitAnswer(Option<kentos_commands::UnitGeometry>),
}

fn event(e: Event) -> Message {
    message(ProjectEvent::Settings(e))
}

impl State {
    pub fn new(doc: &Document) -> Self {
        Self {
            section: Section::General,
            name: doc.name().to_owned(),
            settings: doc.settings().clone(),
            initial_name: doc.name().to_owned(),
            initial: doc.settings().clone(),
            query: String::new(),
            defined: doc
                .settings()
                .custom_crs
                .clone()
                .filter(|_| doc.settings().srid == crs::LOCAL_SRID),
            scale_typed: shortest(doc.settings().plot_scale),
            variables: variable_form::rows(&doc.settings().variables),
            arch: super::arch::rows(doc.settings().arch.as_ref()),
            arch_detail: doc.settings().arch.as_ref().and_then(|a| a.detail),
            arch_method: doc.settings().arch.as_ref().and_then(|a| a.space_method),
            arch_cut: doc
                .settings()
                .arch
                .as_ref()
                .and_then(|a| a.cut_height)
                .map(shortest)
                .unwrap_or_default(),
            arch_zoning: super::arch::ZoningTexts::of(doc.settings().arch.as_ref()),
            arch_lines: doc
                .settings()
                .arch
                .as_ref()
                .and_then(|a| a.line_groups)
                .filter(|g| *g != kentos_commands::LineGroups::Own),
            unit_question: None,
            layers: doc
                .model
                .layers()
                .leaves()
                .into_iter()
                .map(|n| (n.id.clone(), doc.model.layers().path(&n.id)))
                .collect(),
            pens: pens::rows(&doc.settings().pens),
        }
    }

    /// Whether a variable's row has something to put right: Kaydet waits.
    fn variables_blocked(&self) -> bool {
        variable_form::read(&self.variables).blocked()
    }

    /// Whether Kalem kalınlıkları has something to put right: Kaydet waits.
    fn pens_blocked(&self) -> bool {
        pens::read(&self.pens).is_err()
    }

    /// A level the rows take away that objects or a sheet's map name (docs/adr/0720 §3): why it stays; Kaydet waits.
    pub(super) fn levels_in_use(
        &self,
        doc: &kentos_domain::Document,
    ) -> Option<kentos_commands::CommandError> {
        let arch = super::arch::read(
            &self.arch,
            self.arch_detail,
            self.arch_method,
            &self.arch_cut,
            self.arch_lines,
            &self.arch_zoning,
            self.settings.arch.as_ref(),
        )
        .ok()?;
        kentos_native_application::settings_set::levels_in_use(doc, &arch)
    }

    /// Whether Mimari's levels have something to put right: Kaydet waits.
    fn arch_blocked(&self) -> bool {
        super::arch::read(
            &self.arch,
            self.arch_detail,
            self.arch_method,
            &self.arch_cut,
            self.arch_lines,
            &self.arch_zoning,
            self.settings.arch.as_ref(),
        )
        .is_err()
    }

    /// Esc: the question over this window goes first.
    pub(super) fn dismiss_inner(&mut self) -> bool {
        self.unit_question.take().is_some()
    }
}

impl App {
    pub(super) fn project_settings_event(&mut self, e: Event) -> Task<Message> {
        if let Event::Save = e {
            self.save_project_settings(None);
            return Task::none();
        }
        if let Event::UnitAnswer(answer) = e {
            if let Some(Window::Settings(s)) = &mut self.project {
                s.unit_question = None;
            }
            if answer.is_some() {
                self.save_project_settings(answer);
            }
            return Task::none();
        }
        if let Event::OpenApp = e {
            // This window waits under Uygulama ayarları, as it is (app.rs `dialog_back`).
            self.open_settings_at(crate::settings_sections::Section::Appearance);
            self.dialog_under = Some(crate::app::Dialog::Own(crate::dialogs::Shown(
                &crate::project::PROJECT,
            )));
            return Task::none();
        }
        if let Event::SelectLevelUsers = e {
            self.select_level_users();
            return Task::none();
        }
        let Some(Window::Settings(s)) = &mut self.project else {
            return Task::none();
        };
        let d = &mut s.settings;
        match e {
            Event::Section(section) => s.section = section,
            Event::Name(name) => s.name = name,
            Event::Scale(v) => {
                d.plot_scale = v;
                s.scale_typed = shortest(v);
            }
            Event::ScaleTyped(t) => {
                if let Some(n) = crate::annotation_scale::typed_plot_scale(&t) {
                    d.plot_scale = n;
                }
                s.scale_typed = t;
            }
            Event::Height(kind, mm) => {
                d.annotation = d
                    .annotation
                    .clone()
                    .unwrap_or_default()
                    .with(kind, Some(mm))
                    .sanitized();
            }
            Event::ResetHeights => d.annotation = None,
            Event::Font(f) => d.drawing_font = Some(f),
            Event::AutoSelect(on) => d.auto_select = Some(on),
            // A system of the registry takes the definition's place (docs/adr/0168 §1).
            Event::Crs(srid) => {
                d.srid = srid;
                d.custom_crs = None;
            }
            Event::Search(query) => {
                let digits: String = query.chars().filter(char::is_ascii_digit).collect();
                if let Ok(srid) = digits.parse::<u32>()
                    && digits.len() >= 4
                    && crs::system(srid).is_some()
                {
                    d.srid = srid;
                    d.custom_crs = None;
                }
                s.query = query;
            }
            Event::Defined => {
                if let Some(def) = &s.defined {
                    d.srid = crs::LOCAL_SRID;
                    d.custom_crs = Some(def.clone());
                }
            }
            Event::LengthDecimals(n) => d.length_decimals = n.min(4),
            Event::AreaDecimals(n) => d.area_decimals = n.min(4),
            Event::AreaUnit(u) => d.area_unit = u,
            Event::ToolLayer(tool, layer) => {
                d.tool_layers.retain(|t| t.tool != tool);
                if let Some(layer) = layer {
                    d.tool_layers
                        .push(kentos_commands::ToolLayer { tool, layer });
                    d.tool_layers.sort_by_key(|t| {
                        kentos_commands::AnnotationTool::ALL
                            .iter()
                            .position(|a| *a == t.tool)
                    });
                }
            }
            Event::AngleUnit(u) => d.angle_unit = u,
            Event::DrawingUnit(u) => {
                d.drawing_unit = (u != DrawingUnit::M).then_some(u);
                // A metric unit writes decimal (docs/adr/0262 §2).
                if !u.imperial() {
                    d.length_style = None;
                }
            }
            Event::LengthStyle(style) => {
                d.length_style = (style != kentos_commands::LengthStyle::Decimal).then_some(style);
            }
            // The draft takes the rows that hold (docs/adr/0214 §4).
            Event::Pen(edit) => pens::edit(&mut s.pens, edit),
            Event::WorkingElevation(z) => working_elevation::typed(d, z),
            Event::Variable(i, edit) => {
                super::variables::edit(&mut s.variables, i, edit);
                d.variables = variable_form::read(&s.variables).variables;
            }
            Event::AddVariable => {
                s.variables.push(variable_form::new_row(&s.variables));
                d.variables = variable_form::read(&s.variables).variables;
                let id = super::variables::name_id(s.variables.len() - 1);
                return Task::batch([
                    iced::widget::operation::focus(id.clone()),
                    iced::widget::operation::select_all(id),
                ]);
            }
            Event::Level(i, edit) => super::arch::edit(&mut s.arch, i, edit),
            Event::AddLevel => {
                let row = super::arch::new_row(&s.arch);
                s.arch.push(row);
            }
            Event::ArchDetail(detail) => s.arch_detail = detail,
            Event::ArchMethod(method) => s.arch_method = method,
            Event::ArchCut(text) => s.arch_cut = text,
            Event::ArchZoning(field, text) => s.arch_zoning.edit(field, text),
            Event::ArchLines(lines) => s.arch_lines = lines,
            Event::ArchLocalRules(rules) => s.arch_zoning.local = rules,
            Event::ArchZone(zone) => s.arch_zoning.zone = zone,
            Event::ArchLayout(layout) => s.arch_zoning.layout = layout,
            Event::ArchSprinklers(on) => s.arch_zoning.sprinklers = on,
            Event::ArchStructure(system) => {
                // Traditional elements stay only with cut stone masonry (docs/adr/8094).
                let kept = s.arch_zoning.structure.is_some_and(|x| x.traditional);
                s.arch_zoning.structure = system.map(|system| kentos_commands::BuildingStructure {
                    system,
                    traditional: kept
                        && system == kentos_commands::StructuralSystem::CutStoneMasonry,
                });
            }
            Event::ArchTraditional(on) => {
                if let Some(x) = &mut s.arch_zoning.structure {
                    x.traditional =
                        on && x.system == kentos_commands::StructuralSystem::CutStoneMasonry;
                }
            }
            Event::ArchPlanNote(i, edit) => {
                super::plan_notes::edit(&mut s.arch_zoning.plan_notes, i, edit)
            }
            Event::AddPlanNote => {
                let row = super::plan_notes::new_row(&s.arch_zoning.plan_notes);
                s.arch_zoning.plan_notes.push(row);
            }
            Event::RoomChoices(edit) => {
                super::arch::edit_choices(d.arch.get_or_insert_with(Default::default), edit);
            }
            Event::ResetSection if s.section == Section::Arch => {
                s.arch.clear();
                s.arch_detail = None;
                s.arch_method = None;
                s.arch_cut.clear();
                s.arch_lines = None;
                s.arch_zoning = Default::default();
                d.arch = None;
            }
            Event::ResetSection => {
                reset_section(s.section, d);
                s.variables = variable_form::rows(&d.variables);
            }
            Event::OpenApp | Event::Save | Event::UnitAnswer(_) | Event::SelectLevelUsers => {}
        }
        Task::none()
    }

    /// The draft's unit change, when a local project stays local and its unit
    /// changes (docs/adr/0256 §2): with a drawing in it, asked about first
    /// (`unit` none: the question opens, Kaydet waits); then written by
    /// `cad.units.change` as one undo step, the sizes kept on an empty
    /// drawing. Whether Kaydet goes on: a refusal is said and the window stays.
    fn change_unit(&mut self, unit: Option<kentos_commands::UnitGeometry>) -> bool {
        use kentos_commands::{CommandResult, UnitGeometry, UnitsChange};
        let (Some(Window::Settings(s)), Some(doc)) = (&mut self.project, &mut self.document) else {
            return true;
        };
        let (from, to) = (
            s.initial.drawing_unit.unwrap_or(DrawingUnit::M),
            s.settings.drawing_unit.unwrap_or(DrawingUnit::M),
        );
        if from == to || s.initial.has_system() || s.settings.has_system() {
            return true;
        }
        let model = &doc.model;
        let held = !model.is_empty() || !model.blocks().is_empty();
        let Some(geometry) = unit.or((!held).then_some(UnitGeometry::Keep)) else {
            s.unit_question = Some(super::unit_change::Question::of(model, from, to));
            return false;
        };
        let input = UnitsChange {
            from,
            to,
            geometry,
            expected_revision: None,
        };
        let result = kentos_native_application::units_change::execute(
            &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
            input,
        );
        match result {
            CommandResult::Completed { output, warnings } => {
                // The unit command changed world-space frame origins together
                // with the geometry. The settings draft must not put its old
                // copies back when the rest of the form is saved below.
                s.settings.ucs = doc.model.settings().ucs;
                s.settings.named_ucs = doc.model.settings().named_ucs.clone();
                let said = match output.geometry {
                    UnitGeometry::Keep => {
                        format!("Çizim birimi {} oldu; boylar korundu.", output.to.mark())
                    }
                    UnitGeometry::Scale => format!(
                        "Çizim birimi {} oldu; sayılar korundu, çizim ölçeklendi ({} nesne, {} blok tanımı).",
                        output.to.mark(),
                        output.objects,
                        output.blocks
                    ),
                };
                self.say(Level::Success, said);
                for w in warnings {
                    self.warn(w.message);
                }
                true
            }
            CommandResult::Failed { error }
            | CommandResult::Conflict { error }
            | CommandResult::NeedsInput { error } => {
                self.warn(error.message);
                false
            }
            CommandResult::Queued { .. } | CommandResult::Cancelled => false,
        }
    }

    /// Kaydet: the draft goes into the drawing. A local
    /// project's unit changing with a drawing in it is asked about first
    /// (`unit`: the answer, docs/adr/0256 §2) and written by `cad.units.change`.
    fn save_project_settings(&mut self, unit: Option<kentos_commands::UnitGeometry>) {
        if !self.change_unit(unit) {
            return;
        }
        let (Some(Window::Settings(s)), Some(doc)) = (&self.project, &mut self.document) else {
            return;
        };
        // A variable, a level or a pen with something to put right is not saved (its button waits too).
        if s.variables_blocked() || s.arch_blocked() || s.pens_blocked() {
            return;
        }
        // Mimari through `cad.settings.set` first (docs/adr/0339 §3): a level a wall names is kept, and nothing is
        // saved then.
        let mut arch = super::arch::read(
            &s.arch,
            s.arch_detail,
            s.arch_method,
            &s.arch_cut,
            s.arch_lines,
            &s.arch_zoning,
            s.settings.arch.as_ref(),
        )
        .unwrap_or_default();
        // The phase view is Mimari › Tadilat's, not this form's (docs/adr/0346 §2): it stays as it was.
        arch.phase_view = s.initial.arch.as_ref().and_then(|a| a.phase_view);
        // So are Denetim's exceptions (docs/adr/0732 §3).
        arch.audit_exceptions = s
            .initial
            .arch
            .as_ref()
            .map_or_else(Vec::new, |a| a.audit_exceptions.clone());
        // So are the door and window types (docs/adr/0772 §1).
        arch.opening_types = s
            .initial
            .arch
            .as_ref()
            .map_or_else(Vec::new, |a| a.opening_types.clone());
        // So is the building's program (docs/adr/0773): Bina programı writes it.
        arch.program = s
            .initial
            .arch
            .as_ref()
            .map(|a| a.program.clone())
            .unwrap_or_default();
        // So are the room modules (docs/adr/0775).
        arch.modules = s
            .initial
            .arch
            .as_ref()
            .map_or_else(Vec::new, |a| a.modules.clone());
        // So are the building materials (docs/adr/0785): Malzemeler writes them.
        arch.materials = s
            .initial
            .arch
            .as_ref()
            .map_or_else(Vec::new, |a| a.materials.clone());
        // So are the level and view the drawing opens with (docs/adr/0720 §1), but not a level taken away here.
        if !arch.levels.is_empty() {
            let kept = |id: &String| arch.levels.iter().any(|l| l.id == *id);
            arch.active_level = s
                .initial
                .arch
                .as_ref()
                .and_then(|a| a.active_level.clone())
                .filter(|a| a.as_ref().is_none_or(kept));
            arch.level_view = s.initial.arch.as_ref().and_then(|a| a.level_view);
        }
        if Some(&arch) != s.initial.arch.as_ref() && !(arch.is_empty() && s.initial.arch.is_none())
        {
            let input = kentos_commands::SettingsSet {
                arch: Some(arch.clone()),
                ..Default::default()
            };
            let result = kentos_native_application::settings_set::execute(
                &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
                input,
            );
            if let kentos_commands::CommandResult::Failed { error }
            | kentos_commands::CommandResult::Conflict { error }
            | kentos_commands::CommandResult::NeedsInput { error } = result
            {
                // A level objects name stays (docs/adr/0720 §3): they are selected, to give them another level.
                let named: Vec<kentos_domain::Slot> =
                    if error.code == kentos_commands::codes::LEVEL_IN_USE {
                        error
                            .uids
                            .iter()
                            .filter_map(|u| kentos_domain::Uuid::parse_str(u).ok())
                            .filter_map(|u| doc.model.slot_of(u))
                            .collect()
                    } else {
                        Vec::new()
                    };
                if named.is_empty() {
                    self.warn(error.message);
                } else {
                    let n = named.len();
                    self.selection.set(named);
                    self.warn(format!("{} Andığı {n} nesne seçildi.", error.message));
                }
                return;
            }
        }
        // Kalem kalınlıkları through `cad.settings.set` (docs/adr/9369): the objects and layers at a pen's old weight
        // take its new one, in one undo step.
        let (Some(Window::Settings(s)), Some(doc)) = (&self.project, &mut self.document) else {
            return;
        };
        if let Ok(pens) = pens::read(&s.pens)
            && pens != doc.model.settings().pens
        {
            let result = kentos_native_application::settings_set::execute(
                &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
                kentos_commands::SettingsSet {
                    pens: Some(pens),
                    ..Default::default()
                },
            );
            match result {
                kentos_commands::CommandResult::Completed { output, .. } => {
                    if let Some(words) = pens::followed_words(&output) {
                        self.say(Level::Success, words);
                    }
                }
                kentos_commands::CommandResult::Failed { error }
                | kentos_commands::CommandResult::Conflict { error }
                | kentos_commands::CommandResult::NeedsInput { error } => {
                    self.warn(error.message);
                    return;
                }
                // A local command is never queued nor cancelled.
                kentos_commands::CommandResult::Queued { .. }
                | kentos_commands::CommandResult::Cancelled => {}
            }
        }
        // Çalışma kotu through `cad.settings.set` too (docs/adr/9407 §4).
        let (Some(Window::Settings(s)), Some(doc)) = (&self.project, &mut self.document) else {
            return;
        };
        if let Err(why) = working_elevation::save(&mut doc.model, s.settings.working_elevation) {
            self.warn(why);
            return;
        }
        let (Some(Window::Settings(s)), Some(doc)) = (&self.project, &mut self.document) else {
            return;
        };
        let name = s.name.trim();
        let name = if name.is_empty() {
            s.initial_name.clone()
        } else {
            name.to_owned()
        };
        doc.model.set_name(&name);
        let mut settings = s.settings.clone();
        settings.arch = doc.model.settings().arch.clone();
        // The pens and the working elevation as the command left them (above).
        settings.pens = doc.model.settings().pens.clone();
        settings.working_elevation = doc.model.settings().working_elevation;
        // A drawing unit is a local project's (docs/adr/0165 §2): one given a coordinate system is in metres.
        if settings.has_system() {
            settings.drawing_unit = None;
        }
        // What the annotations' heights hung on before, for them to follow (docs/adr/0205 §3).
        let change = kentos_commands::ScaleChange {
            from_scale: s.initial.plot_scale,
            to_scale: settings.plot_scale,
            from: s.initial.annotation.clone().unwrap_or_default(),
            to: settings.annotation.clone().unwrap_or_default(),
        };
        doc.model.set_settings(settings);
        let (Some(Window::Settings(s)), Some(doc)) = (&self.project, &mut self.document) else {
            return;
        };
        // The project's system, a definition's too (docs/adr/0168 §1).
        let assigned = (s.settings.srid, s.settings.custom_crs.as_ref())
            != (s.initial.srid, s.initial.custom_crs.as_ref());
        let title = crs::project_title(doc.settings());
        self.close_project_window();
        if assigned {
            self.say(
                Level::Success,
                format!(
                    "Proje koordinat sistemi {title} olarak atandı. Koordinat değerleri değiştirilmedi."
                ),
            );
        }
        self.announce(
            Level::Success,
            "Proje ayarları kaydedildi. Proje dosyasıyla birlikte saklanacak.",
        );
        // The annotations at the old general height take the new one, in one step.
        self.follow_annotations(change);
    }

    pub(super) fn project_settings_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let Some(doc) = &self.document else {
            return text("").into();
        };
        // The unit question over this window, which waits under it (docs/adr/0256 §2).
        if let Some(q) = &s.unit_question {
            return super::unit_change::view(q, |a| event(Event::UnitAnswer(a)));
        }
        let current = s.section;
        let nav =
            Section::ALL
                .into_iter()
                .fold(Column::new().spacing(2).width(190), |nav, section| {
                    nav.push(
                        button(
                            row![
                                kentos_ui::icon::icon(section.icon()).size(16.0),
                                label::body(section.label())
                            ]
                            .spacing(8)
                            .align_y(iced::Center),
                        )
                        .on_press(event(Event::Section(section)))
                        .padding([6, 10])
                        .width(Fill)
                        .style(style::button::navigation(section == current)),
                    )
                });
        // A level the rows take away that objects name (docs/adr/0720 §3): said under the levels, Kaydet waits.
        let waiting = s.levels_in_use(&doc.model);
        let in_use = waiting.clone();
        let page: Element<'a, Message> = match current {
            Section::General => self.general(s, doc),
            Section::Crs => self.crs_section(s),
            Section::Units => {
                let (scale, heights) = super::scale::view(
                    s.settings.plot_scale,
                    s.settings.annotation.as_ref(),
                    s.settings.unit(),
                    &s.scale_typed,
                    kentos_interaction::Format::of(&s.settings),
                    |v| event(Event::Scale(v)),
                    |t| event(Event::ScaleTyped(t)),
                    |kind, mm| event(Event::Height(kind, mm)),
                    event(Event::ResetHeights),
                );
                units(s, scale, heights)
            }
            // The built-in values as they are now: the draft's name, system and scale.
            Section::Variables => super::variables::view(
                &s.variables,
                super::variables::variables_of(&s.name, &s.settings),
                |i, e| event(Event::Variable(i, e)),
                event(Event::AddVariable),
            ),
            Section::Arch => column![
                super::arch::view(
                    &s.arch,
                    s.arch_detail,
                    |i, e| event(Event::Level(i, e)),
                    event(Event::AddLevel),
                    |d| event(Event::ArchDetail(d)),
                    s.arch_method,
                    |m| event(Event::ArchMethod(m)),
                    &s.arch_cut,
                    |c| event(Event::ArchCut(c)),
                    s.arch_lines,
                    |l| event(Event::ArchLines(l)),
                ),
                super::arch::zoning_view(
                    &s.arch_zoning,
                    |f, t| event(Event::ArchZoning(f, t)),
                    |r| event(Event::ArchLocalRules(r)),
                    |z| event(Event::ArchZone(z)),
                    |l| event(Event::ArchLayout(l)),
                    crate::zoning_badge::summary(doc),
                ),
                super::plan_notes::view(
                    &s.arch_zoning.plan_notes,
                    |i, e| event(Event::ArchPlanNote(i, e)),
                    event(Event::AddPlanNote),
                ),
                super::arch::fire_view(
                    &s.arch_zoning,
                    |on| event(Event::ArchSprinklers(on)),
                    |f, t| event(Event::ArchZoning(f, t)),
                ),
                super::arch::structure_view(
                    &s.arch_zoning,
                    |x| event(Event::ArchStructure(x)),
                    |on| event(Event::ArchTraditional(on)),
                ),
                super::arch::in_use_view(in_use.as_ref(), event(Event::SelectLevelUsers)),
                super::arch::choices_view(s.settings.arch.as_ref(), |e| event(Event::RoomChoices(
                    e
                ))),
            ]
            .spacing(14)
            .into(),
        };
        let content = column![
            text(current.label())
                .font(typography::ui_strong())
                .size(typography::body()),
            label::caption(current.lead()),
            // The page scrolls; Vazgeç and Kaydet stay in view whatever the window's height.
            scrollable(page)
                .direction(style::field::body_scrollbar())
                .height(Fill),
        ]
        .spacing(10)
        .width(Fill);
        let scope = row![
            label::caption("Proje dosyasına kaydedilir:"),
            label::caption(doc.name().to_owned()),
        ]
        .spacing(6);
        // A section without values of its own (Koordinat sistemi) has nothing to reset.
        let own = current != Section::Crs;
        let reset = button(label::body("Bu bölümü varsayılana döndür"))
            .on_press_maybe(own.then_some(event(Event::ResetSection)))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::ghost);
        let reset: Element<'a, Message> = if own {
            reset.into()
        } else {
            kentos_ui::widget::tip(
                reset,
                kentos_ui::widget::Tip::new("Bu bölümde varsayılana dönecek ayar yok."),
                iced::widget::tooltip::Position::Top,
            )
        };
        overlay::blocking(
            Dialog::new("Proje ayarları")
                .push(column![row![nav, content].spacing(16), scope].spacing(12))
                .aside(reset)
                .action(words::secondary(
                    "Vazgeç",
                    Some(message(ProjectEvent::Close)),
                ))
                // A variable, a level in use or a pen with something to put right keeps it waiting.
                .action(words::primary(
                    "Kaydet",
                    (!s.variables_blocked()
                        && !s.arch_blocked()
                        && waiting.is_none()
                        && !s.pens_blocked())
                    .then(|| event(Event::Save)),
                ))
                .width(900.0)
                .max_height(760.0)
                .on_close(Some(message(ProjectEvent::Close))),
        )
    }

    fn general<'a>(&'a self, s: &'a State, doc: &'a Document) -> Element<'a, Message> {
        let name = kentos_ui::widget::text_field("Proje adı", &s.name)
            .on_input(|t| event(Event::Name(t)))
            .width(260);
        let name = name;
        let current = s.settings.drawing_font.unwrap_or(DrawingFont::Barlow);
        let list = fonts(current);
        let names: Vec<Choice> = list.iter().map(|f| Choice::new(f.label())).collect();
        let at = list.iter().position(|f| *f == current);
        let font = Select::new(names, at, move |i| {
            event(Event::Font(list.get(i).copied().unwrap_or(current)))
        })
        .searchable(true);
        let origin = doc.model.origin();
        Column::new()
            .spacing(16)
            .push(group(
                "Proje",
                Column::new()
                    .spacing(10)
                    .push(setting("Proje adı", Some("Dosya adı olarak da kullanılır."), name)),
            ))
            // Otomatik seçim (layer_types.rs, docs/adr/0622 §5).
            .push(group(
                "Seçim",
                setting(
                    "Otomatik seçim",
                    Some("Açıkken tıklama ve kutu bütün görünen katmanların nesnelerini seçer; kapalıyken yalnız etkin katmanın nesnelerini."),
                    kentos_ui::widget::Switch::new(s.settings.auto_select(), |on| event(Event::AutoSelect(on))),
                ),
            ))
            // Çalışma kotu (working_elevation.rs, docs/adr/9407 §4).
            .push(working_elevation::view(s))
            .push(group(
                "Çizim yazı tipi",
                column![
                    label::caption("Çizimdeki yazılar ve ölçü değerleri bu yazı tipiyle çizilir; projeyi açan herkes aynısını görür. Arayüzün yazı tipi Uygulama ayarlarındadır."),
                    container(font).width(260),
                ]
                .spacing(8),
            ))
            .push(group(
                "Özet",
                Column::new()
                    .spacing(8)
                    .push(setting("Nesne sayısı", None, label::body(doc.entity_count().to_string())))
                    .push(setting("Katman sayısı", None, label::body(doc.layer_count().to_string())))
                    .push(setting(
                        "Yerel çizim orijini",
                        Some("Büyük koordinatlar ekran kartında bu noktaya göre çizilir; hassasiyet kaybını önler."),
                        label::mono({
                            let f = kentos_interaction::Format::of(doc.settings());
                            format!(
                                "{} {}  {} {}",
                                f.east_label(),
                                kentos_interaction::fixed(origin.x, 0),
                                f.north_label(),
                                kentos_interaction::fixed(origin.y, 0)
                            )
                        }),
                    )),
            ))
            .into()
    }

    fn crs_section<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        column![crs::picker(
            s.settings.srid,
            s.initial.srid,
            &s.query,
            |srid| event(Event::Crs(srid)),
            |q| event(Event::Search(q)),
            crs::Defined {
                definition: s.defined.as_ref(),
                chosen: s.settings.custom_crs.is_some() && s.settings.srid == crs::LOCAL_SRID,
                was: s.initial.custom_crs.is_some() && s.initial.srid == crs::LOCAL_SRID,
                changed: (s.settings.srid, s.settings.custom_crs.as_ref())
                    != (s.initial.srid, s.initial.custom_crs.as_ref()),
                on_pick: event(Event::Defined),
            },
        ),]
        .spacing(16)
        .into()
    }
}

/// A section's own values back to the defaults the web's plan names
/// (`PROJECT_SETTINGS_DEFAULTS`, the settings schema's `project.*`); the
/// name and the coordinate system stay.
fn reset_section(section: Section, d: &mut ProjectSettings) {
    fn default(key: &str) -> Option<serde_json::Value> {
        crate::settings::schema()
            .get(key)
            .map(|def| def.default.clone())
    }
    fn read<T: serde::de::DeserializeOwned>(key: &str) -> Option<T> {
        default(key).and_then(|v| serde_json::from_value(v).ok())
    }
    match section {
        Section::General => {
            d.drawing_font = read("project.drawingFont");
            d.auto_select = None;
            d.working_elevation = None;
        }
        Section::Units => {
            d.annotation = None;
            d.drawing_unit = None;
            // The drawing scale its unit starts at (docs/adr/0626 §1).
            d.plot_scale = kentos_project::scales::default_scale(d.unit());
            d.length_decimals = default("project.lengthDecimals")
                .and_then(|v| v.as_u64())
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(3);
            d.area_decimals = default("project.areaDecimals")
                .and_then(|v| v.as_u64())
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(2);
            if let Some(unit) = read("project.areaUnit") {
                d.area_unit = unit;
            }
            if let Some(unit) = read("project.angleUnit") {
                d.angle_unit = unit;
            }
            // The tools start on their named layers (UR-003), as in a new project.
            d.tool_layers = kentos_project::new_project::cad_tool_layers();
        }
        Section::Variables => d.variables = Vec::new(),
        Section::Arch => d.arch = None,
        Section::Crs => {}
    }
}

impl App {
    /// Nesneleri seç (docs/adr/0720 §3): what names the level the rows take away is selected and the window closes as
    /// Vazgeç would; giving them another level (Öznitelikler › Kat) lets the level go.
    fn select_level_users(&mut self) {
        let Some(Window::Settings(s)) = &self.project else {
            return;
        };
        let Some(doc) = &self.document else {
            return;
        };
        let Some(error) = s.levels_in_use(&doc.model) else {
            return;
        };
        let named: Vec<kentos_domain::Slot> = error
            .uids
            .iter()
            .filter_map(|u| kentos_domain::Uuid::parse_str(u).ok())
            .filter_map(|u| doc.model.slot_of(u))
            .collect();
        let n = named.len();
        self.close_project_window();
        self.selection.set(named);
        self.say(
            kentos_interaction::Level::Info,
            format!("Katı anan {n} nesne seçildi: Öznitelikler › Kat'tan onlara başka kat verin, sonra katı kaldırın."),
        );
    }
}
