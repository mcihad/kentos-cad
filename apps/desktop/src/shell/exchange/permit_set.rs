//! Ruhsat takımı (docs/adr/8037, M37): the drawing's particulars asked once (written into its variables, where every
//! sheet's title block and PAİY 57(10)'s table read them), then the phase's set made in one undo step and Paftaları
//! toplu yayınla opened on it, checked, one PDF/A-2 file a sheet named by the digital project regulation's EK-2: the
//! user presses Yayınla. A tadilat (docs/adr/8039 §6) gets each storey's plan three times: Mevcut durum, Tadilat
//! projesi and Yeni durum; the box is ticked when the drawing has İptal or İlave beside what stands. Its Dijital teslim
//! kapsamı section (permit_scope.rs, docs/adr/8063) says which digital obligation starts when for the project. A project
//! whose program has several buildings chooses one (docs/adr/8072 §4): its storeys only, its EK-2 building code on
//! every sheet and in every file name.
use super::{Event as Exchange, Window, message};
use crate::app::{App, Message};
use crate::command_rows::{CommandRow, command_row};
use iced::widget::{button, column, container, row};
use iced::{Center, Element, Fill, Task};
use kentos_sheet::permit::{self, Phase};
use kentos_ui::widget::{Choice, Dialog, Select};
use kentos_ui::{label, style};

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] = &[
    // Ruhsat takımı (docs/adr/8037): the particulars, the set and its publication.
    command_row!("arch.permitSet", |app, _id| app.permit_set_open()),
];

/// One particular in the window.
#[derive(Clone, Debug)]
pub struct Field {
    pub name: &'static str,
    pub label: &'static str,
    pub value: String,
    /// The regulation asks it and it has no default: an empty one is said missing on the sheets.
    pub required: bool,
}

pub struct State {
    pub phase: Phase,
    pub fields: Vec<Field>,
    pub status: String,
    /// A tadilat set (docs/adr/8039 §6).
    pub renovation: bool,
    /// The rooms the tadilat changes but that do not say so (docs/adr/8039 §6), said under the box before the set is
    /// made: on its sheets they would keep a wall that is not there.
    pub restate: Vec<String>,
    /// Dijital teslim kapsamı: its particulars and the decision (docs/adr/8063).
    pub scope: super::permit_scope::Scope,
    /// The program's buildings when it has several (docs/adr/8072 §4): each one's id and words; empty: one building.
    pub buildings: Vec<(String, String)>,
    /// The building the set is made for, by its place in `buildings`; none: the whole project.
    pub building: Option<usize>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PermitSet")
            .field("phase", &self.phase)
            .field("renovation", &self.renovation)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Phase(Phase),
    Renovation(bool),
    /// The building chosen, by its place among the program's (none: the whole project).
    Building(Option<usize>),
    Field(usize, String),
    /// Dijital teslim kapsamı (permit_scope.rs): a box's text, a choice (none to leave it empty), a row chosen, the
    /// rule's answer to a generation.
    ScopeField(usize, String),
    ScopeChoice(usize, Option<usize>),
    ScopeChoose(usize),
    ScopeGiven(u64, Result<serde_json::Value, String>),
    Make,
    Close,
}

fn event(e: Event) -> Message {
    message(Exchange::PermitSet(e))
}

/// The window's groups of particulars, by name, in the order a title block and PAİY 57(10) read them.
pub const GROUPS: [(&str, &[&str]); 5] = [
    (
        "Arsa",
        &[
            "il",
            "ilce",
            "mahalle",
            "pafta",
            "ada",
            "parsel",
            "tapu_kaydi",
            "mevcut_yapilar",
        ],
    ),
    (
        "Yapı",
        &[
            "proje_adi",
            "yapi_sahibi",
            "muteahhit",
            "tasiyici_sistem",
            "blok_no",
        ],
    ),
    (
        "Müellif",
        &[
            "mimar",
            "mimar_soyadi",
            "mimar_unvan",
            "sicil_no",
            "btb_no",
            "buro_adi",
            "buro_adres",
            "vergi_no",
            "tasarlayan",
            "cizen",
            "kontrol_eden",
        ],
    ),
    (
        "Dijital teslim (EK-1, EK-2, EK-6, EK-7)",
        &[
            "proje_kodu",
            "bina_kodu",
            "revizyon_no",
            "proje_no",
            "proje_aciklama",
            "posta_kutusu",
        ],
    ),
    ("Denetim", &["denetciler", "yapi_denetim"]),
];

