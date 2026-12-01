//! Şerit düğmeleri ve uygulama (marka) düğmesi.

use std::rc::Rc;

use iced::advanced::widget;
use iced::widget::text::{Fragment, IntoFragment, Wrapping};
use iced::widget::{button, column, container, row, rule, space, text, tooltip};
use iced::{Center, Element, Fill, Length, Padding};

use super::{ICON, LARGE_ICON, LARGE_WEIGHT, content_height, row_height, tab_height};
use crate::icon::{Icon, Tone, icon};
use crate::label;
use crate::style;
use crate::style::button::Ribbon as State;
use crate::theme::{Mode, brand, typography};
use crate::widget::context_menu::{ContextMenu, Menu, MenuButton};
use crate::widget::hover_edge::hover_edge;
use crate::widget::key_tip::{KeyTip, Place, key_tip};
use crate::widget::{Tip, brand_mark, tip};

/// Şerit düğmesinin tasarlandığı boyut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Size {
    /// Üç satır yüksekliğinde; ikon üstte, iki satıra kadar etiket altta.
    Large,
    /// Panelin öncüsü: panel etiketlerini gösterdikçe büyük, yalnız ikon
    /// seviyesinde küçük (DESIGN.md §7.3.1; Ölçülendirme).
    Lead,
    /// Tek satır yüksekliğinde; ikon ve etiket yan yana.
    Small,
}

/// Düğmenin çizildiği biçim. Panel daraldıkça düğmeler bir adım iner:
/// büyük → küçük etiketli → yalnız ikon (DESIGN.md §7.3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Form {
    Large,
    Small,
    Icon,
}

// Ölçüler (12 piksellik gövde metninde; metni taşıyanlar yazıyla büyür).
/// Küçük düğmenin sol ve sağ iç boşluğu.
const SMALL_LEFT: f32 = 4.0;
const SMALL_RIGHT: f32 = 7.0;
/// İkon ile etiket arası.
const GAP: f32 = 6.0;
/// Açılır ok ve onun parçasının iç boşluğu.
const CHEVRON: f32 = 9.0;
const ARROW_PAD: f32 = 3.0;
/// Yalnız ikonlu düğmenin genişliği.
const ICON_ONLY: f32 = 26.0;
/// Büyük düğmenin en dar ve en geniş hâli.
const LARGE_MIN: f32 = 50.0;
const LARGE_MAX: f32 = 100.0;
/// Büyük düğmede etiketin iki yanındaki pay.
const LARGE_PAD: f32 = 5.0;

/// Şerit düğmesi.
///
/// Çalışan araç ([`active`](Button::active)) dolu vurgu, açık anahtar
/// ([`on`](Button::on)) yumuşak vurgu zeminiyle gösterilir. `on_press`
/// verilmeyen düğme devre dışıdır ve sönük görünür. [`menu`](Button::menu)
/// ile menülü ya da bölünmüş düğme olur. Şerit düğmeyi panelin genişliğine
/// göre büyük, küçük ya da yalnız ikon olarak çizer.
pub struct Button<'a, Message> {
    icon: Icon,
    label: Fragment<'a>,
    size: Size,
    on_press: Option<Message>,
    state: State,
    tip: Option<Tip>,
    menu: Option<Rc<dyn Fn() -> Menu<Message> + 'a>>,
    /// Sağ tıklanınca açılan menü (ör. hızlı erişime ekleme).
    context: Option<Rc<dyn Fn() -> Menu<Message> + 'a>>,
    /// Harf ipuçları: düğmenin (bölünmüşte üst parçanın) ve okun.
    key_tips: (Option<KeyTip>, Option<KeyTip>),
    /// Menüsünün kimliği: klavyeyle açılabilir ([`open_menu`](crate::widget::context_menu::open_menu)).
    menu_id: Option<widget::Id>,
    flash: bool,
    /// A small button drawn with its icon only (a narrow custom panel).
    icon_only: bool,
    layout_id: Option<widget::Id>,
    /// A large split's chosen way, quiet under its name beside its arrow ([`Button::subline`]).
    subline: Option<String>,
    /// A switch: on or off, shown by a dot at its icon, not by a pressed look ([`Button::switch`]).
    switch: Option<bool>,
}

