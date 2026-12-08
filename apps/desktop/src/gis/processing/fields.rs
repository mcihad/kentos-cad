//! One control per parameter type, made from the definition (the web's
//! `paramFields.ts`): scope buttons with what they resolve to and the kind
//! chips; numbers with their unit; texts; switches; choices as buttons or a
//! list; the target layer, new or existing; a point shown on the drawing;
//! an attribute name, typed or picked; an expression with its fields,
//! variables, functions and a live line; a field map's rows.

use crate::gis;
use std::fmt;

use iced::widget::{Column, Row, button, column, container, row};
use iced::{Alignment, Center, Element, Fill, Length};
use kentos_interaction::Format;
use kentos_processing::expression::{FUNCTIONS, VARIABLES};
use kentos_processing::features::kind_label;
use kentos_processing::parameters::scopes_of;
use kentos_processing::text::{js_number, tr_lower};
use kentos_processing::values::{FeaturesValue, LayerValue, Scope, point};
use kentos_processing::{EnumOption, ParamDef, ParamKind, ScopeKind};
use kentos_ui::icon::{Icon, Tone, icon};
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::widget::select::{Choice, Select};
use kentos_ui::widget::{Menu, MenuButton, Segmented, Switch, Tip, tip};
use serde_json::{Value, json};

use super::Event;
use super::dialog::ToolDialog;
use crate::app::Message;

/// What a control reads besides its own parameter.
pub(super) struct Env<'a, 'b> {
    pub window: &'a ToolDialog,
    /// Where the control's events go: the tool's window, or the model
    /// designer's fixed value (processing/designer).
    pub send: fn(Event) -> Message,
    /// Sahneden seç beside a features field.
    pub pick_objects: bool,
    /// İfade oluşturucu beside an expression field.
    pub builder: bool,
    pub doc: &'a kentos_domain::Document,
    pub format: &'b Format,
    /// A layer style's colour on the screen (hex or a theme token).
    pub color: &'b dyn Fn(&str) -> iced::Color,
}

impl Env<'_, '_> {
    fn value(&self, name: &str) -> &Value {
        self.window.values.get(name).unwrap_or(&Value::Null)
    }
}

/// The scope buttons' short names.
#[derive(Clone, Copy, PartialEq)]
struct ScopeButton(ScopeKind);

impl fmt::Display for ScopeButton {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self.0 {
            ScopeKind::Selection => "Seçili",
            ScopeKind::Visible => "Görünen",
            ScopeKind::All => "Tümü",
            ScopeKind::Layer => "Katman",
        })
    }
}

/// A choice's button (an index and its label).
#[derive(Clone, Copy, PartialEq)]
struct Option_<'a>(usize, &'a str);

impl fmt::Display for Option_<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.1)
    }
}

/// The control of a parameter.
pub(super) fn control<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    match &def.kind {
        ParamKind::Features { kinds, scopes, .. } => {
            features(def, kinds.as_deref(), scopes.as_deref(), env)
        }
        ParamKind::Number {
            unit, placeholder, ..
        } => number(def, unit, placeholder.as_deref(), env),
        ParamKind::Text {
            placeholder,
            max_length,
            ..
        } => text(def, placeholder.as_deref(), *max_length, env),
        ParamKind::Boolean => {
            let name = def.name.clone();
            let on = env.value(&def.name).as_bool().unwrap_or(false);
            Switch::new(on, move |v| ev(Event::Value(name.clone(), json!(v)))).into()
        }
        ParamKind::Choice { options } => {
            let control = choice(def, options, env);
            // One of its options is a point picked on the drawing (the numbering's start vertex).
            match &def.picks {
                Some((option, _)) => {
                    let chosen = env.value(&def.name).as_str() == Some(option.as_str());
                    row![
                        container(control).width(Fill),
                        tip(
                            pick_button(None, ev(Event::PickChoice(def.name.clone())), chosen),
                            Tip::new("Sahneden seç")
                                .body("Başlangıcı çizimde gösterin: her nesnede o noktaya en yakın köşeden başlanır."),
                            iced::widget::tooltip::Position::Top,
                        ),
                    ]
                    .spacing(6)
                    .align_y(Center)
                    .into()
                }
                None => control,
            }
        }
        ParamKind::Layer { .. } => layer(def, env),
        ParamKind::Point => point_field(def, env),
        ParamKind::Field {
            of,
            allow_new,
            multiple,
        } => field(def, of, *allow_new, *multiple, env),
        ParamKind::File { .. } => file(def, env),
        ParamKind::SaveFile { suffix, .. } => save_file(def, suffix, env),
        ParamKind::Network { .. } => network(def, env),
        ParamKind::AddressSource => address_source(def, env),
        ParamKind::RasterValues {
            of,
            number,
            placeholder,
            ..
        } => raster_values(def, of, *number, placeholder.as_deref(), env),
        ParamKind::RasterPairs { of } => raster_pairs(def, of, env),
        ParamKind::FieldMap {
            target,
            source,
            key,
        } => field_map(def, target, source, key, env),
        ParamKind::Layers { .. } => layers_list(def, env),
        ParamKind::Expression {
            of, placeholder, ..
        } => expression(def, of.as_deref(), placeholder.as_deref(), env),
    }
}

/// A single-line field in the dialog's look.
fn input<'a>(
    placeholder: &str,
    value: &str,
    invalid: bool,
    ev: fn(Event) -> Message,
) -> iced::widget::TextInput<'a, Message> {
    kentos_ui::widget::text_field(placeholder, value)
        .style(style::field::validated(invalid))
        .on_submit(ev(Event::Run))
}