impl App {
    pub fn permit_set_open(&mut self) -> Task<Message> {
        let Some(doc) = &self.document else {
            return Task::none();
        };
        let fold = |s: &str| kentos_sheet::expr::fold(s);
        let vars = &doc.model.settings().variables;
        let fields = permit::PARTICULARS
            .iter()
            .map(|(name, label, default)| {
                let have =
                    vars.iter()
                        .find(|v| fold(&v.name) == fold(name))
                        .map(|v| match &v.value {
                            kentos_commands::VariableValue::Text(t) => t.clone(),
                            kentos_commands::VariableValue::Number(n) => n.to_string(),
                            _ => String::new(),
                        });
                let value = have.unwrap_or_else(|| match *name {
                    "proje_adi" => doc.model.name().to_owned(),
                    // The declared structural system (docs/adr/8146): the user may write otherwise.
                    "tasiyici_sistem" => {
                        kentos_native_application::permit_set::structure_words(&doc.model)
                            .unwrap_or_default()
                    }
                    _ => default.unwrap_or_default().to_owned(),
                });
                Field {
                    name,
                    label,
                    value,
                    required: default.is_none(),
                }
            })
            .collect();
        let renovation = kentos_native_application::permit_set::renovates(&doc.model);
        let restate = kentos_native_application::permit_set::rooms_to_restate(&doc.model);
        let scope = super::permit_scope::Scope::of(&doc.model);
        // Several buildings (docs/adr/8072 §4; EK-2 §2.3): a set for each, the first chosen.
        let buildings: Vec<(String, String)> = doc
            .model
            .settings()
            .arch
            .as_ref()
            .map(|a| {
                a.program
                    .buildings
                    .iter()
                    .map(|b| {
                        let words = match &b.code {
                            Some(c) => format!("{} ({c})", b.name),
                            None => b.name.clone(),
                        };
                        (b.id.clone(), words)
                    })
                    .collect()
            })
            .filter(|b: &Vec<(String, String)>| b.len() > 1)
            .unwrap_or_default();
        let building = (!buildings.is_empty()).then_some(0);
        self.close_exchange();
        self.exchange = Some(Window::PermitSet(Box::new(State {
            phase: Phase::Permit,
            fields,
            status: String::new(),
            renovation,
            restate,
            scope,
            buildings,
            building,
        })));
        self.dialog = Some(crate::app::Dialog::Exchange);
        self.permit_scope_ask()
    }

