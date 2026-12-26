//! Şerit grupları ve grup içi yerleşim yardımcıları.

use std::rc::Rc;

use iced::advanced::widget;
use iced::widget::text::{Fragment, IntoFragment};
use iced::widget::{Column, button, column, container, row, space, text, tooltip};
use iced::{Center, Color, Element, Fill, Length, Padding, Size, Top};

use super::control::Form;
use super::{Button, ICON, ROW_GAP, caption_height, content_height, row_height};
use crate::icon::{Icon, Tone, icon};
use crate::style;
use crate::theme::typography;
use crate::widget::context_menu::{Menu, MenuButton};
use crate::widget::dropdown::{Dropdown, Reaction};
use crate::widget::key_tip::{KeyTip, Place, key_tip};
use crate::widget::{Tip, tip};

/// The header of a group's seldom used tools in its folded panel (G30-45).
pub const MORE_TOOLS: &str = "Diğer araçlar";
/// The header of the commands last run, first in a long menu (G30-45).
pub const RECENT: &str = "Son kullanılanlar";
/// The corner's word and its caret (docs/adr/9395): a bare arrow beside the group's name went unseen; “Diğer ▾” says
/// what is there and that it opens.
const MORE_WORD: &str = "Diğer";
const CORNER_CARET: f32 = 9.0;
const CORNER_PAD: f32 = 4.0;

/// The corner's width in the caption row: its word, its caret and their room.
fn corner_width() -> f32 {
    typography::measured_width(MORE_WORD, foot_size(), false).ceil()
        + 2.0
        + CORNER_CARET
        + CORNER_PAD * 2.0
}

/// Başlıklı araç grubu (panel). Altta ortalanmış grup adı bulunur.
///
/// Düğmelerle ([`Group::tool`]) kurulan ya da kendi görünüşünü veren
/// ([`Group::custom`]) grup şeride sığmak için küçülür: panel önce bütün
/// düğmelerini küçük etiketliye indirir, sığmazsa adını taşıyan tek düğmeye
/// katlanır (DESIGN.md §7.3.1). Şeritte hiçbir düğme yalnız ikonla kalmaz:
/// başlık her zaman görünür (sahibin kuralı, 7 Kasım 2026); yalnız ikon
/// seviyesi (2) etiketli seviyeyle (1) aynı çizilir ve genişlik kazandırmadığı
/// için sığdırmada atlanır. [`Group::push`] ile verilen öğeler (alanlar,
/// galeriler) olduğu gibi kalır.
pub struct Group<'a, Message> {
    title: Fragment<'a>,
    icon: Icon,
    content: Content<'a, Message>,
    keep: bool,
    /// Keeps its place and size with every button off (Pano, usage review G30-47).
    steady: bool,
    labels: bool,
    more: Option<Rc<dyn Fn() -> Menu<Message> + 'a>>,
    /// The group's commands last run: first in a long folded panel (usage review G30-45).
    recent: Option<Rc<dyn Fn() -> Menu<Message> + 'a>>,
    /// How many commands are under the corner (its tip says so); none: not said.
    more_count: Option<usize>,
    launcher: Option<(Message, String)>,
    /// Başlatıcının simgesi: açtığı komutunki; yoksa genel çapraz ok.
    launcher_icon: Option<Icon>,
    /// A command shown by the search is under the ▾, or in the folded panel.
    flash_more: bool,
    flash_folded: bool,
    /// Harf ipuçları: tek düğmeye katlanmışken, ▾'in ve pencere açıcının.
    /// The key tips on the folded button and on the corner.
    key_tips: [Option<KeyTip>; 2],
    /// ▾'in ve tek düğmeye katlanmış hâlin menüsünün kimliği (klavyeyle açılır).
    menu_ids: Option<(widget::Id, widget::Id)>,
}