fn features<'a>(
    def: &'a ParamDef,
    kinds: Option<&'a [String]>,
    scopes: Option<&'a [ScopeKind]>,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let value = FeaturesValue::read(env.value(&def.name))
        .unwrap_or_else(|| FeaturesValue::scope(Scope::Selection));
    let offered = scopes_of(scopes);
    let chosen = match &value.scope {
        Scope::Selection => ScopeKind::Selection,
        Scope::Visible => ScopeKind::Visible,
        Scope::All => ScopeKind::All,
        Scope::Layer(_) => ScopeKind::Layer,
        Scope::Ids(_) => offered.first().copied().unwrap_or(ScopeKind::Selection),
    };
    let name = def.name.clone();
    let mut parts = Column::new().spacing(8).width(Fill);
    let mut scope_row = row![
        Segmented::new(
            offered.iter().copied().map(ScopeButton),
            ScopeButton(chosen),
            move |s| ev(Event::Scope(name.clone(), s.0.id().into())),
        )
        .width(Fill),
    ]
    .spacing(6)
    .align_y(Center);
    if env.pick_objects {
        scope_row = scope_row.push(tip(
            pick_button(
                Some("Sahneden seç"),
                ev(Event::PickObjects(def.name.clone())),
                false,
            ),
            Tip::new("Sahneden seç").body(
                "Nesneleri çizimde tıklayarak ya da pencereyle seçin; Enter bitirir, Esc vazgeçer.",
            ),
            iced::widget::tooltip::Position::Top,
        ));
    }
    parts = parts.push(scope_row);
    // Tümü and Görünen read alike: what each takes is said (docs/adr/9341).
    let meaning = match chosen {
        ScopeKind::All => Some("Görünen katmanların bütün nesneleri; ekranın dışında kalanlar da."),
        ScopeKind::Visible => {
            Some("Yalnız ekranda görünen alandaki nesneler; gizli katmanlarınki alınmaz.")
        }
        _ => None,
    };
    if let Some(meaning) = meaning {
        parts = parts.push(label::caption(meaning).style(style::text::muted));
    }
    if let Scope::Layer(id) = &value.scope {
        let leaves = env.doc.layers().leaves();
        let ids: Vec<String> = leaves.iter().map(|l| l.id.clone()).collect();
        let selected = ids.iter().position(|l| l == id);
        let choices = leaves
            .iter()
            .map(|l| Choice::new(l.name.clone()).color((env.color)(&l.style.color)));
        let name = def.name.clone();
        let chosen_kinds = value.kinds.clone();
        parts = parts.push(Select::new(choices, selected, move |i| {
            let mut v =
                json!({ "scope": "layer", "layerId": ids.get(i).cloned().unwrap_or_default() });
            if let Some(k) = &chosen_kinds {
                v["kinds"] = json!(k);
            }
            ev(Event::Value(name.clone(), v))
        }));
    }
    let found = env.window.inputs.get(&def.name);
    let empty = found.is_none_or(|f| f.count == 0);
    // Nothing read is a warning, unless the input may be empty (an empty layer a run adds to): then it is only said.
    let (glyph, tone) = match (empty, def.allow_empty) {
        (false, _) => (Icon::Check, Tone::Success),
        (true, false) => (Icon::Warning, Tone::Warning),
        (true, true) => (Icon::Info, Tone::Muted),
    };
    parts = parts.push(
        row![
            icon(glyph).size(14.0).tone(tone),
            label::body(found.map(|f| f.description.clone()).unwrap_or_default())
                .style(style::text::muted),
        ]
        .spacing(6)
        .align_y(Center),
    );
    // Kind chips: only when there is a choice (two or more kinds in scope), or to undo one. A narrowing is always seen:
    // its kinds with none in scope show with 0, and with nothing in scope the tool's kinds show too, so a click undoes
    // it. Hidden, Çizgi alone refused the polygon the window called eligible (the owner, 19 November 2026).
    let in_scope = found.map(|f| f.by_kind.as_slice()).unwrap_or_default();
    let mut shown: Vec<(String, usize)> = in_scope.to_vec();
    if let Some(chosen) = &value.kinds {
        let taken: &[String] = if in_scope.is_empty() {
            kinds.unwrap_or_default()
        } else {
            &[]
        };
        for k in chosen.iter().chain(taken) {
            if !shown.iter().any(|(s, _)| s == k) {
                shown.push((k.clone(), 0));
            }
        }
    }
    let present = shown.as_slice();
    if present.len() >= 2 || (value.kinds.is_some() && !present.is_empty()) {
        let on = |k: &str| {
            value
                .kinds
                .as_ref()
                .is_none_or(|ks| ks.iter().any(|x| x == k))
        };
        let mut chips = Row::new()
            .spacing(4)
            .align_y(Center)
            .push(label::caption("Türler").style(style::text::muted));
        for (kind, count) in present {
            let pressed = on(kind);
            let mut face = Row::new().spacing(5).align_y(Center);
            if pressed {
                face = face.push(icon(Icon::Check).size(12.0).tone(Tone::Accent));
            }
            face = face
                .push(label::caption(kind_label(kind)))
                .push(label::mono_caption(count.to_string()).style(style::text::muted));
            chips = chips.push(tip(
                button(face)
                    .padding([3, 9])
                    .style(style::button::toggle(pressed))
                    .on_press(ev(Event::Kind(def.name.clone(), kind.clone()))),
                Tip::new(if pressed {
                    "Bu türü dışarıda bırak"
                } else {
                    "Bu türü de al"
                }),
                iced::widget::tooltip::Position::Bottom,
            ));
        }
        parts = parts.push(chips.wrap());
    } else if let Some(kinds) = kinds {
        // A tool that takes nearly every kind says what it leaves out.
        let left: Vec<&str> = KINDS
            .iter()
            .copied()
            .filter(|k| !kinds.iter().any(|x| x == k))
            .collect();
        let note = if left.len() < kinds.len() {
            let list: Vec<String> = left.iter().map(|k| tr_lower(kind_label(k))).collect();
            let list = list.join(", ");
            let mut chars = list.chars();
            let first = chars
                .next()
                .map(|c| kentos_processing::text::tr_upper(&c.to_string()))
                .unwrap_or_default();
            format!("{first}{} alınmaz.", chars.as_str())
        } else {
            let names: Vec<String> = kinds.iter().map(|k| tr_lower(kind_label(k))).collect();
            format!("Uygun nesneler: {}", names.join(", "))
        };
        parts = parts.push(label::caption(note).style(style::text::muted));
    }
    parts.into()
}

fn number<'a>(
    def: &'a ParamDef,
    unit: &'a str,
    placeholder: Option<&'a str>,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let v = env.value(&def.name);
    let typed = env.window.numbers.get(&def.name).cloned();
    let shown = typed.unwrap_or_else(|| v.as_f64().map(js_number).unwrap_or_default());
    // An optional field left empty is no value, not a wrong one (docs/adr/0205 §2).
    let invalid = !(def.optional && v.is_null()) && v.as_f64().is_none_or(|n| !n.is_finite());
    let name = def.name.clone();
    let field = input(placeholder.unwrap_or(""), &shown, invalid, ev)
        .on_input(move |t| ev(Event::Number(name.clone(), t)))
        .font(typography::mono())
        .align_x(Alignment::End)
        .width(Length::Fixed(typography::scaled(120.0)));
    let mut line = row![field].spacing(8).align_y(Center);
    if !unit.is_empty() {
        line = line.push(label::caption(unit).style(style::text::muted));
    }
    line.into()
}

fn text<'a>(
    def: &'a ParamDef,
    placeholder: Option<&'a str>,
    max_length: Option<usize>,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    if let Some(inheritance) = def.color_picker {
        return color_field(def, inheritance, env);
    }
    let ev = env.send;
    let value = env.value(&def.name).as_str().unwrap_or("");
    let invalid = env.window.issue_of(&def.name).is_some();
    let name = def.name.clone();
    let field = input(placeholder.unwrap_or(""), value, invalid, ev)
        .on_input(move |t| ev(Event::Text(name.clone(), t)));
    // A one or two letter field is short and centred.
    if max_length.is_some_and(|m| m <= 2) {
        field
            .align_x(Alignment::Center)
            .width(Length::Fixed(typography::scaled(64.0)))
            .into()
    } else {
        field.width(Fill).into()
    }
}

/// Shared colour picker plus named drawing swatches: colour codes are optional inside the picker.
/// Values stay ordinary strings, so tool runs and saved model steps use the same API.
fn color_field<'a>(
    def: &'a ParamDef,
    inheritance: bool,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let name = def.name.clone();
    color_choice(
        env.value(&def.name).as_str().unwrap_or_default(),
        inheritance,
        env.color,
        move |value| ev(Event::Value(name.clone(), json!(value))),
    )
}

