//! Sekmeli yuva: panellerin kenarlara yerleştiği, sekmelerle aynı yeri
//! paylaştığı ve sürükleyerek yeniden düzenlendiği çalışma alanı.
//!
//! ```text
//! ┌ Katmanlar │ Stiller ⌃⋯ ┬─────────────────────┬ Özellikler      ⌃⋯ ┐
//! │                        │                     │                     │
//! ├ Görevler           ⌃⋯ ┤       orta          │                     │
//! │                        │  (harita, belgeler) │                     │
//! │                        ├ Tablo │ Geçmiş ── ⋯ ┤                     │
//! │                        │                     │                     │
//! └────────────────────────┴─────────────────────┴─────────────────────┘
//! ```
//!
//! - Yan alanlar tam yüksekliktedir, alt alan ortanın altındadır. Her alan
//!   yığınlardan oluşur: yığın, sekmelerle aynı yeri paylaşan panellerdir.
//! - Alanların ortaya bakan kenarı ve yığınlar arasındaki çizgi sürüklenerek
//!   boyutlandırılır.
//! - Sekme sürüklenince bırakılacağı yer gösterilir. Başka yığının sekme
//!   şeridine ya da gövdesinin ortasına bırakılan panel o yığına katılır;
//!   gövdenin kenarına bırakılan yığını böler; ortanın kenarlarına
//!   bırakılan o kenarın alanına yeni yığın olur; ortanın içine bırakılan
//!   yüzen pencere olur. Esc sürüklemeyi bırakır.
//! - Yan alanlardaki ve yüzen yığınlar başlıklarına daraltılır (⌃ ya da
//!   başlığa çift tık). ⋯ menüsü yığındaki panelleri listeler, paneli
//!   yüzdürür ya da yuvaya geri koyar, kapatır.
//! - Panellerin gövdesi yalnızca görünürken kurulur; arkadaki sekmenin
//!   durumu (kaydırma, açık düğümler) sekmesi öne gelince geri gelir.
//! - Yerleşim uygulamanın durumudur ([`Docks`]); bileşen değişiklikleri
//!   [`Event`] olarak bildirir, [`Docks::update`] uygular. Yerleşim tek
//!   satırlık metne yazılıp okunarak saklanır ([`Docks::save`],
//!   [`Docks::load`]).
//!
//! ```ignore
//! let mut docks = Docks::new();
//! docks.dock(Panel::Layers, Side::Right);
//! docks.split(Panel::Properties, Side::Right);
//! docks.dock(Panel::Table, Side::Bottom);
//!
//! DockSpace::new(map, &self.docks, Message::Dock, |panel| match panel {
//!     Panel::Layers => Pane::new("Katmanlar", || self.layers())
//!         .icon(Icon::Layers)
//!         .actions(self.layer_actions()),
//!     Panel::Properties => Pane::new("Özellikler", || self.inspector()).scrollable(),
//!     Panel::Table => Pane::new("Öznitelik tablosu", || self.table()),
//! })
//!
//! // update
//! Message::Dock(event) => self.docks.update(event),
//! ```

use std::time::Duration;

use iced::advanced::layout::{self, Layout, Node};
use iced::advanced::overlay;
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, Widget, tree};
use iced::advanced::{Clipboard, Shell};
use iced::keyboard::{self, key};
use iced::time::Instant;
use iced::widget::text::{Fragment, IntoFragment, Wrapping};
use iced::widget::{container, row, scrollable, space};
use iced::{
    Background, Border, Center, Color, Element, Event as IcedEvent, Fill, Length, Point, Rectangle,
    Renderer, Shadow, Size, Theme, Vector, border, mouse,
};

use crate::icon::{Icon, icon};
use crate::label;
use crate::style;
use crate::style::button::radius;
use crate::theme::{Tokens, typography};
use crate::widget::context_menu::{Menu, MenuButton};
use crate::widget::tabs::{self, Look};

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod arrangement;
mod model;
use arrangement::*;
pub use model::*;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
mod widget;

/// Alanların varsayılan boyutları, 12 piksellik gövde metnine göre: sol,
/// sağ, alt.
const SIZES: [f32; 3] = [260.0, 300.0, 220.0];
/// Alan boyutunun sınırları.
const MIN_AREA: f32 = 140.0;
const MAX_AREA: f32 = 900.0;
/// Ortada kalan en az yer.
const MIN_CENTER: Size = Size::new(200.0, 120.0);
/// Yığın gövdesinin en az yüksekliği ya da genişliği; tutamak bundan
/// küçültmez.
const MIN_BODY: f32 = 48.0;
/// Payların alt sınırı.
const MIN_WEIGHT: f32 = 0.05;
/// Ortanın kenarında, bırakılan panelin o kenarın alanına gittiği bölge.
const EDGE: f32 = 48.0;
/// Gövdenin kenarında, bırakılan panelin yığını böldüğü bölge (oran).
const SPLIT: f32 = 0.3;
/// Yüzen pencerenin varsayılan ve en küçük boyutu.
const FLOAT: Size = Size::new(320.0, 260.0);
const MIN_FLOAT: Size = Size::new(180.0, 110.0);
/// Tutamağın ve yüzen pencere kenarının çizginin iki yanındaki tutma payı.
const GRAB: f32 = 3.0;
/// Çift tık sayılan en uzun aralık.
const DOUBLE_CLICK: Duration = Duration::from_millis(400);
/// Saklanan (görünmeyen) panel gövdelerinin en fazla sayısı.
const STASH: usize = 24;
/// Başlıktaki menü ve daraltma düğmelerinin genişliği.
const BUTTON: f32 = 22.0;
/// Eylemlerin kendi satırında soldan uzaklığı.
const TOOLBAR_PAD: f32 = 6.0;
/// Yuvadaki panelin içeriği: sekmesi, başlık eylemleri ve gövdesi.
pub struct Pane<'a, Message> {
    title: Fragment<'a>,
    icon: Option<Icon>,
    closable: bool,
    scrollable: bool,
    actions: Option<Element<'a, Message>>,
    /// Eylemler yalnız bir bilgi yazısı: sekmelerin yanına sığmazsa düşer, kendine satır açmaz.
    meta: bool,
    body: Box<dyn FnOnce() -> Element<'a, Message> + 'a>,
}