    pub fn permit_set_event(&mut self, e: Event) -> Task<Message> {
        if matches!(e, Event::Close) {
            self.close_exchange();
            return Task::none();
        }
        if matches!(
            e,
            Event::ScopeField(..)
                | Event::ScopeChoice(..)
                | Event::ScopeChoose(_)
                | Event::ScopeGiven(..)
        ) {
            return self.permit_scope_event(e);
        }
        let Some(Window::PermitSet(s)) = &mut self.exchange else {
            return Task::none();
        };
        match e {
            Event::Phase(p) => s.phase = p,
            Event::Renovation(on) => s.renovation = on,
            Event::Building(k) => s.building = k,
            Event::Field(i, v) => {
                if let Some(f) = s.fields.get_mut(i) {
                    f.value = v;
                }
            }
            Event::Make => {
                let mut input = kentos_native_application::permit_set::PermitSet {
                    phase: s.phase,
                    values: s
                        .fields
                        .iter()
                        .map(|f| (f.name.to_owned(), f.value.clone()))
                        .chain(s.scope.values())
                        .collect(),
                    tables: Vec::new(),
                    lists: Vec::new(),
                    renovation: s.renovation,
                    building: s
                        .building
                        .and_then(|k| s.buildings.get(k))
                        .map(|(id, _)| id.clone()),
                };
                // A building's set goes to its own folder, by its code (EK-2 §2.3).
                let code_of_set = input.building.as_deref().and_then(|id| {
                    self.document
                        .as_ref()
                        .and_then(|d| d.model.program().building(id).and_then(|b| b.code.clone()))
                });
                let Some(doc) = self.document.as_mut() else {
                    return Task::none();
                };
                // The calculation tables and the sheets: one undo step (docs/adr/8037 §3).
                let group = doc.model.begin_group("Ruhsat takımı");
                // The künye first: the model control form's answers read it (EK-9, docs/adr/8047 §10).
                let mut settings = doc.model.settings().clone();
                settings.variables = kentos_native_application::permit_set::with_particulars_of(
                    &doc.model,
                    &input.values,
                );
                doc.model.set_settings(settings);
                let tables = kentos_interaction::calc_tables::ensure(
                    &mut doc.model,
                    &crate::ifc_facts::form_rows,
                );
                if let Ok(t) = &tables {
                    // The room list a sheet of its own (docs/adr/8038), the rest the calculation sheet's.
                    let plot = doc.model.settings().plot_scale.round().max(1.0) as u32;
                    input.tables = t
                        .iter()
                        .filter(|c| c.list.is_none())
                        .map(|c| (c.label.to_owned(), c.bounds))
                        .collect();
                    input.lists = t
                        .iter()
                        .filter_map(|c| {
                            c.list
                                .map(|kind| kentos_native_application::permit_set::ListSheet {
                                    title: c.label.to_owned(),
                                    kind,
                                    bounds: c.bounds,
                                    scale: c.scale.unwrap_or(plot),
                                    // The joinery list's elevations are drawn to scale (docs/adr/8038).
                                    scaled: c.scale.is_some(),
                                })
                        })
                        .collect();
                }
                let made = kentos_native_application::permit_set::execute(
                    &mut kentos_native_application::ExecutionContext::new(&mut doc.model),
                    &input,
                );
                doc.model.end_group(group);
                match made {
                    Err(why) => {
                        if let Some(Window::PermitSet(s)) = &mut self.exchange {
                            s.status = why;
                        } else {
                            // The window that asked is gone: a failure is never silent (docs/adr/9401 §5).
                            self.error(why);
                        }
                    }
                    Ok((_, made, notes)) => {
                        let missing =
                            kentos_native_application::permit_set::missing_particulars(&doc.model);
                        let phase = input.phase;
                        let numbers = match (made.first(), made.last()) {
                            (Some(a), Some(b)) => format!("{} … {}", a.number, b.number),
                            _ => String::new(),
                        };
                        // A tadilat set says so (docs/adr/8039 §6).
                        let kind = if input.renovation {
                            " (tadilat projesi)"
                        } else {
                            ""
                        };
                        let mut said = format!(
                            "{} takımı{kind}: {} pafta ({numbers}){}",
                            phase.name(),
                            made.len(),
                            if missing.is_empty() {
                                String::new()
                            } else {
                                format!(
                                    "; eksik bilgi: {}",
                                    missing
                                        .iter()
                                        .map(|(_, l)| *l)
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                )
                            }
                        );
                        // A list no paper holds (docs/adr/8038).
                        for n in &notes {
                            said.push_str("; ");
                            said.push_str(n);
                        }
                        self.say(kentos_interaction::Level::Info, said);
                        // Paftaları toplu yayınla on the set: a file a sheet, PDF/A-2, named by EK-2, checked.
                        let _ = self.sheet_publish_open();
                        if let Some(Window::SheetPublish(p)) = &mut self.exchange {
                            // A permit publication: its gate checks the sheets come from the model (docs/adr/8065).
                            p.permit = Some(super::permit_gate::Gate::default());
                            let ids: Vec<&str> = made.iter().map(|m| m.sheet.as_str()).collect();
                            for r in &mut p.rows {
                                r.selected = ids.contains(&r.id.as_str());
                            }
                            p.input.mode = kentos_commands::SheetPublishMode::Separate;
                            p.input.pdfa = true;
                            p.input.naming = permit::FILE_NAMING.into();
                            if let Some(dir) = std::path::Path::new(&p.input.path).parent() {
                                let mut set = if input.renovation {
                                    format!("{}-tadilat", phase.name())
                                } else {
                                    phase.name().to_owned()
                                };
                                if let Some(code) = &code_of_set {
                                    set = format!("{set}-{code}");
                                }
                                p.input.path = dir
                                    .join(format!("{set}-{}", kentos_plot::book::today()))
                                    .display()
                                    .to_string();
                            }
                        }
                        return self.sheet_publish_event(super::sheet_publish::Event::Plan);
                    }
                }
            }
            Event::Close
            | Event::ScopeField(..)
            | Event::ScopeChoice(..)
            | Event::ScopeChoose(_)
            | Event::ScopeGiven(..) => {}
        }
        Task::none()
    }