pub(super) fn color_choice<'a>(
    value: &str,
    inheritance: bool,
    color: &dyn Fn(&str) -> iced::Color,
    set: impl Fn(Option<String>) -> Message + Clone + 'a,
) -> Element<'a, Message> {
    use kentos_ui::widget::color::{ColorPicker, to_hex};
    let mut values = vec![String::new()];
    let mut choices = vec![Choice::new("Renk koşulu yok")];
    if inheritance {
        values.extend(["byLayer".into(), "byBlock".into()]);
        choices.extend([
            Choice::new("Katmana göre"),
            Choice::new("Bloğa göre").detail("Blok parçasında"),
        ]);
    }
    // A colour predicate needs literal black; the ribbon's adaptive `ink`
    // token can resolve to white on the drawing canvas.
    let swatches = || {
        crate::ribbon_panels::DRAW_COLORS
            .into_iter()
            .map(|(label, value)| (label, if value == "ink" { "#000000" } else { value }))
    };
    for (label, value) in swatches() {
        values.push(value.into());
        choices.push(Choice::new(label).color(color(value)));
    }
    if !value.is_empty() && !values.iter().any(|s| s.eq_ignore_ascii_case(value)) {
        values.push(value.into());
        choices.push(Choice::new("Özel renk").color(color(value)));
    }
    let selected = values.iter().position(|s| s.eq_ignore_ascii_case(value));
    let choose = set.clone();
    let chooser = Select::new(choices, selected, move |i| {
        let value = values.get(i).filter(|s| !s.is_empty()).cloned();
        choose(value)
    });
    let shown = if value.is_empty() || matches!(value, "byLayer" | "byBlock") {
        color("#E5484D")
    } else {
        color(value)
    };
    let anchor = container(
        row![icon(Icon::Drop).size(14.0), label::caption("Özel renk…")]
            .spacing(6)
            .align_y(Center),
    )
    .padding([7, 8])
    .style(style::container::field_box);
    let picker = ColorPicker::new(shown, move |c| set(Some(to_hex(c))))
        .palette(swatches().map(|(_, value)| color(value)))
        .anchor(anchor);
    row![container(chooser).width(Fill), picker]
        .spacing(8)
        .align_y(Center)
        .into()
}

/// The one option left of a choice acting on objects its input does not hold (docs/adr/9333): the one the others
/// get; none while the choice reaches something or the input is not read.
pub(super) fn only_choice(
    def: &ParamDef,
    options: &[EnumOption],
    window: &ToolDialog,
) -> Option<usize> {
    window
        .acting(def)
        .filter(|(n, _)| *n == 0)
        .and(def.acts_on.as_ref())
        .and_then(|a| a.otherwise.as_deref())
        .and_then(|o| options.iter().position(|x| x.value == o))
}

/// Whether a choice shows as buttons: at most three, every label whole in the control column at the text size in use
/// (plan/bakim.md BK-103). A label cut with “…” says its choice only in its tip; a list's rows say each whole.
pub(super) fn fits_as_buttons(labels: &[&str]) -> bool {
    labels.len() <= 3
        && kentos_ui::widget::segmented::natural_width(labels, false)
            <= typography::scaled(super::window::SIDE)
}

/// A choice: buttons when they fit ([`fits_as_buttons`]), else a list with each one's hint.
fn choice<'a>(
    def: &'a ParamDef,
    options: &'a [EnumOption],
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let value = env.value(&def.name).as_str().unwrap_or("");
    let only = only_choice(def, options, env.window);
    let chosen = only.or_else(|| options.iter().position(|o| o.value == value));
    let name = def.name.clone();
    let values: Vec<String> = options.iter().map(|o| o.value.clone()).collect();
    let labels: Vec<&str> = options.iter().map(|o| o.label.as_str()).collect();
    if fits_as_buttons(&labels) {
        let buttons = options
            .iter()
            .enumerate()
            .map(|(i, o)| Option_(i, o.label.as_str()));
        let hints: Vec<String> = options
            .iter()
            .map(|o| o.hint.clone().unwrap_or_default())
            .collect();
        return Segmented::new_with(
            buttons,
            Option_(
                chosen.unwrap_or(0),
                options
                    .get(chosen.unwrap_or(0))
                    .map_or("", |o| o.label.as_str()),
            ),
            move |o| ev(Event::Value(name.clone(), json!(values[o.0]))),
            move |o| only.is_none_or(|k| k == o.0),
        )
        .hints(hints)
        .width(Fill)
        .into();
    }
    let choices = options.iter().map(|o| {
        let c = Choice::new(o.label.clone());
        match &o.hint {
            Some(hint) => c.detail(hint.clone()),
            None => c,
        }
    });
    Select::new(choices, chosen, move |i| {
        ev(Event::Value(
            name.clone(),
            json!(values.get(i).cloned().unwrap_or_default()),
        ))
    })
    .searchable(false)
    .into()
}

/// The target layer: a new one (named below) or an existing, unlocked one.
fn layer<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    let layers = env.doc.layers();
    let value = LayerValue::read(env.value(&def.name));
    let suggested = match &def.default {
        Some(kentos_processing::DefaultValue::Value(v)) => v
            .get("newName")
            .and_then(Value::as_str)
            .unwrap_or("Yeni katman")
            .to_owned(),
        _ => "Yeni katman".to_owned(),
    };
    let new_name = match &value {
        Some(LayerValue::New(n)) => n.clone(),
        _ => suggested,
    };
    // To a file or a database the result is a table of that name (docs/adr/9354): no layer of the drawing is offered.
    if env.window.sink.place != super::sink::Place::Drawing {
        let name = def.name.clone();
        // A layer of the drawing chosen before: its name is the table's.
        let table = match &value {
            Some(LayerValue::Existing(id)) => layers.get(id).map_or(new_name, |l| l.name.clone()),
            _ => new_name,
        };
        return input("Tablo adı", &table, false, ev)
            .on_input(move |t| ev(Event::LayerName(name.clone(), t)))
            .width(Fill)
            .into();
    }
    let leaves = layers.leaves();
    let trimmed = kentos_processing::text::trim_white(&new_name);
    // A new name an existing layer has writes to that layer (the runner's rule): “(mevcut)”.
    let same = leaves
        .iter()
        .find(|l| tr_lower(kentos_processing::text::trim_white(&l.name)) == tr_lower(trimmed));
    let shown = match same {
        Some(l) => format!("{} (mevcut)", l.name),
        None if trimmed.is_empty() => "(yeni)".to_owned(),
        None => format!("{trimmed} (yeni)"),
    };
    // The web's plan (fieldPlan.ts `layerFieldView`): the new layer, then the
    // existing ones by their place in the tree; locked ones cannot be chosen.
    let mut choices = vec![
        Choice::header("Yeni katman"),
        Choice::new(format!("Yeni: {trimmed}"))
            .icon(crate::icons::from_web(Some("layerAdd")))
            .shown(shown),
        Choice::header("Mevcut katmanlar"),
    ];
    let mut ids = vec![String::new(); 3];
    for l in &leaves {
        let locked = layers.is_locked(&l.id);
        let mut c = Choice::new(layers.path(&l.id)).color((env.color)(&l.style.color));
        if locked {
            c = c.detail("kilitli").disabled();
        }
        choices.push(c);
        ids.push(l.id.clone());
    }
    let selected = match &value {
        Some(LayerValue::New(_)) | None => Some(1),
        Some(LayerValue::Existing(id)) => ids.iter().position(|x| !x.is_empty() && x == id),
    };
    let name = def.name.clone();
    let fresh = new_name.clone();
    let list = Select::new(choices, selected, move |i| match i {
        1 => ev(Event::Value(name.clone(), json!({ "newName": fresh }))),
        i => ev(Event::Value(
            name.clone(),
            json!({ "layerId": ids.get(i).cloned().unwrap_or_default() }),
        )),
    });
    if !matches!(value, Some(LayerValue::New(_))) {
        return list.into();
    }
    let name = def.name.clone();
    let field = input("Yeni katmanın adı", &new_name, false, ev)
        .on_input(move |t| ev(Event::LayerName(name.clone(), t)))
        .width(Fill);
    column![list, field].spacing(8).width(Fill).into()
}