enum Content<'a, Message> {
    /// Olduğu gibi çizilen öğeler.
    Fixed(Vec<Element<'a, Message>>),
    /// Şeridin panelin genişliğine göre dizdiği düğmeler.
    Tools(Vec<Button<'a, Message>>),
    /// Kendi görünüşü (0, 1 ve 2. seviyelerdeki genişliği ve çizimi) ve
    /// katlanınca açılan menüsü.
    Custom {
        widths: [f32; 3],
        view: Rc<dyn Fn(Level) -> Element<'a, Message> + 'a>,
        menu: Rc<dyn Fn() -> Menu<Message> + 'a>,
    },
}

/// Panelin sağındaki ve solundaki iç boşluk.
const PANEL_PAD: f32 = 5.0;
/// Paneldeki öğeler arası.
const ITEM_GAP: f32 = 2.0;
/// Başlığın iki yanındaki pay.
const FOOT_PAD: f32 = 14.0;

impl<'a, Message: Clone + 'a> Group<'a, Message> {
    pub fn new(title: impl IntoFragment<'a>) -> Self {
        Self {
            title: title.into_fragment(),
            icon: Icon::More,
            content: Content::Tools(Vec::new()),
            keep: false,
            steady: false,
            // Başlıklar her zaman görünür (DESIGN.md §7.3.1): yalnız ikon seviyesi yok.
            labels: true,
            more: None,
            recent: None,
            more_count: None,
            launcher: None,
            launcher_icon: None,
            flash_more: false,
            flash_folded: false,
            key_tips: [None, None],
            menu_ids: None,
        }
    }

    /// Büyük düğme, [`Stack`] veya [`Row`] ekler; grup olduğu gibi kalır.
    pub fn push(mut self, item: impl Into<Element<'a, Message>>) -> Self {
        match &mut self.content {
            Content::Fixed(items) => items.push(item.into()),
            Content::Tools(tools) => {
                let mut items: Vec<Element<'a, Message>> =
                    tools.drain(..).map(Element::from).collect();
                items.push(item.into());
                self.content = Content::Fixed(items);
            }
            Content::Custom { view, .. } => {
                self.content = Content::Fixed(vec![view(0), item.into()]);
            }
        }
        self
    }

    /// Düğme ekler: büyük düğmeler tek başına, küçükler sütunda üçer durur.
    pub fn tool(mut self, button: Button<'a, Message>) -> Self {
        match &mut self.content {
            Content::Tools(tools) => tools.push(button),
            Content::Fixed(items) => items.push(button.into()),
            Content::Custom { .. } => {}
        }
        self
    }

    /// Kendi görünüşü olan grup (ör. tema seçimi): `width` tam genişliği,
    /// `menu` katlanınca açılan menüdür.
    pub fn custom(
        self,
        width: f32,
        view: impl Fn() -> Element<'a, Message> + 'a,
        menu: impl Fn() -> Menu<Message> + 'a,
    ) -> Self {
        self.stepped([width; 3], move |_| view(), menu)
    }

    /// Kendi görünüşü seviyeyle daralan grup (ör. etkin katman ve yeni
    /// nesnelerin özellikleri: alanlar kısalır, düğmeler yalnız ikona iner):
    /// `widths` 0, 1 ve 2. seviyelerin tam genişlikleri, `view` seviyedeki
    /// çizimi, `menu` 3. seviyede tek düğmeye katlanınca açılan menüdür.
    /// Genişlik kazandırmayan seviye atlanır (bkz. [`fit`](super::fit)).
    pub fn stepped(
        mut self,
        widths: [f32; 3],
        view: impl Fn(Level) -> Element<'a, Message> + 'a,
        menu: impl Fn() -> Menu<Message> + 'a,
    ) -> Self {
        self.content = Content::Custom {
            widths,
            view: Rc::new(view),
            menu: Rc::new(menu),
        };
        self
    }

    /// Katlanmış panelin düğmesindeki ikon.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Sekmenin ana araçları: öbür paneller tek düğmeye katlanana kadar büyük
    /// düğmelerini korur (Giriş'te Çizim ve
    /// Değiştir; bkz. [`fit`](super::fit)).
    pub fn keep(mut self, keep: bool) -> Self {
        self.keep = keep;
        self
    }

    /// Whether command names are kept while shrinking (the default, the owner's rule of 7 November 2026): the
    /// icon-only presentation is skipped and a narrow group folds into its named menu. `false` gives the icon-only
    /// step back (a test of the fit; no panel of the app).
    pub fn labels(mut self, keep: bool) -> Self {
        self.labels = keep;
        self
    }

    /// Whether it keeps its place with every button off (a group used all the time: Pano), else it folds into its
    /// named button while none of its buttons can do anything (usage review G30-47).
    pub fn steady(mut self, steady: bool) -> Self {
        self.steady = steady;
        self
    }

    /// Every button off and nothing to keep it open: the group folds into its named button, its panel still lists
    /// them, each saying why it is off (G30-47).
    fn idle(&self) -> bool {
        !self.steady
            && !self.keep
            && matches!(&self.content, Content::Tools(tools)
                if !tools.is_empty() && tools.iter().all(|tool| !tool.is_enabled()))
    }

    fn labelled_level(&self, level: Level) -> Level {
        if self.idle() {
            return 3;
        }
        if self.labels && level == 2 { 1 } else { level }
    }

    /// Seyrek araçlar: grubun sağ alt köşesindeki ⌄ ile açılır (kullanım
    /// incelemesi G30-44).
    pub fn more(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.more = Some(Rc::new(menu));
        self
    }

    /// Grubun son çalıştırılan komutları: uzun köşe ve katlanmış panelinde en
    /// üstte, “Son kullanılanlar” başlığıyla (kullanım incelemesi G30-45).
    pub fn recent(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.recent = Some(Rc::new(menu));
        self
    }

    /// Köşenin altındaki seyrek araçların sayısı: köşenin ipucu söyler
    /// (“12 araç daha”).
    pub fn more_count(mut self, count: usize) -> Self {
        self.more_count = Some(count);
        self
    }

    /// Yeri gösterilen komut seyrek araçlarda: köşe düğmesi kısa süre vurgu
    /// çerçevesiyle çizilir.
    pub fn flash_more(mut self, flash: bool) -> Self {
        self.flash_more = flash;
        self
    }

    /// Yeri gösterilen komut bu panelde: panel tek düğmeye katlanmışsa o
    /// düğme kısa süre vurgu çerçevesiyle çizilir.
    pub fn flash_folded(mut self, flash: bool) -> Self {
        self.flash_folded = flash;
        self
    }

    /// Harf ipuçları: tek düğmeye katlanmış hâlinde (`folded`) ve köşe
    /// düğmesinde (`corner`: seyrek araçlar ve grubun ayarı, G30-44).
    pub fn key_tips(mut self, folded: Option<KeyTip>, corner: Option<KeyTip>) -> Self {
        self.key_tips = [folded, corner];
        self
    }

    /// Köşenin (`more`) ve tek düğmeye katlanmış hâlin (`folded`) menülerinin
    /// kimlikleri: klavyeyle açılırlar ([`open_menu`](crate::widget::context_menu::open_menu)).
    pub fn menu_ids(mut self, more: impl Into<widget::Id>, folded: impl Into<widget::Id>) -> Self {
        self.menu_ids = Some((more.into(), folded.into()));
        self
    }

    /// Grubun ayarı: köşe panelinin sonunda “<ad>…” satırı (G30-49; her
    /// grupta aynı yerde, ayrı bir işaret yok).
    pub fn launcher(mut self, message: Message, title: impl Into<String>) -> Self {
        self.launcher = Some((message, title.into()));
        self
    }

    /// Ayar satırının simgesi: neyi açtığını gösteren (ayarlar, katman stili); verilmezse genel çapraz ok.
    pub fn launcher_icon(mut self, icon: Icon) -> Self {
        self.launcher_icon = Some(icon);
        self
    }

    /// Şeridin boyutuna göre küçülebilir mi.
    pub(crate) fn adaptive(&self) -> bool {
        !matches!(self.content, Content::Fixed(_))
    }

    /// Öbür paneller tek düğmeye katlanana kadar büyük düğmelerini korur mu.
    pub fn keeps(&self) -> bool {
        self.keep
    }

    /// Dört seviyedeki genişlikleri (piksel): şeridin [`fit`](super::fit)'i
    /// bunlarla seçer; uygulama sekmelerinin sığdığını sınamak için okur.
    pub fn widths(&self) -> [f32; 4] {
        [0, 1, 2, 3].map(|level| self.width(level))
    }

    /// Seviyedeki genişliği (piksel, sağındaki bölücü dahil).
    pub(crate) fn width(&self, level: Level) -> f32 {
        let level = self.labelled_level(level);
        let body = match (&self.content, level) {
            (_, 3) => return self.folded_width() + PANEL_PAD * 2.0 + 1.0,
            (Content::Tools(tools), level) => tools_width(tools, level),
            (Content::Custom { widths, .. }, level) => widths[usize::from(level.min(2))],
            (Content::Fixed(_), _) => 0.0,
        };
        body.max(self.foot_width()) + PANEL_PAD * 2.0 + 1.0
    }

    /// Başlık satırının genişliği: ortada ad, sağ köşede düğme; ad ortada
    /// kalsın diye köşenin yeri iki yanda da ayrılır.
    fn foot_width(&self) -> f32 {
        let title = typography::measured_width(&self.title, foot_size(), false);
        let corner = if self.has_corner() {
            corner_width() * 2.0
        } else {
            0.0
        };
        title + FOOT_PAD * 2.0 + corner
    }

    /// Whether the group has a corner button: seldom used tools or settings under it.
    fn has_corner(&self) -> bool {
        self.more.is_some() || self.launcher.is_some()
    }

    /// Tek düğmeye katlanmış hâlinin genişliği.
    fn folded_width(&self) -> f32 {
        let s = typography::scaled;
        let label = typography::measured_width(&self.title, typography::caption(), false) + 14.0;
        label.ceil().clamp(s(50.0), s(110.0))
    }

    /// Grubu seviyede çizer: 0 tasarlandığı gibi, 1 bütün düğmeler küçük
    /// etiketli, 2 yalnız ikon, 3 adını taşıyan tek düğme.
    pub(crate) fn view(&self, level: Level) -> Element<'a, Message> {
        let level = self.labelled_level(level);
        if level >= 3 {
            return self.folded();
        }
        let body: Element<'a, Message> = match &self.content {
            Content::Tools(tools) => tools_row(tools, level),
            Content::Custom { view, .. } => view(level),
            Content::Fixed(_) => space::horizontal().width(0).into(),
        };
        self.frame(body, self.width(level) - 1.0)
    }

    /// Gövde ve altında başlık satırı; genişlik sığdırmanın hesapladığıdır
    /// (bölücü hariç), içerik ona göre ortalanır.
    fn frame(&self, body: impl Into<Element<'a, Message>>, width: f32) -> Element<'a, Message> {
        column![
            container(body).height(content_height()).align_y(Top),
            self.foot(),
        ]
        .width(width)
        .padding(Padding {
            top: super::PANEL_PADDING_TOP,
            right: PANEL_PAD,
            bottom: super::PANEL_PADDING_BOTTOM,
            left: PANEL_PAD,
        })
        .height(Fill)
        .align_x(Center)
        .into()
    }

    /// Başlık satırı: ortada ad; sağ köşede, grubun seyrek araçları ya da
    /// ayarı varsa, onları açan “Diğer ▾”: şeritte görünen araçlar orada
    /// yinelenmez. Ad her grupta ortadadır, köşe düğmesi olsun olmasın.
    fn foot(&self) -> Element<'a, Message> {
        let title = text(self.title.clone())
            .font(typography::ui())
            .size(foot_size())
            .wrapping(iced::widget::text::Wrapping::None)
            .style(style::text::muted);
        let corner: Element<'a, Message> = if self.has_corner() {
            let menu = self.corner_menu();
            // In the names' ink, not the title's quiet one: it is a button.
            let mut button = MenuButton::new(
                container(
                    row![
                        text(MORE_WORD)
                            .font(typography::ui())
                            .size(foot_size())
                            .wrapping(iced::widget::text::Wrapping::None),
                        icon(Icon::Caret).size(CORNER_CARET),
                    ]
                    .spacing(2)
                    .align_y(Center),
                )
                .padding([0.0, CORNER_PAD])
                .center_y(caption_height()),
                move || menu(),
            );
            if let Some((more, _)) = &self.menu_ids {
                button = button.id(more.clone());
            }
            let said = match (
                self.more.is_some(),
                self.more_count,
                self.launcher.is_some(),
            ) {
                (true, Some(n), false) => format!("{n} araç daha"),
                (true, Some(n), true) => format!("{n} araç daha ve grubun ayarı"),
                (true, None, false) => "Diğer araçlar".to_owned(),
                (true, None, true) => "Diğer araçlar ve grubun ayarı".to_owned(),
                (false, _, _) => "Grubun ayarı".to_owned(),
            };
            key_tip(
                super::flashed(
                    tip(
                        button,
                        Tip::new(format!("{}: {said}", self.title)),
                        tooltip::Position::Bottom,
                    ),
                    self.flash_more,
                ),
                self.key_tips[1].clone(),
                Place::Icon(corner_width() / 2.0),
            )
        } else {
            space::horizontal().width(0).into()
        };
        row![
            space::horizontal().width(Fill),
            title,
            container(corner).width(Fill).align_x(iced::Right),
        ]
        .height(caption_height())
        .align_y(Center)
        .into()
    }

    /// The corner's panel: the seldom used tools under their own sections, then the group's settings. What the ribbon
    /// shows beside it is not said again (docs/adr/9513).
    fn corner_menu(&self) -> Rc<dyn Fn() -> Menu<Message> + 'a> {
        let more = self.more.clone();
        let launcher = self.launcher.clone();
        let glyph = self.launcher_icon.unwrap_or(Icon::Maximize);
        Rc::new(move || {
            let menu = more.as_ref().map_or_else(Menu::new, |more| more());
            with_launcher(menu, more.is_some(), launcher.as_ref(), glyph)
        })
    }

    /// The panel of the group folded into one button: all of its tools, for none is on the ribbon then, the seldom used
    /// ones after them, and its settings (G30-45): one panel, no menu inside a menu.
    fn whole_menu(&self) -> Rc<dyn Fn() -> Menu<Message> + 'a> {
        let folded = self.folded_menu();
        let launcher = self.launcher.clone();
        let glyph = self.launcher_icon.unwrap_or(Icon::Maximize);
        let recent = self.recent.clone();
        Rc::new(move || {
            let menu = folded();
            // A long panel's commands last run first (G30-45); a short one is read at a glance.
            let menu = match recent.as_ref().map(|recent| recent()) {
                Some(recent) if menu.is_long() && !recent.is_empty() => Menu::new()
                    .header(RECENT)
                    .append(recent)
                    .separator()
                    .append(menu),
                _ => menu,
            };
            with_launcher(menu, true, launcher.as_ref(), glyph)
        })
    }

    /// Adını taşıyan tek düğme; tıklayınca panelin araçları menüde açılır.
    fn folded(&self) -> Element<'a, Message> {
        let width = self.folded_width();
        let menu = self.whole_menu();
        let face = container(
            column![
                icon(self.icon)
                    .size(super::LARGE_ICON)
                    .weight(super::LARGE_WEIGHT),
                row![
                    text(self.title.clone())
                        .font(typography::ui())
                        .size(typography::caption())
                        .wrapping(iced::widget::text::Wrapping::None),
                    icon(Icon::Caret).size(10.0),
                ]
                .spacing(3)
                .align_y(Center),
            ]
            .spacing(typography::scaled(6.0))
            .align_x(Center),
        )
        .center_x(width)
        .height(Fill)
        .padding(Padding {
            top: typography::scaled(10.0),
            ..Padding::ZERO
        });
        let mut folded = MenuButton::new(face, move || menu());
        if let Some((_, id)) = &self.menu_ids {
            folded = folded.id(id.clone());
        }
        container(super::flashed(
            key_tip(
                tip(
                    folded,
                    Tip::new(self.title.to_string()).body(
                        "Pencere dar olduğu için panel tek düğmeye katlandı; tıklayınca araçları açılır.",
                    ),
                    tooltip::Position::Bottom,
                ),
                self.key_tips[0].clone(),
                Place::Bottom,
            ),
            self.flash_folded,
        ))
        .width(self.width(3) - 1.0)
        .padding(Padding {
            top: super::PANEL_PADDING_TOP,
            right: PANEL_PAD,
            bottom: super::PANEL_PADDING_BOTTOM,
            left: PANEL_PAD,
        })
        .height(Fill)
        .into()
    }

    /// Katlanmış panelin menüsü: düğmeleri (aileler alt menü) ve seyrek araçları.
    fn folded_menu(&self) -> Rc<dyn Fn() -> Menu<Message> + 'a> {
        let title = self.title.to_string();
        let more = self.more.clone();
        match &self.content {
            // Kendi menüsü, ardından seyrek araçları aynı panelde başlığıyla (G30-45: alt menü yok).
            Content::Custom { menu, .. } => match more {
                Some(more) => {
                    let menu = menu.clone();
                    Rc::new(move || seldom(menu().separator(), more()))
                }
                None => menu.clone(),
            },
            Content::Tools(tools) => {
                let tools = tools.clone();
                Rc::new(move || {
                    let menu = tools
                        .iter()
                        .fold(Menu::new().header(title.clone()), |menu, tool| {
                            tool.menu_entry(menu)
                        });
                    match &more {
                        Some(more) => seldom(menu.separator(), more()),
                        None => menu,
                    }
                })
            }
            Content::Fixed(_) => Rc::new(Menu::new),
        }
    }
}