impl<'a, Message: 'a> Pane<'a, Message> {
    /// `body` yalnızca panel görünürken çağrılır: arkadaki sekmelerin ve
    /// daraltılmış yığınların gövdesi kurulmaz.
    pub fn new(
        title: impl IntoFragment<'a>,
        body: impl FnOnce() -> Element<'a, Message> + 'a,
    ) -> Self {
        Self {
            title: title.into_fragment(),
            icon: None,
            closable: true,
            scrollable: false,
            actions: None,
            meta: false,
            body: Box::new(body),
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Panel öndeyken duran eylemler (ör. katman ekle düğmesi): sekmelerin yanına sığarsa başlık şeridinin sağında,
    /// sığmazsa sekmelerle karışmasın diye altında kendi satırında (docs/adr/0806).
    pub fn actions(mut self, actions: impl Into<Element<'a, Message>>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Panel öndeyken başlık şeridinin sağında duran kısa bilgi (“3 nesne”): sığmazsa görünmez.
    pub fn meta(mut self, meta: impl Into<Element<'a, Message>>) -> Self {
        self.actions = Some(meta.into());
        self.meta = true;
        self
    }

    /// Gövde sığmadığında ince kaydırma çubuğuyla kaydırılır.
    pub fn scrollable(mut self) -> Self {
        self.scrollable = true;
        self
    }

    /// Kapatılamayan panel: sekmesinde × yoktur.
    pub fn permanent(mut self) -> Self {
        self.closable = false;
        self
    }
}

/// Ortası ve kenarlarındaki panel yığınlarıyla yuva.
pub struct DockSpace<'a, K, Message> {
    center: Element<'a, Message>,
    stacks: Vec<Entry<'a, K, Message>>,
    /// Alanların piksel boyutları.
    sizes: [f32; 3],
    on_event: Box<dyn Fn(Event<K>) -> Message + 'a>,
}

/// Çizilecek yığın.
struct Entry<'a, K, Message> {
    slot: Slot,
    tabs: Vec<Head<'a, K, Message>>,
    active: usize,
    weight: f32,
    collapsed: bool,
    collapsible: bool,
    /// Yüzen pencerenin sınırı.
    float: Option<Rectangle>,
    /// Gövdesi kurulan panel; daraltılmış yığında yok.
    shown: Option<K>,
    /// Eylemler yalnız bir bilgi yazısı: sığmazsa kendine satır açmaz.
    meta: bool,
    /// Eylemler, menü düğmesi, gövde, daraltma ikonu ve şeridin iki oku.
    parts: [Element<'a, Message>; 6],
}

/// Yığındaki sekme.
struct Head<'a, K, Message> {
    key: K,
    closable: bool,
    /// Başlık (ikon ve ad), kapatma ikonu ve sürüklenirken imlecin yanında
    /// çizilen başlık. İkon önbelleği bir karede tek yerde çizilebildiği
    /// için sürüklenen başlık ayrı bir öğedir.
    parts: [Element<'a, Message>; 3],
}

/// Yığın ağacındaki parçaların sırası; sekmeler ardından gelir.
const ACTIONS: usize = 0;
const MENU: usize = 1;
const BODY: usize = 2;
const CHEVRON: usize = 3;
const PREV: usize = 4;
const NEXT: usize = 5;
const TABS: usize = 6;

impl<'a, K, Message> DockSpace<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    /// `center` ortada; `docks`'taki panellerin içeriği `view` ile kurulur,
    /// değişiklikler `on_event` ile bildirilir.
    pub fn new(
        center: impl Into<Element<'a, Message>>,
        docks: &Docks<K>,
        on_event: impl Fn(Event<K>) -> Message + 'a,
        view: impl Fn(K) -> Pane<'a, Message>,
    ) -> Self {
        // Menüden yüzdürülen panel, öbür pencerelerden biraz kayık açılır.
        let offset = 48.0 + 24.0 * docks.floats.len() as f32;
        let float_at = Rectangle::new(
            Point::new(offset, offset),
            Size::new(
                typography::scaled(FLOAT.width),
                typography::scaled(FLOAT.height),
            ),
        );

        let docked = Side::ALL.into_iter().flat_map(|side| {
            docks
                .stacks(side)
                .iter()
                .enumerate()
                .map(move |(index, stack)| (Slot::Docked(side, index), stack, None))
        });
        let floating = docks
            .floats
            .iter()
            .enumerate()
            .map(|(index, float)| (Slot::Floating(index), &float.stack, Some(float.bounds)));

        let stacks = docked
            .chain(floating)
            .filter(|(_, stack, _)| !stack.tabs.is_empty())
            .map(|(slot, stack, bounds)| {
                Entry::new(slot, stack, bounds, float_at, &on_event, &view)
            })
            .collect();

        Self {
            center: center.into(),
            stacks,
            sizes: Side::ALL.map(|side| typography::scaled(docks.size(side))),
            on_event: Box::new(on_event),
        }
    }
}

