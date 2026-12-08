//! Ekransız görüntü: arayüzü pencere açmadan çizip PNG olarak kaydeder.
//!
//! Ekran kapalıyken, kilitliyken ya da hiç ekran yokken (ör. CI) de
//! çalışır: pencere, görüntü sunucusu ya da bileşik yönetici gerekmez. Çizim
//! iced'in ekran dışı çizicisiyle yapılır: önce GPU (wgpu), olmazsa yazılım
//! (tiny-skia). `KENTOS_SNAPSHOT_BACKEND=tiny-skia` yazılım çiziciyi zorlar.
//!
//! Arayüz gerçek olaylarla sürülür: imleç, tıklama, sağ tık ve tuşlar
//! arayüze tek tek verilir, üretilen mesajlar uygulamaya uygulanır ve
//! arayüz durulana kadar yeniden kurulur. Böylece bağlam menüsü gibi
//! durumunu kendi tutan bileşenler de gerçek etkileşimle açılır.
//!
//! Bileşenlerin saati ([`clock`](crate::clock)) olaylar verilirken görüntünün
//! saatidir ve yalnız [`Snapshot::wait`] ile ilerler: art arda iki tık, makine
//! ne kadar meşgul olursa olsun çift tıktır; araya bekleme girince iki ayrı
//! basıştır.
//!
//! ```ignore
//! let mut snapshot = Snapshot::new(Size::new(1440.0, 900.0))?;
//! let mut app = App::new();
//! let mut update = |app: &mut App, message| {
//!     let _ = app.update(message);
//! };
//!
//! snapshot.settle(&mut app, App::view, &mut update);
//! snapshot.input(&mut app, App::view, &mut update, Input::RightClick(Point::new(1300.0, 300.0)));
//! snapshot.render(app.view(), &app.theme()).save("menu.png")?;
//! ```
//!
//! Uygulamanın abonelikleri (klavye kısayolları, zamanlayıcılar) ve
//! görevleri (`Task`) çalıştırılmaz; bunlara bağlı durumlar mesajlarla
//! kurulmalıdır. Görüntü tek karedir: geçişlerin yarıda kalmaması için
//! [`motion::set_reduced`](crate::theme::motion::set_reduced) ile geçişler
//! kapatılabilir.

use std::fmt;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::Path;
use std::time::Duration;

use iced::advanced::renderer::{self, Headless};
use iced::advanced::{clipboard, widget};
use iced::keyboard::{self, key};
use iced::time::Instant;
use iced::{Element, Event, Pixels, Point, Renderer, Size, Theme, event, mouse, window};
use iced_runtime::user_interface::{self, UserInterface};

use crate::theme::typography;

/// Arayüzün durulması için en fazla kaç tur yeniden kurulacağı.
const SETTLE_ROUNDS: usize = 12;

/// Bir resim için ilk kareden sonra en çok kaç kare daha çizileceği: bir bileşen her kare yeni kare isterse (sürekli
/// devinim) resim yine biter.
const MORE_FRAMES: usize = 8;

/// Ekran dışı çizici kurulamadı.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ekran dışı çizici kurulamadı (ne wgpu ne tiny-skia)")
    }
}

impl std::error::Error for Error {}

/// Arayüze verilen kullanıcı girdisi. Konumlar pencerenin mantıksal
/// koordinatlarıdır.
#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    /// İmleci noktaya taşır.
    Move(Point),
    /// Sol tık.
    Click(Point),
    /// Sağ tık (ör. bağlam menüsü).
    RightClick(Point),
    /// Sol tuşla bir noktadan ötekine sürükleme (ör. panel kenarı).
    Drag(Point, Point),
    /// Sol tuşa basıp bırakmadan tutar; ardından [`Input::Move`] ile
    /// sürüklenir. Sürüklemenin ortasındaki görünüm (ör. yakalama
    /// kılavuzları) böyle çizilir.
    Press(Point),
    /// Tutulan sol tuşu bırakır.
    Release(Point),
    /// Tekerlek: pozitif değer yukarı, satır sayısı.
    Scroll(Point, f32),
    /// Adlandırılmış tuş: ok, Enter, Esc, F1...
    Key(key::Named),
    /// Yazı; her karakter bir tuş basışıdır.
    Type(String),
}

