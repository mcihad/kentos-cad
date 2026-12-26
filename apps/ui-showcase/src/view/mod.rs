//! Görünüm: şerit, galeri sayfası ve komut satırı.
//!
//! ```text
//! ┌ Şerit: galeri sayfaları │ görünüm ayarları ┐
//! ├ Galeri sayfası ────────────────────────────┤
//! ├ Komut satırı ──────────────────────────────┤
//! ```
//!
//! Bildirimler pencerenin sağ alt köşesinde, komut satırının üstündedir.

pub(crate) mod blocks;
pub(crate) mod gallery;
mod ribbon;

use iced::widget::{column, container};
use iced::{Element, Fill};

use kentos_ui::style;
use kentos_ui::theme::typography::{Family, Mono, Typography};
use kentos_ui::theme::{Accent, Mode};
use kentos_ui::widget::command_line::{self, Prompt};
use kentos_ui::widget::{CommandLine, Toaster};

use crate::app::{COMMAND_INPUT, Showcase};
use crate::command::{self, Command};
use crate::message::{Message, Pending};

impl Showcase {
    /// The window: a widget's own change on an event is drawn at the next frame (kentos_ui's `presented`,
    /// docs/adr/0976).
    pub fn view(&self) -> Element<'_, Message> {
        kentos_ui::widget::presented(self.window_content()).into()
    }

    fn window_content(&self) -> Element<'_, Message> {
        let base = container(column![self.ribbon(), self.gallery(), self.command_line()])
            .width(Fill)
            .height(Fill)
            .style(style::container::window);

        Toaster::new(base, &self.toasts, Message::ToastClosed)
            .width(340.0)
            .padding(iced::Padding {
                bottom: command_line::height(command_line::LINES, self.command_expanded) + 8.0,
                ..iced::Padding::new(8.0)
            })
            .into()
    }

    fn command_line(&self) -> Element<'_, Message> {
        CommandLine::new(&self.history, &self.command_input)
            .id(COMMAND_INPUT)
            .placeholder("Komut yazın")
            .commands(command::catalog())
            .prompt(self.prompt())
            .on_input(Message::CommandInput)
            .on_submit(Message::CommandSubmitted)
            .on_run(Message::CommandRun)
            .expanded(self.command_expanded, |_| Message::CommandHistoryToggled)
            .into()
    }

    /// Seçenek bekleyen komutun istemi: yazı ailesi, yazı boyutu ve vurgu rengi.
    pub(crate) fn prompt(&self) -> Option<Prompt<'static, Message>> {
        let current = self.typography;
        let choose = move |typography: Typography| Message::TypographyChanged(typography);

        Some(match self.pending? {
            Pending::Accent => Accent::PRESETS.into_iter().fold(
                Prompt::new(format!("Vurgu rengini seçin; şimdi {}", self.accent.name()))
                    .command(command::name(Command::Accent))
                    .placeholder("ya da #RRGGBB yazın"),
                |prompt, accent| {
                    let [dark, light] =
                        [Mode::Dark, Mode::Light].map(|mode| hex_of(accent.color(mode)));

                    prompt
                        .option(accent.name(), Message::AccentChanged(accent))
                        .description(format!("Koyu temada {dark}, aydınlık temada {light}."))
                },
            ),
            Pending::Typeface => {
                let prompt = Family::ALL.into_iter().fold(
                    Prompt::new("Yazı ailesini seçin")
                        .command(command::name(Command::Typeface))
                        .placeholder("ya da adını yazın"),
                    |prompt, family| {
                        prompt
                            .option(family.name(), choose(Typography { family, ..current }))
                            .description(family_note(family))
                    },
                );

                Mono::ALL.into_iter().fold(prompt, |prompt, mono| {
                    prompt
                        .option(mono.name(), choose(Typography { mono, ..current }))
                        .description("Koordinat, ölçü ve komutların eş aralıklı yazısı.")
                })
            }
            Pending::TextSize => {
                let (smallest, largest) = (
                    *Typography::SIZES.start() as u8,
                    *Typography::SIZES.end() as u8,
                );

                (smallest..=largest).fold(
                    Prompt::new(format!(
                        "Yazı boyutunu seçin; şimdi {} piksel",
                        current.size
                    ))
                    .command(command::name(Command::TextSize))
                    .placeholder("ya da sayıyı yazın"),
                    |prompt, size| {
                        prompt
                            .option(
                                size.to_string(),
                                choose(Typography {
                                    size: f32::from(size),
                                    ..current
                                }),
                            )
                            .description(format!("Gövde metni {size} piksel."))
                    },
                )
            }
        })
    }
}

/// Rengin onaltılık yazımı (#rrggbb).
pub(crate) fn hex_of(color: iced::Color) -> String {
    let [red, green, blue, _] = color.into_rgba8();

    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// Temanın kısa tanımı.
pub(crate) fn theme_note(mode: Mode) -> &'static str {
    match mode {
        Mode::Dark => "Grafit renkli arayüz; uzun çalışmada göz yormaz.",
        Mode::Light => {
            "Kâğıt zeminli aydınlık arayüz; aydınlık ortamda ve çıktıya yakın çalışırken."
        }
        Mode::Night => "Çok koyu, az parlak arayüz; karanlık odada ekran parlamaz.",
        Mode::HighContrast => {
            "Siyah zemin, beyaz yazı ve parlak kenarlar; yazılar ve vurgu en az 7:1 karşıtlıkta."
        }
    }
}

/// Yazı ailesinin kısa tanımı.
pub(crate) fn family_note(family: Family) -> &'static str {
    match family {
        Family::IbmPlexSans => {
            "Mühendislik çizgili, dar ve sakin bir grotesk; ekrana çok metin sığar."
        }
        Family::Inter => "Ekran için çizilmiş; x yüksekliği büyük, küçük boyutta en okunaklısı.",
        Family::PlusJakartaSans => "Geometrik, açık ve yumuşak hatlı; ferah bir görünüm.",
        Family::SourceSans3 => "Dar; dar ekranda çok yazı sığar.",
        Family::NotoSans => "Geniş dil desteği.",
        Family::Roboto => "Tanıdık ve dengeli.",
        Family::System => "İşletim sisteminin yazı tipi; uygulamayla gelmez.",
    }
}