/// The group's settings last in its panel, under a line when something stands before them.
fn with_launcher<Message: Clone>(
    menu: Menu<Message>,
    after: bool,
    launcher: Option<&(Message, String)>,
    glyph: Icon,
) -> Menu<Message> {
    match launcher {
        Some((message, name)) => if after { menu.separator() } else { menu }
            .item(name.clone(), message.clone())
            .icon(glyph),
        None => menu,
    }
}

/// A panel's seldom used tools after its own: under Diğer araçlar, or under their own sections' titles when they have
/// them (the catalog's, G30-45).
fn seldom<Message: Clone>(menu: Menu<Message>, more: Menu<Message>) -> Menu<Message> {
    if more.starts_with_header() {
        menu.append(more)
    } else {
        menu.header(MORE_TOOLS).append(more)
    }
}

/// Başlık satırının yazı boyutu (DESIGN.md: `--fs-2xs`).
fn foot_size() -> f32 {
    typography::caption() - 1.0
}

/// Panelin seviyesi: 0 tasarlandığı gibi, 1 küçük etiketli, 2 yalnız
/// ikon, 3 tek düğme.
pub type Level = u8;

/// A piece of a group's row: a large button alone, or a column of three small ones in one form.
enum Piece<'b, 'a, Message> {
    Large(&'b Button<'a, Message>),
    Column(Form, Vec<&'b Button<'a, Message>>),
}

