//! Uygulama durumu ve güncelleme mantığı.

use std::path::PathBuf;
use std::time::Duration;

use iced::keyboard::Modifiers;
use iced::{Event, Size, Subscription, Task, Theme, event, keyboard, window};

use kentos_ui::theme::typography::{self, Typography};
use kentos_ui::theme::{self, Accent, Mode};
use kentos_ui::widget::command_line::{self, Entry};
use kentos_ui::widget::{Toast, Toasts, inspector, tree_view};

use crate::command::{self, Command};
use crate::gallery::{Demo, Gallery, Page};
use crate::message::{Message, Pending, RibbonTab, SizeStep};
use crate::settings::Settings;

/// Yerel saat dilimi: Türkiye (UTC+3), dakika olarak.
pub const TIME_ZONE: i32 = 180;

/// Pencerenin açılış boyutu.
pub const WINDOW_SIZE: Size = Size::new(1440.0, 900.0);

/// Komut kutusunun giriş kimliği: odaklamak ve komut listesini açmak için.
pub const COMMAND_INPUT: &str = "komut-kutusu";

/// Komut geçmişinde tutulan en fazla satır.
const HISTORY_LIMIT: usize = 80;

/// KentOS UI bileşenlerinin vitrini.
pub struct Showcase {
    pub(crate) mode: Mode,
    pub(crate) accent: Accent,
    /// Yazı ailesi ve boyutu; kütüphanenin genel yazı ayarıyla aynıdır.
    pub(crate) typography: Typography,
    /// Ayarların saklandığı dosya; yoksa ayarlar saklanmaz (testler, ekransız
    /// görüntü).
    settings_path: Option<PathBuf>,

    pub(crate) ribbon_tab: RibbonTab,
    /// Şerit daraltılmış: yalnızca sekmeler görünür.
    pub(crate) ribbon_collapsed: bool,

    pub(crate) command_input: String,
    pub(crate) history: Vec<Entry>,
    /// Komut geçmişi açık mı.
    pub(crate) command_expanded: bool,
    /// Seçenek bekleyen komut (VURGU, YAZITIPI, PUNTO).
    pub(crate) pending: Option<Pending>,

    pub(crate) gallery: Gallery,
    /// Model görüntüleyici sayfasının örneği: sayfa ilk açılınca okunur (model_demo.rs).
    pub(crate) model_demo: Option<Box<crate::model_demo::ModelDemo>>,
    pub(crate) python_studio: crate::python::Studio,
    pub(crate) ai_studio: crate::ai::Studio,

    /// Pencerenin köşesindeki bildirimler.
    pub(crate) toasts: Toasts<Message>,
    /// Son tıklanan yer ağaç örneği: F2 seçili satırı yeniden adlandırır.
    tree_focused: bool,
}

impl Showcase {
    pub fn new() -> Self {
        Self {
            mode: Mode::Dark,
            accent: Accent::default(),
            typography: typography::current(),
            settings_path: None,
            ribbon_tab: RibbonTab::Gallery,
            ribbon_collapsed: false,
            command_input: String::new(),
            history: vec![Entry::Output(
                "Komut için yazmaya başlayın. Komut kutusunda ↓ bütün komutları, ↑ öncekileri getirir."
                    .to_owned(),
            )],
            command_expanded: false,
            pending: None,
            gallery: Gallery::default(),
            model_demo: None,
            python_studio: crate::python::Studio::default(),
            ai_studio: crate::ai::Studio::default(),
            toasts: Toasts::new(),
            tree_focused: false,
        }
    }

    /// Saklanan ayarlarla açılış: tema ve yazı ayarı dosyadan gelir,
    /// değişiklikler aynı dosyaya yazılır. Yazı ayarı pencere açılmadan
    /// verilmiş olmalıdır.
    pub fn boot(settings: Settings, path: Option<PathBuf>) -> Self {
        Self {
            mode: settings.mode,
            accent: settings.accent,
            typography: typography::current(),
            settings_path: path,
            ..Self::new()
        }
    }

