//! The menus of the ribbon's own panels (ribbon_panels.rs): the active
//! layer's list, the object templates, the current properties' choices, the
//! plot scales, and the selection's kinds as the Seçim panel lists them.

use iced::widget::{column, container, row, space, text};
use iced::{Color, Element, Fill};
use kentos_commands::LineType;
use kentos_ui::icon::Icon;
use kentos_ui::label;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::Menu;

use super::{DRAW_COLORS, Event, LINE_TYPES};
use crate::app::Message;

/// A line of the layer field's menu.
#[derive(Debug, Clone)]
pub(super) enum LayerLine {
    Header(String),
    Layer {
        id: String,
        name: String,
        color: Color,
        count: usize,
        active: bool,
        locked: bool,
        /// Its own marks, whatever its group's are: on, frozen, and whether it can be frozen (the active layer cannot).
        on: bool,
        frozen: bool,
        freezes: bool,
        own_lock: bool,
    },
}

/// Each layer with its on, frozen and locked marks, each its own button that leaves the list open (docs/adr/9509).
pub(super) fn layer_menu(lines: &[LayerLine]) -> Menu<Message> {
    lines.iter().fold(Menu::new(), |menu, line| match line {
        LayerLine::Header(path) => menu.header(path.clone()),
        LayerLine::Layer {
            id,
            name,
            color,
            count,
            active,
            locked,
            on,
            frozen,
            freezes,
            own_lock,
        } => menu
            .radio(
                name.clone(),
                *active,
                (!*locked).then(|| Message::RibbonPanel(Event::Layer(id.clone()))),
            )
            .mark(
                if *on { Icon::Eye } else { Icon::EyeOff },
                *on,
                Message::LayerVisible(id.clone()),
            )
            .mark(
                crate::icons::from_web(Some(if *frozen { "freeze" } else { "sun" })),
                !*frozen,
                freezes.then(|| Message::LayerFrozen(id.clone())),
            )
            .mark(
                if *own_lock { Icon::Lock } else { Icon::Unlock },
                !*own_lock,
                Message::LayerLocked(id.clone()),
            )
            .swatch(*color)
            .shortcut(count.to_string()),
    })
}

/// A row of the Şablonlar field's menu: a category's (or the recent ones')
/// header, or a template with its tool's icon and name.
#[derive(Debug, Clone)]
pub(super) enum TemplateLine {
    Header(String),
    Template {
        id: String,
        name: String,
        icon: Icon,
        tool: String,
        chosen: bool,
    },
}

/// The templates to draw with; a choice draws
/// with it, the one being drawn with is marked.
pub(super) fn template_menu(lines: &[TemplateLine]) -> Menu<Message> {
    if lines.is_empty() {
        return Menu::new().item("Kitaplıkta nesne şablonu yok", None);
    }
    lines.iter().fold(Menu::new(), |menu, line| match line {
        TemplateLine::Header(label) => menu.header(label.clone()),
        TemplateLine::Template {
            id,
            name,
            icon,
            tool,
            chosen,
        } => menu
            .radio(name.clone(), *chosen, Message::DrawTemplate(id.clone()))
            .icon(*icon)
            .hint(tool.clone()),
    })
}

/// “Katmana göre”, then the choices; none marked where the selected objects differ.
pub(super) fn color_menu(current: Option<Option<&str>>, swatches: &[Color]) -> Menu<Message> {
    let set = |color| Message::RibbonPanel(Event::Color(color));
    DRAW_COLORS.iter().zip(swatches).fold(
        Menu::new()
            .radio("Katmana göre", current == Some(None), set(None))
            .separator(),
        |menu, ((name, value), swatch)| {
            menu.radio(*name, current == Some(Some(*value)), set(Some(*value)))
                .swatch(*swatch)
        },
    )
}

/// Tip ▾: by layer, the four types, then the project's types with patterns for the selected `objects` (new objects take
/// one of the four); `pattern` the one they draw with.
pub(super) fn line_type_menu(
    current: Option<Option<LineType>>,
    patterns: &[String],
    pattern: Option<&str>,
    objects: Option<&Vec<kentos_domain::Slot>>,
) -> Menu<Message> {
    let set = |t| Message::RibbonPanel(Event::LineType(t));
    let menu = LINE_TYPES.iter().fold(
        Menu::new()
            .radio("Katmana göre", current == Some(None), set(None))
            .separator(),
        |menu, (t, name)| menu.radio(*name, current == Some(Some(*t)), set(Some(*t))),
    );
    let Some(ids) = objects else {
        return menu;
    };
    patterns.iter().fold(menu.separator(), |menu, name| {
        menu.radio(
            name.clone(),
            pattern.is_some_and(|p| kentos_commands::same_line_type_name(p, name)),
            of_objects(crate::properties::Event::LinePattern(
                ids.clone(),
                Some(name.clone()),
            )),
        )
    })
}

