//! Topoloji kuralları (docs/adr/0202 §6; the web's
//! `ui/topology/TopologyRulesDialog.ts`): the tolerance and the rules in a
//! table, each its layer, kind, other layer and value, and how many
//! exceptions it has. Kural ekle puts a rule on the active layer; Sil takes
//! the chosen one, its exceptions with it. Lengths are typed in the
//! project's unit, angles in its angle unit. The first problem is said under
//! the table and Kaydet waits for it. Kaydet writes the project's setting
//! (not an undo step, as the layer states).
//!
//! Beside the tolerance, the quality profile (docs/adr/1260 §2): its name, the storage precision and the institution's
//! acceptance threshold, three lengths kept apart. A profile is kept while it has a name.

use crate::gis;
use iced::widget::{Column, button, container, row, text};
use iced::{Center, Element, Fill, Length, Task};
use kentos_commands::{
    TOPOLOGY_TOLERANCE, TopologyProfile, TopologyRule, TopologyRuleKind, TopologySettings,
    TopologyValue,
};
use kentos_geometry_core::ops::topology_rules::Kind;
use kentos_interaction::{Format, Level};
use kentos_ui::icon::icon;
use kentos_ui::theme::typography;
use kentos_ui::widget::Dialog as Frame;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::{label, style};

use crate::app::{App, Dialog, Message};
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::words::{self, Kind as Say};
use crate::icons::from_web;
use crate::traces::Control;

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("topology.rules", |app, _id| app.open_topology_rules())];

/// The window's title, which a trace names it by.
pub const RULES_TITLE: &str = "Topoloji kuralları";
const SAVE: &str = "Kaydet";
const CANCEL: &str = "Vazgeç";
const ADD: &str = "Kural ekle";
const REMOVE: &str = "Sil";
const TOLERANCE: &str = "Tolerans";
const PROFILE: &str = "Kalite profili";
const PRECISION: &str = "Depolama hassasiyeti";
const ACCEPTANCE: &str = "Kabul eşiği";

/// The table's columns and their widths (logical pixels at the default size).
const HEADS: [(&str, f32); 5] = [
    ("Katman", 190.0),
    ("Kural", 260.0),
    ("Öbür katman", 190.0),
    ("Değer", 130.0),
    ("İstisna", 60.0),
];

/// A rule as the window edits it: its value as typed (empty: the kind's default).
#[derive(Debug, Clone, PartialEq)]
pub struct RuleRow {
    pub id: String,
    pub kind: TopologyRuleKind,
    pub layer: String,
    pub other: String,
    pub value: String,
}

/// A decimal as typed: a point or a comma.
fn decimal(t: &str) -> Option<f64> {
    let t = t.trim().replace(',', ".");
    let ok = !t.is_empty()
        && t.trim_start_matches(['+', '-'])
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.')
        && t.matches('.').count() <= 1
        && t.chars().any(|c| c.is_ascii_digit());
    ok.then(|| t.parse().ok()).flatten()
}

/// A value as the window shows it: twelve significant digits (no noise of the unit's conversion).
pub(super) fn shown(v: f64) -> String {
    let s = format!("{:.12e}", v);
    let n: f64 = s.parse().unwrap_or(v);
    kentos_project::new_project::js_number(n)
}

/// One of the angle unit, in radians.
fn angle_radians(format: &Format) -> f64 {
    format.angle_from_typed(1.0)
}

/// A rule as the window shows it.
pub fn row_of(r: &TopologyRule, format: &Format) -> RuleRow {
    let value = match (r.value, r.kind.value()) {
        (Some(v), Some(TopologyValue::Length)) => shown(format.from_metres(v)),
        (Some(v), Some(TopologyValue::Angle)) => shown(v / angle_radians(format)),
        _ => String::new(),
    };
    RuleRow {
        id: r.id.clone(),
        kind: r.kind,
        layer: r.layer.clone(),
        other: r.other.clone().unwrap_or_default(),
        value,
    }
}