    pub fn theme(&self) -> Theme {
        theme::theme(self.mode, self.accent)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subscriptions = vec![event::listen_with(keyboard_event)];

        if self.gallery.page == Page::Ai && self.ai_studio.playing() {
            subscriptions.push(
                iced::time::every(Duration::from_millis(30))
                    .map(|now| Message::AiStudio(crate::ai::Event::Tick(now))),
            );
        }

        if self.gallery.page == Page::Python && self.python_studio.wants_completion() {
            subscriptions.push(
                iced::time::every(Duration::from_millis(90))
                    .map(|_| Message::PythonStudio(crate::python::Event::CompletionTick)),
            );
        }

        Subscription::batch(subscriptions)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::PythonStudio(event) => return self.python_studio.update(event),
            Message::AiStudio(event) => return self.ai_studio.update(event),
            Message::GalleryPageSelected(page) => {
                self.gallery.page = page;
                // The model is read when its page first opens: the showcase's start does not wait for it.
                if page == Page::Model && self.model_demo.is_none() {
                    self.model_demo = Some(Box::new(crate::model_demo::ModelDemo::open()));
                }
            }
            Message::Gallery(
                Demo::Inspector(inspector::Event::Copy(text))
                | Demo::Building(inspector::Event::Copy(text)),
            ) => {
                self.log(format!("Galeri: değer panoya kopyalandı: {text}"));

                return iced::clipboard::write(text);
            }
            Message::Gallery(Demo::Model(message)) => {
                if let Some(line) = self.model_demo.as_mut().and_then(|d| d.update(message)) {
                    self.log(line);
                }
            }
            Message::Gallery(Demo::Notify(index)) => {
                match crate::gallery::sample_toasts().into_iter().nth(index) {
                    Some((_, toast)) => {
                        self.toasts.push(toast);
                    }
                    None => {
                        for (_, toast) in crate::gallery::sample_toasts() {
                            self.toasts.push(toast);
                        }
                    }
                }
            }
            Message::Gallery(demo) => {
                let rename = matches!(demo, Demo::OutlineRename(_));

                if matches!(demo, Demo::OutlineSelected(_)) {
                    self.tree_focused = true;
                }

                if let Some(output) = self.gallery.update(demo) {
                    self.log(output);
                }

                if rename && self.gallery.outline_renaming.is_some() {
                    return Task::batch([
                        iced::widget::operation::focus(tree_view::RENAME),
                        iced::widget::operation::select_all(tree_view::RENAME),
                    ]);
                }
            }

            Message::RibbonTabSelected(tab) => self.ribbon_tab = tab,
            Message::RibbonCollapsed => self.ribbon_collapsed = !self.ribbon_collapsed,

            Message::CommandInput(value) => self.command_input = value,
            Message::CommandSubmitted => {
                let input = std::mem::take(&mut self.command_input);

                return self.submit(input.trim());
            }
            Message::CommandRun(name) => {
                self.command_input.clear();

                return self.submit(&name);
            }
            Message::CommandTyped(text) => {
                self.tree_focused = false;
                self.command_input.push_str(&text);

                return Task::batch([
                    iced::widget::operation::focus(COMMAND_INPUT),
                    iced::widget::operation::move_cursor_to_end(COMMAND_INPUT),
                ]);
            }
            Message::CommandHistoryToggled => self.command_expanded = !self.command_expanded,
            Message::CommandListRequested => {
                self.command_input.clear();

                return command_line::show_commands(COMMAND_INPUT);
            }

            Message::ThemeSelected(mode) => {
                if mode != self.mode {
                    self.set_mode(mode);
                }
            }
            Message::ToggleTheme => self.set_mode(self.mode.toggled()),
            Message::AccentChanged(accent) => {
                self.pending = None;

                if accent != self.accent {
                    self.accent = accent;
                    self.log(format!("Vurgu rengi: {}.", accent.name()));
                    self.save_settings();
                }
            }
            Message::TypographyChanged(typography) => self.set_typography(typography),
            Message::TextSize(step) => {
                let size = match step {
                    SizeStep::Larger => self.typography.size + 1.0,
                    SizeStep::Smaller => self.typography.size - 1.0,
                    SizeStep::Default => Typography::DEFAULT.size,
                };

                self.set_typography(Typography {
                    size,
                    ..self.typography
                });
            }

            Message::ToastClosed(id) => {
                self.toasts.dismiss(id);
            }

            Message::F2Pressed => {
                if self.tree_focused
                    && self.gallery.page == Page::Data
                    && let Some(row) = self.gallery.outline_selected
                {
                    return self.update(Message::Gallery(Demo::OutlineRename(row)));
                }

                self.command_expanded = !self.command_expanded;
            }
            Message::Escape => self.escape(),
            Message::Quit => return window::latest().and_then(window::close),
        }

