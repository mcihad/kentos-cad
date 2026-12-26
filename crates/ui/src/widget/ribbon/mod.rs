//! Şerit (ribbon): sekme şeridi ve seçili sekmenin araç grupları.
//!
//! ```text
//! ┌──────────────┬───────┬──────┬──────────┬─────────────────── meta ┐
//! │ ■ KentOS ⌄   │ Giriş │ Ekle │ Açıklama │                          │
//! ├──────────────┘       └──────┴──────────┴──────────────────────────┤
//! │ ┌────┐ ┌────┐ ▢ Küçük   │ ┌────┐ ▢ Küçük   │ ...                   │
//! │ │ ⊕  │ │ ⊕  │ ▢ Küçük   │ │ ⊕  │ ▢ Küçük   │                       │
//! │ └────┘ └────┘ ▢ Küçük   │ └────┘           │                       │
//! │        Grup adı         │   Grup adı       │                       │
//! └─────────────────────────────────────────────────────────────────────┘
//! ```
//!
//! Grup içeriği 3 satırlık bir ızgaraya oturur: küçük düğmeler ve alanlar
//! bir satır ([`row_height`]), büyük düğmeler üç satır ([`content_height`])
//! yüksekliğindedir.
//!
//! Düğmelerle kurulan gruplar pencereye sığar (DESIGN.md §7.3.1): paneller
//! sağdan sola, her biri bir adım inerek küçülür: büyük → küçük etiketli →
//! yalnız ikon → panelin adını taşıyan tek düğme ([`fit`]). Hiçbir düğme
//! kesilmez; en küçük hâli de sığmayan şerit (çok dar pencere) kaydırılır.
//! Seçili sekmenin alt çizgisi yoktur ve zemini panelle aynıdır; sekme
//! alttaki panele akar.
//!
//! Sekme şeridinde uygulama düğmesinin yanında hızlı erişim düğmeleri
//! durur ([`Ribbon::quick`]); sağ uçtaki düğme şeridi daraltır, daraltılmış
//! şeritte yalnızca sekmeler görünür ([`Ribbon::collapsible`]). Düğmeler
//! menülü ya da bölünmüş olabilir ([`Button::menu`]); [`Gallery`]
//! seçeneklerin önizlemelerini dizer.

mod control;
mod layout;
mod tab_fit;
mod tabs;

pub use control::{AppButton, Button};
pub use layout::{Choice, Field, Gallery, Group, Level, Preview, RECENT, Row, Stack, Tile};

use iced::widget::text::{Fragment, IntoFragment};
use iced::widget::{
    Column, button, column, container, responsive, row, scrollable, space, text, tooltip,
};
use iced::{Element, Fill, Length, Padding, Right};

use crate::icon::{Icon, icon};
use crate::label;
use crate::style;
use crate::theme::typography;
use crate::widget::context_menu::{ContextMenu, Menu, MenuButton};
use crate::widget::key_tip::{KeyTip, Place, key_tip};
use crate::widget::{Tip, horizontal_divider, tip, vertical_divider};

// Ölçüler 12 piksellik gövde metninde tasarlandı; metni taşıyanlar yazı
// boyutuyla büyür (aşağıdaki fonksiyonlar). İkonlar sabit boyuttadır.

/// Izgara satırının yüksekliği: küçük düğme, alan.
pub const ROW: f32 = 24.0;
/// Izgara satırları arasındaki boşluk.
pub const ROW_GAP: f32 = 1.0;
/// Küçük düğme ikonlarının boyutu; alanların önündeki sütun genişliği.
pub const ICON: f32 = 16.0;
/// Büyük düğme ikonlarının boyutu: 20'lik ızgaranın büyük düğmedeki hâli (kullanım incelemesi G30-49).
pub const LARGE_ICON: f32 = 32.0;
/// Büyük ikonların çizgi kalınlığı: büyüyünce ağırlaşmaz, küçükteki ızgara çizgisiyle aynı (1,5).
pub const LARGE_WEIGHT: f32 = 1.5;

/// Grup adının satır yüksekliği.
pub const CAPTION: f32 = 17.0;
const PANEL_PADDING_TOP: f32 = 6.0;
const PANEL_PADDING_BOTTOM: f32 = 2.0;

/// Sekme başlıklarının yüksekliği.
pub const TAB_HEIGHT: f32 = 30.0;
/// Seçili sekmenin üstündeki vurgu çizgisi.
const TAB_ACCENT: f32 = 2.0;
/// Sekme şeridinin pencere kenarından uzaklığı.
const STRIP_TOP: f32 = 4.0;

/// Geçerli yazı boyutunda ızgara satırının yüksekliği.
pub fn row_height() -> f32 {
    typography::scaled(ROW)
}