/// The group's row at the level (usage review G30-44): a large button stands alone, small ones stand three to a column,
/// and every column is full. A run of small buttons that would leave one or two over gives its first one or two the
/// large form, so no column is half empty.
fn pieces<'b, 'a, Message: Clone>(
    tools: &'b [Button<'a, Message>],
    level: Level,
) -> Vec<Piece<'b, 'a, Message>> {
    let small = if level >= 2 { Form::Icon } else { Form::Small };
    let mut pieces = Vec::new();
    let mut at = 0;
    while at < tools.len() {
        if tools[at].large_at(level) {
            pieces.push(Piece::Large(&tools[at]));
            at += 1;
            continue;
        }
        let end = tools[at..]
            .iter()
            .position(|tool| tool.large_at(level))
            .map_or(tools.len(), |n| at + n);
        let spare = (end - at) % 3;
        pieces.extend(tools[at..at + spare].iter().map(Piece::Large));
        pieces.extend(
            tools[at + spare..end]
                .chunks(3)
                .map(|column| Piece::Column(small, column.iter().collect())),
        );
        at = end;
    }
    pieces
}

/// A column's width: its widest button's, which every button of it takes.
fn column_width<Message: Clone>(form: Form, column: &[&Button<'_, Message>]) -> f32 {
    column
        .iter()
        .map(|tool| tool.width(form))
        .fold(0.0, f32::max)
}

/// Düğmeleri seviyede dizer: büyükler tek başına, küçükler dolu sütunlarda
/// üçer; bir sütunun düğmeleri aynı genişliktedir (G30-44).
fn tools_row<'a, Message: Clone + 'a>(
    tools: &[Button<'a, Message>],
    level: Level,
) -> Element<'a, Message> {
    pieces(tools, level)
        .into_iter()
        .fold(
            iced::widget::Row::new().spacing(ITEM_GAP),
            |row, piece| match piece {
                Piece::Large(tool) => row.push(tool.render(Form::Large)),
                Piece::Column(form, column) => {
                    let width = column_width(form, &column);
                    row.push(
                        Column::with_children(
                            column.iter().map(|tool| tool.render_in(form, Some(width))),
                        )
                        .spacing(ROW_GAP),
                    )
                }
            },
        )
        .into()
}

/// [`tools_row`]'un genişliği.
fn tools_width<Message: Clone>(tools: &[Button<'_, Message>], level: Level) -> f32 {
    let pieces = pieces(tools, level);
    let total: f32 = pieces
        .iter()
        .map(|piece| match piece {
            Piece::Large(tool) => tool.width(Form::Large),
            Piece::Column(form, column) => column_width(*form, column),
        })
        .sum();
    total + ITEM_GAP * pieces.len().saturating_sub(1) as f32
}

impl<'a, Message: Clone + 'a> From<Group<'a, Message>> for Element<'a, Message> {
    fn from(group: Group<'a, Message>) -> Self {
        if group.adaptive() {
            return group.view(0);
        }
        let Content::Fixed(items) = group.content else {
            unreachable!("adaptive groups return above")
        };
        column![
            container(iced::widget::Row::with_children(items).spacing(ITEM_GAP))
                .height(content_height())
                .align_y(Top),
            container(
                text(group.title)
                    .font(typography::ui())
                    .size(foot_size())
                    .style(style::text::muted)
            )
            .height(caption_height())
            .align_y(Center),
        ]
        .padding(Padding {
            top: super::PANEL_PADDING_TOP,
            right: PANEL_PAD + 3.0,
            bottom: super::PANEL_PADDING_BOTTOM,
            left: PANEL_PAD + 3.0,
        })
        .height(Fill)
        .align_x(Center)
        .into()
    }
}

/// Öğeleri ızgara satırlarına üstten hizalı, alt alta dizer. Üçten az
/// öğeli yığınlar da üst satırlara oturur; böylece gruplar arasında satırlar
/// hizalı kalır.
pub struct Stack<'a, Message> {
    items: Vec<Element<'a, Message>>,
    width: Length,
}

impl<'a, Message: 'a> Stack<'a, Message> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            width: Length::Shrink,
        }
    }

    /// Küçük düğme, [`Field`] veya [`Row`] ekler.
    pub fn push(mut self, item: impl Into<Element<'a, Message>>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }
}

