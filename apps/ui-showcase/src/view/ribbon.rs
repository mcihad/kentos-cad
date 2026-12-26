//! Şerit: galeri sayfaları ve arayüzün görünümü.

use iced::widget::{button, column, container, row, space, text, tooltip};
use iced::{Border, Center, Color, Element, Fill, Font, Theme};

use kentos_ui::icon::Icon;
use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::typography;
use kentos_ui::theme::typography::{Family, Mono, Typography};
use kentos_ui::theme::{Accent, Mode};
use kentos_ui::widget::ribbon::{self, Button, Group, Ribbon, Stack};
use kentos_ui::widget::{Tip, tip};

use crate::app::Showcase;
use crate::command::{self, Command};
use crate::gallery::Page;
use crate::message::{Message, RibbonTab, SizeStep};
use crate::view::{family_note, hex_of, theme_note};

impl Showcase {
    pub(super) fn ribbon(&self) -> Element<'_, Message> {
        let ribbon = Ribbon::new()
            .tabs(RibbonTab::ALL, self.ribbon_tab, Message::RibbonTabSelected)
            .trailing(label::caption("KentOS UI bileşenleri"))
            .collapsible(self.ribbon_collapsed, Message::RibbonCollapsed);

        match self.ribbon_tab {
            RibbonTab::Gallery => ribbon
                .group(self.gallery_group("Temel", &[Page::Colors, Page::Typography, Page::Icons]))
                .group(self.gallery_group(
                    "Bileşenler",
                    &[
                        Page::Buttons,
                        Page::Data,
                        Page::Frame,
                        Page::Layout,
                        Page::Inputs,
                        Page::Python,
                        Page::Ai,
                        Page::Feedback,
                    ],
                ))
                .group(self.gallery_group(
                    "Yapı",
                    &[Page::Attributes, Page::Library, Page::Building, Page::Model],
                ))
                .group(self.interface_group())
                .into(),
            RibbonTab::View => ribbon
                .group(self.theme_group())
                .group(self.typeface_group())
                .group(self.mono_group())
                .group(self.size_group())
                .into(),
        }
    }

    fn interface_group(&self) -> Group<'_, Message> {
        let theme_label = if self.mode.is_dark() {
            "Aydınlık\ntema"
        } else {
            "Koyu\ntema"
        };

        Group::new("Arayüz")
            .push(Button::large(Icon::Contrast, theme_label).on_press(Message::ToggleTheme))
            .push(
                Stack::new()
                    .push(
                        Button::small(Icon::Terminal, "Komut listesi")
                            .on_press(Message::CommandListRequested),
                    )
                    .push(
                        Button::small(Icon::Type, "Yazı ve boyut")
                            .on_press(Message::RibbonTabSelected(RibbonTab::View))
                            .tip(
                                Tip::new("Yazı ve boyut")
                                    .body("Yazı ailesi ve boyutu Görünüm sekmesinde seçilir.")
                                    .detail("Komut: YAZITIPI, PUNTO"),
                            ),
                    ),
            )
    }

    /// Tema ve vurgu rengi: dört temanın önizleme karoları; sekiz hazır
    /// renk, altında kendi rengini yazdıran düğme.
    fn theme_group(&self) -> Group<'_, Message> {
        let tile = |mode: Mode| theme_tile(mode, self.accent, self.mode == mode);

        let themes = Stack::new()
            .width(78)
            .push(
                ribbon::Row::new()
                    .push(tile(Mode::Dark))
                    .push(tile(Mode::Light)),
            )
            .push(
                ribbon::Row::new()
                    .push(tile(Mode::Night))
                    .push(tile(Mode::HighContrast)),
            )
            // Dar sütunda kısa ad: "Yüksek karşıtlık" iki satıra bölünmesin.
            .push(label::caption(match self.mode {
                Mode::HighContrast => "Karşıtlık",
                mode => mode.label(),
            }));

        let chips = |presets: &[Accent]| {
            presets.iter().fold(ribbon::Row::new(), |row, &accent| {
                row.push(accent_chip(accent, self.mode, self.accent == accent))
            })
        };

        let custom = match self.accent {
            Accent::Custom(_) => Button::small(Icon::Drop, self.accent.name()).on(true),
            _ => Button::small(Icon::Drop, "Özel renk…"),
        }
        .on_press(Message::CommandRun(command::name(Command::Accent).to_owned()))
        .tip(
            Tip::new("Özel vurgu rengi")
                .body("Komut kutusuna #RRGGBB yazın; renk temanın zemininde okunur kalacak kadar ayarlanır.")
                .detail(format!("Komut: {}", command::name(Command::Accent))),
        );

        Group::new("Tema").push(themes).push(
            Stack::new()
                .push(chips(&Accent::PRESETS[..5]))
                .push(chips(&Accent::PRESETS[5..]))
                .push(custom),
        )
    }

    /// Arayüz metninin ailesi: her karo "Aa" örneğini kendi ailesiyle yazar.
    fn typeface_group(&self) -> Group<'_, Message> {
        let current = self.typography;

        Family::ALL
            .into_iter()
            .fold(Group::new("Yazı tipi"), |group, family| {
                let typography = Typography { family, ..current };

                group.push(typeface_tile(
                    "Aa",
                    family.name(),
                    family_note(family),
                    typography.ui(),
                    current.family == family,
                    Message::TypographyChanged(typography),
                ))
            })
    }

    /// Koordinat, ölçü ve komutların eş aralıklı ailesi.
    fn mono_group(&self) -> Group<'_, Message> {
        let current = self.typography;

        Mono::ALL
            .into_iter()
            .fold(Group::new("Eş aralıklı"), |group, mono| {
                let typography = Typography { mono, ..current };

                group.push(typeface_tile(
                    "41°",
                    mono.name(),
                    "Koordinat, ölçü ve komutların yazısı.",
                    typography.mono(),
                    current.mono == mono,
                    Message::TypographyChanged(typography),
                ))
            })
    }

    /// Gövde metninin boyutu ve adım düğmeleri.
    fn size_group(&self) -> Group<'_, Message> {
        let size = self.typography.size;
        let (smallest, largest) = (*Typography::SIZES.start(), *Typography::SIZES.end());

        let value = container(
            column![
                text(format!("{size}"))
                    .font(typography::ui_strong())
                    .size(typography::scaled(24.0)),
                label::caption("piksel"),
            ]
            .spacing(2)
            .align_x(Center),
        )
        .width(typography::scaled(56.0))
        .height(ribbon::content_height())
        .center_x(typography::scaled(56.0))
        .center_y(ribbon::content_height());

        Group::new("Boyut").push(value).push(
            Stack::new()
                .push(
                    Button::small(Icon::Plus, "Büyüt")
                        .on_press_maybe(
                            (size < largest).then_some(Message::TextSize(SizeStep::Larger)),
                        )
                        .tip(Tip::new("Yazıyı büyüt").detail("Ctrl +")),
                )
                .push(
                    Button::small(Icon::Minus, "Küçült")
                        .on_press_maybe(
                            (size > smallest).then_some(Message::TextSize(SizeStep::Smaller)),
                        )
                        .tip(Tip::new("Yazıyı küçült").detail("Ctrl −")),
                )
                .push(
                    Button::small(Icon::Undo, "Varsayılan")
                        .on_press_maybe(
                            (size != Typography::DEFAULT.size)
                                .then_some(Message::TextSize(SizeStep::Default)),
                        )
                        .tip(
                            Tip::new("Varsayılan boyut")
                                .body(format!("{} piksel", Typography::DEFAULT.size))
                                .detail("Ctrl 0"),
                        ),
                ),
        )
    }

    /// Galeri sayfalarına götüren büyük düğmeler; açık sayfa vurgulanır.
    fn gallery_group(&self, title: &'static str, pages: &[Page]) -> Group<'_, Message> {
        pages.iter().fold(Group::new(title), |group, &page| {
            group.push(
                Button::large(page.icon(), page.label())
                    .on(self.gallery.page == page)
                    .on_press(Message::GalleryPageSelected(page))
                    .tip(Tip::new(page.label()).body(page.description())),
            )
        })
    }
}