/// Grup içeriğinin yüksekliği: üç satır.
pub fn content_height() -> f32 {
    row_height() * 3.0 + ROW_GAP * 2.0
}

/// Grup adının satır yüksekliği.
pub fn caption_height() -> f32 {
    typography::scaled(CAPTION)
}

/// Araç panelinin yüksekliği (alt kenar hariç).
pub fn panel_height() -> f32 {
    PANEL_PADDING_TOP + content_height() + caption_height() + PANEL_PADDING_BOTTOM
}

/// Sekme başlıklarının yüksekliği.
pub fn tab_height() -> f32 {
    typography::scaled(TAB_HEIGHT)
}

/// Sekme şeridinin toplam yüksekliği; uygulama menüsü bunun hemen altına
/// açılır.
pub fn strip_height() -> f32 {
    STRIP_TOP + tab_height()
}

const EDGE: f32 = 10.0;

/// Şerit.
pub struct Ribbon<'a, Message> {
    application: Option<AppButton<'a, Message>>,
    tabs: Vec<Tab<'a, Message>>,
    trailing: Option<Element<'a, Message>>,
    tab_viewport: Option<f32>,
    panel: Panel<'a, Message>,
    /// Hızlı erişim düğmeleri ve menüsü.
    quick: Vec<Element<'a, Message>>,
    quick_menu: Option<Box<dyn Fn() -> Menu<Message> + 'a>>,
    quick_tip: Option<Tip>,
    /// Daraltılmış mı ve daraltma düğmesinin mesajı.
    collapse: Option<(bool, Message)>,
    /// Daraltmanın kısayolu ipucunda, platformun yazımıyla (uygulama verir; macOS'ta ⌘F1).
    fold_keys: String,
    /// Şeridin düğmelerin almadığı bir yerinde sağ tık (sekme, panel adı, boş yer).
    context: Option<Box<dyn Fn() -> Menu<Message> + 'a>>,
    /// Harf ipuçları: sekmelerin ve hızlı erişim düğmelerinin, sırasıyla.
    key_tips: (Vec<Option<KeyTip>>, Vec<Option<KeyTip>>),
    /// Daraltılmış şeridin seçili sekmesi açık (çizimin üstünde gösterilir).
    peek: bool,
}

struct Tab<'a, Message> {
    label: Fragment<'a>,
    selected: bool,
    on_press: Message,
    /// Bağlamsal sekmenin sayısı (ör. seçili nesneler); varsa sekme bağlamsaldır.
    count: Option<String>,
    /// A narrow strip keeps it in sight, open or not: a module program's own tab (docs/adr/8005).
    pinned: bool,
    layout_id: Option<iced::advanced::widget::Id>,
}

