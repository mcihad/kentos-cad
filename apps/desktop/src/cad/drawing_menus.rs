//! The right button over the drawing, as CAD programs give it by default (the
//! owner's word, 23 October 2026; docs/adr/0622 §6): it opens the menu of what is
//! going on and never places a point where the pointer is:
//!
//! - a grip being moved: the grip's menu (its modes, Taban noktası,
//!   Referans, Kopya, Bırak), never the grip dropped at the pointer;
//! - a command running: the command's menu (Onayla, İptal, its options,
//!   Nokta hesapla, the one-shot snaps, the locks, the aids);
//! - nothing running: the idle menu, with the selection's edits when
//!   something is selected;
//! - Shift and the right button open the one-shot snap menu at once.
//!
//! With `drafting.rightClickEnter` on (the time-sensitive right click), a
//! quick click is Enter for a running command that takes a
//! confirm and the menu waits for the button held 300 ms; a grip being
//! moved still opens its menu.
//!
//! A one-shot snap makes the next left click snap to its kind only, even
//! with running snaps off (F3). A left press or another command drops it;
//! the command line shows it with a × until then.
//!
//! Over a grip of a selected object, the idle menu starts with the grip's
//! actions (kentos_interaction::grip_menu, docs/adr/0074, 0279): a path's
//! Köşe N with Köşeyi sil, or Kenar N with Ortasına köşe ekle and Düz kenar
//! yap or Yaya dönüştür; then, on every grip, Esnet (the grip turns hot) and
//! Taşı, Döndür, Ölçekle and Aynala with the grip as their first point.
//! While a command waits for a point, the command menu offers Nokta hesapla
//! (docs/adr/0083).
//!
//! A building object selected (a wall, an opening, a room, a slab, an axis …)
//! puts its context tab's own panel first, under the tab's name (docs/adr/8017):
//! Duvarı kaydır and the wall's edits for a wall, Açıklığı taşı and Çevir for a
//! door, Mahali böl and Mahal numarala for a room — what an architect reaches
//! for there, before the edits every object has.

use iced::{Point, Task};
use kentos_interaction::SnapKind;
use kentos_interaction::grip_menu::{self, GripAction, GripMenu};
use kentos_ui::icon::Icon;
use kentos_ui::widget::Menu;

use crate::app::{App, Message};
use crate::catalog::{Item, Standing, catalog};

/// The building's context tabs (`scripts/ui/ribbon.py`'s `ARCH_TABS`): their own panel opens the right click.
const BUILDING_TABS: [&str; 5] = [
    "ctx.wall",
    "ctx.opening",
    "ctx.space",
    "ctx.slab",
    "ctx.arch",
];

/// The kinds a one-shot snap offers, in the order they are reached for.
const SNAP_ORDER: [SnapKind; 14] = [
    SnapKind::Endpoint,
    SnapKind::Midpoint,
    SnapKind::Intersection,
    SnapKind::Center,
    SnapKind::Perpendicular,
    SnapKind::Tangent,
    SnapKind::Quadrant,
    SnapKind::Node,
    SnapKind::Insertion,
    SnapKind::Nearest,
    SnapKind::Centroid,
    SnapKind::Extension,
    SnapKind::Parallel,
    SnapKind::Grid,
];

/// The snap asked for the next point alone (docs/adr/9505 §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnceSnap {
    /// This kind only.
    Kind(SnapKind),
    /// None: the pointer's own place.
    Off,
}

/// The one-shot snap's name.
pub fn once_label(once: OnceSnap) -> &'static str {
    match once {
        OnceSnap::Kind(kind) => snap_label(kind),
        OnceSnap::Off => "kenet yok",
    }
}

/// A snap kind's name.
pub fn snap_label(kind: SnapKind) -> &'static str {
    match kind {
        SnapKind::Endpoint => "Uç nokta",
        SnapKind::Midpoint => "Orta nokta",
        SnapKind::Center => "Merkez",
        SnapKind::Node => "Nokta",
        SnapKind::Quadrant => "Çeyrek",
        SnapKind::Intersection => "Kesişim",
        SnapKind::Perpendicular => "Dik",
        SnapKind::Tangent => "Teğet",
        SnapKind::Nearest => "En yakın",
        SnapKind::Centroid => "Ağırlık merkezi",
        SnapKind::Extension => "Uzantı",
        SnapKind::Parallel => "Paralel",
        SnapKind::Grid => "Karelaj",
        SnapKind::Insertion => "Ekleme noktası",
    }
}

/// The web's icon of a snap kind, drawn like its marker.
fn snap_icon(kind: SnapKind) -> Icon {
    crate::icons::from_web(Some(match kind {
        SnapKind::Endpoint => "snapEndpoint",
        SnapKind::Midpoint => "snapMidpoint",
        SnapKind::Center => "snapCenter",
        SnapKind::Node => "snapNode",
        SnapKind::Quadrant => "snapQuadrant",
        SnapKind::Intersection => "snapIntersection",
        SnapKind::Perpendicular => "snapPerpendicular",
        SnapKind::Tangent => "snapTangent",
        SnapKind::Nearest => "snapNearest",
        SnapKind::Centroid => "snapCentroid",
        SnapKind::Extension => "snapExtension",
        SnapKind::Parallel => "snapParallel",
        SnapKind::Grid => "snapGrid",
        SnapKind::Insertion => "snapInsertion",
    }))
}

/// Which menu is open over the drawing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// No command running.
    Idle,
    /// A command running.
    Command,
    /// A grip being moved, no command running (docs/adr/0622 §6).
    Grip,
    /// Shift and the right button.
    Snap,
}

/// The user's choice that a quick right click is Enter (the time-sensitive right click).
/// How many rows Son girdiler lists.
const RECENT: usize = 10;

pub const RIGHT_CLICK_ENTER: &str = "drafting.rightClickEnter";

/// An open menu and where (logical pixels from the drawing area's top-left).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Open {
    pub kind: Kind,
    pub at: Point,
    /// The grip under the pointer when the idle menu opened, if any.
    pub grip: Option<GripMenu>,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// The menu closed: a command chosen, a click outside, Esc.
    Closed,
    /// A one-shot snap chosen, or dropped (the command line's ×).
    SnapOnce(Option<SnapKind>),
    /// An action of the grip menu.
    Grip(GripAction),
}

impl App {
    /// The values the running tool's option `key` chooses between, as a menu
    /// of radios with their pictures (Yazı's Hiza, docs/adr/0145 §6; the
    /// web's `choiceItems`); none when it offers none.
    pub(crate) fn choice_menu(&self, key: &'static str) -> Option<Menu<Message>> {
        let choices = self.session.option_choices(key);
        (!choices.is_empty()).then(|| {
            choices
                .into_iter()
                .fold(Menu::new(), |menu, c| match c.command {
                    // A group's title (Desen's ANSI, ISO …, docs/adr/9372): no value.
                    None if c.typed.is_empty() => menu.header(c.label),
                    // An entry that opens a window (“Yazı stilleri…”, docs/adr/0183 §4), apart.
                    Some(command) => menu
                        .separator()
                        .item(c.label, Message::Run(command))
                        .icon(crate::icons::from_web(c.icon)),
                    None => {
                        let menu =
                            menu.radio(c.label, c.checked, Message::PromptChoice(key, c.typed));
                        // A hatch pattern's wide sample in its icon's place (docs/adr/0186 §11); a zoning use's
                        // colour before its name.
                        match (c.preview, c.icon) {
                            (Some(color), _) if color.starts_with('#') => {
                                menu.swatch(crate::view::hex_color(color))
                            }
                            (Some(name), _) => menu.preview(crate::icons::from_web(Some(name))),
                            (None, Some(name)) => menu.icon(crate::icons::from_web(Some(name))),
                            (None, None) => menu,
                        }
                    }
                })
        })
    }