impl<'a, Message: 'a> Default for Stack<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Message: 'a> From<Stack<'a, Message>> for Element<'a, Message> {
    fn from(stack: Stack<'a, Message>) -> Self {
        Column::with_children(stack.items)
            .spacing(ROW_GAP)
            .width(stack.width)
            .into()
    }
}

/// Bir ızgara satırında eşit genişlikli hücreler (ör. Göster, Gizle,
/// Sığdır).
pub struct Row<'a, Message> {
    items: Vec<Element<'a, Message>>,
}

impl<'a, Message: 'a> Row<'a, Message> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }

    pub fn push(mut self, item: impl Into<Element<'a, Message>>) -> Self {
        self.items.push(item.into());
        self
    }
}

impl<'a, Message: 'a> Default for Row<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Message: 'a> From<Row<'a, Message>> for Element<'a, Message> {
    fn from(cells: Row<'a, Message>) -> Self {
        iced::widget::Row::with_children(
            cells
                .items
                .into_iter()
                .map(|item| container(item).width(Fill).into()),
        )
        .height(row_height())
        .into()
    }
}

/// Bir ızgara satırında önde küçük bir işaret (ör. renk örneği) ve bir
/// kontrol (ör. açılır liste). İşaret küçük düğmelerin ikon sütununa,
/// kontrol ise etiket sütununa hizalanır.
pub struct Field<'a, Message> {
    leading: Element<'a, Message>,
    control: Element<'a, Message>,
}