fn point_field<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    let p = point(env.value(&def.name));
    let coord = match p {
        Some(p) => label::mono(env.format.point(kentos_interaction::Vec2::new(p.x, p.y))),
        None => label::body("Henüz seçilmedi").style(style::text::muted),
    };
    let pick = pick_button(
        Some(if p.is_some() {
            "Yeniden seç"
        } else {
            "Sahneden seç"
        }),
        ev(Event::Pick(def.name.clone())),
        false,
    );
    row![container(coord).width(Fill), pick]
        .spacing(10)
        .align_y(Center)
        .into()
}

/// Sahneden seç: the KentOS UI inspector's pick (its target icon), for a
/// point or objects picked on the drawing (docs/adr/0088); `on` when what it
/// picks is in use.
fn pick_button<'a>(caption: Option<&'a str>, on_press: Message, on: bool) -> Element<'a, Message> {
    let glyph = icon(Icon::Target)
        .size(14.0)
        .tone(if on { Tone::Accent } else { Tone::Inherit });
    let face: Element<'a, Message> = match caption {
        Some(text) => row![glyph, label::body(text)]
            .spacing(6)
            .align_y(Center)
            .into(),
        None => glyph.into(),
    };
    button(face)
        .padding(if caption.is_some() { [5, 10] } else { [5, 8] })
        .style(style::button::secondary)
        .on_press(on_press)
        .into()
}

/// Every object kind in the web's order (`ENTITY_KIND_LABEL`): what a
/// features field's note names as left out.
const KINDS: [&str; 19] = [
    "point",
    "line",
    "polyline",
    "polygon",
    "circle",
    "arc",
    "ellipse",
    "spline",
    "xline",
    "ray",
    "text",
    "dimension",
    "hatch",
    "insert",
    "leader",
    "table",
    "image",
    "raster",
    "pointcloud",
];

/// An attribute name: typed (a new one too, with `allow_new`) or picked
/// from those its source has (a layer's objects, or a file's columns, the
/// first of `of` shown), with a note on what writing it does; `multiple`:
/// several names, the list checks each.
fn field<'a>(
    def: &'a ParamDef,
    of: &'a [String],
    allow_new: bool,
    multiple: bool,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let value = env.value(&def.name).as_str().unwrap_or("").to_owned();
    let source =
        kentos_processing::parameters::field_source(&env.window.tool, of, &env.window.values)
            .and_then(|p| env.window.inputs.get(&p.name));
    let fields: Vec<(String, usize)> = source.map(|s| s.fields.clone()).unwrap_or_default();
    let rows = source.is_some_and(|s| s.rows);
    let names = kentos_processing::parameters::field_names(multiple, &value);
    let typed = kentos_processing::text::trim_white(&value).to_owned();
    let known = fields.iter().find(|(n, _)| *n == typed);
    let note = if multiple {
        names
            .iter()
            .find(|n| !fields.iter().any(|(f, _)| f == *n))
            .map(|n| format!("“{n}” kaynakta yok."))
            .unwrap_or_default()
    } else if typed.is_empty() {
        String::new()
    } else if let Some((_, count)) = known {
        if rows {
            format!("{count} satırda var.")
        } else if allow_new {
            format!("{count} nesnede var; değeri değişir.")
        } else {
            format!("{count} nesnede var.")
        }
    } else if allow_new {
        "Yeni alan: nesnelere eklenir.".into()
    } else {
        "Bu nesnelerde böyle bir alan yok.".into()
    };
    let name = def.name.clone();
    let menu_fields = fields.clone();
    let chosen = value.clone();
    let menu = move || {
        if menu_fields.is_empty() {
            return Menu::new().item("Bu nesnelerde öznitelik alanı yok", None);
        }
        let names = kentos_processing::parameters::field_names(multiple, &chosen);
        menu_fields.iter().fold(Menu::new(), |m, (f, count)| {
            let on = names.iter().any(|n| n == f);
            let count = if rows {
                format!("{count} satır")
            } else {
                format!("{count} nesne")
            };
            if multiple {
                // A name checked joins the names written, or leaves them.
                let mut next = names.clone();
                if on {
                    next.retain(|n| n != f);
                } else {
                    next.push(f.clone());
                }
                m.check(
                    f.clone(),
                    on,
                    ev(Event::Value(name.clone(), json!(next.join(", ")))),
                )
                .shortcut(count)
            } else {
                m.radio(f.clone(), on, ev(Event::Value(name.clone(), json!(f))))
                    .shortcut(count)
            }
        })
    };
    let open = MenuButton::new(
        container(icon(Icon::ChevronDown).size(14.0).tone(Tone::Muted))
            .padding([6, 8])
            .style(style::container::field_box),
        menu,
    );
    let invalid = env.window.issue_of(&def.name).is_some();
    let combo: Element<'a, Message> = if allow_new {
        let name = def.name.clone();
        row![
            input("Alan adı", &value, invalid, ev)
                .on_input(move |t| ev(Event::Text(name.clone(), t)))
                .width(Fill),
            open
        ]
        .spacing(2)
        .align_y(Center)
        .into()
    } else {
        row![
            container(label::body(if value.is_empty() {
                "Alan seçin".to_owned()
            } else {
                value.clone()
            }))
            .padding([5, 8])
            .width(Fill)
            .style(style::container::field_box),
            open
        ]
        .spacing(2)
        .align_y(Center)
        .into()
    };
    let mut out = column![combo].spacing(6).width(Fill);
    if !note.is_empty() {
        out = out.push(label::caption(note).style(style::text::muted));
    }
    out.into()
}

/// Where a result is written (docs/adr/0207 §7): the chosen path, or beside
/// the source with the suffix; Konum… asks for it, × goes back to beside.
fn save_file<'a>(def: &'a ParamDef, suffix: &'a str, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    let path = env.value(&def.name).as_str().unwrap_or("").to_owned();
    let chosen = !path.trim().is_empty();
    let text = if chosen {
        path.clone()
    } else if suffix.is_empty() {
        "Kaynağın yanına, kaynağın adıyla".to_owned()
    } else {
        format!("Kaynağın yanına, adının sonuna “{suffix}” eklenerek")
    };
    let shown = label::body(text);
    let shown = if chosen {
        shown
    } else {
        shown.style(style::text::muted)
    };
    let pick = button(
        row![
            icon(crate::icons::from_web(Some("save"))).size(14.0),
            label::body("Konum…")
        ]
        .spacing(6)
        .align_y(Center),
    )
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary)
    .on_press(ev(Event::ChooseSave(def.name.clone())));
    let mut line = row![container(shown).width(Fill).clip(true)]
        .spacing(10)
        .align_y(Center);
    if chosen {
        let name = def.name.clone();
        line = line.push(
            button(label::body("×"))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::ghost)
                .on_press(ev(Event::Value(name, json!("")))),
        );
    }
    let line = line.push(pick);
    // A file there, perhaps another result's (GIS-035): said before the run writes over it.
    match env.window.overwrites.get(&def.name).filter(|_| chosen) {
        Some(o) => column![line, label::caption(o.line()).style(style::text::warning)]
            .spacing(4)
            .into(),
        None => line.into(),
    }
}