        Task::none()
    }

    /// Esc: süren adlandırmayı, sonra bekleyen komutu, sonra yazılanı bırakır.
    fn escape(&mut self) {
        if self.gallery.outline_renaming.take().is_some() {
            return;
        }

        match self.pending.take() {
            Some(pending) => {
                let name = match pending {
                    Pending::Typeface => command::name(Command::Typeface),
                    Pending::TextSize => command::name(Command::TextSize),
                    Pending::Accent => command::name(Command::Accent),
                };

                self.log(format!("{name} iptal edildi."));
            }
            None => self.command_input.clear(),
        }
    }

    /// Komut kutusunda onaylanan satır; boş satır son komutu yineler.
    fn submit(&mut self, input: &str) -> Task<Message> {
        if input.is_empty() {
            if self.pending.is_none()
                && let Some(command) = self.last_command()
            {
                self.push(Entry::Input(command::name(command).to_owned()));
                return self.run_command(command);
            }

            return Task::none();
        }

        self.push(Entry::Input(input.to_owned()));

        if let Some(answer) = self.prompt().and_then(|prompt| prompt.find(input).cloned()) {
            return self.update(answer);
        }

        // VURGU beklerken seçeneklerin dışında #RRGGBB de yazılabilir.
        if self.pending == Some(Pending::Accent) {
            return match Accent::parse(input) {
                Some(accent) => self.update(Message::AccentChanged(accent)),
                None => {
                    self.error(format!(
                        "{input}: renk #RRGGBB biçiminde yazılır (ör. #e8618c) ya da hazır renklerden biri seçilir."
                    ));
                    Task::none()
                }
            };
        }

        match command::parse(input) {
            Some(command) => self.run_command(command),
            None => {
                self.error(format!(
                    "Bilinmeyen komut: {}. Bütün komutlar için giriş boşken ↓ tuşuna basın.",
                    command::normalize(input)
                ));
                Task::none()
            }
        }
    }

    /// Geçmişteki son geçerli komut.
    fn last_command(&self) -> Option<Command> {
        self.history.iter().rev().find_map(|entry| match entry {
            Entry::Input(input) => command::parse(input),
            _ => None,
        })
    }

    fn run_command(&mut self, command: Command) -> Task<Message> {
        match command {
            Command::Theme(mode) => self.set_mode(mode.unwrap_or(self.mode.toggled())),
            Command::Accent => self.pending = Some(Pending::Accent),
            Command::Typeface => self.pending = Some(Pending::Typeface),
            Command::TextSize => self.pending = Some(Pending::TextSize),
            Command::Quit => return self.update(Message::Quit),
        }

        Task::none()
    }

    fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
        self.log(format!("Tema: {}.", mode.label()));
        self.save_settings();
    }

    /// Yazı ayarını değiştirir; bekleyen yazı komutu biter.
    fn set_typography(&mut self, typography: Typography) {
        typography::set(typography);

        let previous = self.typography;
        self.typography = typography::current();
        self.pending = None;

        if self.typography != previous {
            self.log(format!(
                "Yazı: {}, {} piksel; eş aralıklı {}.",
                self.typography.family.name(),
                self.typography.size,
                self.typography.mono.name(),
            ));
            self.save_settings();
        }
    }

    /// Tema ve yazı ayarını dosyaya yazar.
    fn save_settings(&mut self) {
        let Some(path) = &self.settings_path else {
            return;
        };

        let settings = Settings {
            mode: self.mode,
            accent: self.accent,
            typography: self.typography,
        };

        if let Err(error) = settings.save(path) {
            let file = path.display().to_string();

            self.error(format!("Ayarlar {file} dosyasına yazılamadı: {error}"));
            self.toasts
                .push(Toast::error("Ayarlar kaydedilemedi").body(format!(
                    "{file}: {error}. Değişiklikler bu oturumda geçerli."
                )));
        }
    }

    fn log(&mut self, output: impl Into<String>) {
        self.push(Entry::Output(output.into()));
    }

    fn error(&mut self, error: impl Into<String>) {
        self.push(Entry::Error(error.into()));
    }

    fn push(&mut self, entry: Entry) {
        self.history.push(entry);

        if self.history.len() > HISTORY_LIMIT {
            self.history.drain(..HISTORY_LIMIT / 2);
        }
    }
}

/// Klavye: kısayollar yalnızca olayı bir bileşen (ör. metin girişi)
/// kullanmadıysa çalışır.
fn keyboard_event(event: Event, status: event::Status, _window: window::Id) -> Option<Message> {
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modifiers,
        text,
        ..
    }) = event
    else {
        return None;
    };

    (status == event::Status::Ignored)
        .then(|| shortcut(key.as_ref(), modifiers).or_else(|| typed(text.as_deref(), modifiers)))
        .flatten()
}

/// Komut kutusu odakta değilken de yazılanlar komut kutusuna gider.
fn typed(text: Option<&str>, modifiers: Modifiers) -> Option<Message> {
    let text = text?;

    let printable = !text.is_empty()
        && text
            .chars()
            .all(|character| !character.is_control() && !character.is_whitespace());

    (printable && !modifiers.command() && !modifiers.alt() && !modifiers.logo())
        .then(|| Message::CommandTyped(text.to_owned()))
}