enum Panel<'a, Message> {
    Groups(Vec<Group<'a, Message>>),
    Placeholder(Fragment<'a>),
}

impl<'a, Message: Clone + 'a> Ribbon<'a, Message> {
    pub fn new() -> Self {
        Self {
            application: None,
            tabs: Vec::new(),
            trailing: None,
            tab_viewport: None,
            panel: Panel::Groups(Vec::new()),
            quick: Vec::new(),
            quick_menu: None,
            quick_tip: None,
            collapse: None,
            fold_keys: "Ctrl+F1".to_owned(),
            context: None,
            key_tips: (Vec::new(), Vec::new()),
            peek: false,
        }
    }

    /// Hızlı erişim düğmesi: uygulama düğmesinin yanında, sekmelerden önce
    /// duran küçük ikon (ör. kaydet, geri al). `on_press` yoksa devre
    /// dışıdır.
    pub fn quick(
        mut self,
        glyph: Icon,
        description: impl Into<String>,
        on_press: Option<Message>,
    ) -> Self {
        self.quick.push(tip(
            button(icon(glyph).size(14.0))
                .on_press_maybe(on_press)
                .padding(crate::theme::metrics::icon_small(14.0))
                .style(style::button::flat),
            Tip::new(description.into()),
            tooltip::Position::Bottom,
        ));
        self
    }

    /// Sağ tıklanınca menü açan hızlı erişim düğmesi (ör. çubuktan
    /// kaldırmak için); menü düğme kapalıyken de açılır.
    pub fn quick_with_menu(
        self,
        glyph: Icon,
        description: impl Into<String>,
        on_press: Option<Message>,
        menu: impl Fn() -> Menu<Message> + 'a,
    ) -> Self {
        self.quick_with_keys(glyph, description, None, on_press, menu)
    }

    /// [`Self::quick_with_menu`], ipucunda komutun kısayoluyla (platformun yazımıyla).
    pub fn quick_with_keys(
        mut self,
        glyph: Icon,
        description: impl Into<String>,
        keys: Option<String>,
        on_press: Option<Message>,
        menu: impl Fn() -> Menu<Message> + 'a,
    ) -> Self {
        let tip_of = match keys {
            Some(keys) => Tip::new(description.into()).detail(keys),
            None => Tip::new(description.into()),
        };
        let face = tip(
            button(icon(glyph).size(14.0))
                .on_press_maybe(on_press)
                .padding(crate::theme::metrics::icon_small(14.0))
                .style(style::button::flat),
            tip_of,
            tooltip::Position::Bottom,
        );
        self.quick
            .push(ContextMenu::new(face, move |_| menu()).into());
        self
    }

    /// Hızlı erişim düğmelerinin sonundaki ⌄ menüsü (ör. düğmeleri gösterip
    /// gizlemek için).
    pub fn quick_menu(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.quick_menu = Some(Box::new(menu));
        self
    }

    /// ⌄ menüsünün ipucu (ör. “Hızlı erişimi özelleştir”).
    pub fn quick_menu_tip(mut self, quick_tip: Tip) -> Self {
        self.quick_tip = Some(quick_tip);
        self
    }

    /// Harf ipuçları: sekmelerin ve hızlı erişim
    /// düğmelerinin, eklendikleri sırayla; yoksa `None`.
    pub fn key_tips(mut self, tabs: Vec<Option<KeyTip>>, quick: Vec<Option<KeyTip>>) -> Self {
        self.key_tips = (tabs, quick);
        self
    }

    /// Şeridin düğmelerin almadığı bir yerinde (sekme, panel adı, boş yer)
    /// sağ tıklanınca açılan menü. Kendi menüsü olan düğme önce gelir.
    pub fn context_menu(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.context = Some(Box::new(menu));
        self
    }

    /// Daraltılmış şeridin seçili sekmesi açık: panel de çizilir (uygulama
    /// onu çizimin üstündeki katmanda gösterir, çizim yerinden oynamaz).
    pub fn peek(mut self, peek: bool) -> Self {
        self.peek = peek;
        self
    }

    /// Sekme şeridinin sağ ucunda şeridi daraltan düğme; daraltılmış
    /// şeritte yalnızca sekmeler görünür.
    pub fn collapsible(mut self, collapsed: bool, on_toggle: Message) -> Self {
        self.collapse = Some((collapsed, on_toggle));
        self
    }

    /// Daraltmanın kısayolu, platformun yazdığı gibi (macOS'ta ⌘F1).
    pub fn fold_keys(mut self, keys: impl Into<String>) -> Self {
        self.fold_keys = keys.into();
        self
    }

    /// Sekme şeridinin başındaki uygulama (marka) düğmesi.
    pub fn application(mut self, application: AppButton<'a, Message>) -> Self {
        self.application = Some(application);
        self
    }

    /// Constrain tabs to their own scrolling area while keeping the application and trailing
    /// controls fixed. The active architecture/context tab is at the end of this strip.
    /// Other ribbon clients retain the default layout.
    pub fn scrolling_tabs(mut self, trailing_width: f32) -> Self {
        self.tab_viewport = Some(trailing_width);
        self
    }

    /// Tek bir sekme ekler.
    pub fn tab(mut self, label: impl IntoFragment<'a>, selected: bool, on_press: Message) -> Self {
        self.tabs.push(Tab {
            label: label.into_fragment(),
            selected,
            on_press,
            count: None,
            pinned: false,
            layout_id: None,
        });
        self
    }

    /// A tab a narrow strip keeps in sight even when another is open, as the open and contextual tabs are: a module
    /// program's own tab (Mimari's Mimari), never put into the ⋯ menu (docs/adr/8005).
    pub fn pinned_tab(
        mut self,
        label: impl IntoFragment<'a>,
        selected: bool,
        on_press: Message,
    ) -> Self {
        self.tabs.push(Tab {
            label: label.into_fragment(),
            selected,
            on_press,
            count: None,
            pinned: true,
            layout_id: None,
        });
        self
    }

    /// Identifies the most recently added tab's rendered bounds for a widget operation.
    pub fn tab_layout_id(mut self, id: impl Into<iced::advanced::widget::Id>) -> Self {
        if let Some(tab) = self.tabs.last_mut() {
            tab.layout_id = Some(id.into());
        }
        self
    }

    /// Bağlamsal sekme ekler (ör. nesne
    /// seçiliyken Seçim): adı vurgu renginde, üstünde ince vurgu çizgisi ve
    /// yanında sayı rozeti (`count`; boşsa rozet yok).
    pub fn contextual_tab(
        mut self,
        label: impl IntoFragment<'a>,
        count: impl Into<String>,
        selected: bool,
        on_press: Message,
    ) -> Self {
        self.tabs.push(Tab {
            label: label.into_fragment(),
            selected,
            on_press,
            count: Some(count.into()),
            pinned: false,
            layout_id: None,
        });
        self
    }

    /// Bir sekme listesi ekler; etiketler `Display` ile yazılır.
    pub fn tabs<T>(
        self,
        tabs: impl IntoIterator<Item = T>,
        selected: T,
        on_select: impl Fn(T) -> Message,
    ) -> Self
    where
        T: Copy + PartialEq + std::fmt::Display,
    {
        tabs.into_iter().fold(self, |ribbon, tab| {
            ribbon.tab(tab.to_string(), tab == selected, on_select(tab))
        })
    }

    /// Sekme şeridinin sağ ucundaki içerik (ör. açık belgenin adı).
    pub fn trailing(mut self, trailing: impl Into<Element<'a, Message>>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// Seçili sekmenin paneline bir grup ekler.
    pub fn group(mut self, group: Group<'a, Message>) -> Self {
        match &mut self.panel {
            Panel::Groups(groups) => groups.push(group),
            Panel::Placeholder(_) => self.panel = Panel::Groups(vec![group]),
        }
        self
    }

    /// Seçili sekmenin panelini grupsuz, açıklama metniyle gösterir.
    pub fn placeholder(mut self, message: impl IntoFragment<'a>) -> Self {
        self.panel = Panel::Placeholder(message.into_fragment());
        self
    }

    /// The tab strip, from the ribbon whose panel and menu were taken out.
    fn strip(self) -> Element<'a, Message> {
        let Ribbon {
            application,
            tabs,
            trailing,
            tab_viewport,
            quick,
            quick_menu,
            quick_tip,
            collapse,
            fold_keys,
            key_tips,
            peek,
            ..
        } = self;
        let (tab_tips, quick_tips) = key_tips;
        let quick: Vec<Element<'a, Message>> = quick
            .into_iter()
            .enumerate()
            .map(|(i, button)| {
                key_tip(
                    button,
                    quick_tips.get(i).cloned().flatten(),
                    Place::Icon(12.0),
                )
            })
            .collect();
        let mut strip = iced::widget::Row::new().height(tab_height() + 1.0);
        // Open over the drawing, the folded ribbon's selected tab flows into its panel.
        let collapsed = collapse.as_ref().is_some_and(|(collapsed, _)| *collapsed) && !peek;

        strip = match application {
            Some(application) => strip.push(underlined(
                row![application, space::horizontal().width(8)],
                Length::Shrink,
            )),
            None => strip.push(underlined(space::horizontal().width(EDGE), Length::Shrink)),
        };

        // Hızlı erişim düğmeleri, ardından sekmelerden ayıran çizgi.
        if !quick.is_empty() || quick_menu.is_some() {
            let mut buttons = iced::widget::Row::with_children(quick)
                .spacing(1)
                .align_y(iced::Center);

            if let Some(menu) = quick_menu {
                let more: Element<'a, Message> = MenuButton::new(
                    container(icon(Icon::Caret).size(10.0)).padding([6, 4]),
                    menu,
                )
                .into();
                buttons = buttons.push(match quick_tip {
                    Some(quick_tip) => tip(more, quick_tip, tooltip::Position::Bottom),
                    None => more,
                });
            }

            strip = strip.push(underlined(
                container(
                    row![
                        buttons,
                        container(vertical_divider()).height(typography::scaled(16.0)),
                    ]
                    .spacing(6)
                    .align_y(iced::Center),
                )
                .height(tab_height())
                .padding(Padding {
                    right: 8.0,
                    ..Padding::ZERO
                })
                .align_y(iced::Center),
                Length::Shrink,
            ));
        }

        let selected = tabs.iter().position(|t| t.selected).unwrap_or(0);
        let selected_name = tabs
            .get(selected)
            .map(|t| t.label.to_string())
            .unwrap_or_default();
        // Each tab as data: a narrow strip is built for the width it gets (docs/adr/8005).
        let specs: Vec<TabSpec<Message>> = tabs
            .into_iter()
            .enumerate()
            .map(|(i, tab)| TabSpec {
                label: tab.label.to_string(),
                selected: tab.selected,
                on_press: tab.on_press,
                count: tab.count,
                pinned: tab.pinned,
                layout_id: tab.layout_id,
                tip: tab_tips.get(i).cloned().flatten(),
            })
            .collect();
        if tab_viewport.is_some() {
            strip = strip.push(
                responsive(move |size| {
                    fitted_tabs(&specs, collapsed, size.width, selected, &selected_name)
                })
                .width(Fill)
                .height(tab_height()),
            );
        } else {
            strip = strip.push(specs.iter().fold(
                iced::widget::Row::new().height(tab_height()),
                |row, spec| row.push(tab_element(spec, collapsed)),
            ));
        }

        let trailing = container(trailing.unwrap_or_else(|| space::horizontal().into()))
            .width(tab_viewport.map_or(Length::Fill, Length::Fixed))
            .height(tab_height())
            .padding([0.0, EDGE])
            .align_x(Right)
            .align_y(iced::Center);

        strip = strip.push(underlined(
            trailing,
            if tab_viewport.is_some() {
                Length::Shrink
            } else {
                Length::Fill
            },
        ));

        if let Some((collapsed, on_toggle)) = collapse {
            let (glyph, description) = if collapsed {
                (Icon::ChevronDown, "Şeridi göster")
            } else {
                (Icon::ChevronUp, "Şeridi daralt")
            };

            strip = strip.push(underlined(
                container(tip(
                    button(icon(glyph).size(11.0))
                        .on_press(on_toggle)
                        .padding(crate::theme::metrics::icon_small(11.0))
                        .style(style::button::flat),
                    Tip::new(description).detail(fold_keys.clone()),
                    tooltip::Position::Left,
                ))
                .height(tab_height())
                .padding(Padding {
                    right: 6.0,
                    ..Padding::ZERO
                })
                .align_y(iced::Center),
                Length::Shrink,
            ));
        }

        container(column![space::vertical().height(STRIP_TOP), strip])
            .width(Fill)
            .style(style::container::window)
            .into()
    }

    fn panel(panel: Panel<'a, Message>) -> Element<'a, Message> {
        let content: Element<'a, Message> = match panel {
            // Pencereye göre küçülen gruplar: seviyeler yerleşimde, o anki genişlikle seçilir.
            Panel::Groups(groups) if groups.iter().all(Group::adaptive) => {
                responsive(move |size| fitted(&groups, size.width))
                    .width(Fill)
                    .height(Fill)
                    .into()
            }
            Panel::Groups(groups) => {
                let mut groups_row = iced::widget::Row::new().height(Fill);

                for group in groups {
                    groups_row = groups_row.push(group).push(vertical_divider());
                }

                // Büyük yazı boyutunda ya da dar pencerede gruplar sığmazsa
                // şerit yatay kaydırılır; ince çubuk yalnızca o zaman görünür.
                scrollable(groups_row)
                    .direction(scrollable::Direction::Horizontal(
                        scrollable::Scrollbar::new().width(3).scroller_width(3),
                    ))
                    .width(Fill)
                    .height(Fill)
                    .into()
            }
            Panel::Placeholder(message) => container(label::muted(message))
                .padding([0, 16])
                .height(Fill)
                .align_y(iced::Center)
                .into(),
        };

        container(content)
            .width(Fill)
            .height(panel_height())
            .style(style::container::surface)
            .into()
    }
}