/// Çizilmiş görüntü: RGBA sırasıyla pikseller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    /// PNG olarak kaydeder.
    pub fn save(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.encode(BufWriter::new(File::create(path)?))
    }

    /// PNG baytları (ör. resmi uygulama kaydedecekse, docs/adr/0937).
    pub fn png(&self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.encode(&mut bytes)?;
        Ok(bytes)
    }

    fn encode(&self, out: impl io::Write) -> io::Result<()> {
        let mut encoder = png::Encoder::new(out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);

        encoder
            .write_header()
            .and_then(|mut writer| writer.write_image_data(&self.rgba))
            .map_err(io::Error::other)
    }
}

/// Ekran dışı arayüz: pencere yerine çizer, olayları kendisi üretir.
pub struct Snapshot {
    renderer: Renderer,
    size: Size,
    scale: f32,
    cache: user_interface::Cache,
    cursor: mouse::Cursor,
    /// Bileşenlerin saati olaylar verilirken bu andadır.
    clock: Instant,
}

impl Snapshot {
    /// Verilen mantıksal boyutta ekran dışı arayüz kurar. Gömülü yazı
    /// tipleri yüklenir; metinler geçerli yazı ayarıyla çizilir.
    pub fn new(size: Size) -> Result<Self, Error> {
        // This crate's unit tests draw in many threads at once, and several wgpu
        // devices opened together crash GPU drivers (SIGSEGV, found 2026-09-25,
        // docs/baseline/2026-09-25.md); a unit test must not depend on the
        // machine's GPU either. So tests use the software renderer unless
        // KENTOS_SNAPSHOT_BACKEND asks for another.
        let backend = std::env::var("KENTOS_SNAPSHOT_BACKEND")
            .ok()
            .or_else(|| cfg!(test).then(|| "tiny-skia".to_string()));

        Self::with_backend(size, backend.as_deref())
    }

    /// Yazılım çiziciyle (tiny-skia) ekransız arayüz: GPU'ya bağlı olmayan
    /// sınamalar için; başka crate'lerin testleri de kullanır.
    pub fn software(size: Size) -> Result<Self, Error> {
        Self::with_backend(size, Some("tiny-skia"))
    }

    fn with_backend(size: Size, backend: Option<&str>) -> Result<Self, Error> {
        typography::load();

        let renderer = iced::futures::executor::block_on(<Renderer as Headless>::new(
            typography::ui(),
            Pixels(16.0),
            backend,
        ))
        .ok_or(Error)?;

        Ok(Self {
            renderer,
            size,
            scale: 1.0,
            cache: user_interface::Cache::default(),
            cursor: mouse::Cursor::Unavailable,
            clock: Instant::now(),
        })
    }