/// A file (docs/adr/0200 §7): its button, its name and what it holds, or
/// that it must be chosen again (the last values keep only its name and path).
fn file<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    let v = env.value(&def.name);
    let name = v.get("name").and_then(Value::as_str);
    let table = kentos_processing::parameters::file_table(v);
    let (text, note, button_text, chosen) = match (name, &table) {
        (None, _) => (
            "Dosya seçilmedi".to_owned(),
            String::new(),
            "Dosya seç…",
            false,
        ),
        (Some(n), Some((header, rows))) => (
            n.to_owned(),
            format!(
                "{} satır, {} sütun",
                rows.len(),
                header.iter().filter(|h| !h.is_empty()).count()
            ),
            "Başka dosya…",
            true,
        ),
        (Some(n), None) => (
            n.to_owned(),
            if v.get("rows").is_some() {
                "Dosya boş.".to_owned()
            } else {
                "Yeniden seçin: dosyanın içeriği saklanmaz.".to_owned()
            },
            "Dosya seç…",
            false,
        ),
    };
    let shown = label::body(text);
    let shown = if chosen {
        shown
    } else {
        shown.style(style::text::muted)
    };
    let pick = button(
        row![
            icon(crate::icons::from_web(Some("tableFile"))).size(14.0),
            label::body(button_text)
        ]
        .spacing(6)
        .align_y(Center),
    )
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary)
    .on_press(ev(Event::ChooseFile(def.name.clone())));
    let mut out = column![
        row![container(shown).width(Fill).clip(true), pick]
            .spacing(10)
            .align_y(Center)
    ]
    .spacing(6)
    .width(Fill);
    // A workbook's sheets (docs/adr/0223 §1): the one whose rows are read.
    let sheets: Vec<String> = v["sheets"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s["name"].as_str().map(str::to_owned))
        .collect();
    if sheets.len() > 1 {
        let at = v["sheet"]
            .as_str()
            .and_then(|c| sheets.iter().position(|s| s == c));
        let param = def.name.clone();
        let names = sheets.clone();
        let select = Select::new(sheets.into_iter().map(Choice::new), at, move |i| {
            ev(Event::Sheet(param.clone(), names[i].clone()))
        });
        out = out.push(
            row![
                container(label::muted("Sayfa")).width(Length::Shrink),
                container(select).width(Fill)
            ]
            .spacing(8)
            .align_y(Center),
        );
    }
    if !note.is_empty() {
        out = out.push(label::caption(note).style(style::text::muted));
    }
    out.into()
}

/// A network and its cost (docs/adr/0209 §10): the project's networks and the chosen one's costs (Uzunluk first),
/// with Ağlar… beside them; a project without one says so and offers Ağlar….
/// Adres kaynağı (docs/adr/0229 §11): the project's address data, then the device's providers, those that cannot
/// be asked or whose results may not be written into a drawing dimmed with why; the two windows that make one below.
fn address_source<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    use kentos_processing::address::{AddressHost, project_sources, provider_sources};
    let ev = env.send;
    let o = crate::address::online::online();
    let providers = o.providers();
    let mut online = provider_sources(&providers);
    for (s, p) in online.iter_mut().zip(&providers) {
        if s.why.is_none() {
            s.why = o
                .why_not(p)
                .or_else(|| p.batch_refusal(1).map(|_| "toplu işte kullanılmaz".into()));
        }
    }
    let locals = project_sources(env.doc);
    let mut choices: Vec<Choice> = Vec::new();
    let mut ids: Vec<Option<String>> = Vec::new();
    if !locals.is_empty() {
        choices.push(Choice::header("Projenin adres verisi"));
        ids.push(None);
        for s in &locals {
            let short = s.name.split_once(": ").map_or(s.name.as_str(), |(_, n)| n);
            choices.push(Choice::new(short).icon(crate::icons::from_web(Some("addressData"))));
            ids.push(Some(s.id.clone()));
        }
    }
    choices.push(Choice::header("Çevrimiçi sağlayıcılar"));
    ids.push(None);
    for s in &online {
        let mut c =
            Choice::new(s.name.clone()).icon(crate::icons::from_web(Some("addressProviders")));
        if let Some(why) = &s.why {
            c = c.disabled().detail(why.clone());
        }
        choices.push(c);
        ids.push(Some(s.id.clone()));
    }
    let current = env.value(&def.name).as_str().unwrap_or("").to_owned();
    let at = ids
        .iter()
        .position(|i| i.as_deref() == Some(current.as_str()));
    let name = def.name.clone();
    Select::new(choices, at, move |i| {
        let id = ids
            .get(i)
            .cloned()
            .flatten()
            .unwrap_or_else(|| current.clone());
        ev(Event::Value(name.clone(), json!(id)))
    })
    .placeholder("Adres kaynağı seçin")
    .action(
        crate::icons::from_web(Some("addressData")),
        "Adres verisi…",
        ev(Event::Command("address.data")),
    )
    .action(
        crate::icons::from_web(Some("addressProviders")),
        "Adres sağlayıcıları…",
        ev(Event::Command("address.providers")),
    )
    .into()
}

fn network<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    let ev = env.send;
    let networks = &env.doc.settings().networks;
    let manage = button(
        row![
            icon(crate::icons::from_web(Some("networks"))).size(14.0),
            label::body("Ağlar…")
        ]
        .spacing(6)
        .align_y(Center),
    )
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary)
    .on_press(ev(Event::Command("network.manage")));
    if networks.is_empty() {
        return row![
            container(label::body("Projede ağ yok.").style(style::text::muted)).width(Fill),
            manage
        ]
        .spacing(10)
        .align_y(Center)
        .into();
    }
    let v = env.value(&def.name);
    let id = v.get("network").and_then(Value::as_str).unwrap_or("");
    let at = networks.iter().position(|n| n.id == id).unwrap_or(0);
    let chosen = &networks[at];
    let costs: Vec<String> = chosen.cost_names().into_iter().map(str::to_owned).collect();
    let cost = v
        .get("cost")
        .and_then(Value::as_str)
        .filter(|c| costs.iter().any(|x| x == c))
        .unwrap_or(&costs[0])
        .to_owned();
    let name = def.name.clone();
    let ids: Vec<(String, Vec<String>)> = networks
        .iter()
        .map(|n| {
            (
                n.id.clone(),
                n.cost_names().into_iter().map(str::to_owned).collect(),
            )
        })
        .collect();
    let kept = cost.clone();
    let pick = Select::new(
        networks.iter().map(|n| {
            Choice::new(n.name.clone()).detail(if n.kind == kentos_commands::NetworkKind::Road {
                "Yol ağı"
            } else {
                "Şebeke"
            })
        }),
        Some(at),
        move |i| {
            let (id, names) = ids.get(i).cloned().unwrap_or_default();
            let c = if names.contains(&kept) {
                kept.clone()
            } else {
                names.first().cloned().unwrap_or_default()
            };
            ev(Event::Value(
                name.clone(),
                json!({ "network": id, "cost": c }),
            ))
        },
    )
    .searchable(false);
    let name = def.name.clone();
    let network_id = chosen.id.clone();
    let cost_at = costs.iter().position(|c| *c == cost);
    let names = costs.clone();
    let cost_pick = Select::new(
        costs.iter().map(|c| Choice::new(c.clone())),
        cost_at,
        move |i| {
            ev(Event::Value(
                name.clone(),
                json!({ "network": network_id, "cost": names.get(i).cloned().unwrap_or_default() }),
            ))
        },
    )
    .searchable(false);
    // The network's name and the cost share what the button leaves, the name more (“Yollar”, “İçme suyu”; “Süre”).
    row![
        container(pick).width(Length::FillPortion(3)),
        container(cost_pick).width(Length::FillPortion(2)),
        manage
    ]
    .spacing(8)
    .align_y(Center)
    .into()
}