impl<'a, K, Message> Entry<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    fn new(
        slot: Slot,
        stack: &Stack<K>,
        float: Option<Rectangle>,
        float_at: Rectangle,
        on_event: &dyn Fn(Event<K>) -> Message,
        view: &dyn Fn(K) -> Pane<'a, Message>,
    ) -> Self {
        let active = stack.active.min(stack.tabs.len().saturating_sub(1));
        let collapsible = !matches!(slot, Slot::Docked(Side::Bottom, _));
        let collapsed = stack.collapsed && collapsible;

        let mut titles = Vec::with_capacity(stack.tabs.len());
        let mut tabs = Vec::with_capacity(stack.tabs.len());
        let mut shown = None;
        let mut body = None;
        let mut actions = None;
        let mut meta = false;
        let mut closable = false;

        for (index, key) in stack.tabs.iter().enumerate() {
            let pane = view(*key);

            titles.push(pane.title.to_string());

            if index == active {
                closable = pane.closable;

                if !collapsed {
                    let content = (pane.body)();

                    shown = Some(*key);
                    actions = pane.actions;
                    meta = pane.meta;
                    body = Some(if pane.scrollable {
                        scrollable(content)
                            .direction(style::field::thin_scrollbar())
                            .spacing(0)
                            .width(Fill)
                            .height(Fill)
                            .into()
                    } else {
                        container(content).width(Fill).height(Fill).into()
                    });
                }
            }

            let heading = || {
                let mut heading = row![].spacing(6).align_y(Center);

                if let Some(glyph) = pane.icon {
                    heading = heading.push(icon(glyph).size(14.0));
                }

                heading.push(label::text(pane.title.clone()).wrapping(Wrapping::None))
            };

            tabs.push(Head {
                key: *key,
                closable: pane.closable,
                parts: [
                    heading().into(),
                    icon(Icon::Close).size(tabs::GLYPH).into(),
                    heading().into(),
                ],
            });
        }

        // Menü: yığındaki paneller ve yığının komutları. Mesajlar şimdi
        // kurulur; menü her açılışta bunlardan yeniden kurulur.
        let choices: Vec<(String, Message)> = stack
            .tabs
            .iter()
            .zip(titles)
            .map(|(key, title)| (title, on_event(Event::Selected(*key))))
            .collect();
        let front = stack.tabs.get(active).copied();
        let place = match (slot, front) {
            (Slot::Floating(index), _) => {
                Some(("Yuvaya yerleştir", on_event(Event::Docked(index))))
            }
            (Slot::Docked(..), Some(key)) => Some((
                "Paneli yüzdür",
                on_event(Event::Moved(key, Target::Float(float_at))),
            )),
            (Slot::Docked(..), None) => None,
        };
        let fold = collapsible.then(|| {
            (
                if collapsed { "Aç" } else { "Daralt" },
                on_event(Event::Collapsed(slot, !collapsed)),
            )
        });
        let close = front
            .filter(|_| closable)
            .map(|key| on_event(Event::Closed(key)));

        let menu = MenuButton::new(
            container(icon(Icon::More).size(14.0))
                .center_x(typography::scaled(BUTTON))
                .center_y(tabs::height()),
            move || {
                let mut menu = choices.iter().enumerate().fold(
                    Menu::new().header("Paneller"),
                    |menu, (index, (title, message))| {
                        menu.check(title.clone(), index == active, message.clone())
                    },
                );

                menu = menu.separator();

                for (label, message) in place.iter().chain(&fold) {
                    menu = menu.item(*label, message.clone());
                }

                if let Some(message) = &close {
                    menu = menu.separator().item("Paneli kapat", message.clone());
                }

                menu
            },
        );

        let chevron = icon(if collapsed {
            Icon::ChevronDown
        } else {
            Icon::ChevronUp
        })
        .size(tabs::GLYPH);

        Self {
            slot,
            tabs,
            active,
            weight: stack.weight,
            collapsed,
            collapsible,
            float,
            shown,
            meta,
            parts: [
                actions.unwrap_or_else(|| space::horizontal().width(0).into()),
                menu.into(),
                body.unwrap_or_else(|| space::horizontal().width(0).into()),
                chevron.into(),
                icon(Icon::ChevronLeft).size(12.0).into(),
                icon(Icon::ChevronRight).size(12.0).into(),
            ],
        }
    }

    fn tree(&self) -> Tree {
        Tree {
            tag: tree::Tag::stateless(),
            state: tree::State::None,
            children: self
                .parts
                .iter()
                .map(Tree::new)
                .chain(self.tabs.iter().map(|tab| Tree {
                    tag: tree::Tag::stateless(),
                    state: tree::State::None,
                    children: tab.parts.iter().map(Tree::new).collect(),
                }))
                .collect(),
        }
    }

    /// Gövde dışındaki parçaların ağaçları sırasıyla eşlenir; gövde
    /// ağacını çağıran panelle eşler.
    fn diff(&self, tree: &mut Tree) {
        tree.children
            .resize_with(TABS + self.tabs.len(), Tree::empty);

        for part in [ACTIONS, MENU, CHEVRON, PREV, NEXT] {
            tree.children[part].diff(&self.parts[part]);
        }

        for (tab, head) in tree.children[TABS..].iter_mut().zip(&self.tabs) {
            tab.diff_children(&head.parts);
        }
    }

    fn is_floating(&self) -> bool {
        self.float.is_some()
    }

    /// Öndeki sekmenin paneli.
    fn front(&self) -> Option<K> {
        self.tabs.get(self.active).map(|tab| tab.key)
    }

    /// Yığını `bounds` içine yerleştirir, parçalarının yerini `frame`'e
    /// yazar. Yerler yuvanın sol üst köşesine göredir; düğümler yığının
    /// köşesine göre.
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        bounds: Rectangle,
        frame: &mut Frame,
    ) -> Node {
        let height = tabs::height();
        let inset = if self.is_floating() { 1.0 } else { 0.0 };
        let origin = Vector::new(bounds.x, bounds.y);

        let header = Rectangle::new(
            Point::new(bounds.x + inset, bounds.y + inset),
            Size::new((bounds.width - 2.0 * inset).max(0.0), height),
        );

        // Başlığın sağı: menü ve daraltma.
        let button = typography::scaled(BUTTON);
        let menu = Rectangle::new(
            Point::new(header.x + header.width - button - 2.0, header.y),
            Size::new(button, height),
        );
        let chevron = self.collapsible.then_some(Rectangle {
            x: menu.x - button,
            ..menu
        });
        let trailing = chevron.map_or(menu.x, |chevron| chevron.x);

        // Sekmeler daralmaz: her biri başlığı ve kapatma düğmesinin yeri kadar geniştir, seçilince genişliği değişmez
        // (docs/adr/0806).
        let (min, max) = (
            typography::scaled(tabs::MIN_WIDTH),
            typography::scaled(tabs::MAX_WIDTH),
        );
        let labels: Vec<Node> = self
            .tabs
            .iter_mut()
            .zip(tree.children[TABS..].iter_mut())
            .map(|(head, tree)| {
                head.parts[0].as_widget_mut().layout(
                    &mut tree.children[0],
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, height)),
                )
            })
            .collect();
        let natural: Vec<f32> = self
            .tabs
            .iter()
            .zip(&labels)
            .map(|(head, label)| {
                (tabs::PAD + label.size().width + tabs::trail(head.closable)).clamp(min, max)
            })
            .collect();
        let total: f32 = natural.iter().sum();

        // Eylemler: sekmelerin yanına sığarsa başlıkta, sığmazsa altında kendi satırında; sekmelerle karışmazlar.
        let actions = self.parts[ACTIONS].as_widget_mut().layout(
            &mut tree.children[ACTIONS],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(header.width, height)),
        );
        let actions_size = actions.size();
        let has_actions = actions_size.width > 0.0;
        let beside = if has_actions {
            actions_size.width + 4.0
        } else {
            0.0
        };
        let inline = has_actions && total + beside <= trailing - header.x;
        let below = has_actions && !inline && !self.meta && !self.collapsed;
        let actions_rect = if inline {
            Rectangle::new(
                Point::new(
                    trailing - beside,
                    header.y + ((height - actions_size.height) / 2.0).round(),
                ),
                actions_size,
            )
        } else if below {
            Rectangle::new(
                Point::new(
                    header.x + TOOLBAR_PAD,
                    header.y + height + ((height - actions_size.height) / 2.0).round(),
                ),
                actions_size,
            )
        } else {
            Rectangle::default()
        };
        let toolbar = below.then_some(Rectangle {
            y: header.y + height,
            ..header
        });
        let body_top = header.y + height + if below { height } else { 0.0 };
        let body = Rectangle::new(
            Point::new(header.x, body_top),
            Size::new(
                header.width,
                (bounds.y + bounds.height - inset - body_top).max(0.0),
            ),
        );

        // Sığmayan şerit kayar: oklar başlığın sağında.
        let free = (trailing - if inline { beside } else { 0.0 } - header.x).max(0.0);
        let overflow = total > free;
        let arrow = tabs::arrow_width();
        let room = (free - if overflow { 2.0 * arrow } else { 0.0 }).max(0.0);
        let widths: Vec<f32> = natural.iter().map(|width| width.min(room)).collect();
        let offset = frame.scroll.settle(&widths, self.active, room);
        frame.strip = Rectangle {
            width: room,
            ..header
        };
        frame.arrows = overflow.then(|| {
            let prev = Rectangle::new(
                Point::new(header.x + room, header.y),
                Size::new(arrow, height),
            );
            (
                prev,
                Rectangle {
                    x: prev.x + arrow,
                    ..prev
                },
            )
        });

        frame.tabs.clear();
        frame.clipped.clear();

        let mut x = header.x - offset;
        let mut nodes = Vec::with_capacity(TABS + self.tabs.len());
        let mut heads = Vec::with_capacity(self.tabs.len());

        for ((head, tree), (label, width)) in self
            .tabs
            .iter_mut()
            .zip(tree.children[TABS..].iter_mut())
            .zip(labels.into_iter().zip(widths))
        {
            let rect = Rectangle::new(Point::new(x, header.y), Size::new(width, height));
            let trail = tabs::trail(head.closable);

            frame
                .clipped
                .push(label.size().width > tabs::room(rect, trail).width + 0.5);

            // Şeridin dışında kalan sekme çizilmez.
            if x + width <= header.x || x >= header.x + room {
                x += width;
                frame.tabs.push(None);
                heads.push(Node::with_children(
                    Size::ZERO,
                    vec![Node::default(), Node::default(), Node::default()],
                ));
                continue;
            }

            let label_y = ((height - label.size().height) / 2.0).round();
            let glyph = head.parts[1]
                .as_widget_mut()
                .layout(
                    &mut tree.children[1],
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(tabs::GLYPH, tabs::GLYPH)),
                )
                .move_to(
                    tabs::square(tabs::close_area(rect).center(), tabs::GLYPH).position() - origin,
                );

            let at = Point::new(rect.x + tabs::PAD, rect.y + label_y) - origin;
            let ghost = head.parts[2]
                .as_widget_mut()
                .layout(
                    &mut tree.children[2],
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(f32::INFINITY, height)),
                )
                .move_to(at);

            frame.tabs.push(Some(rect));
            heads.push(Node::with_children(
                Size::ZERO,
                vec![label.move_to(at), glyph, ghost],
            ));
            x += width;
        }

        // A meta that does not fit: its node stays, out of everything's way.
        nodes.push(actions.move_to(if has_actions && !inline && !below {
            Point::new(-1.0e5, -1.0e5)
        } else {
            actions_rect.position() - origin
        }));
        nodes.push(
            self.parts[MENU]
                .as_widget_mut()
                .layout(
                    &mut tree.children[MENU],
                    renderer,
                    &layout::Limits::new(Size::ZERO, menu.size()),
                )
                .move_to(menu.position() - origin),
        );
        nodes.push(if self.shown.is_some() {
            self.parts[BODY]
                .as_widget_mut()
                .layout(
                    &mut tree.children[BODY],
                    renderer,
                    &layout::Limits::new(Size::ZERO, body.size()),
                )
                .move_to(body.position() - origin)
        } else {
            Node::default()
        });
        nodes.push(match chevron {
            Some(chevron) => self.parts[CHEVRON]
                .as_widget_mut()
                .layout(
                    &mut tree.children[CHEVRON],
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(tabs::GLYPH, tabs::GLYPH)),
                )
                .move_to(tabs::square(chevron.center(), tabs::GLYPH).position() - origin),
            None => Node::default(),
        });
        for (part, slot) in [
            (PREV, frame.arrows.map(|(prev, _)| prev)),
            (NEXT, frame.arrows.map(|(_, next)| next)),
        ] {
            nodes.push(match slot {
                Some(slot) => {
                    let glyph = self.parts[part].as_widget_mut().layout(
                        &mut tree.children[part],
                        renderer,
                        &layout::Limits::new(Size::ZERO, slot.size()),
                    );
                    let side = glyph.size().width;
                    glyph.move_to(tabs::square(slot.center(), side).position() - origin)
                }
                None => Node::default(),
            });
        }
        nodes.extend(heads);

        frame.bounds = bounds;
        frame.header = header;
        frame.body = body;
        frame.menu = menu;
        frame.chevron = chevron;
        frame.actions = actions_rect;
        frame.toolbar = toolbar;

        Node::with_children(bounds.size(), nodes).move_to(bounds.position())
    }
}