/// Kısayollar: Esc, Ctrl+F1 (şeridi daralt), F2 (komut geçmişi; ağaç
/// örneğinde seçili satırı adlandırır); Ctrl +, Ctrl − ve Ctrl 0 yazı
/// boyutunu değiştirir.
fn shortcut(key: keyboard::Key<&str>, modifiers: Modifiers) -> Option<Message> {
    use keyboard::Key;
    use keyboard::key::Named;

    match key {
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::F1) if modifiers.command() => Some(Message::RibbonCollapsed),
        Key::Named(Named::F2) => Some(Message::F2Pressed),
        Key::Character("+" | "=") if modifiers.command() => {
            Some(Message::TextSize(SizeStep::Larger))
        }
        Key::Character("-") if modifiers.command() => Some(Message::TextSize(SizeStep::Smaller)),
        Key::Character("0") if modifiers.command() => Some(Message::TextSize(SizeStep::Default)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use kentos_ui::theme::typography::Family;

    use super::*;

    fn submit(app: &mut Showcase, input: &str) {
        let _ = app.update(Message::CommandInput(input.to_owned()));
        let _ = app.update(Message::CommandSubmitted);
    }

    #[test]
    fn typeface_command_waits_for_an_option() {
        let mut app = Showcase::new();

        submit(&mut app, "yazıtipi");
        assert_eq!(app.pending, Some(Pending::Typeface));

        let _ = app.update(Message::Escape);
        assert_eq!(app.pending, None);

        submit(&mut app, "yazıtipi");
        let other = Family::ALL
            .into_iter()
            .find(|family| *family != app.typography.family)
            .expect("ikinci aile");
        submit(&mut app, other.name());
        assert_eq!(app.pending, None);
        assert_eq!(app.typography.family, other);

        let _ = app.update(Message::TypographyChanged(Typography::DEFAULT));
    }

    #[test]
    fn f2_renames_the_gallery_tree_row_on_the_data_page() {
        let mut app = Showcase::new();

        let _ = app.update(Message::GalleryPageSelected(Page::Data));
        let _ = app.update(Message::Gallery(Demo::OutlineSelected(2)));
        let _ = app.update(Message::F2Pressed);
        assert_eq!(
            app.gallery.outline_renaming,
            Some((2, "Kapılar".to_owned()))
        );

        let _ = app.update(Message::Gallery(Demo::OutlineInput(
            "Kapı doğramaları".to_owned(),
        )));
        let _ = app.update(Message::Gallery(Demo::OutlineRenamed));
        assert_eq!(app.gallery.outline[2].name, "Kapı doğramaları");

        // Esc adlandırmayı bırakır, ad değişmez.
        let _ = app.update(Message::F2Pressed);
        let _ = app.update(Message::Gallery(Demo::OutlineInput("Başka".to_owned())));
        let _ = app.update(Message::Escape);
        assert!(app.gallery.outline_renaming.is_none());
        assert_eq!(app.gallery.outline[2].name, "Kapı doğramaları");

        // Komut kutusuna yazılınca F2 yeniden geçmişi açar.
        let _ = app.update(Message::CommandTyped("t".to_owned()));
        let _ = app.update(Message::F2Pressed);
        assert!(app.gallery.outline_renaming.is_none());
        assert!(app.command_expanded);
    }

    #[test]
    fn the_accent_command_offers_presets_and_hex_codes() {
        let mut app = Showcase::new();

        submit(&mut app, "vurgu");
        submit(&mut app, "mavimsi");
        assert!(matches!(app.history.last(), Some(Entry::Error(_))));
        assert_eq!(app.pending, Some(Pending::Accent));

        submit(&mut app, "#ff8800");
        assert_eq!(app.accent, Accent::Custom(0xff8800));
        assert_eq!(app.pending, None);
    }

    #[test]
    fn themes_are_chosen_from_commands_and_messages() {
        let mut app = Showcase::new();

        for (command, mode) in [
            ("gece", Mode::Night),
            ("karşıtlık", Mode::HighContrast),
            ("aydınlık", Mode::Light),
            ("koyu", Mode::Dark),
        ] {
            submit(&mut app, command);
            assert_eq!(app.mode, mode, "{command}");
        }

        let _ = app.update(Message::ThemeSelected(Mode::Light));
        assert_eq!(app.mode, Mode::Light);
    }

    #[test]
    fn unknown_commands_are_errors_and_enter_repeats_the_last_command() {
        let mut app = Showcase::new();

        submit(&mut app, "merhaba");
        assert!(matches!(app.history.last(), Some(Entry::Error(_))));

        submit(&mut app, "tema");
        let mode = app.mode;
        submit(&mut app, "");
        assert_eq!(app.mode, mode.toggled());
    }
}