    /// The right button went down on the drawing; with Shift, the snap menu opens.
    pub(crate) fn right_pressed(&mut self, at: Point) {
        // The drawing takes the keyboard from the layer tree.
        self.layers_keyboard = false;
        self.cad.blocks_panel.keyboard = false;
        self.cad.template_work.templates_panel.keyboard = false;
        self.cad.drawing_menu = self.modifiers.shift().then_some(Open {
            kind: Kind::Snap,
            at,
            grip: None,
        });
    }

    /// The right button has been held (the drawing area times it, viewport.rs):
    /// the menu of what is going on.
    pub(crate) fn right_held(&mut self, at: Point) {
        if self.cad.drawing_menu.is_some() {
            return;
        }
        self.open_drawing_menu(at);
    }

    /// The right button came up sooner than the hold: the menu of what is
    /// going on; Enter when the user chose it so or the step offers no option, never for a grip
    /// (docs/adr/0622 §6, 9509).
    pub(crate) fn right_clicked(&mut self, at: Point) -> Task<Message> {
        if self.cad.drawing_menu.is_some() {
            return Task::none();
        }
        if !self
            .field
            .as_ref()
            .is_some_and(|f| f.preview != kentos_interaction::InputPreview::Off)
        {
            self.field = None;
        }
        self.line_focused = false;
        if self.right_click_enters() && self.session.confirms() && !self.session.grip_active() {
            return self.confirm();
        }
        self.open_drawing_menu(at);
        Task::none()
    }

    /// Whether a right click is Enter: by the user's choice, or when the running step offers no option a menu would
    /// show (docs/adr/9509).
    fn right_click_enters(&self) -> bool {
        self.settings.bool(RIGHT_CLICK_ENTER)
            || self.session.is_running()
                && self
                    .prompt()
                    .options
                    .iter()
                    .all(|o| matches!(o.key, "Enter" | "Esc"))
    }

    /// The menu of what is going on, at `at`: a grip's while one is moved,
    /// the command's while one runs, the idle menu otherwise.
    fn open_drawing_menu(&mut self, at: Point) {
        let kind = if self.session.grip_active() {
            Kind::Grip
        } else if self.session.takes_text() {
            Kind::Command
        } else {
            Kind::Idle
        };
        let grip = self.grip_under(kind, at);
        self.cad.drawing_menu = Some(Open { kind, at, grip });
    }