/// Fields shown as chips; the rest sit behind a “+n” menu.
const CHIP_FIELDS: usize = 6;

/// How a field is written in an expression: bare when it can be, in
/// brackets otherwise.
fn field_token(name: &str) -> String {
    const RESERVED: [&str; 12] = [
        "VE", "VEYA", "DEGIL", "AND", "OR", "NOT", "DOGRU", "YANLIS", "TRUE", "FALSE", "BOS",
        "NULL",
    ];
    let mut chars = name.chars();
    let plain = chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_');
    let folded = kentos_processing::text::fold_turkish(name);
    if plain && !RESERVED.contains(&folded.as_str()) {
        name.to_owned()
    } else {
        format!("[{name}]")
    }
}

/// An expression: one line in mono (typed like the command line), the
/// input's fields as chips, the variables and functions in menus that say
/// what each one does, and a live line on what it gives.
fn expression<'a>(
    def: &'a ParamDef,
    of: Option<&'a str>,
    placeholder: Option<&'a str>,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    let ev = env.send;
    let value = env.value(&def.name).as_str().unwrap_or("");
    let invalid = env.window.issue_of(&def.name).is_some();
    let name = def.name.clone();
    let line = input(placeholder.unwrap_or(""), value, invalid, ev)
        .on_input(move |t| ev(Event::Text(name.clone(), t)))
        .font(typography::mono())
        .width(Fill);
    // İfade oluşturucu on this field's text (expression/, DESIGN.md §7.16).
    let mut line = row![line].spacing(6).align_y(Center);
    if env.builder {
        line = line.push(tip(
            button(icon(crate::icons::from_web(Some("expression"))).size(16.0))
                .padding(kentos_ui::theme::metrics::action())
                .style(style::button::secondary)
                .on_press(Message::Gis(gis::Event::Builder(
                    crate::expression::Event::OpenProcessing(def.name.clone()),
                ))),
            Tip::new("İfade oluşturucu…"),
            iced::widget::tooltip::Position::Top,
        ));
    }
    let fields: Vec<(String, usize)> = of
        .and_then(|of| env.window.inputs.get(of))
        .map(|s| s.fields.clone())
        .unwrap_or_default();
    let insert = |text: String| ev(Event::Insert(def.name.clone(), text));
    let mut chips = Row::new().spacing(4).align_y(Center);
    if !fields.is_empty() {
        chips = chips.push(label::caption("Alanlar").style(style::text::muted));
    }
    for (f, count) in fields.iter().take(CHIP_FIELDS) {
        chips = chips.push(tip(
            button(label::caption(f.clone()))
                .padding(kentos_ui::theme::metrics::action_small())
                .style(style::button::secondary)
                .on_press(insert(field_token(f))),
            Tip::new(format!("{count} nesnede var; ifadeye ekle")),
            iced::widget::tooltip::Position::Bottom,
        ));
    }
    let rest: Vec<(String, usize)> = fields.iter().skip(CHIP_FIELDS).cloned().collect();
    if !rest.is_empty() {
        let name = def.name.clone();
        let count = rest.len();
        chips = chips.push(MenuButton::new(menu_face(format!("+{count}")), move || {
            rest.iter().fold(Menu::new(), |m, (f, n)| {
                m.item(f.clone(), ev(Event::Insert(name.clone(), field_token(f))))
                    .shortcut(n.to_string())
            })
        }));
    }
    let variables = {
        let name = def.name.clone();
        MenuButton::new(menu_face("Değişkenler".into()), move || {
            VARIABLES.iter().fold(Menu::new(), |m, v| {
                m.item(
                    format!("${}", v.name),
                    ev(Event::Insert(name.clone(), format!("${}", v.name))),
                )
                .detail(v.description)
            })
        })
    };
    let functions = {
        let name = def.name.clone();
        MenuButton::new(menu_face("İşlevler".into()), move || {
            FUNCTIONS.iter().fold(Menu::new(), |m, f| {
                m.item(
                    f.signature,
                    ev(Event::Insert(name.clone(), format!("{}(", f.name))),
                )
                .detail(f.description)
            })
        })
    };
    let bar = row![
        container(chips.wrap()).width(Fill),
        row![variables, functions].spacing(2)
    ]
    .spacing(8)
    .align_y(Alignment::Start);
    let mut out = column![line, bar].spacing(8).width(Fill);
    // The last run's expression, offered, not written in (docs/adr/9341).
    if let Some(last) = env
        .window
        .recalled
        .get(&def.name)
        .filter(|l| l.as_str() != value)
    {
        let name = def.name.clone();
        let text = last.clone();
        out = out.push(
            button(label::caption(format!("Son ifade: {last}")).font(typography::mono()))
                .padding(kentos_ui::theme::metrics::action_small())
                .style(style::button::secondary)
                .on_press(ev(Event::Text(name, text))),
        );
    }
    // The live line, hidden while the field shows a problem.
    if let (Some(text), false) = (env.window.previews.get(&def.name), invalid) {
        let note = text.contains(" yok.") || text.contains(" boş.");
        // The preview counts the expression alone: what Gelişmiş ayarlar adds is said with it.
        let changed = env.window.advanced_changed();
        let text = if changed.is_empty() || note {
            text.clone()
        } else {
            format!(
                "{text} Yalnız ifade sayıldı; gelişmiş ayarlardaki {} Çalıştır'da ayrıca uygulanır, seçilen daha az olabilir.",
                changed.join(", ")
            )
        };
        out = out.push(
            row![
                icon(if note { Icon::Info } else { Icon::Check })
                    .size(14.0)
                    .tone(if note { Tone::Muted } else { Tone::Success }),
                label::body(text).style(style::text::muted)
            ]
            .spacing(6)
            .align_y(Alignment::Start),
        );
    }
    out.into()
}

/// A menu's face in the expression bar: its name and a chevron.
fn menu_face<'a>(text: String) -> Element<'a, Message> {
    container(
        row![
            label::caption(text),
            icon(Icon::ChevronDown).size(12.0).tone(Tone::Muted)
        ]
        .spacing(3)
        .align_y(Center),
    )
    .padding([3, 6])
    .into()
}

/// The input's raster names; none when they are not known (a model's step, whose input has no summary).
fn rasters_of(env: &Env<'_, '_>, of: &str) -> Option<Vec<String>> {
    env.window.inputs.get(of).map(|s| s.rasters.clone())
}

/// A row's name: faint when the input does not hold it.
fn raster_name<'a>(name: String, listed: bool) -> Element<'a, Message> {
    let t = label::body(name);
    container(if listed {
        t.style(style::text::muted)
    } else {
        t.style(style::text::faint)
    })
    .width(Length::FillPortion(2))
    .clip(true)
    .into()
}

/// A row's × for a name the input does not hold.
fn remove_row<'a>(on_press: Message) -> Element<'a, Message> {
    tip(
        button(icon(Icon::Close).size(12.0))
            .padding(kentos_ui::theme::metrics::icon_small(12.0))
            .style(style::button::ghost)
            .on_press(on_press),
        Tip::new(kentos_processing::raster_rows::REMOVE)
            .body(kentos_processing::raster_rows::MISSING),
        iced::widget::tooltip::Position::Top,
    )
}