impl<'a, Message: Clone + 'a> Default for Ribbon<'a, Message> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Message: Clone + 'a> From<Ribbon<'a, Message>> for Element<'a, Message> {
    fn from(mut ribbon: Ribbon<'a, Message>) -> Self {
        let panel = std::mem::replace(&mut ribbon.panel, Panel::Groups(Vec::new()));
        let context = ribbon.context.take();
        let collapsed = ribbon
            .collapse
            .as_ref()
            .is_some_and(|(collapsed, _)| *collapsed);
        // Open over the drawing, the folded ribbon's tab flows into its panel.
        let shows_panel = !collapsed || ribbon.peek;
        let strip = ribbon.strip();

        let whole: Element<'a, Message> = if !shows_panel {
            strip
        } else {
            Column::new()
                .push(strip)
                .push(Ribbon::panel(panel))
                .push(horizontal_divider())
                .into()
        };
        match context {
            Some(menu) => ContextMenu::new(whole, move |_| menu()).into(),
            None => whole,
        }
    }
}

/// Grupları genişliğe sığdırıp çizer; en küçük hâli de sığmıyorsa kaydırır.
fn fitted<'a, Message: Clone + 'a>(
    groups: &[Group<'a, Message>],
    available: f32,
) -> Element<'a, Message> {
    let widths: Vec<[f32; 4]> = groups.iter().map(Group::widths).collect();
    let keep: Vec<bool> = groups.iter().map(Group::keeps).collect();
    let (levels, overflow) = fit(&widths, &keep, available);
    let row = groups.iter().zip(levels).fold(
        iced::widget::Row::new().height(Fill),
        |row, (group, level)| row.push(group.view(level)).push(vertical_divider()),
    );
    if overflow {
        scrollable(row)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(3).scroller_width(3),
            ))
            .width(Fill)
            .height(Fill)
            .into()
    } else {
        row.into()
    }
}