    pub(crate) fn drawing_menu_event(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Closed => self.cad.drawing_menu = None,
            Event::SnapOnce(kind) => {
                self.set_snap_once(kind.map(OnceSnap::Kind));
            }
            Event::Grip(action) => {
                if let Some(grip) = self.cad.drawing_menu.take().and_then(|open| open.grip) {
                    return self.grip_action(grip, action);
                }
            }
        }
        Task::none()
    }

    /// A grip menu's item: a vertex or edge action through its command, Esnet
    /// heats the grip, a transform starts its tool and takes the grip as its
    /// first point (docs/adr/0279).
    pub(crate) fn grip_action(&mut self, grip: GripMenu, action: GripAction) -> Task<Message> {
        // Yay… and Kenar genişliği…: Kenar düzenle on the edge (docs/adr/0288).
        if action.segment_edit().is_some() {
            if let Some(tool) = self
                .with_tool(|_, cx| grip_menu::segment_tool(grip, action, cx))
                .flatten()
            {
                self.session.run(Box::new(tool));
                self.with_tool(|s, cx| s.activate(cx));
            }
            return Task::none();
        }
        if action.vertex_action().is_some() {
            self.with_tool(|_, cx| grip_menu::apply(grip, action, cx));
        } else if action == GripAction::Stretch {
            self.with_tool(|s, cx| s.heat_grip(grip.slot, grip.grip, grip.at, cx));
        } else if let Some(tool) = action.tool() {
            let task = self.start_tool(tool);
            if self.session.tool_id() == tool {
                self.with_tool(|s, cx| s.accept_point(grip.at, cx));
            }
            return task;
        }
        Task::none()
    }

    /// The grip menu's grip under `at`, for the idle menu.
    fn grip_under(&mut self, kind: Kind, at: Point) -> Option<GripMenu> {
        if kind != Kind::Idle {
            return None;
        }
        let screen = [f64::from(at.x), f64::from(at.y)];
        self.with_tool(|_, cx| grip_menu::at(screen, cx)).flatten()
    }

    /// The one-shot snap, while the command it was chosen in runs.
    pub(crate) fn snap_once(&self) -> Option<OnceSnap> {
        self.snap_once
            .filter(|(_, tool)| *tool == self.session.tool_id())
            .map(|(once, _)| once)
    }

    /// Sets the one-shot snap for the running command, or drops it.
    pub(crate) fn set_snap_once(&mut self, once: Option<OnceSnap>) {
        self.snap_once = once.map(|once| (once, self.session.tool_id()));
    }

    /// The open menu's items.
    pub(crate) fn drawing_menu_items(&self) -> Menu<Message> {
        match self.cad.drawing_menu.map(|open| open.kind) {
            Some(Kind::Snap) => {
                self.snap_menu(Menu::new().header("Tek seferlik kenet (sonraki tık)"))
            }
            Some(Kind::Command) => self.command_menu(),
            Some(Kind::Grip) => self.grip_mode_menu(),
            Some(Kind::Idle) | None => self.idle_menu(),
        }
    }

    /// A catalog command as a menu item: its title,
    /// icon and key, its check where it has one; dimmed where it cannot run.
    pub fn command_item(&self, menu: Menu<Message>, id: &'static str) -> Menu<Message> {
        let Some(command) = catalog().get(id) else {
            return menu;
        };
        let runs = command.standing == Standing::Runs && self.available(id);
        let on_press = runs.then_some(Message::Run(id));
        // Hakkında names the program: “KentOS Mimari hakkında”.
        let title = if id == "help.about" {
            format!("{} hakkında", crate::program::TITLE)
        } else {
            command.title.to_owned()
        };
        let menu = match self.checked(id) {
            Some(on) => menu.check(title, on, on_press),
            None => menu.item(title, on_press).icon(command.icon),
        };
        match crate::keymap::first_key(command) {
            Some(keys) => menu.shortcut(keys),
            None => menu,
        }
    }

    /// No command running, after the grip's actions
    /// when the menu opened over one.
    fn idle_menu(&self) -> Menu<Message> {
        let mut menu = Menu::new();
        if let Some(grip) = self.cad.drawing_menu.and_then(|open| open.grip) {
            menu = menu.header(grip.header());
            let own = grip.own_count();
            for (i, action) in grip.actions().into_iter().enumerate() {
                if i == own && own > 0 {
                    menu = menu.separator();
                }
                menu = menu
                    .item(
                        action.label(),
                        Message::Cad(crate::cad::Event::DrawingMenu(Event::Grip(action))),
                    )
                    .icon(crate::icons::from_web(Some(action.icon())));
            }
            menu = menu.separator();
        }
        // A building object's own tools first, under its tab's name (docs/adr/8017).
        if let Some((name, tools)) = self.building_tools() {
            menu = menu.header(name);
            // Özellikler closes the whole menu.
            menu = tools
                .into_iter()
                .filter(|id| *id != "view.properties")
                .fold(menu, |menu, id| self.command_item(menu, id));
            menu = menu.separator();
        }
        // The last object template by its name (docs/adr/0176 §3), else the last command.
        let template = self.last_template_name().map(str::to_owned);
        if let Some(last) = self.session.last() {
            let title = template.as_deref().unwrap_or_else(|| {
                catalog()
                    .get(&format!("tool.{last}"))
                    .map_or(last, |command| command.title)
            });
            menu = menu
                .item(format!("Yinele: {title}"), Message::Run("tool.repeat"))
                .shortcut("Enter");
        }
        // What was run and typed before, then the clipboard, isolation and the order in lists of their own; the edit menu
        // with a selection, the default menu without one (docs/adr/0622 §6, 9509).
        let recent = self.recent_menu();
        if !recent.is_empty() {
            menu = menu.submenu("Son girdiler", recent);
        }
        let list = |ids: &[&'static str]| {
            ids.iter().fold(Menu::new(), |menu, id| match *id {
                "-" => menu.separator(),
                id => self.command_item(menu, id),
            })
        };
        let web = |name: &str| crate::icons::from_web(Some(name));
        let clipboard = list(&[
            "edit.cut",
            "edit.copy",
            "edit.paste",
            "edit.pasteOriginal",
            "edit.pasteBlock",
        ]);
        let isolation = list(&[
            "view.isolateObjects",
            "view.endObjectIsolation",
            "-",
            "tool.layerIsolate",
            "layer.unisolate",
        ]);
        let mut menu = menu
            .separator()
            .submenu("Pano", clipboard)
            .icon(web("paste"))
            .submenu("Yalıt", isolation)
            .icon(web("layerIsolate"))
            .separator();
        if self.selection.is_empty() {
            menu = menu.append(list(&[
                "edit.undo",
                "edit.redo",
                "-",
                "tool.pan",
                "tool.zoomWindow",
                "view.zoomExtents",
                "view.previous",
                "-",
                "edit.selectAll",
                "edit.previousSelection",
            ]));
        } else {
            menu = menu
                .append(list(&[
                    "tool.erase",
                    "tool.move",
                    "tool.copy",
                    "tool.scale",
                    "tool.rotate",
                    "tool.mirror",
                ]))
                .separator()
                .submenu(
                    "Çizim sırası",
                    list(&[
                        "edit.bringToFront",
                        "edit.sendToBack",
                        "tool.drawOrderAbove",
                        "tool.drawOrderUnder",
                    ]),
                )
                .icon(web("bringToFront"))
                .separator()
                .append(list(&[
                    "tool.selectSimilar",
                    "edit.deselect",
                    "view.zoomSelection",
                ]));
        }
        if let Some(quick) = crate::properties::quick_select() {
            menu = self.command_item(menu, quick.id);
        }
        menu = menu.separator();
        let menu = self.command_item(menu, "text.findReplace");
        let menu = self.command_item(menu, "view.coords");
        // Last: the objects' Özellikler, or the program's settings.
        let menu = self.command_item(
            menu,
            if self.selection.is_empty() {
                "tools.options"
            } else {
                "view.properties"
            },
        );
        // What the extensions add to the drawing's menu (extensions/ribbon.rs, docs/adr/8057 §3).
        self.extension_menu(kentos_extensions::manifest::MenuTarget::Drawing, None, menu)
    }

    /// Son girdiler ▸: while a command runs what was typed to one, else the commands last run; the latest first.
    fn recent_menu(&self) -> Menu<Message> {
        if self.session.is_running() {
            return self.recent_typed.iter().fold(Menu::new(), |menu, text| {
                menu.item(text.clone(), Message::TypeAgain(text.clone()))
            });
        }
        self.recent_runs
            .iter()
            .take(RECENT)
            .fold(Menu::new(), |menu, id| self.command_item(menu, id))
    }

    /// The selection's building tab's name and its own tools (docs/adr/8017): the first panel after Seçim and
    /// Düzenle, as the ribbon shows it (a family's every tool), Özellikler last; none for any other selection.
    pub(crate) fn building_tools(&self) -> Option<(&'static str, Vec<&'static str>)> {
        let tab = self
            .selection_tab()
            .filter(|t| BUILDING_TABS.contains(&t.id))?;
        let panel = tab
            .panels
            .iter()
            .find(|p| p.label != "Seçim" && p.label != "Düzenle")?;
        let mut ids = Vec::new();
        for item in &panel.items {
            match item {
                Item::Command { id, .. } => ids.push(*id),
                Item::Split { entries, .. } => ids.extend(entries.iter().map(|e| e.id)),
                Item::Menu { ids: menu, .. } => ids.extend(menu.iter().copied()),
                Item::Builtin(_) => {}
            }
        }
        // Özellikler closes the section on every building object (the ribbon puts it first on most tabs):
        // the object's own tools lead.
        if let Some(at) = ids.iter().position(|id| *id == "view.properties") {
            let properties = ids.remove(at);
            ids.push(properties);
        }
        (!ids.is_empty()).then_some((tab.label, ids))
    }

    /// A grip being moved (docs/adr/0622 §6; the grip menu): its
    /// modes and their options as the prompt offers them, then Bırak (the
    /// grip goes back, Esc) and the one-shot snaps; never the grip dropped
    /// at the pointer.
    fn grip_mode_menu(&self) -> Menu<Message> {
        let prompt = self.prompt();
        let mut menu = Menu::new().header(prompt.title().unwrap_or_else(|| "Tutamaç".to_owned()));
        for option in prompt
            .options
            .iter()
            .filter(|o| o.key != "Enter" && o.key != "Esc")
        {
            let label = match &option.value {
                Some(value) => format!("{}: {value}", option.label),
                None => option.label.to_owned(),
            };
            menu = menu
                .item(label, Message::PromptOption(option.key))
                .shortcut(option.key);
        }
        menu.separator()
            .item("Bırak", Message::Run("tool.cancel"))
            .icon(Icon::Close)
            .shortcut("Esc")
            .separator()
            .submenu("Tek seferlik kenet", self.snap_menu(Menu::new()))
            .icon(crate::icons::from_web(Some("snap")))
    }

    /// The command menu's confirm row: Enter may finish picking, advance a stage, or apply a fence without leaving the
    /// command; the tool's own words for that action, else Onayla / bitir.
    fn confirm_label(&self) -> String {
        self.prompt()
            .options
            .iter()
            .find(|option| option.key == "Enter")
            .map_or_else(
                || "Onayla / bitir".to_owned(),
                |option| match &option.value {
                    Some(value) => format!("{}: {value}", option.label),
                    None => option.label.to_owned(),
                },
            )
    }

    /// A running command's step as the command line shows it, a right click as it really works (UR-015). Unless a quick right click is Enter, a right click opens this menu, so “sağ
    /// tıklayın” reads “Enter'a basın (ya da sağ tık › Onayla / bitir)”, the menu's own row named.
    pub(crate) fn step_words(&self, text: &str) -> String {
        // The shortcuts in the platform's spelling (UR-016): ⌘Enter on macOS, as the editors beside it say.
        let text = crate::keys::shown(text);
        if self.right_click_enters() || !text.contains("sağ tık") {
            return text;
        }
        right_click_words(&text, &self.confirm_label())
    }

    /// A command running.
    fn command_menu(&self) -> Menu<Message> {
        let prompt = self.prompt();
        let confirm = self.confirm_label();
        let draft = self
            .field
            .as_ref()
            .filter(|f| f.preview != kentos_interaction::InputPreview::Off);
        let invalid = draft.is_some_and(|f| f.preview == kentos_interaction::InputPreview::Invalid);
        let confirm = match draft {
            Some(_) if invalid => "Önce değeri düzeltin".to_owned(),
            Some(f) if !f.text.trim().is_empty() => format!("Uygula: {}", f.text.trim()),
            _ => confirm,
        };
        let mut menu = Menu::new()
            .header(prompt.title().unwrap_or_else(|| "Komut".to_owned()))
            .item(confirm, (!invalid).then_some(Message::Run("tool.confirm")))
            .icon(Icon::Check)
            .shortcut("Enter")
            .item("İptal", Message::Run("tool.cancel"))
            .icon(Icon::Close)
            .shortcut("Esc");
        let recent = self.recent_menu();
        if !recent.is_empty() {
            menu = menu.submenu("Son girdiler", recent);
        }
        let mut menu = menu.separator();
        for option in prompt
            .options
            .iter()
            .filter(|o| o.key != "Enter" && o.key != "Esc")
        {
            let label = match &option.value {
                Some(value) => format!("{}: {value}", option.label),
                None => option.label.to_owned(),
            };
            // An option that offers values (Yazı's Hiza, docs/adr/0145 §6) opens them as a submenu.
            menu = match self.choice_menu(option.key) {
                Some(choices) => menu.submenu(label, choices),
                None => menu
                    .item(label, Message::PromptOption(option.key))
                    .shortcut(option.key),
            };
        }
        let mut menu = menu.separator();
        if self.session.can_calc_point() {
            menu = menu
                .submenu("Nokta hesapla", crate::point_calc::calc_menu())
                .icon(crate::icons::from_web(Some("calc")));
        }
        let mut menu = menu
            .submenu("Tek seferlik kenet", self.snap_menu(Menu::new()))
            .icon(crate::icons::from_web(Some("snap")));
        // The digitizing locks (docs/adr/0166 §6), while a command takes
        // points: a reference point may come before the first corner (§5).
        if self.session.takes_points() {
            menu = menu
                .submenu("Kilit", self.lock_menu())
                .icon(crate::icons::from_web(Some("lock")));
        }
        [
            "draft.snap",
            "draft.ortho",
            "draft.rightAngle",
            "draft.polar",
            "draft.tracking",
            "-",
            "tool.pan",
            "tool.zoomWindow",
            "view.zoomExtents",
        ]
        .into_iter()
        .fold(menu, |menu, id| match id {
            "-" => menu.separator(),
            id => self.command_item(menu, id),
        })
    }

    /// Kilit ▸: the locks for the next point.
    fn lock_menu(&self) -> Menu<Message> {
        let mut menu = self.command_item(Menu::new(), "draft.lock.length");
        let angle = format!("{} kilidi…", self.format().direction_name());
        let on_press = self
            .available("draft.lock.angle")
            .then_some(Message::Run("draft.lock.angle"));
        if let Some(command) = catalog().get("draft.lock.angle") {
            menu = menu.item(angle, on_press).icon(command.icon);
        }
        let menu = self.command_item(menu, "draft.lock.deflection");
        // The coordinates under the project's axis names (docs/adr/0267 §1).
        let format = self.format();
        let mut menu = menu;
        for (id, label) in [
            ("draft.lock.east", format.east_label()),
            ("draft.lock.north", format.north_label()),
        ] {
            let on_press = self.available(id).then_some(Message::Run(id));
            if let Some(command) = catalog().get(id) {
                menu = menu
                    .item(format!("{label} kilidi…"), on_press)
                    .icon(command.icon);
            }
        }
        let menu = self.command_item(menu, "draft.lock.parallel");
        let menu = self.command_item(menu, "draft.lock.perpendicular");
        let menu = self.command_item(menu, "draft.lock.reference");
        let menu = self
            .command_item(menu, "draft.lock.construction")
            .separator();
        let menu = self.command_item(menu, "draft.lock.keep");
        self.command_item(menu, "draft.lock.clear")
    }

    /// The one-shot snaps, after `menu`'s header.
    fn snap_menu(&self, menu: Menu<Message>) -> Menu<Message> {
        let current = self.snap_once();
        let menu = SNAP_ORDER
            .into_iter()
            .fold(menu, |menu, kind| {
                menu.check(
                    snap_label(kind),
                    current == Some(OnceSnap::Kind(kind)),
                    Message::Cad(crate::cad::Event::DrawingMenu(Event::SnapOnce(Some(kind)))),
                )
                .icon(snap_icon(kind))
            })
            .separator();
        self.snap_menu_points(menu)
            .item("Kenet ayarları…", Message::Run("tools.options"))
            .icon(crate::icons::from_web(Some("settings")))
    }

    /// The one-shot menu's points that are not snaps (docs/adr/0270 §3, the Shift+right menu): Geçici
    /// izleme noktası, Referans noktası (a point given from a base) and İki nokta ortası (the point calculator's), while a
    /// command takes points.
    fn snap_menu_points(&self, menu: Menu<Message>) -> Menu<Message> {
        if !self.session.takes_points() {
            return menu;
        }
        let menu = self.command_item(menu, "draft.trackPoint");
        let menu = self.command_item(menu, "draft.lock.reference");
        if !self.session.can_calc_point() {
            return menu.separator();
        }
        menu.item(
            "İki nokta ortası",
            Message::PointCalc(kentos_interaction::point_calc::CalcKind::Mid),
        )
        .icon(crate::icons::from_web(Some("calcMid")))
        .separator()
    }
}