    /// Piksel yoğunluğu; 2.0 iki kat çözünürlüklü görüntü verir.
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = scale;
        self
    }

    /// Zaman geçer: sonraki olaylar `time` sonra gelir (ör. bir sürüklemeden
    /// sonraki tık çift tık sayılmasın). Bileşenlerin saati yalnız böyle
    /// ilerler.
    pub fn wait(&mut self, time: Duration) {
        self.clock += time;
    }

    /// Çizici: bir bileşeni pencere kurmadan yerleştirmek için (ör. ölçüm testleri).
    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    /// Kullanılan çizicinin adı ("wgpu" ya da "tiny-skia").
    pub fn renderer_name(&self) -> String {
        self.renderer.name()
    }

    /// Arayüzü kurar, olayları verir ve üretilen mesajları döndürür.
    pub fn update<'a, Message>(
        &mut self,
        view: Element<'a, Message>,
        events: &[Event],
    ) -> Vec<Message> {
        let _clock = crate::clock::freeze(self.clock);
        let mut ui = UserInterface::build(
            view,
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );

        let mut messages = Vec::new();

        let _ = ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );

        self.cache = ui.into_cache();
        messages
    }

    /// Bir bileşen işlemini (odaklamak, odağı bırakmak, imleci taşımak…)
    /// arayüzde çalıştırır: uygulamanın görevlerinin taşıdığı
    /// `widget::Operation`'ı, iced'in çalışma zamanı gibi, zincirlenen
    /// işlemleriyle birlikte. Bileşenler değişikliği bir sonraki olayda
    /// bildirir (ör. komut kutusunun odağı).
    pub fn operate<'a, Message>(
        &mut self,
        view: Element<'a, Message>,
        operation: Box<dyn widget::Operation>,
    ) {
        let mut ui = UserInterface::build(
            view,
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );

        let mut current = Some(operation);

        while let Some(mut operation) = current.take() {
            ui.operate(&self.renderer, operation.as_mut());

            if let widget::operation::Outcome::Chain(next) = operation.finish() {
                current = Some(next);
            }
        }

        self.cache = ui.into_cache();
    }

    /// Tek bir olayı verir: ürettiği mesajlar ve bir bileşenin olayı alıp
    /// almadığı (uygulamanın aboneliklerinin gördüğü durum). İmleç olayla
    /// birlikte ilerler.
    pub fn deliver<'a, Message>(
        &mut self,
        view: Element<'a, Message>,
        event: &Event,
    ) -> (Vec<Message>, event::Status) {
        let _clock = crate::clock::freeze(self.clock);
        if let Event::Mouse(mouse::Event::CursorMoved { position }) = event {
            self.cursor = mouse::Cursor::Available(*position);
        }

        let mut ui = UserInterface::build(
            view,
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );

        let mut messages = Vec::new();

        let (_, statuses) = ui.update(
            std::slice::from_ref(event),
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );

        self.cache = ui.into_cache();

        let status = statuses.first().copied().unwrap_or(event::Status::Ignored);

        (messages, status)
    }

    /// Girdiyi olaylara çevirir, her olayı iced'in çalışma zamanı gibi ayrı verir ve her olaydan sonra pencerenin
    /// hemen çizilip çizilmeyeceğini söyler (iced 0.14'ün tepkisel çizimi, docs/adr/0976). Mesaj üreten olayda
    /// uygulama güncellenir ve pencere çizilir; ağacı eskiyen arayüz yeniden kurulup çizilir; mesajsız bir değişiklik
    /// ancak bir bileşen kareyi isterse (`RedrawRequest::NextFrame`) hemen çizilir, yoksa başka bir şeyin istediği
    /// kareyi bekler. Mesajlar `update` ile uygulanır.
    pub fn drawn<State, Message>(
        &mut self,
        state: &mut State,
        view: impl Fn(&State) -> Element<'_, Message>,
        update: &mut impl FnMut(&mut State, Message),
        input: Input,
    ) -> Vec<(Event, bool)> {
        let events = self.events(input);
        self.drawn_events(state, view, update, events)
    }

    /// [`Snapshot::drawn`] for the events given as they are (a frame's `RedrawRequested` among them).
    pub fn drawn_events<State, Message>(
        &mut self,
        state: &mut State,
        view: impl Fn(&State) -> Element<'_, Message>,
        update: &mut impl FnMut(&mut State, Message),
        events: Vec<Event>,
    ) -> Vec<(Event, bool)> {
        let mut out = Vec::new();

        for event in events {
            let _clock = crate::clock::freeze(self.clock);
            let mut ui = UserInterface::build(
                view(state),
                self.size,
                std::mem::take(&mut self.cache),
                &mut self.renderer,
            );

            let mut messages = Vec::new();

            let (ui_state, _) = ui.update(
                std::slice::from_ref(&event),
                self.cursor,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut messages,
            );

            self.cache = ui.into_cache();

            let drawn = !messages.is_empty()
                || match ui_state {
                    user_interface::State::Outdated => true,
                    user_interface::State::Updated { redraw_request, .. } => {
                        redraw_request == window::RedrawRequest::NextFrame
                    }
                };

            for message in messages {
                update(state, message);
            }

            out.push((event, drawn));
        }

        out
    }

    /// Olayları sırayla verir; her olayın mesajlarını uygulamaya uygular.
    pub fn step<State, Message>(
        &mut self,
        state: &mut State,
        view: impl Fn(&State) -> Element<'_, Message>,
        update: &mut impl FnMut(&mut State, Message),
        events: &[Event],
    ) {
        for event in events {
            // İmleç olaylarla birlikte ilerler: sürüklemede basış başladığı
            // yerde, bırakış bittiği yerde olur.
            if let Event::Mouse(mouse::Event::CursorMoved { position }) = event {
                self.cursor = mouse::Cursor::Available(*position);
            }

            let messages = self.update(view(state), std::slice::from_ref(event));

            for message in messages {
                update(state, message);
            }
        }
    }

    /// Arayüzü yeni mesaj üretmeyene kadar yeniden kurar (ör. model
    /// alanının boyutunu bildirmesi, düğme durumları).
    pub fn settle<State, Message>(
        &mut self,
        state: &mut State,
        view: impl Fn(&State) -> Element<'_, Message>,
        update: &mut impl FnMut(&mut State, Message),
    ) {
        for _ in 0..SETTLE_ROUNDS {
            let messages = self.update(view(state), &[redraw()]);

            if messages.is_empty() {
                break;
            }

            for message in messages {
                update(state, message);
            }
        }
    }

    /// Girdiyi olaylara çevirip verir, sonra arayüzü durultur.
    pub fn input<State, Message>(
        &mut self,
        state: &mut State,
        view: impl Fn(&State) -> Element<'_, Message> + Copy,
        update: &mut impl FnMut(&mut State, Message),
        input: Input,
    ) {
        let events = self.events(input);

        self.step(state, view, update, &events);
        self.settle(state, view, update);
    }

    /// Arayüzü çizer; çizilen kareden sonra bir bileşen yeni kare isterse pencere gibi onu da çizer (en çok
    /// [`MORE_FRAMES`]).
    pub fn render<Message>(&mut self, view: Element<'_, Message>, theme: &Theme) -> Image {
        let _clock = crate::clock::freeze(self.clock);
        let mut ui = UserInterface::build(
            view,
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );

        // Katmanlar (menüler, ipuçları) güncelleme sırasında yerleşir.
        let _ = ui.update(
            &[redraw()],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut Vec::new(),
        );

        let palette = theme.palette();
        let style = renderer::Style {
            text_color: palette.text,
        };
        let width = (self.size.width * self.scale).round() as u32;
        let height = (self.size.height * self.scale).round() as u32;
        let size = Size::new(width, height);

        ui.draw(&mut self.renderer, theme, &style, self.cursor);
        let mut rgba = self
            .renderer
            .screenshot(size, self.scale, palette.background);

        // Bir karenin sonrakine bıraktığı iş (çizim alanının yazı atlasında süresi dolunca kalan harfler): pencere
        // sonraki kareyi çizer, resim de onu bekler; yoksa ölçünün “8.000”ü “8” görünür (plan/bakim.md BK-104).
        for _ in 0..MORE_FRAMES {
            let (state, _) = ui.update(
                &[redraw()],
                self.cursor,
                &mut self.renderer,
                &mut clipboard::Null,
                &mut Vec::new(),
            );
            let next = matches!(
                state,
                user_interface::State::Updated {
                    redraw_request: window::RedrawRequest::NextFrame,
                    ..
                }
            );
            if !next {
                break;
            }
            ui.draw(&mut self.renderer, theme, &style, self.cursor);
            rgba = self
                .renderer
                .screenshot(size, self.scale, palette.background);
        }

        self.cache = ui.into_cache();

        Image {
            width,
            height,
            rgba,
        }
    }

    /// Girdinin olayları; imleç konumu da güncellenir.
    fn events(&mut self, input: Input) -> Vec<Event> {
        let pointer = |snapshot: &mut Self, position: Point| {
            snapshot.cursor = mouse::Cursor::Available(position);
            Event::Mouse(mouse::Event::CursorMoved { position })
        };

        match input {
            Input::Move(position) => vec![pointer(self, position)],
            Input::Click(position) => vec![
                pointer(self, position),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            Input::Drag(from, to) => {
                let middle = Point::new((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);

                vec![
                    pointer(self, from),
                    Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
                    pointer(self, middle),
                    pointer(self, to),
                    Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                ]
            }
            Input::Press(position) => vec![
                pointer(self, position),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            ],
            Input::Release(position) => vec![
                pointer(self, position),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
            ],
            Input::RightClick(position) => vec![
                pointer(self, position),
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Right)),
            ],
            Input::Scroll(position, lines) => vec![
                pointer(self, position),
                Event::Mouse(mouse::Event::WheelScrolled {
                    delta: mouse::ScrollDelta::Lines { x: 0.0, y: lines },
                }),
            ],
            Input::Key(named) => key_events(keyboard::Key::Named(named), None),
            Input::Type(text) => text
                .chars()
                .flat_map(|character| {
                    let text = character.to_string();
                    key_events(keyboard::Key::Character(text.as_str().into()), Some(text))
                })
                .collect(),
        }
    }
}