impl<'a, Message: Clone + 'a> Clone for Button<'a, Message> {
    fn clone(&self) -> Self {
        Self {
            icon: self.icon,
            label: self.label.clone(),
            size: self.size,
            on_press: self.on_press.clone(),
            state: self.state,
            tip: self.tip.clone(),
            menu: self.menu.clone(),
            context: self.context.clone(),
            key_tips: self.key_tips.clone(),
            menu_id: self.menu_id.clone(),
            flash: self.flash,
            icon_only: self.icon_only,
            layout_id: self.layout_id.clone(),
            subline: self.subline.clone(),
            switch: self.switch,
        }
    }
}

impl<'a, Message: Clone + 'a> Button<'a, Message> {
    /// Büyük düğme. Etiket `\n` ile iki satıra bölünebilir.
    pub fn large(icon: Icon, label: impl IntoFragment<'a>) -> Self {
        Self::new(icon, label, Size::Large)
    }

    /// Küçük düğme.
    pub fn small(icon: Icon, label: impl IntoFragment<'a>) -> Self {
        Self::new(icon, label, Size::Small)
    }

    /// Panelin öncüsü: büyük düğme, panel küçük etiketli düğmelere inince de
    /// büyük kalır; yalnız ikon seviyesinde küçülür.
    pub fn lead(icon: Icon, label: impl IntoFragment<'a>) -> Self {
        Self::new(icon, label, Size::Lead)
    }

    fn new(icon: Icon, label: impl IntoFragment<'a>, size: Size) -> Self {
        Self {
            icon,
            label: label.into_fragment(),
            size,
            on_press: None,
            state: State::Idle,
            tip: None,
            menu: None,
            context: None,
            key_tips: (None, None),
            menu_id: None,
            flash: false,
            icon_only: false,
            layout_id: None,
            subline: None,
            switch: None,
        }
    }

    /// A switch (Dolgular, Saydamlık): a small dot at its icon's corner says it is on (filled) or off (a ring); it is
    /// not drawn as a pressed command (usage review G30-49).
    pub fn switch(mut self, on: bool) -> Self {
        self.switch = Some(on);
        if self.state == State::On {
            self.state = State::Idle;
        }
        self
    }

    /// A large split's chosen way (a method, a family's tool), quiet under its name beside the arrow (usage review
    /// G30-46): the name stays the family's, so the button keeps its width as the choice changes. A small split says it
    /// in its tip and icon; a name of two lines leaves no room for it.
    pub fn subline(mut self, way: Option<String>) -> Self {
        self.subline = way;
        self
    }

    /// Düğmeye menü ekler. `on_press` da verilmişse düğme bölünür: ikon
    /// (büyük düğmede üst kısım, küçükte etiketle birlikte sol kısım) eylemi
    /// yapar, ok menüyü açar. Verilmemişse düğmenin tamamı menüyü açar.
    pub fn menu(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.menu = Some(Rc::new(menu));
        self
    }

    /// Harf ipuçları: `face` düğmenin (bölünmüş düğmede üst parçanın, yalnız
    /// menü açanda bütün düğmenin), `arrow` bölünmüş düğmenin okunun.
    pub fn key_tips(mut self, face: Option<KeyTip>, arrow: Option<KeyTip>) -> Self {
        self.key_tips = (face, arrow);
        self
    }

    /// Menüsünün kimliği: menü klavyeyle açılabilir (ör. harf ipucuyla).
    pub fn menu_id(mut self, id: impl Into<widget::Id>) -> Self {
        self.menu_id = Some(id.into());
        self
    }

    /// Sağ tıklanınca açılan menü: düğmenin tamamında, bölünmüş düğmenin
    /// iki parçasında da; düğme kapalıyken de açılır.
    pub fn context(mut self, menu: impl Fn() -> Menu<Message> + 'a) -> Self {
        self.context = Some(Rc::new(menu));
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Identifies the face's rendered bounds for a widget operation.
    pub fn layout_id(mut self, id: impl Into<widget::Id>) -> Self {
        self.layout_id = Some(id.into());
        self
    }

    pub fn on_press_maybe(mut self, message: Option<Message>) -> Self {
        self.on_press = message;
        self
    }

    /// Çalışan araç: dolu vurgu.
    pub fn active(mut self, active: bool) -> Self {
        if active {
            self.state = State::Running;
        } else if self.state == State::Running {
            self.state = State::Idle;
        }
        self
    }

    /// Açık anahtar (ör. kenet, panel): yumuşak vurgu zemini.
    pub fn on(mut self, on: bool) -> Self {
        if self.state != State::Running {
            self.state = if on { State::On } else { State::Idle };
        }
        self
    }

    pub fn tip(mut self, tip: Tip) -> Self {
        self.tip = Some(tip);
        self
    }

    /// Yeri gösterilen düğme (komut aramasının "Şeritte göster"i): kısa
    /// süre vurgu çerçevesiyle çizilir.
    pub fn flash(mut self, flash: bool) -> Self {
        self.flash = flash;
        self
    }

    /// Küçük düğme yalnız ikonuyla çizilir; etiketi ipucunda kalır. Kendi
    /// görünüşü olan panel ([`Group::stepped`](super::Group::stepped))
    /// daralınca düğmelerini böyle çizer, şeridin kendi dizdikleri gibi.
    pub fn icon_only(mut self, on: bool) -> Self {
        self.icon_only = on;
        self
    }

    /// Çizileceği biçimdeki genişliği (piksel): kendi görünüşü olan panel
    /// seviyelerinin genişliğini bununla hesaplar.
    pub fn measure(&self) -> f32 {
        self.width(self.form())
    }

    /// Çizileceği biçim: tasarlandığı boyut, küçükse ve istendiyse yalnız ikon.
    fn form(&self) -> Form {
        match self.size {
            Size::Large | Size::Lead => Form::Large,
            Size::Small if self.icon_only => Form::Icon,
            Size::Small => Form::Small,
        }
    }

    /// Whether it does something: it runs, or its list opens (an off one is dimmed and says why in its tip).
    pub(crate) fn is_enabled(&self) -> bool {
        self.on_press.is_some() || self.menu.is_some()
    }

    /// Bu seviyedeki panelde büyük mü çizilir: büyük düğme tasarlandığı
    /// seviyede (0), öncü etiketler göründükçe (0 ve 1).
    pub(crate) fn large_at(&self, level: u8) -> bool {
        match self.size {
            Size::Large => level == 0,
            Size::Lead => level <= 1,
            Size::Small => false,
        }
    }

    /// Katlanmış panelin menüsündeki satırı: menülü düğme alt menü, öbürü
    /// komut. Kendi görünüşü olan panel katlanınca menüsünü bununla kurar.
    pub fn menu_entry(&self, menu: Menu<Message>) -> Menu<Message> {
        let label = self.label.to_string().replace('\n', " ");
        match &self.menu {
            Some(submenu) => menu.submenu(label, submenu()).icon(self.icon),
            None => menu.item(label, self.on_press.clone()).icon(self.icon),
        }
    }

    /// Etiketin en uzun satırının genişliği (açıklama boyutunda).
    fn label_width(&self) -> f32 {
        widest_line(&self.label)
    }

    /// Biçimdeki genişliği (piksel): şerit panelleri buna göre sığdırır.
    pub(crate) fn width(&self, form: Form) -> f32 {
        let s = typography::scaled;
        let split = self.menu.is_some() && self.on_press.is_some();
        let menu_only = self.menu.is_some() && self.on_press.is_none();
        let arrow = CHEVRON + ARROW_PAD * 2.0;
        match form {
            // A menu-only button's arrow stands beside its name (G30-46).
            Form::Large if menu_only => large_width(self.label_width() + 3.0 + CHEVRON),
            Form::Large => large_width(self.label_width()),
            Form::Small => {
                // A switch's dot takes two pixels beside its icon.
                let dot = if self.switch.is_some() { 2.0 } else { 0.0 };
                let face = SMALL_LEFT + ICON + dot + GAP + self.label_width();
                // A split's face, the line between (1) and its arrow.
                if split {
                    face + 5.0 + 1.0 + arrow
                } else if menu_only {
                    face + GAP + CHEVRON + SMALL_RIGHT
                } else {
                    face + SMALL_RIGHT
                }
            }
            Form::Icon => {
                if split {
                    s(ICON_ONLY - 2.0) + 1.0 + arrow
                } else if menu_only {
                    SMALL_LEFT + ICON + 2.0 + CHEVRON + SMALL_LEFT
                } else {
                    s(ICON_ONLY)
                }
            }
        }
    }

    /// Düğmeyi verilen biçimde çizer.
    pub(crate) fn render(&self, form: Form) -> Element<'a, Message> {
        self.render_in(form, None)
    }

    /// Düğmeyi verilen biçimde çizer; küçük düğme `width` verildiyse o
    /// genişliktedir: bir sütunun düğmeleri en genişinin genişliğini alır,
    /// sağ kenarları ve ikonları hizalı durur (kullanım incelemesi G30-44).
    pub(crate) fn render_in(&self, form: Form, width: Option<f32>) -> Element<'a, Message> {
        let width = width.filter(|_| form == Form::Small);
        let face_tip = self.key_tips.0.clone();
        let content = match (&self.menu, &self.on_press) {
            (Some(menu), Some(message)) => self.split(form, message.clone(), menu.clone(), width),
            (Some(menu), None) => key_tip(
                self.dropdown(form, menu.clone(), width),
                face_tip,
                self.place(form),
            ),
            (None, _) => key_tip(self.plain(form, width), face_tip, self.place(form)),
        };
        let content = super::flashed(content, self.flash);

        let content = match &self.tip {
            Some(button_tip) => tip(content, button_tip.clone(), tooltip::Position::Bottom),
            None => content,
        };
        let content: Element<'a, Message> = match &self.context {
            Some(menu) => {
                let menu = menu.clone();
                ContextMenu::new(content, move |_| menu()).into()
            }
            None => content,
        };
        match &self.layout_id {
            Some(id) => container(content).id(id.clone()).into(),
            None => content,
        }
    }

    /// Where a key tip sits on the button: a
    /// large one's bottom, a small one's icon.
    fn place(&self, form: Form) -> Place {
        match form {
            Form::Large => Place::Bottom,
            Form::Small => Place::Icon(SMALL_LEFT + ICON / 2.0),
            Form::Icon => Place::Icon(self.width(form) / 2.0),
        }
    }

    fn glyph(&self, form: Form) -> Element<'a, Message> {
        let (glyph, side): (Element<'a, Message>, f32) = match form {
            Form::Large => (
                icon(self.icon).size(LARGE_ICON).weight(LARGE_WEIGHT).into(),
                LARGE_ICON,
            ),
            Form::Small | Form::Icon => (icon(self.icon).size(ICON).into(), ICON),
        };
        let Some(on) = self.switch else {
            return glyph;
        };
        // A switch's state at its icon's lower right corner: filled in the accent when on, a ring when off.
        let dot =
            container(space::horizontal())
                .width(6)
                .height(6)
                .style(move |theme: &iced::Theme| {
                    let tokens = crate::theme::Tokens::of(theme);
                    iced::widget::container::Style {
                        background: on.then_some(tokens.accent.into()),
                        border: iced::Border {
                            color: if on { tokens.accent } else { tokens.muted },
                            width: 1.0,
                            radius: crate::theme::shape::radius(3.0).into(),
                        },
                        ..iced::widget::container::Style::default()
                    }
                });
        iced::widget::stack![
            glyph,
            container(dot)
                .width(side + 2.0)
                .height(side + 2.0)
                .align_x(iced::Right)
                .align_y(iced::Bottom)
        ]
        .width(side + 2.0)
        .height(side + 2.0)
        .into()
    }

    /// Etiket: kendi rengiyle (ikon düğmenin rengini alır, etiket almaz).
    fn caption(&self, large: bool) -> iced::widget::Text<'a> {
        self.caption_in(large, self.state)
    }

    /// Etiket, `state` durumundaki bir zeminin üstünde.
    fn caption_in(&self, large: bool, state: State) -> iced::widget::Text<'a> {
        let enabled = self.on_press.is_some() || self.menu.is_some();
        let label = text(self.label.clone())
            .font(typography::ui())
            .size(typography::caption())
            .style(move |theme: &iced::Theme| iced::widget::text::Style {
                color: Some(style::button::ribbon_label(theme, state, enabled)),
            });
        if large {
            label
                .line_height(1.18)
                .wrapping(Wrapping::Word)
                .align_x(Center)
        } else {
            label.wrapping(Wrapping::None)
        }
    }

    /// A large button's icon in its zone: as high as a split's upper part and its line, the icon at its top (usage
    /// review G30-49: every large name starts on one line).
    fn icon_zone(&self) -> Element<'a, Message> {
        container(self.glyph(Form::Large))
            .center_x(Fill)
            .height(large_split_top() + 2.0)
            .padding(Padding {
                top: typography::scaled(6.0),
                ..Padding::ZERO
            })
            .into()
    }

    /// A large split's chosen way as drawn under its name: quiet and small, cut to the button's width; none when the
    /// name takes two lines.
    fn way(&self, width: f32) -> Option<Element<'a, Message>> {
        let way = self.subline.clone()?;
        let one_line = !self.label.contains('\n') && self.label_width() <= width - LARGE_PAD * 2.0;
        // As wide as it is, never wider than the button beside its arrow: a long one ends in “…”.
        let room = width - CHEVRON - 2.0 - 4.0;
        let size = typography::caption() - 1.0;
        let own = typography::measured_width(&way, size, false).ceil() + 1.0;
        one_line.then(|| {
            crate::widget::elided::Elided::new(way)
                .font(typography::ui())
                .size(size)
                .width(own.min(room))
                .style(style::text::muted)
                .into()
        })
    }

    fn plain(&self, form: Form, column: Option<f32>) -> Element<'a, Message> {
        let width = self.width(form);
        let face = match form {
            // The icon in the same zone as a split's upper part, so every large button's name starts on one line
            // (usage review G30-49).
            Form::Large => button(
                column![self.icon_zone(), self.caption(true)]
                    .align_x(Center)
                    .width(Fill),
            )
            .width(width)
            .height(content_height())
            .padding(Padding {
                top: 0.0,
                right: LARGE_PAD,
                bottom: 2.0,
                left: LARGE_PAD,
            }),
            Form::Small => button(
                row![self.glyph(form), self.caption(false)]
                    .spacing(GAP)
                    .height(Fill)
                    .align_y(Center),
            )
            .width(column.map_or(Length::Shrink, Length::Fixed))
            .height(row_height())
            .padding(Padding {
                left: SMALL_LEFT,
                right: SMALL_RIGHT,
                ..Padding::ZERO
            }),
            Form::Icon => button(container(self.glyph(form)).center(Fill))
                .width(width)
                .height(row_height())
                .padding(0),
        };
        face.on_press_maybe(self.on_press.clone())
            .style(style::button::ribbon(self.state))
            .into()
    }

    /// Bölünmüş düğme: eylem ve menü ayrı ayrı aydınlanır.
    fn split(
        &self,
        form: Form,
        message: Message,
        menu: Rc<dyn Fn() -> Menu<Message> + 'a>,
        column: Option<f32>,
    ) -> Element<'a, Message> {
        let chevron = || icon(Icon::ChevronDown).size(CHEVRON).tone(Tone::Muted);
        let open = move || menu();
        let (face_tip, arrow_tip) = self.key_tips.clone();
        let with_id = |menu: MenuButton<'a, Message>| match &self.menu_id {
            Some(id) => menu.id(id.clone()),
            None => menu,
        };
        match form {
            Form::Large => {
                let width = self.width(form);
                let top = large_split_top();
                let column = column![
                    key_tip(
                        button(container(self.glyph(form)).center_x(Fill).padding(Padding {
                            top: typography::scaled(6.0),
                            ..Padding::ZERO
                        }))
                        .on_press(message)
                        .width(width)
                        .height(top)
                        .padding(0)
                        .style(style::button::ribbon(self.state)),
                        face_tip,
                        Place::Icon(width / 2.0),
                    ),
                    // A thin line between the parts: a split is told from a menu-only button at a glance
                    // (usage review G30-46).
                    container(rule::horizontal(1).style(style::field::hairline))
                        .width(width)
                        .padding([0.0, 8.0]),
                    // The label stands under the lit part, on the ribbon's own
                    // ground: its colour stays the idle one while the tool runs (only the face above is filled).
                    // The chosen way, quiet beside the arrow, when the name keeps to one line.
                    key_tip(
                        with_id(MenuButton::new(
                            container(
                                column![
                                    self.caption_in(true, State::Idle),
                                    match self.way(width) {
                                        Some(way) =>
                                            row![way, chevron()].spacing(2).align_y(Center).into(),
                                        None => Element::from(chevron()),
                                    }
                                ]
                                .spacing(1)
                                .align_x(Center)
                            )
                            .center_x(width)
                            .height(content_height() - top - 1.0)
                            .padding(Padding {
                                top: 1.0,
                                ..Padding::ZERO
                            }),
                            open,
                        )),
                        arrow_tip,
                        Place::Icon(width / 2.0),
                    ),
                ]
                .width(width);

                // The whole button is outlined while hovered; each part lights on its own.
                hover_edge(column).into()
            }
            Form::Small | Form::Icon => {
                let main: Element<'a, Message> = if form == Form::Small {
                    row![self.glyph(form), self.caption(false)]
                        .spacing(GAP)
                        .height(Fill)
                        .align_y(Center)
                        .into()
                } else {
                    container(self.glyph(form)).center(Fill).into()
                };
                let main = button(main)
                    .on_press(message)
                    .height(row_height())
                    .padding(Padding {
                        left: if form == Form::Small { SMALL_LEFT } else { 0.0 },
                        right: if form == Form::Small { 5.0 } else { 0.0 },
                        ..Padding::ZERO
                    })
                    .style(style::button::ribbon(self.state));
                let arrow = CHEVRON + ARROW_PAD * 2.0;
                let main: Element<'a, Message> = if form == Form::Icon {
                    main.width(typography::scaled(ICON_ONLY - 2.0)).into()
                } else {
                    match column {
                        // The face takes the column's width less its arrow: the arrows stand in a line.
                        Some(width) => main.width((width - arrow - 1.0).max(0.0)).into(),
                        None => main.into(),
                    }
                };
                let main_place = if form == Form::Icon {
                    Place::Icon(typography::scaled(ICON_ONLY - 2.0) / 2.0)
                } else {
                    Place::Icon(SMALL_LEFT + ICON / 2.0)
                };
                hover_edge(row![
                    key_tip(main, face_tip, main_place),
                    // A thin line between the face and its arrow (G30-46): a split at a glance.
                    container(rule::vertical(1).style(style::field::hairline))
                        .height(row_height())
                        .padding([5.0, 0.0]),
                    key_tip(
                        with_id(MenuButton::new(
                            container(chevron())
                                .center_y(row_height())
                                .padding([0.0, ARROW_PAD]),
                            open,
                        )),
                        arrow_tip,
                        Place::Icon(ARROW_PAD + CHEVRON / 2.0),
                    ),
                ])
                .into()
            }
        }
    }

    /// Yalnız menü açan düğme.
    fn dropdown(
        &self,
        form: Form,
        menu: Rc<dyn Fn() -> Menu<Message> + 'a>,
        column: Option<f32>,
    ) -> Element<'a, Message> {
        let chevron = || icon(Icon::ChevronDown).size(CHEVRON).tone(Tone::Muted);
        let open = move || menu();
        let content: Element<'a, Message> = match form {
            // Its arrow beside its name, no line (G30-46): the whole button opens the list. Its name on the line every
            // large button's starts on (G30-49).
            Form::Large => container(
                column![
                    self.icon_zone(),
                    row![self.caption(true), chevron()]
                        .spacing(3)
                        .align_y(Center)
                ]
                .align_x(Center),
            )
            .center_x(self.width(form))
            .height(content_height())
            .into(),
            Form::Small => container(
                row![self.glyph(form), self.caption(false), chevron()]
                    .spacing(GAP)
                    .align_y(Center),
            )
            .width(column.map_or(Length::Shrink, Length::Fixed))
            .center_y(row_height())
            .padding(Padding {
                left: SMALL_LEFT,
                right: SMALL_RIGHT,
                ..Padding::ZERO
            })
            .into(),
            Form::Icon => container(row![self.glyph(form), chevron()].spacing(2).align_y(Center))
                .center_y(row_height())
                .padding([0.0, SMALL_LEFT])
                .into(),
        };
        let menu = MenuButton::new(content, open);
        match &self.menu_id {
            Some(id) => menu.id(id.clone()).into(),
            None => menu.into(),
        }
    }
}