/// Tema karosu: temanın küçük bir penceresi; üstte pencere şeridi, gövdede
/// yazı çizgisi ve vurgu noktası, kenar temanın kenar renginde.
fn theme_tile<'a>(mode: Mode, accent: Accent, selected: bool) -> Element<'a, Message> {
    let tokens = mode.tokens(accent);

    let block = |color: Color, width: f32, height: f32, radius: f32| {
        container(space::horizontal())
            .width(width)
            .height(height)
            .style(move |_: &Theme| container::Style {
                background: Some(color.into()),
                border: iced::border::rounded(radius),
                ..container::Style::default()
            })
    };

    let body = container(
        row![
            block(tokens.text, 10.0, 2.0, 1.0),
            space::horizontal(),
            block(tokens.accent, 5.0, 5.0, 2.5),
        ]
        .align_y(Center),
    )
    .padding([0, 3])
    .width(Fill)
    .center_y(11)
    .style(move |_: &Theme| container::Style {
        background: Some(tokens.surface.into()),
        ..container::Style::default()
    });

    let preview = container(column![block(tokens.window, 26.0, 4.0, 0.0), body])
        .width(28)
        .padding(1)
        .style(move |_: &Theme| container::Style {
            background: Some(tokens.window.into()),
            border: Border {
                color: tokens.border,
                width: 1.0,
                radius: 2.0.into(),
            },
            ..container::Style::default()
        });

    tip(
        button(preview)
            .on_press(Message::ThemeSelected(mode))
            .padding(2)
            .style(style::button::swatch(selected)),
        Tip::new(mode.label()).body(theme_note(mode)),
        tooltip::Position::Bottom,
    )
}