/// “sağ tıklayın”, “Enter ya da sağ tıkla …” and “Enter ya da sağ tık …” when a right click opens the command menu:
/// Enter first, the menu's row `confirm` after the right click.
fn right_click_words(text: &str, confirm: &str) -> String {
    const MARK: &str = "\u{1}";
    text.replace("Enter ya da sağ tıkla ", MARK)
        .replace("Enter ya da sağ tık ", &format!("{MARK}{MARK}"))
        .replace(
            "sağ tıklayın",
            &format!("Enter'a basın (ya da sağ tık › {confirm})"),
        )
        .replace(
            &format!("{MARK}{MARK}"),
            &format!("Enter (ya da sağ tık › {confirm}) "),
        )
        .replace(MARK, &format!("Enter (ya da sağ tık › {confirm}) ile "))
}

#[cfg(test)]
mod tests {

    /// UR-015: a right click that opens the menu is said as it works, the menu's row named; Enter first.
    #[test]
    fn a_right_click_is_said_as_the_menu_takes_it() {
        let c = "Onayla / bitir";
        assert_eq!(
            super::right_click_words("merkez tamam; uygulamak için sağ tıklayın", c),
            "merkez tamam; uygulamak için Enter'a basın (ya da sağ tık › Onayla / bitir)"
        );
        assert_eq!(
            super::right_click_words("seçin, Enter ya da sağ tıkla tarayın", c),
            "seçin, Enter (ya da sağ tık › Onayla / bitir) ile tarayın"
        );
        assert_eq!(
            super::right_click_words("Enter ya da sağ tık bitirir", c),
            "Enter (ya da sağ tık › Onayla / bitir) bitirir"
        );
        assert_eq!(
            super::right_click_words("bir noktaya tıklayın", c),
            "bir noktaya tıklayın"
        );
    }