impl<'a, Message: 'a> Field<'a, Message> {
    pub fn new(
        leading: impl Into<Element<'a, Message>>,
        control: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            leading: leading.into(),
            control: control.into(),
        }
    }
}

impl<'a, Message: 'a> From<Field<'a, Message>> for Element<'a, Message> {
    fn from(field: Field<'a, Message>) -> Self {
        row![
            container(field.leading).width(ICON).align_x(Center),
            field.control,
        ]
        .spacing(6)
        .padding([0, 6])
        .height(row_height())
        .align_y(Center)
        .into()
    }
}

/// Şeritte açılır alan (web'in şerit `Dropdown`'u): önde soluk adı (ör.
/// “Renk”), isteğe bağlı renk örneği, değeri ve açılır ok; tıklayınca menüsü
/// açılır. Genişliği verilir; sığmayan değer “…” ile kısalır.
pub struct Choice<'a, Message> {
    label: Option<String>,
    swatch: Option<Color>,
    /// The label's icon in its place (a narrow ribbon), muted as the label.
    label_glyph: Option<Icon>,
    /// The value's own icon (an object template's).
    glyph: Option<Icon>,
    value: String,
    width: f32,
    menu: Rc<dyn Fn() -> Menu<Message> + 'a>,
    tip: Option<Tip>,
}

impl<'a, Message: Clone + 'a> Choice<'a, Message> {
    /// `value` gösterilen seçim, `menu` tıklayınca açılan seçenekler.
    pub fn new(value: impl Into<String>, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        Self {
            label: None,
            swatch: None,
            label_glyph: None,
            glyph: None,
            value: value.into(),
            width: 150.0,
            menu: Rc::new(menu),
            tip: None,
        }
    }

    /// Değerden önceki soluk ad (ör. “Renk”, “Ölçek”).
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Değerden önce renk örneği (katmanın ya da rengin).
    pub fn swatch(mut self, color: Option<Color>) -> Self {
        self.swatch = color;
        self
    }

    /// Adın yerine alanın ikonu (dar şeritte Renk, Tip, Kalınlık, Ölçek),
    /// ad gibi soluk; verilince ad gösterilmez.
    pub fn label_icon(mut self, glyph: Option<Icon>) -> Self {
        self.label_glyph = glyph;
        self
    }

    /// Değerin kendi ikonu, renk örneğinden önce (ör. nesne şablonunun).
    pub fn icon(mut self, glyph: Option<Icon>) -> Self {
        self.glyph = glyph;
        self
    }

    /// Tam genişlik (piksel, yazı ölçeğiyle büyütülmüş).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    pub fn tip(mut self, tip: Tip) -> Self {
        self.tip = Some(tip);
        self
    }
}

impl<'a, Message: Clone + 'a> From<Choice<'a, Message>> for Element<'a, Message> {
    fn from(choice: Choice<'a, Message>) -> Self {
        const PAD: f32 = 6.0;
        const GAP: f32 = 5.0;
        const GLYPH: f32 = 13.0;
        let size = typography::caption();
        let mut room = choice.width - PAD * 2.0 - 2.0 - GAP - 9.0;
        let mut face = row![].spacing(GAP).align_y(Center);
        if let Some(glyph) = choice.label_glyph {
            room -= GLYPH + GAP;
            face = face.push(icon(glyph).size(GLYPH).tone(Tone::Muted));
        } else if let Some(label) = &choice.label {
            room -= typography::text_width(label, size) + GAP;
            face = face.push(
                text(label.clone())
                    .font(typography::ui())
                    .size(size)
                    .wrapping(iced::widget::text::Wrapping::None)
                    .style(style::text::muted),
            );
        }
        if let Some(glyph) = choice.glyph {
            room -= GLYPH + GAP;
            face = face.push(icon(glyph).size(GLYPH));
        }
        if let Some(color) = choice.swatch {
            room -= 10.0 + GAP;
            face = face.push(crate::widget::swatch(color));
        }
        let value = typography::elide(&choice.value, size, room.max(0.0)).into_owned();
        face = face
            .push(
                container(
                    text(value)
                        .font(typography::ui())
                        .size(size)
                        .wrapping(iced::widget::text::Wrapping::None),
                )
                .width(Fill)
                .clip(true),
            )
            .push(icon(Icon::ChevronDown).size(9.0).tone(Tone::Muted));
        let menu = choice.menu.clone();
        let field: Element<'a, Message> = MenuButton::new(
            container(face)
                .padding([0.0, PAD])
                .width(choice.width)
                .height(row_height() - 2.0)
                .align_y(Center)
                .style(style::container::field_box),
            move || menu(),
        )
        .edge()
        .into();
        let field = match choice.tip {
            Some(t) => tip(field, t, tooltip::Position::Bottom),
            None => field,
        };
        container(field).height(row_height()).align_y(Center).into()
    }
}