/// A value for each raster (docs/adr/0237 §9): a row a raster, its name and its
/// field; the names the input does not hold faint with ×; in a model's step a name can be added.
fn raster_values<'a>(
    def: &'a ParamDef,
    of: &str,
    number: bool,
    placeholder: Option<&'a str>,
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    use kentos_processing::raster_rows::{
        ADD, ADD_BUTTON, values_view, with_name, with_value, without,
    };
    let ev = env.send;
    let value = env.value(&def.name).clone();
    let view = values_view(&value, rasters_of(env, of).as_deref());
    let mut col = Column::new().spacing(4);
    for r in view.rows {
        let (name, raster, current) = (def.name.clone(), r.name.clone(), value.clone());
        let invalid = number
            && !r.text.trim().is_empty()
            && r.text
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_or(true, |n| !n.is_finite());
        let mut field = input(placeholder.unwrap_or(""), &r.text, invalid, ev).on_input(move |t| {
            ev(Event::Value(
                name.clone(),
                with_value(&current, number, &raster, &t),
            ))
        });
        if number {
            field = field.font(typography::mono()).align_x(Alignment::End);
        }
        let mut line = Row::new()
            .push(raster_name(r.name.clone(), r.listed))
            .push(container(field.width(Fill)).width(Length::FillPortion(3)))
            .spacing(6)
            .align_y(Center);
        if !r.listed {
            line = line.push(remove_row(ev(Event::Value(
                def.name.clone(),
                without(&value, &r.name),
            ))));
        }
        col = col.push(line);
    }
    if let Some(note) = view.note {
        col = col.push(label::caption(note).style(style::text::muted));
    }
    if view.adds {
        let draft = env
            .window
            .drafts
            .get(&def.name)
            .cloned()
            .unwrap_or_default();
        let name = def.name.clone();
        let field =
            input(ADD, &draft, false, ev).on_input(move |t| ev(Event::Draft(name.clone(), t)));
        let add = button(label::body(ADD_BUTTON))
            .padding(kentos_ui::theme::metrics::action())
            .style(style::button::secondary)
            .on_press_maybe((!draft.trim().is_empty()).then(|| {
                ev(Event::Value(
                    def.name.clone(),
                    with_name(&value, number, &draft),
                ))
            }));
        col = col.push(row![field.width(Fill), add].spacing(6).align_y(Center));
    }
    col.into()
}

/// A comparison for each pair of rasters (İkili karşılaştırma, docs/adr/0237 §9): a
/// row a pair, its list of 17.
fn raster_pairs<'a>(def: &'a ParamDef, of: &str, env: &Env<'a, '_>) -> Element<'a, Message> {
    use kentos_processing::raster_rows::{PAIR_VALUES, pair_label, pairs_view, with_pair};
    let ev = env.send;
    let value = env.value(&def.name).clone();
    let (rows, note) = pairs_view(&value, rasters_of(env, of).as_deref());
    let mut col = Column::new().spacing(4);
    for r in rows {
        let at = PAIR_VALUES.iter().position(|v| f64::from(*v) == r.value);
        let (name, a, b, current) = (def.name.clone(), r.a.clone(), r.b.clone(), value.clone());
        let pick = Select::new(
            PAIR_VALUES
                .iter()
                .map(|v| Choice::new(pair_label(&r.a, &r.b, *v))),
            at,
            move |i| {
                let v = PAIR_VALUES.get(i).copied().unwrap_or(1);
                ev(Event::Value(name.clone(), with_pair(&current, &a, &b, v)))
            },
        );
        let mut line = Row::new()
            .push(raster_name(format!("{} — {}", r.a, r.b), r.listed))
            .push(container(pick).width(Length::FillPortion(3)))
            .spacing(6)
            .align_y(Center);
        if !r.listed {
            line = line.push(remove_row(ev(Event::Value(
                def.name.clone(),
                with_pair(&value, &r.a, &r.b, 1),
            ))));
        }
        col = col.push(line);
    }
    if let Some(note) = note {
        col = col.push(label::caption(note).style(style::text::muted));
    }
    col.into()
}

/// The names a summary offers (a layer's objects' fields, or a file's columns), most common first.
fn names_of(summary: Option<&kentos_processing::InputSummary>) -> Option<Vec<String>> {
    summary.map(|s| s.fields.iter().map(|(n, _)| n.clone()).collect())
}