/// Vurgu rengi düğmesi: yuvarlak renk örneği; seçili renk vurgu halkasıyla.
fn accent_chip<'a>(accent: Accent, mode: Mode, selected: bool) -> Element<'a, Message> {
    let color = accent.color(mode);

    let chip = container(space::horizontal())
        .width(14)
        .height(14)
        .style(move |_: &Theme| container::Style {
            background: Some(color.into()),
            border: Border {
                color: Color::BLACK.scale_alpha(0.3),
                width: 1.0,
                radius: 7.0.into(),
            },
            ..container::Style::default()
        });

    tip(
        button(chip)
            .on_press(Message::AccentChanged(accent))
            .padding(2)
            .style(move |theme, status| {
                let mut style = style::button::swatch(selected)(theme, status);
                style.border.radius = 10.0.into();
                style
            }),
        Tip::new(accent.name()).body(format!(
            "Koyu temada {}, aydınlık temada {}.",
            hex_of(accent.color(Mode::Dark)),
            hex_of(accent.color(Mode::Light))
        )),
        tooltip::Position::Bottom,
    )
}

/// Yazı ailesi karosu: örnek metin kendi ailesiyle, adı arayüz yazısıyla.
fn typeface_tile<'a>(
    sample: &'a str,
    name: &'static str,
    note: &'static str,
    font: Font,
    active: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let tile = button(
        column![
            text(sample)
                .font(font)
                .size(typography::scaled(22.0))
                .line_height(1.0),
            label::caption(name)
                .style(style::text::default)
                .align_x(Center)
                .width(Fill),
        ]
        .spacing(5)
        .align_x(Center)
        .width(Fill),
    )
    .on_press(on_press)
    .width(typography::scaled(84.0))
    .height(ribbon::content_height())
    .padding([7, 4])
    .style(style::button::tool(active));

    tip(tile, Tip::new(name).body(note), tooltip::Position::Bottom)
}