/// Her panelin seviyesini genişliğe göre seçer:
/// her panel bir adım inmeden hiçbiri iki adım inmez, önce en sağdaki.
/// `keep` paneller (sekmenin ana araçları: Çizim, Oluştur, Değiştir) büyük
/// düğmelerini öbür paneller tek düğmeye katlanana kadar korur; önce küçük
/// etiketliye iner, en son katlanırlar (sahibin kuralı, 24 Kasım 2026: “en
/// önemli araçlar büyük olur”). Genişlik kazandırmayan adım atlanır. Son
/// adımdan artan yer geri verilir: önce `keep` paneller, sonra soldan sağa,
/// her panel hâlâ sığan en büyük hâline döner; böylece daha çok düğme adıyla
/// görünür. `widths[i][l]`: panelin `l` seviyesindeki genişliği. Sonuç
/// seviyeler ve en küçük hâlin de sığmadığı.
pub fn fit(widths: &[[f32; 4]], keep: &[bool], available: f32) -> (Vec<u8>, bool) {
    let mut levels = vec![0u8; widths.len()];
    let mut total: f32 = widths.iter().map(|w| w[0]).sum();
    let next = |levels: &[u8], i: usize| -> Option<u8> {
        let here = widths[i][usize::from(levels[i])];
        (levels[i] + 1..=3).find(|&l| widths[i][usize::from(l)] < here - 0.5)
    };
    let kept = |i: usize| keep.get(i).copied().unwrap_or(false);
    // A kept panel's every step after every other panel's (whose last, the fold, is 3); its own fold last of all.
    let rank = |i: usize, l: u8| f32::from(l) + if kept(i) { 3.5 } else { 0.0 };
    // Tutulmayanlar önce, sağdaki önce.
    let mut order: Vec<usize> = (0..widths.len()).collect();
    order.sort_by_key(|&i| (kept(i), std::cmp::Reverse(i)));
    while total > available {
        let mut pick: Option<(usize, u8)> = None;
        for &i in &order {
            if let Some(l) = next(&levels, i)
                && pick.is_none_or(|(p, to)| rank(i, l) < rank(p, to))
            {
                pick = Some((i, l));
            }
        }
        let Some((i, l)) = pick else { break };
        total -= widths[i][usize::from(levels[i])] - widths[i][usize::from(l)];
        levels[i] = l;
    }
    if total <= available {
        let mut back: Vec<usize> = (0..widths.len()).collect();
        back.sort_by_key(|&i| (!kept(i), i));
        for i in back {
            // While a kept panel is shrunk the others stay at icons.
            let whole = (0..widths.len()).all(|k| !kept(k) || levels[k] == 0);
            let floor = if kept(i) || whole { 0 } else { 2 };
            let here = widths[i][usize::from(levels[i])];
            if let Some(l) =
                (floor..levels[i]).find(|&l| total - here + widths[i][usize::from(l)] <= available)
            {
                total += widths[i][usize::from(l)] - here;
                levels[i] = l;
            }
        }
    }
    (levels, total > available + 0.5)
}