impl<'a, K, Message> DockSpace<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    /// Noktanın (yuvanın köşesine göre) altındaki bölge: yüzen pencereler
    /// önden arkaya, tutamaklar, yığınlar, alanlar ve orta.
    fn hit(&self, state: &State<K>, point: Point) -> Option<Hit> {
        for (index, entry) in self.stacks.iter().enumerate().rev() {
            if !entry.is_floating() {
                continue;
            }

            let Some(frame) = state.frames.get(index) else {
                continue;
            };
            let bounds = frame.bounds;
            let right = (point.x - (bounds.x + bounds.width)).abs() <= GRAB
                && point.y >= bounds.y
                && point.y <= bounds.y + bounds.height + GRAB;
            let bottom = !entry.collapsed
                && (point.y - (bounds.y + bounds.height)).abs() <= GRAB
                && point.x >= bounds.x
                && point.x <= bounds.x + bounds.width + GRAB;

            if right || bottom {
                return Some(Hit::Resize(index, right, bottom));
            }

            if bounds.contains(point) {
                return Some(self.hit_stack(index, frame, point));
            }
        }

        if let Some(index) = state
            .plan
            .lines
            .iter()
            .position(|line| line.sash.is_some() && line.grab().contains(point))
        {
            return Some(Hit::Line(index));
        }

        for (index, entry) in self.stacks.iter().enumerate() {
            if entry.is_floating() {
                continue;
            }

            if let Some(frame) = state.frames.get(index)
                && frame.bounds.contains(point)
            {
                return Some(self.hit_stack(index, frame, point));
            }
        }

        if let Some(side) = Side::ALL
            .into_iter()
            .find(|side| state.plan.areas[side.index()].is_some_and(|area| area.contains(point)))
        {
            return Some(Hit::Area(side));
        }

        state.plan.center.contains(point).then_some(Hit::Center)
    }

    fn hit_stack(&self, index: usize, frame: &Frame, point: Point) -> Hit {
        let entry = &self.stacks[index];

        if frame.toolbar.is_some_and(|row| row.contains(point)) {
            return if frame.actions.contains(point) {
                Hit::Actions(index)
            } else {
                Hit::Header(index)
            };
        }

        if !frame.header.contains(point) {
            return if frame.body.contains(point) && entry.shown.is_some() {
                Hit::Body(index)
            } else {
                Hit::Header(index)
            };
        }

        if frame.menu.contains(point) {
            return Hit::Menu(index);
        }

        if frame.chevron.is_some_and(|chevron| chevron.contains(point)) {
            return Hit::Chevron(index);
        }

        if frame.toolbar.is_none() && frame.actions.width > 0.0 && frame.actions.contains(point) {
            return Hit::Actions(index);
        }

        if let Some((prev, next)) = frame.arrows {
            if prev.contains(point) {
                return Hit::Prev(index);
            }
            if next.contains(point) {
                return Hit::Next(index);
            }
        }

        if !frame.strip.contains(point) {
            return Hit::Header(index);
        }

        for (tab, rect) in frame.tabs.iter().enumerate() {
            let Some(rect) = rect else {
                continue;
            };

            if shows_close(&entry.tabs[tab], tab == entry.active, true)
                && tabs::close_area(*rect).contains(point)
            {
                return Hit::Close(index, tab);
            }

            if rect.contains(point) {
                return Hit::Tab(index, tab);
            }
        }

        Hit::Header(index)
    }

    /// Sürüklenen sekmenin bırakılacağı yer; değişiklik olmayacaksa yok.
    fn drop(&self, state: &State<K>, source: usize, tab: usize, point: Point) -> Option<Drop> {
        let alone = self
            .stacks
            .get(source)
            .is_some_and(|entry| entry.tabs.len() == 1);
        let area = state.plan.center.union(&Rectangle::with_size(
            state
                .frames
                .iter()
                .map(|frame| frame.bounds)
                .chain(state.plan.areas.iter().flatten().copied())
                .fold(state.plan.center, |all, rect| all.union(&rect))
                .size(),
        ));

        let floating = self
            .stacks
            .iter()
            .enumerate()
            .rev()
            .filter(|(_, entry)| entry.is_floating());
        let docked = self
            .stacks
            .iter()
            .enumerate()
            .filter(|(_, entry)| !entry.is_floating());

        for (index, entry) in floating.chain(docked) {
            let Some(frame) = state.frames.get(index) else {
                continue;
            };

            if !frame.bounds.contains(point) {
                continue;
            }

            let own = index == source;

            // Sekme şeridine: imlecin geçtiği sekmelerin ortasına göre
            // sıraya girer.
            if frame.header.contains(point) || entry.shown.is_none() || entry.is_floating() {
                let visible: Vec<(usize, Rectangle)> = frame
                    .tabs
                    .iter()
                    .enumerate()
                    .filter_map(|(index, rect)| rect.map(|rect| (index, rect)))
                    .collect();
                let first = visible.first().map_or(0, |(index, _)| *index);
                let position = if frame.header.contains(point) {
                    first
                        + visible
                            .iter()
                            .filter(|(_, rect)| point.x > rect.center_x())
                            .count()
                } else {
                    entry.tabs.len()
                };

                // Aynı yığında aynı yer: değişiklik yok.
                let settled = if position > tab {
                    position - 1
                } else {
                    position
                };

                if own && (alone || settled == tab) {
                    return None;
                }

                let x = visible
                    .iter()
                    .find(|(index, _)| *index >= position)
                    .map(|(_, rect)| rect.x)
                    .or_else(|| visible.last().map(|(_, rect)| rect.x + rect.width))
                    .unwrap_or(frame.header.x)
                    .clamp(frame.strip.x, frame.strip.x + frame.strip.width);

                return Some(Drop {
                    target: Target::Tab(entry.slot, position),
                    preview: frame.bounds,
                    marker: Some(Rectangle::new(
                        Point::new(x - 1.0, frame.header.y + 4.0),
                        Size::new(2.0, frame.header.height - 8.0),
                    )),
                });
            }

            // Gövdenin kenarı yığını böler, ortası yığına katar.
            let Slot::Docked(side, stack) = entry.slot else {
                return None;
            };
            let body = frame.body;
            let ratio = if side.vertical() {
                (point.y - body.y) / body.height.max(1.0)
            } else {
                (point.x - body.x) / body.width.max(1.0)
            };

            if !(SPLIT..=1.0 - SPLIT).contains(&ratio) {
                if own && alone {
                    return None;
                }

                let after = ratio > 0.5;
                let bounds = frame.bounds;
                let preview = match (side.vertical(), after) {
                    (true, false) => Rectangle {
                        height: (bounds.height / 2.0).round(),
                        ..bounds
                    },
                    (true, true) => Rectangle {
                        y: bounds.y + (bounds.height / 2.0).round(),
                        height: bounds.height - (bounds.height / 2.0).round(),
                        ..bounds
                    },
                    (false, false) => Rectangle {
                        width: (bounds.width / 2.0).round(),
                        ..bounds
                    },
                    (false, true) => Rectangle {
                        x: bounds.x + (bounds.width / 2.0).round(),
                        width: bounds.width - (bounds.width / 2.0).round(),
                        ..bounds
                    },
                };

                return Some(Drop {
                    target: Target::Split { side, stack, after },
                    preview,
                    marker: None,
                });
            }

            if own {
                return None;
            }

            return Some(Drop {
                target: Target::Tab(entry.slot, entry.tabs.len()),
                preview: frame.bounds,
                marker: None,
            });
        }

        // Alanın boş kalan yeri: alanın sonuna yeni yığın.
        for side in Side::ALL {
            if let Some(area) = state.plan.areas[side.index()]
                && area.contains(point)
            {
                return Some(Drop {
                    target: Target::Edge(side),
                    preview: self.edge_preview(state, side),
                    marker: None,
                });
            }
        }

        let center = state.plan.center;

        if !center.contains(point) {
            return None;
        }

        // Ortanın kenarları o kenarın alanına, içi yüzen pencereye.
        let edges = [
            (Side::Left, point.x - center.x),
            (Side::Right, center.x + center.width - point.x),
            (Side::Bottom, center.y + center.height - point.y),
        ];

        if let Some((side, _)) = edges
            .into_iter()
            .filter(|(_, distance)| *distance < EDGE)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
        {
            return Some(Drop {
                target: Target::Edge(side),
                preview: self.edge_preview(state, side),
                marker: None,
            });
        }

        let size = Size::new(
            typography::scaled(FLOAT.width),
            typography::scaled(FLOAT.height),
        );
        let bounds = place(
            Rectangle::new(
                Point::new(point.x - 48.0, point.y - tabs::height() / 2.0),
                size,
            ),
            false,
            tabs::height(),
            area.size(),
        );

        Some(Drop {
            target: Target::Float(bounds),
            preview: bounds,
            marker: None,
        })
    }

    /// Alanın sonuna eklenecek yığının yeri: alan boşsa ortanın kenarında
    /// alanın boyu kadar şerit, doluysa son yığının ikinci yarısı.
    fn edge_preview(&self, state: &State<K>, side: Side) -> Rectangle {
        let last = self
            .stacks
            .iter()
            .zip(&state.frames)
            .filter(|(entry, _)| matches!(entry.slot, Slot::Docked(other, _) if other == side))
            .map(|(_, frame)| frame.bounds)
            .last();

        if let Some(bounds) = last {
            return if side.vertical() {
                let half = (bounds.height / 2.0).round();

                Rectangle {
                    y: bounds.y + half,
                    height: bounds.height - half,
                    ..bounds
                }
            } else {
                let half = (bounds.width / 2.0).round();

                Rectangle {
                    x: bounds.x + half,
                    width: bounds.width - half,
                    ..bounds
                }
            };
        }

        let center = state.plan.center;
        let size = self.sizes[side.index()];

        match side {
            Side::Left => Rectangle {
                width: size.min(center.width / 2.0),
                ..center
            },
            Side::Right => {
                let width = size.min(center.width / 2.0);

                Rectangle {
                    x: center.x + center.width - width,
                    width,
                    ..center
                }
            }
            Side::Bottom => {
                let height = size.min(center.height / 2.0);

                Rectangle {
                    y: center.y + center.height - height,
                    height,
                    ..center
                }
            }
        }
    }

    /// Tutamak sürüklenince yeni boyut ya da paylar.
    fn drag_sash(
        &self,
        state: &State<K>,
        line: usize,
        origin: Point,
        sizes: &[f32],
        position: Point,
    ) -> Option<Event<K>> {
        let sash = state.plan.lines.get(line)?.sash?;
        let delta = if sash.horizontal() {
            position.x - origin.x
        } else {
            position.y - origin.y
        };

        match sash {
            Sash::Area(side) => {
                let start = *sizes.first()?;
                let grown = match side {
                    Side::Left => start + delta,
                    Side::Right | Side::Bottom => start - delta,
                };

                // Orta en az kendi payı kadar kalır.
                let whole = state
                    .plan
                    .areas
                    .iter()
                    .flatten()
                    .fold(state.plan.center, |all, area| all.union(area));
                let others: f32 = match side {
                    Side::Left => state.plan.areas[1].map_or(0.0, |area| area.width),
                    Side::Right => state.plan.areas[0].map_or(0.0, |area| area.width),
                    Side::Bottom => 0.0,
                };
                let limit = if side.vertical() {
                    whole.width - others - typography::scaled(MIN_CENTER.width)
                } else {
                    whole.height - typography::scaled(MIN_CENTER.height)
                };
                let size = grown
                    .min(limit)
                    .max(typography::scaled(MIN_AREA))
                    .min(typography::scaled(MAX_AREA));

                Some(Event::Resized(side, typography::unscaled(size)))
            }
            Sash::Between(side, order) => {
                // Öndeki ve arkadaki yığın birbirinden alır; ikisi de en az
                // gövde payı kadar kalır.
                let before = *sizes.get(order)?;
                let after = *sizes.get(order + 1)?;
                let minimum = tabs::height() + MIN_BODY;
                let total = before + after;
                let moved = (before + delta)
                    .clamp(minimum.min(total / 2.0), (total - minimum).max(total / 2.0));

                let mut sizes = sizes.to_vec();
                sizes[order] = moved;
                sizes[order + 1] = total - moved;

                let members: Vec<&Entry<'_, K, Message>> = self
                    .stacks
                    .iter()
                    .filter(|entry| matches!(entry.slot, Slot::Docked(other, _) if other == side))
                    .collect();
                let open: f32 = members
                    .iter()
                    .zip(&sizes)
                    .filter(|(entry, _)| !(side.vertical() && entry.collapsed))
                    .map(|(_, size)| *size)
                    .sum();

                let weights = members
                    .iter()
                    .zip(&sizes)
                    .map(|(entry, size)| {
                        if side.vertical() && entry.collapsed {
                            entry.weight
                        } else {
                            size / open.max(1.0)
                        }
                    })
                    .collect();

                Some(Event::Shared(side, weights))
            }
        }
    }

    /// Tutamağın sürüklenmeye başladığı andaki boyutlar: alanın boyutu ya
    /// da alandaki yığınların boyları.
    fn sash_sizes(&self, state: &State<K>, line: usize) -> Vec<f32> {
        let Some(sash) = state.plan.lines.get(line).and_then(|line| line.sash) else {
            return Vec::new();
        };
        let side = sash.side();

        match sash {
            Sash::Area(_) => state.plan.areas[side.index()]
                .map(|area| {
                    if side.vertical() {
                        area.width
                    } else {
                        area.height
                    }
                })
                .into_iter()
                .collect(),
            Sash::Between(..) => self
                .stacks
                .iter()
                .zip(&state.frames)
                .filter(|(entry, _)| matches!(entry.slot, Slot::Docked(other, _) if other == side))
                .map(|(_, frame)| {
                    if side.vertical() {
                        frame.bounds.height
                    } else {
                        frame.bounds.width
                    }
                })
                .collect(),
        }
    }
}