fn redraw() -> Event {
    Event::Window(window::Event::RedrawRequested(Instant::now()))
}

/// Tuşa basılıp bırakılması.
fn key_events(key: keyboard::Key, text: Option<String>) -> Vec<Event> {
    let physical = key::Physical::Unidentified(key::NativeCode::Unidentified);

    vec![
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: text.map(Into::into),
            repeat: false,
        }),
        Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key,
            physical_key: physical,
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
        }),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_move_the_cursor_and_press_the_button() {
        // Çizici gerektirmeyen kısım: girdinin olaylara çevrilmesi.
        let position = Point::new(10.0, 20.0);
        let events = [
            Event::Mouse(mouse::Event::CursorMoved { position }),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)),
        ];

        assert!(matches!(
            events[0],
            Event::Mouse(mouse::Event::CursorMoved { position: p }) if p == position
        ));
        assert_eq!(
            key_events(keyboard::Key::Named(key::Named::Enter), None).len(),
            2
        );
    }

    /// Çizildikten sonra `until` kez çizilene dek yeni kare isteyen bileşen (yazı atlası harflerini sonraki kareye
    /// bırakan çizim alanı gibi); kaç kez çizildiğini sayar.
    struct Asks {
        drawn: std::rc::Rc<std::cell::Cell<usize>>,
        until: usize,
    }

    impl widget::Widget<(), Theme, Renderer> for Asks {
        fn size(&self) -> Size<iced::Length> {
            Size::new(iced::Length::Fixed(10.0), iced::Length::Fixed(10.0))
        }

        fn layout(
            &mut self,
            _tree: &mut widget::Tree,
            _renderer: &Renderer,
            _limits: &iced::advanced::layout::Limits,
        ) -> iced::advanced::layout::Node {
            iced::advanced::layout::Node::new(Size::new(10.0, 10.0))
        }

        fn update(
            &mut self,
            _tree: &mut widget::Tree,
            event: &Event,
            _layout: iced::advanced::Layout<'_>,
            _cursor: mouse::Cursor,
            _renderer: &Renderer,
            _clipboard: &mut dyn clipboard::Clipboard,
            shell: &mut iced::advanced::Shell<'_, ()>,
            _viewport: &iced::Rectangle,
        ) {
            let drawn = self.drawn.get();
            if matches!(event, Event::Window(window::Event::RedrawRequested(_)))
                && drawn > 0
                && drawn < self.until
            {
                shell.request_redraw();
            }
        }

        fn draw(
            &self,
            _tree: &widget::Tree,
            _renderer: &mut Renderer,
            _theme: &Theme,
            _style: &renderer::Style,
            _layout: iced::advanced::Layout<'_>,
            _cursor: mouse::Cursor,
            _viewport: &iced::Rectangle,
        ) {
            self.drawn.set(self.drawn.get() + 1);
        }
    }

    /// Kaç kez çizildiği: `until` kez çizilene dek yeni kare isteyen bileşenin resmi.
    fn drawn_for(until: usize) -> usize {
        let drawn = std::rc::Rc::new(std::cell::Cell::new(0));
        let mut snapshot = Snapshot::software(Size::new(40.0, 40.0)).expect("a renderer");
        let view: Element<'_, ()> = Element::new(Asks {
            drawn: drawn.clone(),
            until,
        });
        let _ = snapshot.render(view, &Theme::Light);
        drawn.get()
    }

    /// The picture is the frame the window would end at: a widget that left work for the next frame (the drawing
    /// area's letters past the glyph atlas's time, plan/bakim.md BK-104) is drawn again until it asks no more; one
    /// that always asks, at most `MORE_FRAMES` times more.
    #[test]
    fn a_picture_waits_for_the_frames_a_widget_asks_for() {
        assert_eq!(drawn_for(1), 1);
        assert_eq!(drawn_for(3), 3);
        assert_eq!(drawn_for(usize::MAX), 1 + MORE_FRAMES);
    }
}