/// Sekme şeridindeki bir öğe; altında şerit boyunca uzanan çizgiyle.
fn underlined<'a, Message: 'a>(
    content: impl Into<Element<'a, Message>>,
    width: impl Into<Length>,
) -> Element<'a, Message> {
    column![content.into(), horizontal_divider()]
        .width(width)
        .into()
}

/// Sekmenin yazısı: seçiliyse kalın; bağlamsal sekmede vurgu renginde ve
/// yanında sayı rozeti.
fn tab_face<'a, Message: 'a>(
    title: Fragment<'a>,
    selected: bool,
    count: Option<String>,
) -> Element<'a, Message> {
    let Some(count) = count else {
        return if selected {
            label::strong(title).into()
        } else {
            label::body(title).into()
        };
    };
    let accent_text = |theme: &iced::Theme| iced::widget::text::Style {
        color: Some(crate::theme::Tokens::of(theme).accent_hover),
    };
    let name = if selected {
        label::strong(title)
    } else {
        label::body(title)
    };
    // No count (what is going on, not what is selected): the name alone.
    if count.is_empty() {
        return name.style(accent_text).into();
    }
    row![
        name.style(accent_text),
        container(
            iced::widget::text(count)
                .font(typography::mono())
                .size(typography::caption() - 1.0)
                .style(accent_text),
        )
        .padding([0.0, 5.0])
        .height(typography::scaled(16.0))
        .center_y(typography::scaled(16.0))
        .style(style::container::count),
    ]
    .spacing(6)
    .align_y(iced::Center)
    .into()
}