    /// UR-015's pictures (`.run/gui-evidence/kullanim-UR-015/`): Dikme in, its line picked, the step saying Enter and
    /// the menu's row, light and dark:
    ///
    /// ```text
    /// RUST_MIN_STACK=67108864 cargo test -p kentos-desktop --lib drawing_menus::tests::right_click_screens -- --ignored --nocapture
    /// ```
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn right_click_screens() {
        use crate::app::{App, Message};
        use crate::tools_scenes::{E, N, Objects, click, open, run};
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-UR-015");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
            let (mut app, _) = App::boot(None);
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            let mut o = Objects::new();
            o.line("cizim", [0.0, 0.0], [20.0, 0.0]);
            open(&mut app, o);
            app.draft.snap = false;
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: E - 2.0,
                    min_y: N - 6.0,
                    max_x: E + 22.0,
                    max_y: N + 6.0,
                },
                24.0,
            );
            run(&mut app, "tool.perpIn");
            click(&mut app, [10.0, 0.0]);
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                .expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("sag-tik-istemi-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
        }
    }

    /// UR-016's pictures (`.run/gui-evidence/kullanim-UR-016/`): Çok satırlı yazı's editor open, its hint and the
    /// command line saying the same shortcut, light and dark.
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn paragraph_shortcut_screens() {
        use crate::app::{App, Message};
        use crate::tools_scenes::{E, N, Objects, click, open, run};
        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../.run/gui-evidence/kullanim-UR-016");
        std::fs::create_dir_all(&out).expect("a folder");
        for (theme, name) in [("light", "acik"), ("dark", "koyu")] {
            let (mut app, _) = App::boot(None);
            let _ = app
                .settings
                .choose(&[("appearance.theme", serde_json::Value::from(theme))]);
            app.apply_settings();
            open(&mut app, Objects::new());
            app.draft.snap = false;
            app.viewport.camera.fit(
                &kentos_render_wgpu::Bounds {
                    min_x: E - 2.0,
                    min_y: N - 6.0,
                    max_x: E + 22.0,
                    max_y: N + 6.0,
                },
                24.0,
            );
            run(&mut app, "tool.mtext");
            click(&mut app, [2.0, 3.0]);
            click(&mut app, [14.0, -3.0]);
            let mut snapshot = kentos_ui::snapshot::Snapshot::new(iced::Size::new(1440.0, 900.0))
                .expect("a renderer");
            let mut update = |app: &mut App, m: Message| {
                let _ = app.update(m);
            };
            snapshot.settle(&mut app, App::view, &mut update);
            let file = out.join(format!("cok-satirli-yazi-{name}.png"));
            snapshot
                .render(app.view(), &app.theme())
                .save(&file)
                .expect("writes");
            println!("{}", file.display());
        }
    }

    /// UR-015: the command line says it by the user's choice: with a quick right click as Enter, as the tool wrote it.
    #[test]
    fn the_command_line_says_a_right_click_by_the_users_choice() {
        let mut app = crate::files_testing::app_with_drawing();
        assert_eq!(
            app.step_words("uygulamak için sağ tıklayın"),
            "uygulamak için Enter'a basın (ya da sağ tık › Onayla / bitir)"
        );
        let _ = app
            .settings
            .choose(&[(super::RIGHT_CLICK_ENTER, serde_json::Value::Bool(true))]);
        assert_eq!(
            app.step_words("uygulamak için sağ tıklayın"),
            "uygulamak için sağ tıklayın"
        );
    }

    /// UR-016: a step's shortcut in the platform's spelling, the same the paragraph editor's hint uses.
    #[test]
    fn a_steps_shortcut_reads_as_the_platform_writes_it() {
        let app = crate::files_testing::app_with_drawing();
        let step = app.step_words("Enter yeni satır, Ctrl+Enter ya da Tamam ekler, Esc vazgeçer");
        assert_eq!(
            step,
            crate::keys::shown("Enter yeni satır, Ctrl+Enter ya da Tamam ekler, Esc vazgeçer")
        );
        if cfg!(target_os = "macos") {
            assert!(step.contains("⌘Enter ya da Tamam ekler"), "{step}");
        }
        assert!(
            crate::keys::shown("Ctrl+Enter: ekle · Esc: vazgeç").starts_with(
                if cfg!(target_os = "macos") {
                    "⌘Enter"
                } else {
                    "Ctrl+Enter"
                }
            )
        );
    }
    use iced::Point;
    use kentos_interaction::SnapKind;

    use super::{Event, Kind, OnceSnap};
    use crate::app::{App, Message};
    use crate::files_testing::app_with_drawing;
    use crate::viewport;

    fn view(app: &mut App, event: viewport::Event) {
        let _ = app.update(Message::Viewport(event));
    }

    #[test]
    fn a_right_click_opens_the_menu_of_what_is_going_on() {
        let mut app = app_with_drawing();
        let at = Point::new(300.0, 200.0);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Idle));
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
        assert!(app.cad.drawing_menu.is_none());
        // A command running: its menu, the command goes on (docs/adr/0622 §6).
        // Daire asks with options (2 nokta, 3 nokta): they are in the menu.
        let _ = app.update(Message::Run("tool.circle"));
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Command));
        assert!(app.session.is_running(), "a right click is no Enter");
        let menu = format!("{:?}", app.drawing_menu_items());
        assert!(
            menu.contains("Onayla / bitir") && menu.contains("İptal"),
            "{menu}"
        );
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
        let _ = app.update(Message::Run("tool.cancel"));
        // Çizgi's first point has no option: Enter is all there is to choose, and a right click is it (docs/adr/9509).
        let _ = app.update(Message::Run("tool.line"));
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        assert!(app.cad.drawing_menu.is_none());
        assert!(!app.session.is_running());
        // The time-sensitive right click, chosen: a quick click is Enter with options too.
        let _ = app.update(Message::Run("tool.circle"));
        let _ = app
            .settings
            .choose(&[(super::RIGHT_CLICK_ENTER, serde_json::Value::Bool(true))]);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        assert!(app.cad.drawing_menu.is_none());
        assert!(
            !app.session.is_running(),
            "Enter with no point leaves the tool"
        );
    }

    /// UR2-001: Çizgi's two points, a right click and the menu's Bitir, clicked through the window's own widgets: the
    /// menu closes at one click, the tool leaves, and the next click on the new line selects it (no second chain).
    #[test]
    fn bitir_in_the_menu_ends_the_line_and_the_next_click_selects_it() {
        use iced::Size;
        use kentos_ui::snapshot::{Input, Snapshot};

        let mut app = app_with_drawing();
        let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0)).expect("a renderer");
        let mut update = |app: &mut App, message| {
            let _ = app.update(message);
        };
        snapshot.settle(&mut app, App::view, &mut update);
        let area = app.viewport.bounds;
        let screen = |x: f32, y: f32| Point::new(area.x + area.width * x, area.y + area.height * y);
        let count = |app: &App| app.document.as_ref().map_or(0, |d| d.model.len());
        let _ = app.update(Message::Run("tool.line"));
        let (a, b) = (screen(0.30, 0.12), screen(0.50, 0.12));
        for at in [a, b] {
            snapshot.input(&mut app, App::view, &mut update, Input::Click(at));
        }
        let lines = count(&app);
        snapshot.input(&mut app, App::view, &mut update, Input::RightClick(b));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Command));
        crate::files_testing::evidence(&mut snapshot, &app, "ur2-001", "1-menu");
        // The menu's Bitir, beside the pointer (the command line's chip says Bitir too).
        let bitir = crate::files_testing::find_texts(&mut snapshot, &app, "Bitir")
            .into_iter()
            .min_by(|p, q| {
                (p.center().y - b.y)
                    .abs()
                    .total_cmp(&(q.center().y - b.y).abs())
            })
            .expect("the menu's Bitir");
        snapshot.input(
            &mut app,
            App::view,
            &mut update,
            Input::Click(bitir.center()),
        );
        assert!(app.cad.drawing_menu.is_none(), "one click closes the menu");
        assert!(!app.session.is_running(), "Bitir leaves the tool");
        assert_eq!(count(&app), lines, "the menu's click drew nothing");
        let middle = Point::new((a.x + b.x) / 2.0, a.y);
        snapshot.input(&mut app, App::view, &mut update, Input::Click(middle));
        assert_eq!(count(&app), lines, "no second chain began");
        assert_eq!(app.selection.ids().len(), 1, "the new line is selected");
        crate::files_testing::evidence(&mut snapshot, &app, "ur2-001", "2-secildi");
        let picked = app
            .document
            .as_ref()
            .unwrap()
            .model
            .get(app.selection.ids()[0])
            .map(|e| e.kind());
        assert_eq!(picked, Some("line"));
    }

    #[test]
    fn the_menu_names_the_enter_action_of_the_current_move_stage() {
        use kentos_domain::Slot;

        fn menu(app: &mut App) -> String {
            // The menu itself: a right click is Enter where Enter is all the step takes (docs/adr/9509).
            app.open_drawing_menu(Point::new(300.0, 200.0));
            let text = format!("{:?}", app.drawing_menu_items());
            let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
            text
        }

        let mut app = app_with_drawing();
        let revision = app.document.as_ref().unwrap().model.revision();
        let _ = app.update(Message::Run("tool.move"));
        assert!(menu(&mut app).contains("Bitir"));
        // Pick a real parcel corner through the viewport, as a mouse does.
        let parcel = Slot(4);
        app.spatial.sync(&app.document.as_ref().unwrap().model);
        let corner = app.spatial.grips(&[parcel])[0].points[0];
        let [x, y] = app.viewport.camera.world_to_screen(corner);
        let at = Point::new(x as f32, y as f32);
        view(&mut app, viewport::Event::Pressed(at));
        view(&mut app, viewport::Event::Released(at));
        assert_eq!(app.selection.ids(), &[parcel]);
        assert!(menu(&mut app).contains("Seçimi tamamla"));
        // One menu action completes picking; it must not move the object.
        let _ = app.update(Message::Run("tool.confirm"));
        assert!(app.session.is_running());
        assert!(menu(&mut app).contains("Koordinat farkı gir"));
        let _ = app.update(Message::Run("tool.confirm"));
        assert!(menu(&mut app).contains("İşlem yapmadan bitir"));
        let _ = app.update(Message::Run("tool.confirm"));
        assert!(!app.session.is_running());
        assert_eq!(app.document.as_ref().unwrap().model.revision(), revision);

        // At the second point Enter takes the first as the displacement, not the pointer's place.
        let _ = app.update(Message::Run("tool.move"));
        view(&mut app, viewport::Event::Pressed(at));
        view(&mut app, viewport::Event::Released(at));
        let _ = app.update(Message::Run("tool.confirm"));
        view(&mut app, viewport::Event::Pressed(at));
        view(&mut app, viewport::Event::Released(at));
        assert!(menu(&mut app).contains("İlk noktayı yer değiştirme say"));
        let _ = app.update(Message::Run("tool.confirm"));
        assert!(!app.session.is_running());
        assert_eq!(
            app.memory.last_displacement.map(|d| (d[0], d[1])),
            app.session.last_point().map(|p| (p.x, p.y))
        );
    }

    #[test]
    fn the_confirm_menu_shows_the_radius_it_will_apply_once() {
        use kentos_domain::Slot;

        // The sample parcel has curved edges; this acceptance uses the
        // interaction fixture's rectangle, whose adjacent sides are straight.
        let snapshot = kentos_commands::DocumentSnapshotV1::from_json(include_str!(
            "../../../../fixtures/interaction/v1/objects.kcad"
        ))
        .unwrap();
        let doc = crate::document::Document::new(snapshot, None).unwrap();
        let (mut app, _) = App::boot(None);
        let _ = app.update(Message::Opened(Some(Ok(Box::new(doc)))));
        let parcel = Slot(4);
        let doc = &app.document.as_ref().unwrap().model;
        let before = doc.get(parcel).cloned();
        let revision = doc.revision();
        app.spatial.sync(doc);
        let corner = app.spatial.grips(&[parcel])[0].points[0];
        let [x, y] = app.viewport.camera.world_to_screen(corner);
        let at = Point::new(x as f32, y as f32);
        let _ = app.update(Message::Run("tool.fillet"));
        view(&mut app, viewport::Event::Pressed(at));
        view(&mut app, viewport::Event::Released(at));
        // Known only now: a radius known at the click is applied by the click.
        app.memory.fillet_radius = Some(1.0);
        view(&mut app, viewport::Event::Moved(at));
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        let menu = format!("{:?}", app.drawing_menu_items());
        assert!(menu.contains("Son yarıçap: 1.000 m"), "{menu}");
        assert_eq!(app.document.as_ref().unwrap().model.revision(), revision);
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
        let _ = app.update(Message::Run("tool.confirm"));
        assert_ne!(
            app.document.as_ref().unwrap().model.get(parcel),
            before.as_ref()
        );
        assert!(
            app.session
                .prompt()
                .step
                .starts_with("köşeyi ya da sırayla")
        );
        let _ = app.update(Message::Run("tool.cancel"));
        let _ = app.update(Message::Run("edit.undo"));
        assert_eq!(
            app.document.as_ref().unwrap().model.get(parcel),
            before.as_ref()
        );
    }

    /// A grip being moved (the owner's report, 23 October 2026): a right
    /// click opens the grip's menu and the grip stays where it was until a
    /// point is given; never dropped where the pointer is, even with the
    /// quick right click as Enter.
    #[test]
    fn a_right_click_never_drops_a_moved_grip_at_the_pointer() {
        use kentos_domain::Slot;
        use kentos_interaction::grip_menu::GripAction;

        fn corner(app: &App) -> Option<(f64, f64)> {
            match app.document.as_ref().and_then(|d| d.model.get(Slot(4))) {
                Some(kentos_commands::Entity::Polygon(p)) => p.pts.first().map(|v| (v.x, v.y)),
                _ => None,
            }
        }
        for quick_enter in [false, true] {
            let mut app = app_with_drawing();
            let _ = app.settings.choose(&[(
                super::RIGHT_CLICK_ENTER,
                serde_json::Value::Bool(quick_enter),
            )]);
            let parcel = Slot(4);
            app.selection.set([parcel]);
            let doc = app.document.as_ref().expect("open");
            app.spatial.sync(&doc.model);
            let first = app.spatial.grips(&[parcel])[0].points[0];
            let [x, y] = app.viewport.camera.world_to_screen(first);
            let on_grip = Point::new(x as f32, y as f32);
            let before = corner(&app);
            // Esnet from the grip's menu: the grip turns hot and follows the pointer.
            view(&mut app, viewport::Event::RightPressed(on_grip));
            view(&mut app, viewport::Event::RightClick(on_grip));
            let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Grip(
                GripAction::Stretch,
            ))));
            assert!(app.session.grip_active(), "the grip is hot");
            let elsewhere = Point::new(on_grip.x + 60.0, on_grip.y + 40.0);
            view(&mut app, viewport::Event::Moved(elsewhere));
            view(&mut app, viewport::Event::RightPressed(elsewhere));
            view(&mut app, viewport::Event::RightClick(elsewhere));
            assert_eq!(
                app.cad.drawing_menu.map(|m| m.kind),
                Some(Kind::Grip),
                "{quick_enter}"
            );
            assert_eq!(
                corner(&app),
                before,
                "the grip is not dropped at the pointer"
            );
            assert!(app.session.grip_active(), "the grip is still hot");
            // Its menu: the modes and Bırak, not Onayla.
            let menu = format!("{:?}", app.drawing_menu_items());
            assert!(menu.contains("Bırak") && !menu.contains("Onayla"), "{menu}");
            // Bırak: the grip goes back, nothing written.
            let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
            let _ = app.update(Message::Run("tool.cancel"));
            assert!(!app.session.grip_active());
            assert_eq!(corner(&app), before);
        }
    }

    /// A quick right click on a grip of the selected parcel opens the idle
    /// menu with the grip's actions first; Köşeyi
    /// sil takes the corner away in one step, “Köşe sil”. Away from the
    /// grips, the plain idle menu.
    #[test]
    fn a_right_click_on_a_grip_offers_its_actions() {
        use kentos_domain::Slot;
        use kentos_interaction::grip_menu::GripAction;

        fn corners(app: &App) -> usize {
            match app.document.as_ref().and_then(|d| d.model.get(Slot(4))) {
                Some(kentos_commands::Entity::Polygon(p)) => p.pts.len(),
                _ => 0,
            }
        }
        let mut app = app_with_drawing();
        let parcel = Slot(4);
        app.selection.set([parcel]);
        let doc = app.document.as_ref().expect("open");
        app.spatial.sync(&doc.model);
        let corner = app.spatial.grips(&[parcel])[0].points[0];
        let [x, y] = app.viewport.camera.world_to_screen(corner);
        let at = Point::new(x as f32, y as f32);
        let before = corners(&app);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        let open = app.cad.drawing_menu.expect("a menu");
        assert_eq!(open.kind, Kind::Idle);
        assert_eq!(open.grip.map(|g| g.header()).as_deref(), Some("Köşe 1"));
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Grip(
            GripAction::RemoveVertex,
        ))));
        assert!(app.cad.drawing_menu.is_none());
        assert_eq!(corners(&app), before - 1);
        assert_eq!(crate::files_testing::last_said(&app), "Köşe sil: tamam.");
        let doc = app.document.as_mut().expect("open");
        assert_eq!(doc.model.undo().as_deref(), Some("Köşe sil"));

        let away = Point::new(5.0, 5.0);
        view(&mut app, viewport::Event::RightPressed(away));
        view(&mut app, viewport::Event::RightClick(away));
        assert_eq!(
            app.cad.drawing_menu.map(|m| (m.kind, m.grip)),
            Some((Kind::Idle, None))
        );
    }

    /// Every grip offers Esnet and the transforms after its own actions
    /// (docs/adr/0279): Taşı starts the move tool with the grip as its base
    /// point, so the next point moves the selection from the grip; Esnet heats
    /// the grip, so the next point places that corner alone.
    #[test]
    fn a_grip_takes_the_transforms_with_itself_as_the_base_point() {
        use kentos_domain::Slot;
        use kentos_interaction::Vec2;
        use kentos_interaction::grip_menu::GripAction;

        fn first(app: &App) -> (f64, f64, usize) {
            match app.document.as_ref().and_then(|d| d.model.get(Slot(4))) {
                Some(kentos_commands::Entity::Polygon(p)) => (p.pts[0].x, p.pts[0].y, p.pts.len()),
                _ => (0.0, 0.0, 0),
            }
        }
        let mut app = app_with_drawing();
        let parcel = Slot(4);
        app.selection.set([parcel]);
        let doc = app.document.as_ref().expect("open");
        app.spatial.sync(&doc.model);
        let corner = app.spatial.grips(&[parcel])[0].points[0];
        let [x, y] = app.viewport.camera.world_to_screen(corner);
        let at = Point::new(x as f32, y as f32);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        let grip = app.cad.drawing_menu.and_then(|m| m.grip).expect("the grip");
        assert_eq!(grip.own_count(), 1);
        assert_eq!(
            grip.actions()[1..],
            [
                GripAction::Stretch,
                GripAction::Move,
                GripAction::Rotate,
                GripAction::Scale,
                GripAction::Mirror
            ]
        );
        let (x0, y0, n) = first(&app);
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Grip(
            GripAction::Move,
        ))));
        assert_eq!(app.session.tool_id(), "move");
        let to = Vec2::new(corner.x + 2.0, corner.y - 1.0);
        app.with_tool(|s, cx| s.accept_point(to, cx));
        assert_eq!(first(&app), (x0 + 2.0, y0 - 1.0, n));
        assert!(
            !app.session.is_running(),
            "one move, then back to selecting"
        );

        // Esnet: the grip turns hot; the next point is the corner's new place.
        app.selection.set([parcel]);
        let doc = app.document.as_ref().expect("open");
        app.spatial.sync(&doc.model);
        let corner = app.spatial.grips(&[parcel])[0].points[0];
        let [x, y] = app.viewport.camera.world_to_screen(corner);
        let at = Point::new(x as f32, y as f32);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightClick(at));
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Grip(
            GripAction::Stretch,
        ))));
        let to = Vec2::new(corner.x - 3.0, corner.y);
        app.with_tool(|s, cx| s.accept_point(to, cx));
        assert_eq!(first(&app), (corner.x - 3.0, corner.y, n));
    }

    #[test]
    fn held_it_opens_the_command_menu_and_shift_the_snap_menu() {
        let mut app = app_with_drawing();
        let at = Point::new(300.0, 200.0);
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightHeld(at));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Idle));
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
        let _ = app.update(Message::Run("tool.line"));
        view(&mut app, viewport::Event::RightPressed(at));
        view(&mut app, viewport::Event::RightHeld(at));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Command));
        assert!(app.session.is_running(), "held, it is no Enter");
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(Event::Closed)));
        app.modifiers = iced::keyboard::Modifiers::SHIFT;
        view(&mut app, viewport::Event::RightPressed(at));
        assert_eq!(app.cad.drawing_menu.map(|m| m.kind), Some(Kind::Snap));
    }

    #[test]
    fn a_one_shot_snap_lasts_for_the_next_press_of_its_command() {
        let mut app = app_with_drawing();
        let _ = app.update(Message::Run("tool.line"));
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(
            Event::SnapOnce(Some(SnapKind::Midpoint)),
        )));
        assert_eq!(app.snap_once(), Some(OnceSnap::Kind(SnapKind::Midpoint)));
        view(&mut app, viewport::Event::Pressed(Point::new(300.0, 200.0)));
        assert_eq!(app.snap_once(), None, "a left press drops it");
        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(
            Event::SnapOnce(Some(SnapKind::Center)),
        )));
        let _ = app.update(Message::Run("tool.circle"));
        assert_eq!(app.snap_once(), None, "another command drops it");
    }
}