    pub(crate) fn permit_set_view<'a>(&'a self, s: &'a State) -> Element<'a, Message> {
        let phases = row(Phase::ALL.iter().map(|p| {
            let words = format!("{} · 1/{}", p.name(), p.scale());
            button(label::body(words))
                .padding(kentos_ui::theme::metrics::action())
                .on_press(event(Event::Phase(*p)))
                .style(if *p == s.phase {
                    style::button::primary
                } else {
                    style::button::secondary
                })
                .into()
        }))
        .spacing(6);
        let mut body = column![
            label::body(
                "Bilgiler çizimin değişkenlerine yazılır; bütün paftaların anteti ve ilk paftanın bilgi tablosu \
                 (PAİY 57/10) buradan okur. Yıldızlı alanlar zorunludur; boş kalırsa paftada ‹ad?› yazılır ve yayın \
                 bekler. Arsa alanı, emsal, kat adedi ve bağımsız bölümler çizimden okunur.",
            ),
            label::caption("Proje aşaması ve planların ölçeği"),
            phases,
        ]
        .spacing(8);
        // Several buildings (docs/adr/8072 §4): the set of one of them, or of the whole project.
        if !s.buildings.is_empty() {
            let mut names = vec!["Bütün proje".to_owned()];
            names.extend(s.buildings.iter().map(|(_, w)| w.clone()));
            let chosen = s.building.map_or(0, |k| k + 1);
            body = body.push(
                row![
                    container(label::body("Bina")).width(iced::Length::Fixed(80.0)),
                    container(
                        Select::new(names.into_iter().map(Choice::new), Some(chosen), |i| {
                            event(Event::Building(i.checked_sub(1)))
                        })
                        .searchable(false)
                    )
                    .width(iced::Length::Fixed(260.0)),
                ]
                .spacing(8)
                .align_y(Center),
            );
            body = body.push(label::caption(
                "Bir binanın takımı yalnız onun katlarını çizer (ortak kat sayıldığı binada); kat kodları binanın \
                 ±0,00'ından. Paftaların antetinde ve dosya adında bina kodu ve blok no seçilen binanınkidir (EK-2 \
                 §2.3); aşağıdaki alanlar bütün proje içindir.",
            ));
        }
        // A tadilat set (docs/adr/8039 §6; PAİY 4(1)(dddd), 58; Mimarlar Odası: mevcut, iptal and ilave each its way).
        let check = if s.renovation {
            kentos_ui::widget::tree_view::Check::Checked
        } else {
            kentos_ui::widget::tree_view::Check::Unchecked
        };
        body = body.push(
            row![
                kentos_ui::widget::tree_view::check_box(
                    check,
                    Some(event(Event::Renovation(!s.renovation)))
                ),
                column![
                    label::body("Tadilat projesi"),
                    label::caption(
                        "Her kat üç paftada: mevcut durum, tadilat projesi (mevcut düz, ilave taralı, iptal \
                         kesikli) ve yeni durum. Vaziyet planı tadilat projesi tekniğiyle çizilir."
                    ),
                ]
                .spacing(2)
                .width(Fill),
            ]
            .spacing(8)
            .align_y(Center),
        );
        // The rooms that would keep a wall that is not there, before the set is made (docs/adr/8039 §6).
        if s.renovation && !s.restate.is_empty() {
            body = body.push(
                label::caption(format!(
                    "Tadilatta değişen ama İptal yapılmamış mahaller: {}. Paftalarda orada olmayan bir duvarı oda \
                     sınırı olarak gösterirler; bu odaları İptal yapıp yenilerini Yeni durumda çizin.",
                    s.restate.join(", ")
                ))
                .style(style::text::warning),
            );
        }
        for (title, names) in GROUPS {
            body = body.push(label::body(title).font(kentos_ui::theme::typography::ui_strong()));
            let mut pair: Vec<Element<'a, Message>> = Vec::new();
            for name in names {
                let Some((i, f)) = s.fields.iter().enumerate().find(|(_, f)| f.name == *name)
                else {
                    continue;
                };
                let caption = if f.required {
                    format!("{} *", f.label)
                } else {
                    f.label.to_owned()
                };
                let field = kentos_ui::widget::text_field("", &f.value)
                    .on_input(move |v| event(Event::Field(i, v)));
                pair.push(
                    column![label::caption(caption), field]
                        .spacing(2)
                        .width(Fill)
                        .into(),
                );
                if pair.len() == 2 {
                    body = body.push(row(std::mem::take(&mut pair)).spacing(10));
                }
            }
            if !pair.is_empty() {
                pair.push(iced::widget::space().width(Fill).into());
                body = body.push(row(pair).spacing(10));
            }
            // The scope decision beside the digital delivery's codes (docs/adr/8063).
            if title.starts_with("Dijital teslim") {
                body = body.push(self.permit_scope_view(&s.scope));
            }
        }
        if !s.status.is_empty() {
            body = body.push(label::body(&s.status).style(style::text::warning));
        }
        // Wide enough for Dijital teslim kapsamı's table to say its articles whole (docs/adr/8063).
        Dialog::new("Ruhsat takımı")
            .scroll(body)
            .width(860.)
            .max_height(720.)
            .aside(
                button(label::body("Vazgeç"))
                    .on_press(event(Event::Close))
                    .padding(kentos_ui::theme::metrics::action())
                    .style(style::button::secondary),
            )
            .action(
                button(label::body("Paftaları oluştur"))
                    .on_press(event(Event::Make))
                    .padding(kentos_ui::theme::metrics::action())
                    .style(style::button::primary),
            )
            .modal(event(Event::Close))
    }
}