/// The rule a row writes: another layer only between layers, a value only where the kind takes one.
pub fn rule_of(r: &RuleRow, format: &Format) -> TopologyRule {
    let value = match (r.kind.value(), decimal(&r.value)) {
        (Some(TopologyValue::Length), Some(v)) => Some(format.to_metres(v)),
        (Some(TopologyValue::Angle), Some(v)) => Some(v * angle_radians(format)),
        _ => None,
    };
    TopologyRule {
        id: r.id.clone(),
        kind: r.kind,
        layer: r.layer.clone(),
        other: (r.kind.between() && !r.other.is_empty()).then(|| r.other.clone()),
        value,
    }
}

/// What is wrong with the window's values, in the order a reader meets them.
pub fn rules_problem(
    tolerance: &str,
    rows: &[RuleRow],
    format: &Format,
    layer_name: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let t = decimal(tolerance).map(|t| format.to_metres(t));
    if !t.is_some_and(TopologySettings::tolerance_holds) {
        return Some("Tolerans 0,000001 m ile 1 m arasında bir sayı olmalı.".to_owned());
    }
    for (i, r) in rows.iter().enumerate() {
        let n = format!("{}. kural", i + 1);
        if layer_name(&r.layer).is_none() {
            return Some(format!("{n}: katman seçin."));
        }
        if r.kind.between() && layer_name(&r.other).is_none() {
            return Some(format!("{n}: öbür katmanı seçin."));
        }
        if r.kind.between() && r.other == r.layer {
            return Some(format!("{n}: öbür katman kuralın kendi katmanı olamaz."));
        }
        if let Some(kind) = r.kind.value()
            && !r.value.trim().is_empty()
        {
            let si = decimal(&r.value).map(|v| match kind {
                TopologyValue::Length => format.to_metres(v),
                TopologyValue::Angle => v * angle_radians(format),
            });
            if !si.is_some_and(|v| TopologySettings::value_holds(kind, v)) {
                return Some(match kind {
                    TopologyValue::Length => {
                        format!("{n}: değer sıfırdan büyük bir uzunluk olmalı.")
                    }
                    TopologyValue::Angle => {
                        format!("{n}: açı sıfırdan büyük, dik açıdan küçük olmalı.")
                    }
                });
            }
        }
    }
    None
}

/// The quality profile as typed (docs/adr/1260 §2): none without a name; what is wrong with it beside the
/// tolerance `t` (metres).
pub fn profile_of(
    name: &str,
    precision: &str,
    acceptance: &str,
    t: f64,
    format: &Format,
) -> Result<Option<TopologyProfile>, String> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(None);
    }
    let length = |s: &str| decimal(s).map(|v| format.to_metres(v));
    let (Some(precision), Some(acceptance)) = (length(precision), length(acceptance)) else {
        return Err(
            "Kalite profili: depolama hassasiyeti ve kabul eşiği birer uzunluk olmalı.".to_owned(),
        );
    };
    let p = TopologyProfile {
        name: name.to_owned(),
        edition: None,
        precision,
        acceptance,
    };
    match p.problem(t) {
        Some(why) => Err(format!("Kalite profili: {why}.")),
        None => Ok(Some(p)),
    }
}

/// The window: the tolerance and the rows as typed, the settings it opened
/// with, the chosen row and what it last said.
#[derive(Debug, Clone)]
pub struct Window {
    tolerance: String,
    /// The quality profile's name, storage precision and acceptance threshold as typed.
    profile: String,
    precision: String,
    acceptance: String,
    rows: Vec<RuleRow>,
    before: Option<TopologySettings>,
    chosen: Option<usize>,
    said: Option<(Say, String)>,
}

#[derive(Debug, Clone)]
pub enum Event {
    Tolerance(String),
    Profile(String),
    Precision(String),
    Acceptance(String),
    /// A row's layer, kind or other layer chosen (by its place in its list).
    Layer(usize, usize),
    Kind(usize, usize),
    Other(usize, usize),
    Value(usize, String),
    Choose(usize),
    Add,
    Remove,
    Save,
    Cancel,
}