/// A tab of the strip as data, so a narrow strip can be built again for its width (docs/adr/8005).
struct TabSpec<Message> {
    label: String,
    selected: bool,
    on_press: Message,
    count: Option<String>,
    pinned: bool,
    tip: Option<KeyTip>,
    layout_id: Option<iced::advanced::widget::Id>,
}

/// The button of the tabs a narrow strip leaves out: “+3” and its chevron (usage review G30-48), as wide as a
/// two-digit count would make it.
fn more_tab_width() -> f32 {
    typography::measured_width("+99", typography::body(), true) + 4.0 + 9.0 + 20.0
}

/// A tab's width in the strip, as it is drawn open (the widest): the app's layout of its tab row reads it to give the
/// tabs their room before the trailing controls shrink (usage review G30-48).
pub fn tab_width(label: &str) -> f32 {
    typography::measured_width(label, typography::body(), true) + 22.0
}

impl<Message> TabSpec<Message> {
    /// Its width as drawn: the name, its padding, a contextual tab's gap and count.
    fn width(&self) -> f32 {
        let name = typography::measured_width(&self.label, typography::body(), self.selected);
        let count = self
            .count
            .as_ref()
            .filter(|c| !c.is_empty())
            .map_or(0.0, |c| {
                4.0 + 6.0
                    + 10.0
                    + typography::measured_font_width(
                        c,
                        typography::caption() - 1.0,
                        typography::mono(),
                    )
            });
        name + 22.0 + count
    }
}

/// A tab: its face, open or not, a contextual one's accent line and its key tip.
fn tab_element<'a, Message: Clone + 'a>(
    spec: &TabSpec<Message>,
    collapsed: bool,
) -> Element<'a, Message> {
    let contextual = spec.count.is_some();
    // Daraltılmış şeritte hiçbir sekme açık görünmez.
    let open = spec.selected && !collapsed;
    let face = tab_face(Fragment::from(spec.label.clone()), open, spec.count.clone());
    let tab_button = if open {
        selected_tab(face)
    } else {
        underlined(
            button(container(face).height(Fill).align_y(iced::Center))
                .on_press(spec.on_press.clone())
                .height(tab_height())
                .padding([0, 11])
                .style(style::button::tab),
            Length::Shrink,
        )
    };
    // The tab's key tip under its middle.
    let tab_button = key_tip(tab_button, spec.tip.clone(), Place::Under);
    let tab_button = match &spec.layout_id {
        Some(id) => container(tab_button).id(id.clone()).into(),
        None => tab_button,
    };
    if !contextual {
        return tab_button;
    }
    // A contextual tab stands a little apart, a thin accent line over it, open or not.
    underlined(
        row![
            space::horizontal().width(4),
            iced::widget::stack![
                tab_button,
                container(space::horizontal())
                    .width(Fill)
                    .height(TAB_ACCENT)
                    .style(style::container::accent),
            ]
        ],
        Length::Shrink,
    )
}

/// The strip for `width`: every tab when they fit; else the open and contextual tabs, the leading others that fit and
/// a ⋯ menu of the rest before the contextual tabs; a strip narrower still scrolls to its open tab (docs/adr/8005).
fn fitted_tabs<'a, Message: Clone + 'a>(
    specs: &[TabSpec<Message>],
    collapsed: bool,
    width: f32,
    selected: usize,
    selected_name: &str,
) -> Element<'a, Message> {
    let widths: Vec<f32> = specs.iter().map(TabSpec::width).collect();
    let keep: Vec<bool> = specs
        .iter()
        .map(|s| s.selected || s.pinned || s.count.is_some())
        .collect();
    let all = || {
        specs.iter().fold(
            iced::widget::Row::new().height(tab_height()),
            |row, spec| row.push(tab_element(spec, collapsed)),
        )
    };
    let shown = match tab_fit::plan(&widths, &keep, more_tab_width(), width) {
        None => return tabs::active_tabs(all().into(), selected, selected_name.to_owned()),
        Some(shown) if shown.iter().all(|s| *s) => return all().into(),
        Some(shown) => shown,
    };
    let hidden: Vec<(String, Message)> = specs
        .iter()
        .zip(&shown)
        .filter(|(_, s)| !**s)
        .map(|(spec, _)| (spec.label.clone(), spec.on_press.clone()))
        .collect();
    let names = hidden
        .iter()
        .map(|(n, _)| n.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let hidden_count = hidden.len();
    // How many tabs are left out, on the button itself (usage review G30-48: “+3”, not a bare ⋯).
    let count = format!("+{}", hidden.len());
    let more = move || {
        let hidden = hidden.clone();
        let menu = MenuButton::new(
            container(
                row![
                    text(count.clone())
                        .font(typography::ui_strong())
                        .size(typography::body())
                        .wrapping(iced::widget::text::Wrapping::None),
                    icon(Icon::Caret).size(10.0),
                ]
                .spacing(4)
                .align_y(iced::Center),
            )
            .padding([0, 10])
            .height(tab_height())
            .align_y(iced::Center),
            move || {
                hidden.iter().fold(Menu::new(), |menu, (name, on_press)| {
                    menu.item(name.clone(), on_press.clone())
                })
            },
        );
        underlined(
            tip(
                menu,
                Tip::new(format!("{} sekme daha", hidden_count)).body(names.clone()),
                tooltip::Position::Bottom,
            ),
            Length::Shrink,
        )
    };
    let first_contextual = specs
        .iter()
        .position(|s| s.count.is_some())
        .unwrap_or(specs.len());
    let mut row = iced::widget::Row::new().height(tab_height());
    for (i, spec) in specs.iter().enumerate() {
        if i == first_contextual {
            row = row.push(more());
        }
        if shown[i] {
            row = row.push(tab_element(spec, collapsed));
        }
    }
    if first_contextual == specs.len() {
        row = row.push(more());
    }
    row.into()
}