impl<'a, K, Message> DockSpace<'a, K, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    /// Basış ve bırakma: sekmeler, kapatma ve daraltma düğmeleri, başlık,
    /// tutamaklar ve yüzen pencerenin kenarları. Olay kullanıldıysa
    /// `Some(true)`.
    fn press(
        &self,
        tree: &mut Tree,
        event: &IcedEvent,
        hit: Option<Hit>,
        cursor: mouse::Cursor,
        origin: Vector,
        shell: &mut Shell<'_, Message>,
    ) -> Option<bool> {
        let state = tree.state.downcast_mut::<State<K>>();
        let position = cursor.position()?;

        match event {
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let hit = hit?;
                let raise = |shell: &mut Shell<'_, Message>, index: usize| {
                    if let Slot::Floating(float) = self.stacks[index].slot
                        && index + 1 < self.stacks.len()
                    {
                        shell.publish((self.on_event)(Event::Raised(float)));
                    }
                };

                match hit {
                    Hit::Tab(index, tab) => {
                        let entry = &self.stacks[index];
                        let key = entry.tabs[tab].key;

                        if tab != entry.active || entry.collapsed {
                            shell.publish((self.on_event)(Event::Selected(key)));
                        } else {
                            raise(shell, index);
                        }

                        state.focus = Some(key);
                        state.gesture = Some(Gesture::Press {
                            key,
                            entry: index,
                            tab,
                            origin: position,
                        });

                        Some(true)
                    }
                    Hit::Close(..) | Hit::Chevron(_) => {
                        state.pressed = Some(hit);
                        Some(true)
                    }
                    Hit::Prev(index) | Hit::Next(index) => {
                        if let Some(frame) = state.frames.get_mut(index)
                            && frame.scroll.step(matches!(hit, Hit::Next(_)))
                        {
                            super::reactive::changed(shell);
                        }
                        Some(true)
                    }
                    Hit::Header(index) => {
                        let entry = &self.stacks[index];
                        let now = Instant::now();
                        let double = state.last_press.is_some_and(|(last, time)| {
                            last == hit && now.duration_since(time) <= DOUBLE_CLICK
                        });

                        state.focus = entry.front();

                        if double && entry.collapsible {
                            state.last_press = None;
                            state.gesture = None;
                            shell.publish((self.on_event)(Event::Collapsed(
                                entry.slot,
                                !entry.collapsed,
                            )));
                        } else {
                            state.last_press = Some((hit, now));

                            if let (Slot::Floating(float), Some(frame)) =
                                (entry.slot, state.frames.get(index))
                            {
                                raise(shell, index);
                                state.gesture = Some(Gesture::Move {
                                    float,
                                    origin: position,
                                    start: frame.bounds,
                                });
                            }
                        }

                        Some(true)
                    }
                    Hit::Resize(index, right, bottom) => {
                        if let (Slot::Floating(float), Some(frame)) =
                            (self.stacks[index].slot, state.frames.get(index))
                        {
                            raise(shell, index);
                            state.gesture = Some(Gesture::Resize {
                                float,
                                right,
                                bottom,
                                origin: position,
                                start: frame.bounds,
                            });
                        }

                        Some(true)
                    }
                    Hit::Line(line) => {
                        // A double click puts the edge back: the area's first size, or
                        // the stacks' equal shares.
                        let now = Instant::now();
                        let double = state.last_press.is_some_and(|(last, time)| {
                            last == hit && now.duration_since(time) <= DOUBLE_CLICK
                        });
                        if double {
                            state.last_press = None;
                            state.gesture = None;
                            match state.plan.lines.get(line).and_then(|line| line.sash) {
                                Some(Sash::Area(side)) => {
                                    shell.publish((self.on_event)(Event::Reset(side)));
                                }
                                Some(Sash::Between(side, _)) => {
                                    let count = self
                                        .stacks
                                        .iter()
                                        .filter(|entry| {
                                            matches!(entry.slot, Slot::Docked(other, _) if other == side)
                                        })
                                        .count();
                                    if count > 0 {
                                        shell.publish((self.on_event)(Event::Shared(
                                            side,
                                            vec![1.0 / count as f32; count],
                                        )));
                                    }
                                }
                                None => {}
                            }
                            return Some(true);
                        }
                        state.last_press = Some((hit, now));
                        let sizes = self.sash_sizes(state, line);

                        state.gesture = Some(Gesture::Sash {
                            line,
                            origin: position,
                            sizes,
                        });

                        Some(true)
                    }
                    Hit::Body(index) | Hit::Actions(index) | Hit::Menu(index) => {
                        state.focus = self.stacks[index].front();
                        raise(shell, index);
                        Some(false)
                    }
                    Hit::Area(_) | Hit::Center => Some(false),
                }
            }
            // Tekerlek sekmelerin üstünde şeridi kaydırır.
            IcedEvent::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let index = match hit? {
                    Hit::Tab(index, _)
                    | Hit::Close(index, _)
                    | Hit::Prev(index)
                    | Hit::Next(index) => index,
                    Hit::Header(index)
                        if state
                            .frames
                            .get(index)
                            .is_some_and(|frame| frame.header.contains(position - origin)) =>
                    {
                        index
                    }
                    _ => return Some(false),
                };
                let Some(frame) = state.frames.get_mut(index) else {
                    return Some(false);
                };
                if frame.arrows.is_some() && frame.scroll.wheel(*delta) {
                    super::reactive::changed(shell);
                    return Some(true);
                }
                Some(false)
            }
            IcedEvent::Mouse(mouse::Event::ButtonPressed(mouse::Button::Middle)) => {
                if let Some(Hit::Tab(index, tab) | Hit::Close(index, tab)) = hit
                    && let Some(head) = self.stacks[index].tabs.get(tab)
                    && head.closable
                {
                    shell.publish((self.on_event)(Event::Closed(head.key)));
                    return Some(true);
                }

                Some(false)
            }
            IcedEvent::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let pressed = state.pressed.take()?;

                if Some(pressed) == hit {
                    match pressed {
                        Hit::Close(index, tab) => {
                            if let Some(head) = self.stacks[index].tabs.get(tab) {
                                shell.publish((self.on_event)(Event::Closed(head.key)));
                            }
                        }
                        Hit::Chevron(index) => {
                            let entry = &self.stacks[index];

                            shell.publish((self.on_event)(Event::Collapsed(
                                entry.slot,
                                !entry.collapsed,
                            )));
                        }
                        _ => {}
                    }
                }

                let _ = origin;
                Some(true)
            }
            _ => Some(false),
        }
    }

    /// Yığının başlığı, sekmeleri, düğmeleri ve gövdesi.
    #[allow(clippy::too_many_arguments)]
    fn draw_stack(
        &self,
        index: usize,
        entry: &Entry<'a, K, Message>,
        tree: &Tree,
        frame: &Frame,
        layout: Layout<'_>,
        state: &State<K>,
        renderer: &mut Renderer,
        theme: &Theme,
        t: &Tokens,
        origin: Vector,
        cursor: mouse::Cursor,
        clip: &Rectangle,
        hit: Option<Hit>,
    ) {
        let header = frame.header + origin;
        let hovered = if state.gesture.is_none() { hit } else { None };

        tabs::strip(renderer, t, header, false);

        // Eylemlerin satırı panelin zemininde, altında ince çizgi: sekmeler değil, öndeki panelin düğmeleri.
        if let Some(row) = frame.toolbar {
            let row = row + origin;
            fill(renderer, row, t.surface);
            fill(
                renderer,
                Rectangle {
                    y: row.y + row.height - 1.0,
                    height: 1.0,
                    ..row
                },
                t.rule(),
            );
        }

        let mut parts = layout.children();
        let actions = parts.next();
        let menu = parts.next();
        let body = parts.next();
        let chevron = parts.next();
        let prev = parts.next();
        let next = parts.next();
        let strip = frame.strip + origin;

        // Sekmeler şeridin içinde: kesilen kenarlar soluk.
        renderer.with_layer(strip, |renderer| {
        for (tab, ((head, head_tree), head_layout)) in entry
            .tabs
            .iter()
            .zip(&tree.children[TABS..])
            .zip(parts)
            .enumerate()
        {
            let Some(rect) = frame.tabs.get(tab).copied().flatten() else {
                continue;
            };
            let rect = rect + origin;
            let active = tab == entry.active;
            let tab_hovered = matches!(hovered, Some(Hit::Tab(i, t) | Hit::Close(i, t)) if i == index && t == tab);
            let under = tabs::tab(
                renderer,
                t,
                rect,
                Look {
                    active,
                    hovered: tab_hovered,
                    bottom: false,
                    accent: active && state.focus == Some(head.key),
                },
            );

            let mut head_parts = head_layout.children();
            let (Some(label), Some(glyph)) = (head_parts.next(), head_parts.next()) else {
                continue;
            };
            let text_color = if active || tab_hovered {
                t.text
            } else {
                t.muted
            };
            let draw_label = |renderer: &mut Renderer| {
                head.parts[0].as_widget().draw(
                    &head_tree.children[0],
                    renderer,
                    theme,
                    &renderer::Style { text_color },
                    label,
                    mouse::Cursor::Unavailable,
                    clip,
                );
            };
            let close = shows_close(head, active, tab_hovered);

            // En geniş sınırı aşan başlık kısılır, sonu solar.
            if frame.clipped.get(tab).copied().unwrap_or(false) {
                let room = tabs::room(rect, tabs::trail(head.closable));

                renderer.with_layer(room, draw_label);
                renderer.with_layer(room, |renderer| tabs::fade(renderer, room, under));
            } else {
                draw_label(renderer);
            }

            if close {
                let close_hovered = hovered == Some(Hit::Close(index, tab));

                if close_hovered {
                    renderer.fill_quad(
                        Quad {
                            bounds: tabs::close_area(rect),
                            border: border::rounded(crate::theme::shape::radius(3.0)),
                            ..Quad::default()
                        },
                        Background::Color(t.layer(0.12)),
                    );
                }

                head.parts[1].as_widget().draw(
                    &head_tree.children[1],
                    renderer,
                    theme,
                    &renderer::Style {
                        text_color: if close_hovered { t.text } else { t.muted },
                    },
                    glyph,
                    mouse::Cursor::Unavailable,
                    clip,
                );
            }
        }

        tabs::fade_edges(renderer, strip, &frame.scroll, t.window);
        });

        if frame.arrows.is_some() {
            for (part, glyph, hit_here, can) in [
                (
                    PREV,
                    prev,
                    hovered == Some(Hit::Prev(index)),
                    frame.scroll.can_back(),
                ),
                (
                    NEXT,
                    next,
                    hovered == Some(Hit::Next(index)),
                    frame.scroll.can_forth(),
                ),
            ] {
                if let Some(glyph) = glyph {
                    tabs::draw_arrow(
                        renderer,
                        t,
                        theme,
                        &entry.parts[part],
                        &tree.children[part],
                        glyph,
                        can,
                        hit_here,
                        clip,
                    );
                }
            }
        }

        if let (Some(square), Some(glyph)) = (frame.chevron, chevron) {
            let hot = hovered == Some(Hit::Chevron(index));

            if hot {
                renderer.fill_quad(
                    Quad {
                        bounds: (square + origin).shrink(4.0),
                        border: border::rounded(crate::theme::shape::radius(3.0)),
                        ..Quad::default()
                    },
                    Background::Color(t.layer(0.08)),
                );
            }

            entry.parts[CHEVRON].as_widget().draw(
                &tree.children[CHEVRON],
                renderer,
                theme,
                &renderer::Style {
                    text_color: if hot { t.text } else { t.muted },
                },
                glyph,
                mouse::Cursor::Unavailable,
                clip,
            );
        }

        for (part, part_layout) in [
            (ACTIONS, actions.filter(|_| frame.actions.width > 0.0)),
            (MENU, menu),
        ] {
            if let Some(part_layout) = part_layout {
                entry.parts[part].as_widget().draw(
                    &tree.children[part],
                    renderer,
                    theme,
                    &renderer::Style {
                        text_color: t.muted,
                    },
                    part_layout,
                    cursor,
                    clip,
                );
            }
        }

        if entry.shown.is_some()
            && let Some(body_layout) = body
            && let Some(body_clip) = (frame.body + origin).intersection(clip)
        {
            renderer.with_layer(body_clip, |renderer| {
                entry.parts[BODY].as_widget().draw(
                    &tree.children[BODY],
                    renderer,
                    theme,
                    &renderer::Style { text_color: t.text },
                    body_layout,
                    cursor,
                    &body_clip,
                );
            });
        }
    }

    /// İmlecin yanında sürüklenen sekme.
    #[allow(clippy::too_many_arguments)]
    fn draw_ghost(
        &self,
        index: usize,
        tab: usize,
        position: Point,
        tree: &Tree,
        layouts: &[Layout<'_>],
        renderer: &mut Renderer,
        theme: &Theme,
        t: &Tokens,
    ) {
        let (Some(head), Some(entry_layout)) = (
            self.stacks.get(index).and_then(|entry| entry.tabs.get(tab)),
            layouts.get(index),
        ) else {
            return;
        };
        let Some(label) = entry_layout
            .children()
            .nth(TABS + tab)
            .and_then(|head_layout| head_layout.children().nth(2))
        else {
            return;
        };
        let label_bounds = label.bounds();
        let height = tabs::height() - 4.0;
        let chip = Rectangle::new(
            Point::new(position.x + 14.0, position.y + 10.0),
            Size::new(label_bounds.width + 2.0 * tabs::PAD, height),
        );

        renderer.fill_quad(
            Quad {
                bounds: chip,
                border: Border {
                    color: t.accent,
                    width: 1.0,
                    radius: radius().into(),
                },
                shadow: Shadow {
                    color: t.shadow(),
                    offset: Vector::new(0.0, 4.0),
                    blur_radius: 12.0,
                },
                ..Quad::default()
            },
            Background::Color(t.popover),
        );

        let offset = Vector::new(
            chip.x + tabs::PAD - label_bounds.x,
            chip.center_y() - label_bounds.center_y(),
        );

        renderer.with_translation(offset, |renderer| {
            head.parts[2].as_widget().draw(
                &tree.children[index + 1].children[TABS + tab].children[2],
                renderer,
                theme,
                &renderer::Style { text_color: t.text },
                label,
                mouse::Cursor::Unavailable,
                &Rectangle::INFINITE,
            );
        });
    }
}