/// Pictures for the owner: the idle menu, the command menu (Çizgi running),
/// the one-shot snap menu and its chip in the command line, the grip menu
/// over the selected parcel's first corner and its first edge's middle, and
/// Kilit ▸ (Çoklu çizgi after its first point, docs/adr/0166 §6);
/// `.run/shots/sag-tik-*`.
/// `cargo test -p kentos-desktop drawing_menus::screens -- --ignored --nocapture`
#[cfg(test)]
#[test]
#[ignore = "pictures for the owner, run by hand"]
fn screens() {
    use iced::Size;
    use kentos_ui::snapshot::{Input, Snapshot};

    let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
    std::fs::create_dir_all(&out).expect("a folder for the pictures");
    for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
        for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
            for name in [
                "bosta",
                "komut",
                "kenet",
                "sonraki-tik",
                "tutamac-kose",
                "tutamac-kenar",
                "kilit",
            ] {
                let mut app = crate::files_testing::app_with_drawing();
                let _ = app
                    .settings
                    .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                app.apply_settings();
                let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                let mut update = |app: &mut App, message| {
                    let _ = app.update(message);
                };
                snapshot.settle(&mut app, App::view, &mut update);
                let area = app.viewport.bounds;
                let at = Point::new(area.width * 0.45, area.height * 0.35);
                match name {
                    "bosta" => {
                        // A line drawn first, so Yinele names it.
                        let _ = app.update(Message::Run("tool.line"));
                        let _ = app.update(Message::Run("tool.cancel"));
                        let screen = Point::new(area.x + at.x, area.y + at.y);
                        snapshot.input(&mut app, App::view, &mut update, Input::RightClick(screen));
                    }
                    "komut" => {
                        let _ = app.update(Message::Run("tool.line"));
                        app.right_held(at);
                    }
                    "kilit" => {
                        // Çoklu çizgi with its first point, so that the locks
                        // can be had; the command menu held open and Kilit
                        // reached from its foot with the keys (Zoom extents,
                        // the five drafting aids, then Kilit) and opened.
                        let _ = app.update(Message::Run("tool.polyline"));
                        let first = Point::new(at.x - 160.0, at.y + 80.0);
                        for event in [
                            crate::viewport::Event::Moved(first),
                            crate::viewport::Event::Pressed(first),
                            crate::viewport::Event::Released(first),
                        ] {
                            let _ = app.update(Message::Viewport(event));
                        }
                        app.right_held(at);
                        snapshot.settle(&mut app, App::view, &mut update);
                        use iced::keyboard::key::Named;
                        for _ in 0..7 {
                            snapshot.input(
                                &mut app,
                                App::view,
                                &mut update,
                                Input::Key(Named::ArrowUp),
                            );
                        }
                        snapshot.input(
                            &mut app,
                            App::view,
                            &mut update,
                            Input::Key(Named::ArrowRight),
                        );
                    }
                    "kenet" => {
                        let _ = app.update(Message::Run("tool.line"));
                        app.modifiers = iced::keyboard::Modifiers::SHIFT;
                        app.right_pressed(at);
                        app.modifiers = iced::keyboard::Modifiers::default();
                    }
                    "tutamac-kose" | "tutamac-kenar" => {
                        // The parcel selected; a right click on its first
                        // corner's grip or on its first edge's middle one
                        // (its corners' grips come first, then the middles).
                        let parcel = kentos_domain::Slot(4);
                        app.selection.set([parcel]);
                        let doc = app.document.as_ref().expect("open");
                        let Some(kentos_commands::Entity::Polygon(p)) = doc.model.get(parcel)
                        else {
                            panic!("the parcel");
                        };
                        let corners = p.pts.len();
                        app.spatial.sync(&doc.model);
                        let grips = app.spatial.grips(&[parcel])[0].points.clone();
                        let grip = if name == "tutamac-kose" {
                            grips[0]
                        } else {
                            grips[corners]
                        };
                        let [x, y] = app.viewport.camera.world_to_screen(grip);
                        let screen = Point::new(area.x + x as f32, area.y + y as f32);
                        snapshot.input(&mut app, App::view, &mut update, Input::RightClick(screen));
                        assert!(
                            app.cad.drawing_menu.is_some_and(|m| m.grip.is_some()),
                            "{name}: the grip menu opens"
                        );
                    }
                    _ => {
                        let _ = app.update(Message::Run("tool.line"));
                        let _ = app.update(Message::Cad(crate::cad::Event::DrawingMenu(
                            Event::SnapOnce(Some(SnapKind::Intersection)),
                        )));
                    }
                }
                snapshot.settle(&mut app, App::view, &mut update);
                let file = out.join(format!("sag-tik-{name}-{width}x{height}{suffix}.png"));
                snapshot
                    .render(app.view(), &app.theme())
                    .save(&file)
                    .expect("writes the picture");
                println!("{}", file.display());
            }
        }
    }
}
