//! Hızlı seç (`edit.quickSelect`, docs/adr/9508): the objects of a kind whose property is as asked, from the whole
//! drawing or the selection, selected or taken out. The question is `cad.entities.select`'s (`region: properties` with
//! `test`), as scripts and agents ask it; the values the drawing has are listed for layers, colours, line types,
//! weights and blocks. How many objects match follows the form.

use std::collections::BTreeSet;
use std::fmt;

use iced::{Element, Task};
use kentos_commands::{
    PropertyTest, SelectKind, SelectProperties, SelectRegion, TestOperator, TestedProperty,
};
use kentos_domain::Slot;
use kentos_interaction::Level;
use kentos_native_application::entities_select::{self, filter_kind, own_words};
use kentos_ui::widget::{
    Choice, Dialog as Frame, Form, NumberInput, Segmented, Select, Switch, text_field,
};

use crate::app::{App, Message};
use crate::dialogs::{DialogEvent, DialogWindow};
use crate::exchange::words::{self, Kind};
use crate::ribbon_panels::{LINE_TYPES, weight_text};
use crate::traces::Control;
use crate::view::{kind_name, theme_color_words};

pub const TITLE: &str = "Hızlı seç";
const SELECT: &str = "Seç";
const CLOSE: &str = "Kapat";

/// Where the objects are looked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    #[default]
    Drawing,
    Selection,
}

impl fmt::Display for Scope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Drawing => "Bütün çizim",
            Self::Selection => "Seçim",
        })
    }
}

/// What becomes of the objects found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Take {
    #[default]
    Found,
    /// Those of the scope not found.
    Others,
}

impl fmt::Display for Take {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Found => "Uyanlar",
            Self::Others => "Uymayanlar",
        })
    }
}

/// The window's choices, kept while the program runs.
#[derive(Debug)]
pub struct State {
    pub scope: Scope,
    /// The kind looked for; none: every kind.
    pub kind: Option<SelectKind>,
    /// The property tested; none: every object of the kind.
    pub property: Option<TestedProperty>,
    pub operator: TestOperator,
    /// The value asked, as the command takes it.
    pub value: String,
    pub take: Take,
    /// The objects found join the selection.
    pub append: bool,
    /// The kinds the scope's objects are of.
    kinds: Vec<SelectKind>,
    /// The values those objects have of a property that lists them.
    values: Vec<String>,
    /// How many objects the form selects now, or why it cannot be asked.
    pub found: Result<usize, String>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            scope: Scope::Drawing,
            kind: None,
            property: None,
            operator: TestOperator::Equal,
            value: String::new(),
            take: Take::Found,
            append: false,
            kinds: Vec::new(),
            values: Vec::new(),
            found: Ok(0),
        }
    }
}

#[derive(Clone, Debug)]
pub enum Event {
    Scope(Scope),
    Kind(Option<SelectKind>),
    Property(Option<TestedProperty>),
    Operator(TestOperator),
    Value(String),
    Take(Take),
    Append(bool),
    Go,
    Close,
}

pub fn msg(e: Event) -> Message {
    Message::Dialog(DialogEvent::new(&WINDOW, e))
}

/// The window as the shell knows it (dialogs.rs).
pub struct QuickSelect;
pub static WINDOW: QuickSelect = QuickSelect;

impl DialogWindow for QuickSelect {
    fn id(&self) -> &'static str {
        "quickSelect"
    }

    fn state(&self) -> Option<Box<dyn std::any::Any>> {
        Some(Box::new(State::default()))
    }

    fn command(&self) -> Option<&'static str> {
        Some("edit.quickSelect")
    }

    fn open(&self, app: &mut App) -> Task<Message> {
        app.open_quick_select();
        Task::none()
    }

    fn title(&self, _app: &App) -> String {
        TITLE.to_owned()
    }

    fn view<'a>(&self, app: &'a App) -> Element<'a, Message> {
        app.quick_select_view()
    }

    fn event(&self, app: &mut App, event: DialogEvent) -> Task<Message> {
        if let Some(event) = event.take::<Event>() {
            app.quick_select_event(event);
        }
        Task::none()
    }

    fn control(&self, _app: &App, control: Control<'_>) -> Result<Option<Message>, String> {
        Ok(match control {
            Control::Press(SELECT) => Some(msg(Event::Go)),
            Control::Press(CLOSE) => Some(msg(Event::Close)),
            other => return Err(format!("“{TITLE}” penceresinde {other} yok")),
        })
    }
}