/// Açık sekme: yazı ana renkte ve
/// yarı kalın, altında 2 piksellik vurgu çizgisi; sekme satırının alt
/// çizgisi altından sürer.
fn selected_tab<'a, Message: 'a>(face: Element<'a, Message>) -> Element<'a, Message> {
    underlined(
        column![
            container(face)
                .height(tab_height() - TAB_ACCENT)
                .padding([0, 11])
                .align_y(iced::Center),
            container(space::horizontal())
                .width(Fill)
                .height(TAB_ACCENT)
                .style(style::container::accent),
        ]
        .width(Length::Shrink),
        Length::Shrink,
    )
}

/// Şeritte yeri gösterilen öğe (ör. komut aramasının "Şeritte göster"i):
/// üstünde kısa süre duran vurgu çerçevesi (2 px
/// vurgu rengi). Çerçeve öğenin yerini değiştirmez.
pub(crate) fn flashed<'a, Message: 'a>(
    content: Element<'a, Message>,
    on: bool,
) -> Element<'a, Message> {
    if !on {
        return content;
    }
    iced::widget::stack![
        content,
        container(space::horizontal())
            .width(iced::Fill)
            .height(iced::Fill)
            .style(|theme: &iced::Theme| container::Style {
                border: iced::Border {
                    color: crate::theme::Tokens::of(theme).accent,
                    width: 2.0,
                    radius: crate::style::button::radius().into(),
                },
                ..container::Style::default()
            }),
    ]
    .into()
}

#[cfg(test)]
mod fit_tests {
    use super::fit;

    /// A tab's main tools (a kept panel) stay large while another panel can still fold (the owner's rule of 24 November
    /// 2026): the other panels go small, then fold, right first; only then does the kept panel go small, and it folds
    /// last of all. Each level's width: large, small, icons (as small: no icon-only step), folded.
    #[test]
    fn a_kept_panel_stays_large_until_the_others_fold() {
        let widths = [
            [300.0, 200.0, 200.0, 80.0],
            [250.0, 180.0, 180.0, 70.0],
            [200.0, 150.0, 150.0, 60.0],
        ];
        let keep = [true, false, false];
        assert_eq!(fit(&widths, &keep, 750.0), (vec![0, 0, 0], false));
        // The rightmost steps down first.
        assert_eq!(fit(&widths, &keep, 700.0), (vec![0, 0, 1], false));
        // Before the kept panel's large tools go small, the others fold (once its tools were small: [1, 1, 1]).
        assert_eq!(fit(&widths, &keep, 600.0), (vec![0, 1, 3], false));
        assert_eq!(fit(&widths, &keep, 450.0), (vec![0, 3, 3], false));
        // Every other panel folded: now it goes small, and it folds last.
        assert_eq!(fit(&widths, &keep, 400.0), (vec![1, 3, 3], false));
        assert_eq!(fit(&widths, &keep, 220.0), (vec![3, 3, 3], false));
        assert_eq!(fit(&widths, &keep, 200.0), (vec![3, 3, 3], true));
        // Without a kept panel, as before: every panel small before any folds, the room left given back from the left.
        assert_eq!(fit(&widths, &[false; 3], 600.0), (vec![1, 0, 1], false));
    }
}