fn msg(event: Event) -> Message {
    Message::Gis(gis::Event::TopologyRules(event))
}

impl App {
    /// The layers the window lists, by id with their paths.
    fn rule_layers(&self) -> Vec<(String, String)> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        let layers = doc.model.layers();
        layers
            .leaves()
            .iter()
            .map(|n| (n.id.clone(), layers.path(&n.id)))
            .collect()
    }

    /// The settings the window would write.
    fn rules_settings(&self, w: &Window) -> Option<TopologySettings> {
        let format = self.format();
        let rules: Vec<TopologyRule> = w.rows.iter().map(|r| rule_of(r, &format)).collect();
        let t = decimal(&w.tolerance)
            .map(|t| format.to_metres(t))
            .unwrap_or(TOPOLOGY_TOLERANCE);
        let exceptions = w
            .before
            .as_ref()
            .map(|b| b.exceptions.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|x| rules.iter().any(|r| r.id == x.rule))
            .collect();
        let profile = profile_of(&w.profile, &w.precision, &w.acceptance, t, &format)
            .ok()
            .flatten()
            .map(|mut p| {
                // The edition the file had stays: the window does not edit it.
                p.edition = w
                    .before
                    .as_ref()
                    .and_then(|b| b.profile.as_ref())
                    .and_then(|b| b.edition.clone());
                p
            });
        TopologySettings {
            tolerance: ((t - TOPOLOGY_TOLERANCE).abs() > 1e-12).then_some(t),
            rules,
            exceptions,
            profile,
        }
        .sanitized()
    }

    /// What is wrong with the profile as typed, beside the tolerance typed.
    fn profile_problem(&self, w: &Window) -> Option<String> {
        let format = self.format();
        let t = decimal(&w.tolerance)
            .map(|t| format.to_metres(t))
            .unwrap_or(TOPOLOGY_TOLERANCE);
        profile_of(&w.profile, &w.precision, &w.acceptance, t, &format).err()
    }

    fn rules_changed(&self, w: &Window) -> bool {
        self.rules_settings(w) != w.before
    }

    /// `topology.rules`: the window.
    pub(crate) fn open_topology_rules(&mut self) -> Task<Message> {
        let Some(doc) = &self.document else {
            self.output("Açık çizim yok.");
            return Task::none();
        };
        let format = Format::of(doc.settings());
        let before = doc.model.settings().topology.clone();
        let tolerance = shown(
            format.from_metres(
                before
                    .as_ref()
                    .map_or(TOPOLOGY_TOLERANCE, |t| t.tolerance()),
            ),
        );
        let rows: Vec<RuleRow> = before
            .as_ref()
            .map(|t| t.rules.iter().map(|r| row_of(r, &format)).collect())
            .unwrap_or_default();
        let profile = before.as_ref().and_then(|t| t.profile.as_ref());
        self.gis.topology_rules = Some(Window {
            tolerance,
            profile: profile.map(|p| p.name.clone()).unwrap_or_default(),
            precision: profile
                .map(|p| shown(format.from_metres(p.precision)))
                .unwrap_or_default(),
            acceptance: profile
                .map(|p| shown(format.from_metres(p.acceptance)))
                .unwrap_or_default(),
            chosen: (!rows.is_empty()).then_some(0),
            rows,
            before,
            said: None,
        });
        self.dialog = Some(Dialog::Gis(gis::GisDialogKind::TopologyRules));
        Task::none()
    }

    pub(crate) fn topology_rules_event(&mut self, event: Event) -> Task<Message> {
        let layers = self.rule_layers();
        let active = self
            .document
            .as_ref()
            .map(|d| d.model.layers().active().to_owned())
            .unwrap_or_default();
        let Some(w) = self.gis.topology_rules.as_mut() else {
            return Task::none();
        };
        w.said = None;
        match event {
            Event::Tolerance(t) => w.tolerance = t,
            Event::Profile(t) => w.profile = t,
            Event::Precision(t) => w.precision = t,
            Event::Acceptance(t) => w.acceptance = t,
            Event::Layer(i, k) => {
                if let (Some(r), Some((id, _))) = (w.rows.get_mut(i), layers.get(k)) {
                    r.layer = id.clone();
                }
                w.chosen = Some(i);
            }
            Event::Other(i, k) => {
                if let (Some(r), Some((id, _))) = (w.rows.get_mut(i), layers.get(k)) {
                    r.other = id.clone();
                }
                w.chosen = Some(i);
            }
            Event::Kind(i, k) => {
                if let (Some(r), Some(kind)) = (w.rows.get_mut(i), TopologyRuleKind::ALL.get(k)) {
                    r.kind = *kind;
                    if !kind.between() {
                        r.other.clear();
                    }
                    if kind.value().is_none() {
                        r.value.clear();
                    }
                }
                w.chosen = Some(i);
            }
            Event::Value(i, t) => {
                if let Some(r) = w.rows.get_mut(i) {
                    r.value = t;
                }
                w.chosen = Some(i);
            }
            Event::Choose(i) => w.chosen = Some(i),
            Event::Add => {
                let layer = if layers.iter().any(|(id, _)| *id == active) {
                    active
                } else {
                    layers.first().map(|(id, _)| id.clone()).unwrap_or_default()
                };
                let id = (1..)
                    .map(|n| format!("kural-{n}"))
                    .find(|id| !w.rows.iter().any(|r| r.id == *id))
                    .unwrap_or_default();
                w.rows.push(RuleRow {
                    id,
                    kind: TopologyRuleKind::MustNotOverlap,
                    layer,
                    other: String::new(),
                    value: String::new(),
                });
                w.chosen = Some(w.rows.len() - 1);
            }
            Event::Remove => {
                if let Some(i) = w.chosen.filter(|&i| i < w.rows.len()) {
                    w.rows.remove(i);
                    w.chosen = (!w.rows.is_empty()).then(|| i.min(w.rows.len() - 1));
                }
            }
            Event::Save => return self.save_topology_rules(),
            Event::Cancel => {
                self.gis.topology_rules = None;
                self.dialog = None;
            }
        }
        Task::none()
    }

    /// Kaydet: the project's setting; says how many rules, or why not.
    fn save_topology_rules(&mut self) -> Task<Message> {
        let Some(w) = self.gis.topology_rules.clone() else {
            return Task::none();
        };
        let format = self.format();
        let layers = self.rule_layers();
        let name = |id: &str| layers.iter().find(|(l, _)| l == id).map(|(_, p)| p.clone());
        if let Some(p) =
            rules_problem(&w.tolerance, &w.rows, &format, name).or_else(|| self.profile_problem(&w))
        {
            if let Some(w) = self.gis.topology_rules.as_mut() {
                w.said = Some((Say::Error, p));
            }
            return Task::none();
        }
        let next = self.rules_settings(&w);
        let Some(doc) = self.document.as_mut() else {
            return Task::none();
        };
        let mut settings = doc.model.settings().clone();
        settings.topology = next;
        doc.model.set_settings(settings);
        self.gis.topology_rules = None;
        self.dialog = None;
        self.announce(
            Level::Info,
            format!("Topoloji kuralları kaydedildi: {} kural.", w.rows.len()),
        );
        Task::none()
    }

    pub(crate) fn topology_rules_view(&self) -> Element<'_, Message> {
        let (Some(w), Some(_)) = (&self.gis.topology_rules, &self.document) else {
            return text("").into();
        };
        let format = self.format();
        let layers = self.rule_layers();
        let width = |j: usize| Length::Fixed(typography::scaled(HEADS[j].1));
        let head = HEADS
            .iter()
            .enumerate()
            .fold(row![].spacing(6), |r, (j, (h, _))| {
                r.push(container(label::caption(*h)).width(width(j)))
            });
        let kinds: Vec<Kind> = TopologyRuleKind::ALL
            .iter()
            .filter_map(|k| Kind::of_key(k.key()))
            .collect();
        let exceptions_of = |id: &str| {
            w.before
                .as_ref()
                .map_or(0, |b| b.exceptions.iter().filter(|x| x.rule == id).count())
        };
        let mut rows = Column::new().spacing(4);
        for (i, r) in w.rows.iter().enumerate() {
            let choices = || layers.iter().map(|(_, p)| Choice::new(p.clone()));
            let at = |id: &str| layers.iter().position(|(l, _)| l == id);
            let layer = Select::new(choices(), at(&r.layer), move |k| msg(Event::Layer(i, k)));
            let kind = Select::new(
                kinds.iter().map(|k| Choice::new(k.label())),
                TopologyRuleKind::ALL.iter().position(|k| *k == r.kind),
                move |k| msg(Event::Kind(i, k)),
            );
            let other: Element<'_, Message> = if r.kind.between() {
                Select::new(choices(), at(&r.other), move |k| msg(Event::Other(i, k))).into()
            } else {
                container(label::muted("—")).padding([4, 8]).into()
            };
            let unit = match r.kind.value() {
                Some(TopologyValue::Length) => format.length_unit_label(),
                Some(TopologyValue::Angle) => format.angle_unit_label(),
                None => "",
            };
            let default = r
                .kind
                .default_value()
                .zip(r.kind.value())
                .map(|(v, k)| match k {
                    TopologyValue::Length => shown(format.from_metres(v)),
                    TopologyValue::Angle => shown(v / angle_radians(&format)),
                })
                .unwrap_or_default();
            let field = kentos_ui::widget::text_field(&default, &r.value)
                .align_x(iced::alignment::Horizontal::Right);
            let field = if r.kind.value().is_some() {
                field.on_input(move |t| msg(Event::Value(i, t)))
            } else {
                field
            };
            let line = row![
                container(layer).width(width(0)),
                container(kind).width(width(1)),
                container(other).width(width(2)),
                container(row![field, label::caption(unit)].spacing(6).align_y(Center))
                    .width(width(3)),
                container(label::body(exceptions_of(&r.id).to_string())).width(width(4)),
            ]
            .spacing(6)
            .align_y(Center);
            rows = rows.push(
                button(line)
                    .on_press(msg(Event::Choose(i)))
                    .padding([2, 4])
                    .style(style::button::table_row(w.chosen == Some(i), false)),
            );
        }
        if w.rows.is_empty() {
            rows =
                rows.push(container(label::muted("Kural yok: Kural ekle ile ekleyin.")).padding(8));
        }
        let table = container(
            Column::new()
                .push(container(head).padding([4, 8]))
                .push(kentos_ui::widget::horizontal_divider())
                .push(
                    iced::widget::scrollable(rows).height(Length::Fixed(typography::scaled(260.0))),
                ),
        )
        .style(style::container::field_box)
        .width(Fill);
        let tool = |glyph: &str, words: &'static str, on: Option<Message>| {
            button(
                row![icon(from_web(Some(glyph))).size(14.0), label::body(words)]
                    .spacing(6)
                    .align_y(Center),
            )
            .style(style::button::secondary)
            .padding(kentos_ui::theme::metrics::action())
            .on_press_maybe(on)
        };
        let actions = row![
            tool("plus", ADD, Some(msg(Event::Add))),
            tool("erase", REMOVE, w.chosen.map(|_| msg(Event::Remove))),
        ]
        .spacing(8)
        .align_y(Center);
        let name = |id: &str| layers.iter().find(|(l, _)| l == id).map(|(_, p)| p.clone());
        let problem =
            rules_problem(&w.tolerance, &w.rows, &format, name).or_else(|| self.profile_problem(w));
        let n = w.rows.len();
        let line = match (&w.said, &problem) {
            (Some((kind, words)), _) => words::text_line(*kind, words.clone()),
            (None, Some(p)) => words::text_line(Say::Error, p.clone()),
            (None, None) if n == 0 => {
                words::text_line(Say::Ok, "Kural yok: topoloji denetlenmez.".to_owned())
            }
            (None, None) => words::text_line(
                Say::Ok,
                format!("{n} kural; denetim alt panelin Topoloji sekmesinde."),
            ),
        };
        // The tolerance and the quality profile (docs/adr/1260 §2): the lengths and the name on one line, kept apart.
        let unit = format.length_unit_label();
        let field = |caption: &'static str, value: &str, width: f32, on: fn(String) -> Event| {
            let named = width > 150.0;
            Column::new().spacing(4).push(label::caption(caption)).push(
                row![
                    container(
                        kentos_ui::widget::text_field("", value)
                            .on_input(move |t| msg(on(t)))
                            .align_x(if named {
                                iced::alignment::Horizontal::Left
                            } else {
                                iced::alignment::Horizontal::Right
                            })
                    )
                    .width(Length::Fixed(typography::scaled(width))),
                ]
                .extend((!named).then(|| label::caption(unit).into()))
                .spacing(6)
                .align_y(Center),
            )
        };
        let tolerance = Column::new()
            .spacing(4)
            .push(
                row![
                    field(TOLERANCE, &w.tolerance, 110.0, Event::Tolerance),
                    field(PROFILE, &w.profile, 240.0, Event::Profile),
                    field(PRECISION, &w.precision, 110.0, Event::Precision),
                    field(ACCEPTANCE, &w.acceptance, 110.0, Event::Acceptance),
                ]
                .spacing(20)
                .align_y(iced::alignment::Vertical::Bottom),
            )
            // What each length is compared to, with the values typed (docs/adr/9146).
            .push(label::muted(super::tolerance_words::explained(
                &w.tolerance,
                (!w.profile.trim().is_empty())
                    .then_some((w.precision.as_str(), w.acceptance.as_str())),
                unit,
            )));
        let ready = problem.is_none() && self.rules_changed(w);
        Frame::new(RULES_TITLE)
            .push(
                Column::new()
                    .spacing(10)
                    .push(tolerance)
                    .push(table)
                    .push(actions)
                    .push(words::summary(vec![line])),
            )
            .action(words::secondary(CANCEL, Some(msg(Event::Cancel))))
            .action(words::primary(SAVE, ready.then(|| msg(Event::Save))))
            .width(900.0)
            .modal(msg(Event::Cancel))
    }

    /// The window's controls by their words (a trace's `dialog` step): the
    /// tolerance, the chosen row's value, a row by its number, the buttons.
    pub(crate) fn topology_rules_control(
        &self,
        control: Control<'_>,
    ) -> Result<Option<Message>, String> {
        let Some(w) = &self.gis.topology_rules else {
            return Err(format!("{RULES_TITLE} penceresi açık değil"));
        };
        Ok(match control {
            Control::Fill(TOLERANCE, t) => Some(msg(Event::Tolerance(t.to_owned()))),
            Control::Fill(PROFILE, t) => Some(msg(Event::Profile(t.to_owned()))),
            Control::Fill(PRECISION, t) => Some(msg(Event::Precision(t.to_owned()))),
            Control::Fill(ACCEPTANCE, t) => Some(msg(Event::Acceptance(t.to_owned()))),
            Control::Fill("Değer", t) => {
                let i = w.chosen.ok_or("seçili kural yok")?;
                Some(msg(Event::Value(i, t.to_owned())))
            }
            Control::Row(n) if n >= 1 && n <= w.rows.len() => Some(msg(Event::Choose(n - 1))),
            Control::Press(SAVE) => self.rules_changed(w).then(|| msg(Event::Save)),
            Control::Press(CANCEL) => Some(msg(Event::Cancel)),
            Control::Press(ADD) => Some(msg(Event::Add)),
            Control::Press(REMOVE) => w.chosen.map(|_| msg(Event::Remove)),
            other => return Err(format!("“{RULES_TITLE}” penceresinde {other} yok")),
        })
    }
}