/// A property in the user's words.
fn property_name(p: TestedProperty) -> &'static str {
    match p {
        TestedProperty::Layer => "Katman",
        TestedProperty::Color => "Renk",
        TestedProperty::LineType => "Çizgi tipi",
        TestedProperty::LineTypeScale => "Çizgi tipi ölçeği",
        TestedProperty::LineWeight => "Çizgi kalınlığı",
        TestedProperty::Length => "Uzunluk (m)",
        TestedProperty::Area => "Alan (m²)",
        TestedProperty::Radius => "Yarıçap (m)",
        TestedProperty::Text => "Yazı",
        TestedProperty::Height => "Yazı yüksekliği (m)",
        TestedProperty::Rotation => "Dönüklük (°)",
        TestedProperty::Block => "Blok",
    }
}

fn operator_name(o: TestOperator) -> &'static str {
    match o {
        TestOperator::Equal => "= Eşit",
        TestOperator::NotEqual => "≠ Eşit değil",
        TestOperator::Greater => "> Büyük",
        TestOperator::Less => "< Küçük",
        TestOperator::Contains => "İçerir",
    }
}

/// How `p` can be compared.
fn operators(p: TestedProperty) -> &'static [TestOperator] {
    use TestOperator::{Contains, Equal, Greater, Less, NotEqual};
    match p {
        // The weights the drawing has are listed, the layer's own word among them.
        TestedProperty::LineWeight => &[Equal, NotEqual],
        p if p.is_number() => &[Equal, NotEqual, Greater, Less],
        TestedProperty::Text | TestedProperty::Block => &[Equal, NotEqual, Contains],
        _ => &[Equal, NotEqual],
    }
}

/// Whether the drawing's own values of `p` are listed to choose from; the others are typed.
fn listed(p: TestedProperty, operator: TestOperator) -> bool {
    match p {
        TestedProperty::Layer
        | TestedProperty::Color
        | TestedProperty::LineType
        | TestedProperty::LineWeight => true,
        TestedProperty::Block => operator != TestOperator::Contains,
        _ => false,
    }
}