fn of_objects(event: crate::properties::Event) -> Message {
    Message::Cad(crate::cad::Event::Properties(event))
}

/// A look the selected objects share: none when they differ, no value of its own when it is their layer's.
type Shared = Option<Option<f64>>;

/// What the lists leave to the panel's corner: Saydamlık ▸ and Çizgi tipi ölçeği ▸ of the selected objects. New
/// objects take their layer's: with nothing selected the choices are off and the header says so.
pub(super) fn look_corner(
    look: Option<(Shared, Shared)>,
    objects: Option<&Vec<kentos_domain::Slot>>,
) -> Menu<Message> {
    use crate::properties::Event as Edit;
    let (transparency, scale) = look.unwrap_or((Some(None), Some(None)));
    let to = |edit: &dyn Fn(Vec<kentos_domain::Slot>) -> Edit| {
        objects.map(|ids| of_objects(edit(ids.clone())))
    };
    let percent = |t: f64| format!("%{}", (t * 100.0).round());
    let factor = |s: f64| s.to_string();
    let of_new = |menu: Menu<Message>| {
        if objects.is_some() {
            menu
        } else {
            menu.header("Yeni nesneler katmanınkini alır; nesne seçin")
        }
    };
    let transparencies = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9].into_iter().fold(
        of_new(Menu::new())
            .radio(
                "Katmana göre",
                transparency == Some(None),
                to(&|ids| Edit::Transparency(ids, None)),
            )
            .separator(),
        |menu, t| {
            menu.radio(
                percent(t),
                transparency == Some(Some(t)),
                to(&move |ids| Edit::Transparency(ids, Some(t))),
            )
        },
    );
    let scales =
        [0.25, 0.5, 1.0, 2.0, 5.0, 10.0]
            .into_iter()
            .fold(of_new(Menu::new()), |menu, s| {
                menu.radio(
                    factor(s),
                    scale.map(|c| c.unwrap_or(1.0)) == Some(s),
                    to(&move |ids| Edit::LineTypeScale(ids, (s != 1.0).then_some(s))),
                )
            });
    let said = |shown: Option<String>| shown.unwrap_or_else(|| super::selected::VARIES.to_owned());
    Menu::new()
        .submenu("Saydamlık", transparencies)
        .hint(said(transparency.map(|t| {
            t.map_or_else(|| "Katmana göre".to_owned(), percent)
        })))
        .submenu("Çizgi tipi ölçeği", scales)
        .hint(said(scale.map(|s| factor(s.unwrap_or(1.0)))))
}

/// Kalınlık ▾ (docs/adr/9369): by layer, the project's pens, the ISO 128 series, DXF's others and a typed one.
pub(super) fn weight_menu(
    pens: &[kentos_commands::Pen],
    current: Option<Option<f64>>,
    objects: Option<&Vec<kentos_domain::Slot>>,
) -> Menu<Message> {
    let set = |w| Message::RibbonPanel(Event::Weight(w));
    super::weights::weight_items(
        Menu::new()
            .radio("Katmana göre", current == Some(None), set(None))
            .separator(),
        pens,
        current.flatten(),
        |w| set(Some(w)),
        Some(Message::WeightAsk(crate::weight_ask::Event::Open(
            objects.map_or(crate::weight_ask::Target::Draft, |ids| {
                crate::weight_ask::Target::Objects(ids.clone())
            }),
            current.flatten(),
        ))),
    )
}

/// The kinds' column: up to three lines, else two and “n tür daha”, a line
/// before it.
pub(super) fn kinds_column(kinds: &[(usize, String)], width: f32) -> Element<'static, Message> {
    let shown = if kinds.len() > 3 { &kinds[..2] } else { kinds };
    let room = width - 12.0;
    let size = typography::body();
    let mut lines = column![].spacing(3);
    for (n, kind) in shown {
        let line = format!("{n} {kind}");
        lines = lines.push(
            text(typography::elide(&line, size, room).into_owned())
                .font(typography::ui())
                .size(size)
                .wrapping(iced::widget::text::Wrapping::None),
        );
    }
    if kinds.len() > 3 {
        lines = lines.push(label::muted(format!("{} tür daha", kinds.len() - 2)));
    }
    row![
        container(space::vertical())
            .width(1)
            .height(Fill)
            .style(|theme: &iced::Theme| container::Style {
                background: Some(Tokens::of(theme).border.scale_alpha(0.6).into()),
                ..container::Style::default()
            }),
        container(lines)
            .width(width - 1.0)
            .height(Fill)
            .padding([0, 6])
            .center_y(Fill),
    ]
    .height(Fill)
    .into()
}