/// Galeri karosunun önizlemesi.
#[derive(Debug, Clone, PartialEq)]
pub enum Preview {
    /// Renk örneği.
    Color(Color),
    /// İkon.
    Icon(Icon),
    /// Çizgi örneği: rengi ve kalınlığı (piksel).
    Line(Color, f32),
}

/// Galerideki seçenek.
#[derive(Debug, Clone, PartialEq)]
pub struct Tile {
    pub label: String,
    pub preview: Preview,
}

impl Tile {
    pub fn new(label: impl Into<String>, preview: Preview) -> Self {
        Self {
            label: label.into(),
            preview,
        }
    }
}

/// Şerit galerisi: seçeneklerin önizlemeleri bir satırda; ⌄ düğmesi
/// hepsini ızgarada açar. Satırdaki karolar seçili karoyu içerecek biçimde
/// kayar.
pub struct Gallery<'a, Message> {
    tiles: Vec<Tile>,
    selected: Option<usize>,
    on_select: Rc<dyn Fn(usize) -> Message + 'a>,
    columns: usize,
}

impl<'a, Message: Clone + 'a> Gallery<'a, Message> {
    pub fn new(
        tiles: impl IntoIterator<Item = Tile>,
        selected: Option<usize>,
        on_select: impl Fn(usize) -> Message + 'a,
    ) -> Self {
        Self {
            tiles: tiles.into_iter().collect(),
            selected,
            on_select: Rc::new(on_select),
            columns: 4,
        }
    }

    /// Satırda görünen karo sayısı (varsayılan 4).
    pub fn columns(mut self, columns: usize) -> Self {
        self.columns = columns.max(1);
        self
    }
}

/// Karonun genişliği ve önizlemenin boyutu.
const TILE: f32 = 50.0;
const PREVIEW: Size = Size::new(34.0, 20.0);
/// Açılan ızgarada bir satırdaki karo sayısı.
const GRID_COLUMNS: usize = 5;

impl<'a, Message: Clone + 'a> From<Gallery<'a, Message>> for Element<'a, Message> {
    fn from(gallery: Gallery<'a, Message>) -> Self {
        let Gallery {
            tiles,
            selected,
            on_select,
            columns,
        } = gallery;
        let width = typography::scaled(TILE);

        // Seçili karo satırda kalır: satır gerekirse onu son karo yapacak
        // kadar kayar.
        let first = selected.map_or(0, |selected| (selected + 1).saturating_sub(columns));
        let inline = tiles.iter().enumerate().skip(first).take(columns).fold(
            iced::widget::Row::new().spacing(1),
            |row, (index, tile)| {
                row.push(
                    button(tile_content(tile))
                        .on_press((on_select)(index))
                        .width(width)
                        .height(content_height())
                        .padding([4, 2])
                        .style(style::button::tool(selected == Some(index))),
                )
            },
        );

        let grid_tiles = tiles.clone();
        let reduce_select = on_select.clone();

        let more = Dropdown::new(
            container(icon(Icon::ChevronDown).size(10.0))
                .center_x(typography::scaled(16.0))
                .center_y(content_height())
                .style(style::container::field_box),
            || (),
            move |_: &()| grid(&grid_tiles, selected),
            move |_: &mut (), index: usize| Reaction::commit((reduce_select)(index)),
        );

        row![inline, more].spacing(2).into()
    }
}

/// Karonun içeriği: önizleme ve adı.
fn tile_content<'a, Message: 'a>(tile: &Tile) -> Element<'a, Message> {
    // Karolar eşit genişliktedir; uzun ad kırpılır.
    column![
        preview(&tile.preview),
        container(
            text(tile.label.clone())
                .font(typography::ui())
                .size(typography::caption())
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .center_x(Fill)
        .clip(true),
    ]
    .spacing(4)
    .width(Fill)
    .align_x(Center)
    .into()
}

fn preview<'a, Message: 'a>(preview: &Preview) -> Element<'a, Message> {
    let size = Size::new(
        typography::scaled(PREVIEW.width),
        typography::scaled(PREVIEW.height),
    );

    match preview {
        Preview::Color(color) => container(space::horizontal())
            .width(size.width)
            .height(size.height)
            .style(style::container::swatch(*color))
            .into(),
        Preview::Icon(glyph) => container(icon(*glyph).size(20.0))
            .center_x(size.width)
            .center_y(size.height)
            .into(),
        Preview::Line(color, weight) => {
            let (color, weight) = (*color, *weight);

            container(
                container(space::horizontal())
                    .width(Fill)
                    .height(weight.max(1.0))
                    .style(move |_theme| container::Style {
                        background: Some(color.into()),
                        ..container::Style::default()
                    }),
            )
            .width(size.width)
            .center_y(size.height)
            .into()
        }
    }
}