/// The properties an object of `kind` has.
fn properties(kind: Option<SelectKind>) -> Vec<TestedProperty> {
    TestedProperty::ALL
        .into_iter()
        .filter(|p| {
            let Some(kind) = kind else {
                return true;
            };
            match p {
                TestedProperty::Radius => matches!(kind, SelectKind::Circle | SelectKind::Arc),
                TestedProperty::Text | TestedProperty::Height => matches!(
                    kind,
                    SelectKind::Text | SelectKind::Dimension | SelectKind::Leader
                ),
                TestedProperty::Rotation => matches!(kind, SelectKind::Text | SelectKind::Insert),
                TestedProperty::Block => kind == SelectKind::Insert,
                TestedProperty::Area => matches!(
                    kind,
                    SelectKind::Polygon
                        | SelectKind::Circle
                        | SelectKind::Ellipse
                        | SelectKind::Hatch
                        | SelectKind::Space
                        | SelectKind::Slab
                ),
                TestedProperty::Length => !matches!(
                    kind,
                    SelectKind::Point
                        | SelectKind::Text
                        | SelectKind::Insert
                        | SelectKind::Image
                        | SelectKind::Table
                        | SelectKind::Xline
                        | SelectKind::Ray
                ),
                _ => true,
            }
        })
        .collect()
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    match letters.next() {
        Some('i') => format!("İ{}", letters.as_str()),
        Some(c) => c.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

impl State {
    /// The property's test, or none when every object of the kind is asked for.
    fn query(&self) -> SelectProperties {
        SelectProperties {
            test: self.property.map(|property| PropertyTest {
                property,
                operator: self.operator,
                value: self.value.clone(),
            }),
            ..SelectProperties::default()
        }
    }
}

impl App {
    fn open_quick_select(&mut self) {
        if self.document.is_none() {
            self.output("Açık çizim yok. Önce bir çizim açın (Ctrl+O).");
            return;
        }
        let selected = !self.selection.is_empty();
        if let Some(s) = self.dialogs.get_mut::<State>()
            && !selected
        {
            s.scope = Scope::Drawing;
        }
        self.show(&WINDOW);
        self.quick_select_again(true);
    }

    /// The scope's objects: those shown, of the drawing or of the selection.
    fn quick_scope(&mut self, scope: Scope) -> Vec<Slot> {
        let region = match scope {
            Scope::Drawing => SelectRegion::All,
            Scope::Selection => SelectRegion::Objects {
                uids: self.selected_uids(),
            },
        };
        self.quick_ask(region, None).unwrap_or_default()
    }

    fn selected_uids(&self) -> Vec<String> {
        let Some(doc) = &self.document else {
            return Vec::new();
        };
        self.selection
            .ids()
            .iter()
            .filter_map(|s| doc.model.uid(*s))
            .map(|u| u.to_string())
            .collect()
    }

    fn quick_ask(
        &mut self,
        region: SelectRegion,
        kind: Option<SelectKind>,
    ) -> Result<Vec<Slot>, String> {
        let Some(doc) = self.document.as_ref() else {
            return Ok(Vec::new());
        };
        self.spatial.sync(&doc.model);
        entities_select::select(
            &doc.model,
            self.spatial.store(),
            &kentos_commands::EntitiesSelect {
                model_scope: None,
                region,
                kinds: kind.map(|k| vec![k]),
                layers: None,
            },
        )
        .map(|found| found.slots)
        .map_err(|e| e.message)
    }

    /// The objects the form asks for.
    fn quick_found(&mut self) -> Result<Vec<Slot>, String> {
        let Some(s) = self.dialogs.get::<State>() else {
            return Ok(Vec::new());
        };
        let (scope, kind, take, query) = (s.scope, s.kind, s.take, s.query());
        let source = match scope {
            Scope::Drawing => SelectRegion::All,
            Scope::Selection => SelectRegion::Objects {
                uids: self.selected_uids(),
            },
        };
        let found = self.quick_ask(
            SelectRegion::Properties {
                source: Box::new(source),
                query,
            },
            kind,
        )?;
        if take == Take::Found {
            return Ok(found);
        }
        let found: std::collections::HashSet<Slot> = found.into_iter().collect();
        Ok(self
            .quick_scope(scope)
            .into_iter()
            .filter(|s| !found.contains(s))
            .collect())
    }

    /// The lists and the count as the form is now; the lists only when the scope or the property changed (`lists`).
    fn quick_select_again(&mut self, lists: bool) {
        if lists {
            let Some(s) = self.dialogs.get::<State>() else {
                return;
            };
            let (scope, kind, property) = (s.scope, s.kind, s.property);
            let objects = self.quick_scope(scope);
            let Some(doc) = &self.document else {
                return;
            };
            let kind_of = |slot: &Slot| {
                let kind = filter_kind(doc.model.get(*slot)?);
                SelectKind::ALL.into_iter().find(|k| k.name() == kind)
            };
            let have: Vec<&'static str> = objects
                .iter()
                .filter_map(kind_of)
                .map(SelectKind::name)
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect();
            let kinds: Vec<SelectKind> = SelectKind::ALL
                .into_iter()
                .filter(|k| have.contains(&k.name()))
                .collect();
            let kind = kind.filter(|k| kinds.contains(k));
            let property = property.filter(|p| properties(kind).contains(p));
            let values: Vec<String> = property
                .map(|p| {
                    objects
                        .iter()
                        .filter(|s| kind.is_none() || kind_of(s) == kind)
                        .filter_map(|s| own_words(&doc.model, doc.model.get(*s)?, p))
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect()
                })
                .unwrap_or_default();
            if let Some(s) = self.dialogs.get_mut::<State>() {
                s.kind = kind;
                s.property = property;
                if let Some(p) = property {
                    if !operators(p).contains(&s.operator) {
                        s.operator = TestOperator::Equal;
                    }
                    let known = values.contains(&s.value);
                    if listed(p, s.operator) && !known {
                        s.value = values.first().cloned().unwrap_or_default();
                    } else if p.is_number()
                        && !listed(p, s.operator)
                        && s.value.parse::<f64>().is_err()
                    {
                        s.value = "1".into();
                    }
                }
                s.kinds = kinds;
                s.values = values;
            }
        }
        let found = self.quick_found().map(|f| f.len());
        if let Some(s) = self.dialogs.get_mut::<State>() {
            s.found = found;
        }
    }

    pub(crate) fn quick_select_event(&mut self, event: Event) {
        let Some(s) = self.dialogs.get_mut::<State>() else {
            return;
        };
        let mut lists = true;
        match event {
            Event::Scope(scope) => s.scope = scope,
            Event::Kind(kind) => s.kind = kind,
            Event::Property(property) => {
                if s.property != property {
                    s.value.clear();
                }
                s.property = property;
            }
            Event::Operator(o) => s.operator = o,
            Event::Value(value) => {
                s.value = value;
                lists = false;
            }
            Event::Take(take) => {
                s.take = take;
                lists = false;
            }
            Event::Append(on) => {
                s.append = on;
                return;
            }
            Event::Close => {
                self.dialog = None;
                return;
            }
            Event::Go => {
                let append = s.append;
                match self.quick_found() {
                    Ok(found) => {
                        let n = found.len();
                        if append {
                            self.selection.add(found);
                        } else {
                            self.selection.set(found);
                        }
                        self.dialog = None;
                        self.say(
                            if n == 0 { Level::Warn } else { Level::Success },
                            format!("{TITLE}: {n} nesne seçildi."),
                        );
                    }
                    Err(why) => self.warn(why),
                }
                return;
            }
        }
        self.quick_select_again(lists);
    }

    /// A listed value in the user's words.
    fn quick_value_words(&self, p: TestedProperty, value: &str) -> String {
        if value == "byLayer" {
            return "Katmandan".to_owned();
        }
        match p {
            TestedProperty::Layer => self
                .document
                .as_ref()
                .and_then(|d| d.model.layers().get(value).map(|n| n.name.clone()))
                .unwrap_or_else(|| value.to_owned()),
            TestedProperty::Color => {
                theme_color_words(value).map_or_else(|| value.to_uppercase(), str::to_owned)
            }
            TestedProperty::LineType => LINE_TYPES
                .iter()
                .find(|(t, _)| t.name() == value)
                .map_or_else(|| value.to_owned(), |(_, l)| (*l).to_owned()),
            TestedProperty::LineWeight => value
                .parse()
                .map_or_else(|_| value.to_owned(), |w: f64| weight_text(w)),
            _ => value.to_owned(),
        }
    }

    pub(crate) fn quick_select_view(&self) -> Element<'_, Message> {
        let Some(s) = self.dialogs.get::<State>() else {
            return iced::widget::space().into();
        };
        let mut form = Form::new().label_width(96.0);
        if !self.selection.is_empty() {
            form = form.field(
                "Uygulanan",
                Segmented::new([Scope::Drawing, Scope::Selection], s.scope, |v| {
                    msg(Event::Scope(v))
                }),
            );
        }
        let kinds = s.kinds.clone();
        form = form.field(
            "Nesne türü",
            Select::new(
                std::iter::once(Choice::new("Her tür"))
                    .chain(
                        kinds
                            .iter()
                            .map(|k| Choice::new(capital(kind_name(k.name())))),
                    )
                    .collect::<Vec<_>>(),
                Some(
                    s.kind
                        .and_then(|k| kinds.iter().position(|x| *x == k))
                        .map_or(0, |i| i + 1),
                ),
                move |i| msg(Event::Kind(i.checked_sub(1).map(|i| kinds[i]))),
            ),
        );
        let all = properties(s.kind);
        form = form.field(
            "Özellik",
            Select::new(
                std::iter::once(Choice::new("Hepsi"))
                    .chain(all.iter().map(|p| Choice::new(property_name(*p))))
                    .collect::<Vec<_>>(),
                Some(
                    s.property
                        .and_then(|p| all.iter().position(|x| *x == p))
                        .map_or(0, |i| i + 1),
                ),
                move |i| msg(Event::Property(i.checked_sub(1).map(|i| all[i]))),
            )
            .searchable(false),
        );
        if let Some(p) = s.property {
            let ops = operators(p);
            form = form.field(
                "Karşılaştırma",
                Select::new(
                    ops.iter().map(|o| Choice::new(operator_name(*o))),
                    ops.iter().position(|o| *o == s.operator),
                    move |i| msg(Event::Operator(ops[i])),
                )
                .searchable(false),
            );
            let value: Element<'_, Message> = if listed(p, s.operator) {
                let values = s.values.clone();
                Select::new(
                    s.values
                        .iter()
                        .map(|v| Choice::new(self.quick_value_words(p, v))),
                    s.values.iter().position(|v| *v == s.value),
                    move |i| msg(Event::Value(values[i].clone())),
                )
                .into()
            } else if p.is_number() {
                NumberInput::new(s.value.parse().unwrap_or(0.0), |v| {
                    msg(Event::Value(v.to_string()))
                })
                .decimals(4)
                .point()
                .into()
            } else {
                text_field("Aranan yazı", &s.value)
                    .on_input(|v| msg(Event::Value(v)))
                    .on_submit(msg(Event::Go))
                    .into()
            };
            form = form.field("Değer", value);
        }
        form = form
            .field(
                "Seçilecek",
                Segmented::new([Take::Found, Take::Others], s.take, |v| msg(Event::Take(v))),
            )
            .field(
                "",
                Switch::new(s.append, |on| msg(Event::Append(on))).label("Şimdiki seçime ekle"),
            );
        let (line, ready) = match &s.found {
            Ok(0) => (words::text_line(Kind::Info, "Uyan nesne yok."), false),
            Ok(n) => (
                words::text_line(Kind::Ok, format!("{n} nesne seçilecek.")),
                true,
            ),
            Err(why) => (words::text_line(Kind::Warn, why.clone()), false),
        };
        Frame::new(TITLE)
            .push(form)
            .push(line)
            .aside(words::ghost(CLOSE, Some(msg(Event::Close))))
            .action(words::primary(SELECT, ready.then(|| msg(Event::Go))))
            .width(440.0)
            .modal(msg(Event::Close))
    }
}