/// Alan eşleme (docs/adr/0216 §2): a row a
/// target field (typed, or picked from the target's fields), its source
/// column (or none) and its default, its × last; a row with a problem framed
/// in the warning colour, its reason under it; Satır ekle and Aynı adlarla
/// doldur under the rows, the note last.
fn field_map<'a>(
    def: &'a ParamDef,
    target: &str,
    source: &[String],
    key: &[String],
    env: &Env<'a, '_>,
) -> Element<'a, Message> {
    use kentos_processing::field_map::{self as fm, Part};
    use kentos_processing::parameters::{field_map_key, field_source};
    let ev = env.send;
    let map = fm::read(env.value(&def.name)).unwrap_or_default();
    let targets = names_of(env.window.inputs.get(target));
    let columns = names_of(
        field_source(&env.window.tool, source, &env.window.values)
            .and_then(|p| env.window.inputs.get(&p.name)),
    );
    let key = field_map_key(key, &env.window.values);
    let view = fm::view(&map, targets.as_deref(), columns.as_deref(), &key);
    // The columns' shares and the ×'s width.
    let (wide, mid, narrow) = (23, 20, 17);
    let cross = Length::Fixed(typography::scaled(24.0));
    let set =
        move |name: &str, map: &[fm::MapRow]| ev(Event::Value(name.to_owned(), fm::value_of(map)));
    let mut col = Column::new().spacing(4).width(Fill);
    if !view.rows.is_empty() {
        let head = |t: &'static str, share: u16| {
            container(kentos_ui::widget::table::title(t))
                .padding([0, 8])
                .width(Length::FillPortion(share))
                .clip(true)
        };
        col = col.push(kentos_ui::widget::table::band(
            row![
                head(fm::TARGET, wide),
                head(fm::SOURCE, mid),
                head(fm::DEFAULT, narrow),
                Row::new().width(cross)
            ]
            .spacing(6),
        ));
    }
    for (i, r) in view.rows.iter().enumerate() {
        let warn = r.problem.is_some();
        let framed = move |theme: &iced::Theme, status| {
            let base = style::field::input(theme, status);
            if warn {
                iced::widget::text_input::Style {
                    border: iced::Border {
                        color: kentos_ui::theme::Tokens::of(theme).warning,
                        ..base.border
                    },
                    ..base
                }
            } else {
                base
            }
        };
        let (name, current) = (def.name.clone(), map.clone());
        let typed = kentos_ui::widget::text_field(fm::TARGET, &r.target)
            .style(framed)
            .on_input(move |t| set(&name, &fm::with_part(&current, i, Part::Target, &t)))
            .on_submit(ev(Event::Run));
        let (name, current, offered, chosen) = (
            def.name.clone(),
            map.clone(),
            view.targets.clone(),
            trim_white_owned(&r.target),
        );
        let menu = move || {
            if offered.is_empty() {
                return Menu::new().item("Bu nesnelerde öznitelik alanı yok", None);
            }
            offered.iter().fold(Menu::new(), |m, f| {
                m.radio(
                    f.clone(),
                    *f == chosen,
                    set(&name, &fm::with_part(&current, i, Part::Target, f)),
                )
            })
        };
        let open = MenuButton::new(
            container(icon(Icon::ChevronDown).size(14.0).tone(Tone::Muted))
                .padding([6, 8])
                .style(style::container::field_box),
            menu,
        );
        let combo = row![typed.width(Fill), open].spacing(2).align_y(Center);
        let source = trim_white_owned(&r.source);
        let at = if source.is_empty() {
            Some(0)
        } else {
            view.columns
                .iter()
                .position(|c| *c == source)
                .map(|k| k + 1)
        };
        let (name, current, columns) = (def.name.clone(), map.clone(), view.columns.clone());
        let pick = Select::new(
            std::iter::once(Choice::new(fm::NONE)).chain(view.columns.iter().map(Choice::new)),
            at,
            move |k| {
                let column = k
                    .checked_sub(1)
                    .and_then(|k| columns.get(k))
                    .map_or("", String::as_str);
                set(&name, &fm::with_part(&current, i, Part::Source, column))
            },
        )
        .placeholder(if source.is_empty() {
            fm::NONE.to_owned()
        } else {
            source
        });
        let (name, current) = (def.name.clone(), map.clone());
        let fallback = kentos_ui::widget::text_field("", &r.default)
            .style(framed)
            .on_input(move |t| set(&name, &fm::with_part(&current, i, Part::Default, &t)))
            .on_submit(ev(Event::Run));
        let remove = tip(
            button(icon(Icon::Close).size(12.0))
                .padding(kentos_ui::theme::metrics::icon_small(12.0))
                .style(style::button::ghost)
                .on_press(set(&def.name, &fm::without_row(&map, i))),
            Tip::new(fm::REMOVE),
            iced::widget::tooltip::Position::Top,
        );
        col = col.push(
            row![
                container(combo).width(Length::FillPortion(wide)),
                container(pick).width(Length::FillPortion(mid)),
                container(fallback.width(Fill)).width(Length::FillPortion(narrow)),
                container(remove).width(cross).center_x(cross),
            ]
            .spacing(6)
            .align_y(Center),
        );
        if let Some(problem) = &r.problem {
            col = col.push(label::caption(problem.clone()).style(style::text::warning));
        }
    }
    let add = button(
        row![icon(Icon::Plus).size(14.0), label::body(fm::ADD)]
            .spacing(6)
            .align_y(Center),
    )
    .padding(kentos_ui::theme::metrics::action())
    .style(style::button::secondary)
    .on_press(set(&def.name, &fm::with_new_row(&map)));
    let fill = tip(
        button(
            row![
                icon(crate::icons::from_web(Some("fieldMapFill"))).size(14.0),
                label::body(fm::FILL)
            ]
            .spacing(6)
            .align_y(Center),
        )
        .padding(kentos_ui::theme::metrics::action())
        .style(style::button::secondary)
        .on_press_maybe(
            view.fills
                .then(|| set(&def.name, &fm::filled(&map, &view.columns, &key))),
        ),
        Tip::new(fm::FILL).body(fm::FILL_HINT),
        iced::widget::tooltip::Position::Top,
    );
    col = col.push(row![add, fill].spacing(6).align_y(Center));
    if let Some(note) = view.note {
        col = col.push(label::caption(note).style(style::text::muted));
    }
    col.into()
}

/// A name as the run reads it: trimmed (JavaScript's white space).
fn trim_white_owned(s: &str) -> String {
    kentos_processing::text::trim_white(s).to_owned()
}

/// Katmanlar (docs/adr/0217 §7): every layer in the
/// tree's order with its objects, checked to be chosen; a locked one marked
/// (its objects are not taken); under the list what the chosen ones hold.
fn layers_list<'a>(def: &'a ParamDef, env: &Env<'a, '_>) -> Element<'a, Message> {
    use kentos_ui::theme::Tokens;
    use kentos_ui::widget::tree_view::{Check, check_box};
    use kentos_ui::widget::{Elided, VirtualList};
    const ROW: f32 = 26.0;
    let ev = env.send;
    let layers = env.doc.layers();
    let chosen: Vec<String> = env
        .value(&def.name)
        .as_array()
        .map(|ids| {
            ids.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let leaves: Vec<(String, String, bool, usize)> = layers
        .leaves()
        .into_iter()
        .map(|l| {
            (
                l.id.clone(),
                layers.path(&l.id),
                layers.is_locked(&l.id),
                env.doc.by_layer(&l.id).count(),
            )
        })
        .collect();
    let order: Vec<String> = leaves.iter().map(|l| l.0.clone()).collect();
    let name = def.name.clone();
    let rows = leaves.clone();
    let list = VirtualList::new(rows.len(), typography::scaled(ROW), move |i| {
        let (id, path, locked, n) = &rows[i];
        let on = chosen.contains(id);
        // Checked or not, the chosen ones in the tree's order.
        let next: Vec<String> = order
            .iter()
            .filter(|x| if *x == id { !on } else { chosen.contains(x) })
            .cloned()
            .collect();
        let toggle = ev(Event::Value(name.clone(), json!(next)));
        let quiet = *locked;
        let label_text = Elided::new(path.clone())
            .size(typography::caption())
            .font(typography::ui())
            .style(move |theme: &iced::Theme| {
                let t = Tokens::of(theme);
                iced::widget::text::Style {
                    color: Some(if quiet { t.muted } else { t.text }),
                }
            })
            .width(Fill);
        let named: Element<'_, Message> = if *locked {
            tip(
                row![icon(Icon::Lock).size(12.0).tone(Tone::Muted), label_text]
                    .spacing(4)
                    .align_y(Center)
                    .width(Fill),
                Tip::new("Kilitli: nesneleri alınmaz"),
                iced::widget::tooltip::Position::Top,
            )
        } else {
            row![label_text].width(Fill).into()
        };
        row![
            container(check_box(
                if on { Check::Checked } else { Check::Unchecked },
                Some(toggle.clone()),
            ))
            .width(typography::scaled(28.0))
            .center_x(typography::scaled(28.0)),
            button(named)
                .on_press(toggle)
                .padding(0)
                .style(style::button::ghost)
                .width(Fill),
            container(label::mono_caption(n.to_string()).style(style::text::muted))
                .width(typography::scaled(56.0))
                .align_x(Alignment::End),
        ]
        .spacing(8)
        .padding([0, 8])
        .height(typography::scaled(ROW))
        .align_y(Center)
        .into()
    })
    .height(typography::scaled(
        (ROW * leaves.len().clamp(3, 8) as f32).min(220.0),
    ));
    let head = kentos_ui::widget::table::band(
        row![
            container(iced::widget::text("")).width(typography::scaled(28.0)),
            container(kentos_ui::widget::table::title("Katman")).width(Fill),
            container(kentos_ui::widget::table::title("Nesne"))
                .width(typography::scaled(56.0))
                .align_x(Alignment::End),
        ]
        .spacing(8)
        .padding([0, 8]),
    );
    let table = container(Column::new().push(head).push(list))
        .style(style::container::field_box)
        .width(Fill);
    let note = if env
        .value(&def.name)
        .as_array()
        .is_some_and(|a| !a.is_empty())
    {
        env.window
            .inputs
            .get(&def.name)
            .map(|s| s.description.clone())
            .unwrap_or_default()
    } else {
        "Katmanları işaretleyin.".to_owned()
    };
    column![table, label::caption(note).style(style::text::muted)]
        .spacing(6)
        .width(Fill)
        .into()
}