impl<'a, K, Message> From<DockSpace<'a, K, Message>> for Element<'a, Message>
where
    K: Copy + PartialEq + 'static,
    Message: Clone + 'a,
{
    fn from(dock: DockSpace<'a, K, Message>) -> Self {
        Element::new(dock)
    }
}

/// Sekmede kapatma düğmesi görünür mü: öndeki sekmede her zaman, arkadakinde üzerine gelince.
fn shows_close<K, Message>(head: &Head<'_, K, Message>, active: bool, hovered: bool) -> bool {
    head.closable && (active || hovered)
}

/// Listeden anahtarın ağacını alır.
fn take<K: PartialEq>(trees: &mut Vec<(K, Tree)>, key: K) -> Option<Tree> {
    let index = trees.iter().position(|(stored, _)| *stored == key)?;
    Some(trees.swap_remove(index).1)
}

fn resize_interaction(right: bool, bottom: bool) -> mouse::Interaction {
    match (right, bottom) {
        (true, true) => mouse::Interaction::ResizingDiagonallyDown,
        (true, false) => mouse::Interaction::ResizingHorizontally,
        _ => mouse::Interaction::ResizingVertically,
    }
}

/// Boyutlandırılabilen pencerenin sağ alt köşesindeki nokta üçgeni.
fn draw_grip(renderer: &mut Renderer, t: &Tokens, bounds: Rectangle) {
    let right = bounds.x + bounds.width;
    let bottom = bounds.y + bounds.height;
    let color = t.muted.scale_alpha(0.7);

    for (column, row) in [(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (0, 2)] {
        fill(
            renderer,
            Rectangle {
                x: right - 5.0 - 4.0 * column as f32,
                y: bottom - 5.0 - 4.0 * row as f32,
                width: 2.0,
                height: 2.0,
            },
            color,
        );
    }
}

fn fill(renderer: &mut Renderer, bounds: Rectangle, color: Color) {
    renderer.fill_quad(
        Quad {
            bounds,
            ..Quad::default()
        },
        Background::Color(color),
    );
}

#[cfg(test)]
mod tests;

/// Gerçek olaylarla: sekmeyi başka yığına ve ortaya sürükleme, daraltma,
/// alanı boyutlandırma, kapatma ve Esc ile vazgeçme.
#[cfg(all(test, feature = "snapshot"))]
mod interaction;