/// Bütün karoların ızgarası (açılan panel).
fn grid<'a>(tiles: &[Tile], selected: Option<usize>) -> Element<'a, usize> {
    let width = typography::scaled(TILE + 8.0);

    let rows = tiles
        .iter()
        .enumerate()
        .collect::<Vec<_>>()
        .chunks(GRID_COLUMNS)
        .fold(Column::new().spacing(2), |column, chunk| {
            column.push(chunk.iter().fold(
                iced::widget::Row::new().spacing(2),
                |row, (index, tile)| {
                    row.push(
                        button(tile_content(tile))
                            .on_press(*index)
                            .width(width)
                            .padding([6, 2])
                            .style(style::button::tool(selected == Some(*index))),
                    )
                },
            ))
        });

    container(rows)
        .padding(6)
        .style(style::container::popover)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small(label: &str) -> Button<'static, ()> {
        Button::<()>::small(Icon::Button, label.to_owned()).on_press(())
    }

    /// The forms of a group's row, large as L and a column as its size.
    fn shape(tools: &[Button<'_, ()>], level: Level) -> String {
        pieces(tools, level)
            .iter()
            .map(|piece| match piece {
                Piece::Large(_) => "L".to_owned(),
                Piece::Column(_, column) => column.len().to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// A panel's lead (Ölçülendirme) stays large while the panel shows its
    /// labels; a large button is small from level 1 (DESIGN.md §7.3.1).
    #[test]
    fn a_lead_button_stays_large_while_labels_show() {
        let lead = || Button::<()>::lead(Icon::Button, "Ölçülendirme");
        let large = || Button::<()>::large(Icon::Button, "Ölçülendirme");
        assert!(lead().large_at(0) && lead().large_at(1) && !lead().large_at(2));
        assert!(large().large_at(0) && !large().large_at(1));
        let row = |first: Button<'static, ()>| {
            vec![first, small("Uzat"), small("Kırp"), small("Kopyala")]
        };
        assert_eq!(shape(&row(lead()), 1), "L 3");
        assert_eq!(
            shape(&row(large()), 1),
            "L 3",
            "four small: the first takes the large form"
        );
        assert_eq!(shape(&row(large()), 0), "L 3");
        assert_eq!(tools_width(&row(lead()), 1), tools_width(&row(lead()), 0));
    }

    /// Every column is full (usage review G30-44): one or two small buttons over a run of threes take the large form,
    /// the first ones of the run.
    #[test]
    fn every_column_of_small_buttons_is_full() {
        let row = |n: usize| {
            (0..n)
                .map(|i| small(&format!("Araç {i}")))
                .collect::<Vec<_>>()
        };
        assert_eq!(shape(&row(1), 1), "L");
        assert_eq!(shape(&row(2), 1), "L L");
        assert_eq!(shape(&row(3), 1), "3");
        assert_eq!(shape(&row(4), 1), "L 3");
        assert_eq!(shape(&row(5), 1), "L L 3");
        assert_eq!(shape(&row(7), 1), "L 3 3");
        // A large button between runs: each run is full on its own.
        let mut mixed = row(2);
        mixed.push(Button::<()>::large(Icon::Button, "Duvar"));
        mixed.extend(row(4));
        assert_eq!(shape(&mixed, 0), "L L L L 3");
    }

    /// A column's buttons are as wide as its widest (G30-44): their right edges and icons line up.
    #[test]
    fn a_column_is_as_wide_as_its_widest_button() {
        let names = ["Kes", "Döndürülmüş dikdörtgen", "Uzat"];
        let tools: Vec<_> = names.iter().map(|n| small(n)).collect();
        let widest = tools
            .iter()
            .map(|t| t.width(Form::Small))
            .fold(0.0, f32::max);
        assert!((tools_width(&tools, 1) - widest).abs() < 0.01);
    }

    /// A split keeps its width whatever way is chosen (usage review G30-46): its face is the family's name, the way
    /// quiet under it; a menu-only button keeps room for its arrow beside its name.
    #[test]
    fn a_split_keeps_its_width_whatever_way_is_chosen() {
        let split = |way: Option<&str>| {
            Button::<()>::large(Icon::Button, "Daire")
                .on_press(())
                .menu(Menu::new)
                .subline(way.map(str::to_owned))
        };
        for form in [Form::Large, Form::Small] {
            let plain = split(None).width(form);
            for way in ["3 nokta", "Teğet, teğet, yarıçap"] {
                assert!((split(Some(way)).width(form) - plain).abs() < 0.01, "{way}");
            }
        }
        let menu = Button::<()>::large(Icon::Button, "Denetimler").menu(Menu::new);
        let bare = Button::<()>::large(Icon::Button, "Denetimler").on_press(());
        assert!(
            menu.width(Form::Large) > bare.width(Form::Large),
            "its arrow beside its name"
        );
    }

    /// A group whose every button is off folds into its named button (usage review G30-47); a steady one (Pano) and a
    /// kept one stay as they are.
    #[test]
    fn a_group_whose_every_button_is_off_folds_unless_it_is_steady() {
        let off = || Button::<()>::small(Icon::Button, "Yapıştır");
        let group = |steady: bool| {
            Group::<()>::new("Pano")
                .tool(off())
                .tool(off())
                .tool(off())
                .steady(steady)
        };
        let idle = group(false).widths();
        assert_eq!(idle[0], idle[3], "folded at every width: {idle:?}");
        let steady = group(true).widths();
        assert!(steady[0] > steady[3], "{steady:?}");
        let on = Group::<()>::new("Pano")
            .tool(off().on_press(()))
            .tool(off())
            .tool(off())
            .widths();
        assert!(on[0] > on[3], "one button on keeps the group open: {on:?}");
    }

    /// A small split button is as wide as the face it shows and no wider (the owner's rule of 24 November 2026: no
    /// space between buttons): its column ends where its longest name does.
    #[test]
    fn a_small_split_is_as_wide_as_its_own_face() {
        let split = |label: &str| {
            Button::<()>::small(Icon::Button, label.to_owned())
                .on_press(())
                .menu(Menu::new)
        };
        let column = |label: &str| vec![split(label), split("Daire"), split("Yay")];
        let short = tools_width(&column("Dikdörtgen"), 1);
        let long = tools_width(&column("Döndürülmüş dikdörtgen"), 1);
        assert!(short < long, "{short} {long}");
        // Its face, its arrow and their paddings: the name's own width and a fixed rest.
        let name = |s: &str| typography::measured_width(s, typography::caption(), false);
        let rest = short - name("Dikdörtgen");
        assert!(
            (long - name("Döndürülmüş dikdörtgen") - rest).abs() < 0.01,
            "{short} {long}"
        );
    }
}