/// The upper part of a large split, its icon's zone: every large button's icon zone is as high (G30-49).
fn large_split_top() -> f32 {
    (content_height() * 0.54).round()
}

/// Büyük düğmenin genişliği: etiketin en uzun satırına göre, en dar ve en
/// geniş hâl arasında.
fn large_width(label: f32) -> f32 {
    let s = typography::scaled;
    (label + LARGE_PAD * 2.0)
        .ceil()
        .clamp(s(LARGE_MIN), s(LARGE_MAX))
}

impl<'a, Message: Clone + 'a> From<Button<'a, Message>> for Element<'a, Message> {
    fn from(ribbon_button: Button<'a, Message>) -> Self {
        ribbon_button.render(ribbon_button.form())
    }
}

/// Sekme şeridinin başındaki marka düğmesi (DESIGN.md
/// §2): logo, marka yazısı ve açılır menü oku; zemini yoktur, üzerine
/// gelince ya da menü açıkken hafifçe belirir. Yazı markanın laciverti
/// tonundadır, seçilen vurguyu izlemez.
pub struct AppButton<'a, Message> {
    title: Fragment<'a>,
    tail: Option<Fragment<'a>>,
    tip: Option<Tip>,
    open: bool,
    on_press: Option<Message>,
    wordmark: bool,
}

