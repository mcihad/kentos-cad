//! Bileşen galerisi: kentos-ui'nin kataloğu.
//!
//! Her sayfa, bileşenleri katalog girdileri ([`entry`]) olarak dizer:
//!
//! ```text
//! ┌ Bileşen adı ─────────────────────── kentos_ui::modül::yolu ┐
//! │ Ne işe yaradığı.                                            │
//! │ [canlı örnek]                                               │
//! │ ┌ kullanım kodu ──────────────────────────────────────────┐ │
//! └─────────────────────────────────────────────────────────────┘
//! ```

mod ai;
mod attributes;
mod building;
mod controls;
mod feedback;
mod foundations;
mod frame;
mod inputs;
mod layout;
mod library;
mod model;
mod python;
pub(crate) mod scene;

use iced::widget::{column, container, scrollable, space};
use iced::{Color, Element, Fill, Theme};

use kentos_ui::label;
use kentos_ui::style;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::Panel;

use crate::app::Showcase;
use crate::gallery::{Demo, Page};
use crate::message::Message;

/// Katalog sayfasının en geniş hâli; daha geniş pencerede sola hizalı kalır.
const PAGE_WIDTH: f32 = 1080.0;

impl Showcase {
    pub(super) fn gallery(&self) -> Element<'_, Message> {
        let page = self.gallery.page;

        let entries = match page {
            Page::Colors => self.colors_page(),
            Page::Typography => self.typography_page(),
            Page::Icons => foundations::icons_page(),
            Page::Buttons => self.buttons_page(),
            Page::Data => self.data_page(),
            Page::Frame => self.frame_page(),
            Page::Layout => self.layout_page(),
            Page::Inputs => self.inputs_page(),
            Page::Python => self.python_page(),
            Page::Ai => self.ai_page(),
            Page::Feedback => self.feedback_page(),
            Page::Attributes => self.attributes_page(),
            Page::Library => self.library_page(),
            Page::Building => self.building_page(),
            Page::Model => self.model_page(),
        };

        let header = column![
            label::title(page.label()).size(typography::figure()),
            label::muted(page.description()),
        ]
        .spacing(4);

        let width = if matches!(page, Page::Python | Page::Ai | Page::Model) {
            1280.0
        } else {
            PAGE_WIDTH
        };
        let content = column![header]
            .extend(entries)
            .spacing(16)
            .padding(20)
            .max_width(typography::scaled(width));

        container(
            scrollable(content)
                .direction(style::field::thin_scrollbar())
                .width(Fill)
                .height(Fill),
        )
        .width(Fill)
        .height(Fill)
        .style(style::container::window)
        .into()
    }
}

/// Katalog girdisi: başlık çubuğunda bileşenin adı ve modül yolu; gövdede
/// açıklama, canlı örnek ve varsa kullanım kodu.
fn entry<'a>(
    title: &'a str,
    path: &'a str,
    description: impl iced::widget::text::IntoFragment<'a>,
    stage: impl Into<Element<'a, Message>>,
    code: Option<&'a str>,
) -> Element<'a, Message> {
    let mut body = column![label::muted(description), stage.into()]
        .spacing(12)
        .padding([12, 14]);

    if let Some(code) = code {
        body = body.push(
            container(label::mono_caption(code).style(style::text::default))
                .padding([8, 10])
                .width(Fill)
                .style(style::container::field),
        );
    }

    // İç boşluk, başlık çubuğunun zemininin kenar çizgisini örtmesini önler.
    container(Panel::new(title, body).trailing(label::mono_caption(path)))
        .padding(1)
        .width(Fill)
        .style(style::container::bordered)
        .into()
}

/// Galerideki etkisiz örnek düğmelerin mesajı: komut satırına yazılır.
fn pressed(name: &'static str) -> Message {
    Message::Gallery(Demo::Pressed(name))
}

/// Örneklerin çizim alanı zemini: alanların gömük rengi.
fn stage(theme: &Theme) -> container::Style {
    style::container::solid(Tokens::of(theme).field)(theme)
}

/// Rengi ve ince kenarıyla gösteren örnek kutu.
fn chip<'a>(color: Color, width: f32, height: f32) -> Element<'a, Message> {
    container(space::horizontal())
        .width(width)
        .height(height)
        .style(style::container::swatch(color))
        .into()
}

/// Rengin onaltılık yazımı; saydam renklerde saydamlık da yazılır.
fn hex(color: Color) -> String {
    let [red, green, blue, alpha] = color.into_rgba8();

    if alpha == u8::MAX {
        format!("#{red:02x}{green:02x}{blue:02x}")
    } else {
        format!(
            "#{red:02x}{green:02x}{blue:02x} {:.0}%",
            f32::from(alpha) / 2.55
        )
    }
}