impl<'a, Message: Clone + 'a> AppButton<'a, Message> {
    pub fn new(title: impl IntoFragment<'a>) -> Self {
        Self {
            title: title.into_fragment(),
            tail: None,
            tip: None,
            open: false,
            on_press: None,
            wordmark: false,
        }
    }

    /// Yazının ince ikinci kısmı: "Kent"in ardındaki "OS".
    pub fn tail(mut self, tail: impl IntoFragment<'a>) -> Self {
        self.tail = Some(tail.into_fragment());
        self
    }

    /// Menü kapalıyken gösterilen ipucu.
    pub fn tip(mut self, tip: Tip) -> Self {
        self.tip = Some(tip);
        self
    }

    /// Menü açıkken düğmenin zemini belirir.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// Use the supplied light/dark KentOS wordmark instead of the generic title.
    pub fn wordmark(mut self) -> Self {
        self.wordmark = true;
        self
    }
}

impl<'a, Message: Clone + 'a> From<AppButton<'a, Message>> for Element<'a, Message> {
    fn from(app_button: AppButton<'a, Message>) -> Self {
        let brand_text = |alpha: f32| {
            move |theme: &iced::Theme| text::Style {
                color: Some(brand(Mode::of(theme)).text.scale_alpha(alpha)),
            }
        };
        let mut word = row![label::heading(app_button.title).style(brand_text(1.0))];
        if let Some(tail) = app_button.tail {
            word = word.push(
                label::text(tail)
                    .size(typography::heading())
                    .style(brand_text(0.85)),
            );
        }
        let face_content = if app_button.wordmark {
            row![
                crate::widget::brand_logo(typography::scaled(100.0)),
                icon(Icon::ChevronDown).size(12.0)
            ]
        } else {
            row![brand_mark(20.0), word, icon(Icon::ChevronDown).size(12.0)]
        };
        let face: Element<'a, Message> =
            button(face_content.spacing(7).height(Fill).align_y(Center))
                .on_press_maybe(app_button.on_press)
                .height(typography::scaled(26.0))
                .padding(Padding {
                    top: 0.0,
                    right: 6.0,
                    bottom: 0.0,
                    left: 3.0,
                })
                .style(style::button::brand(app_button.open))
                .into();
        let face = match app_button.tip {
            Some(hint) if !app_button.open => tip(face, hint, tooltip::Position::Bottom),
            _ => face,
        };
        container(face)
            .height(tab_height())
            .padding(Padding {
                left: 6.0,
                ..Padding::ZERO
            })
            .align_y(Center)
            .into()
    }
}

/// The widest line of a label, in the caption's size.
fn widest_line(text: &str) -> f32 {
    text.lines()
        .map(|line| typography::measured_width(line, typography::caption(), false))
        .fold(0.0, f32::max)
}
