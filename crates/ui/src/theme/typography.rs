//! Yazı tipleri ve tip ölçeği.
//!
//! Arayüzün yazı ailesi ve boyutu çalışırken değişir: uygulama [`set`] ile
//! yeni bir [`Typography`] verir, sonraki çizimde bütün metinler yeni aile ve
//! boyutla kurulur. Bileşenler yazı tipini ve boyutunu bu modülden okur
//! ([`ui`], [`body`] ...). Satır yüksekliği gibi metni taşıyan ölçüler de yazı
//! boyutuyla büyür ([`scaled`]); tam piksele yuvarlandıkları için çizgiler ve
//! kenarlar her boyutta keskin kalır.
//!
//! | Boyut       | 12 px gövde | 13 px gövde (varsayılan) | 15 px gövde |
//! |-------------|-------------|--------------------------|-------------|
//! | [`caption`] | 11          | 12                       | 14          |
//! | [`body`]    | 12          | 13                       | 15          |
//! | [`heading`] | 13          | 14                       | 16          |
//! | [`title`]   | 14          | 15                       | 17          |
//! | [`figure`]  | 20          | 22                       | 25          |
//!
//! Aileler kütüphaneye gömülüdür (`fonts` özelliği, varsayılan açık); makinede
//! kurulu olmaları gerekmez. Hepsi SIL Open Font License 1.1 ile dağıtılır,
//! kaynakları ve lisansları `assets/fonts` klasöründedir. Uygulama açılışta
//! [`load`] çağırır:
//!
//! ```ignore
//! typography::load();
//! typography::set(Typography { family: Family::Inter, ..Typography::DEFAULT });
//!
//! iced::application(App::new, App::update, App::view)
//!     .default_font(typography::ui())
//!     .run()
//! ```
//!
//! Ayar bütün uygulama için tektir. Bileşenler yazı tipini açıkça verir; iced'in
//! varsayılan yazı tipi (`default_font`) yalnızca açıkça verilmemiş metinlere
//! uygulanır ve açılışta seçilen aile olarak kalır.

use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

use iced::font::Weight;
use iced::{Font, Length};

/// Arayüz metninin yazı ailesi. Varsayılanı web'inki gibi Plus Jakarta
/// Sans'tır (DESIGN.md, docs/adr/0126).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Family {
    /// Mühendislik çizgili, dar ve sakin bir grotesk.
    IbmPlexSans,
    /// Ekran için çizilmiş; x yüksekliği büyük, küçük boyutta en okunaklısı.
    Inter,
    /// Geometrik, açık ve yumuşak hatlı.
    #[default]
    PlusJakartaSans,
    /// Dar; dar ekranda çok yazı sığar.
    SourceSans3,
    /// Geniş dil desteği.
    NotoSans,
    /// Tanıdık ve dengeli.
    Roboto,
    /// İşletim sisteminin yazı tipi (gömülü değil).
    System,
}

impl Family {
    /// Seçim listelerindeki sırasıyla (web'in `UI_FONTS`'u).
    pub const ALL: [Family; 7] = [
        Family::PlusJakartaSans,
        Family::Inter,
        Family::IbmPlexSans,
        Family::SourceSans3,
        Family::NotoSans,
        Family::Roboto,
        Family::System,
    ];

    /// Yazı tipinin adı; gösterilen ad da budur.
    pub const fn name(self) -> &'static str {
        match self {
            Family::IbmPlexSans => "IBM Plex Sans",
            Family::Inter => "Inter",
            Family::PlusJakartaSans => "Plus Jakarta Sans",
            Family::SourceSans3 => "Source Sans 3",
            Family::NotoSans => "Noto Sans",
            Family::Roboto => "Roboto",
            Family::System => "Sistem yazı tipi",
        }
    }

    /// Harflerin ortalama genişliği (em), Türkçe arayüz metninde ölçülmüş
    /// (`scripts/fonts/ui_fonts.py --advance`): normal ve yarı kalın. Sistemin
    /// yazı tipi bilinmediği için geniş bir sans (DejaVu Sans) gibi sayılır:
    /// yazı kesilmez, şerit biraz erken küçülür.
    const fn advance(self) -> (f32, f32) {
        match self {
            Family::IbmPlexSans => (0.456, 0.474),
            Family::Inter => (0.483, 0.493),
            Family::PlusJakartaSans => (0.472, 0.482),
            Family::SourceSans3 => (0.425, 0.438),
            Family::NotoSans => (0.480, 0.499),
            Family::Roboto => (0.454, 0.460),
            Family::System => (0.52, 0.54),
        }
    }
}

/// Koordinat, ölçü ve komutların eş aralıklı yazı ailesi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Mono {
    #[default]
    IbmPlexMono,
    JetBrainsMono,
}

impl Mono {
    pub const ALL: [Mono; 2] = [Mono::IbmPlexMono, Mono::JetBrainsMono];

    pub const fn name(self) -> &'static str {
        match self {
            Mono::IbmPlexMono => "IBM Plex Mono",
            Mono::JetBrainsMono => "JetBrains Mono",
        }
    }
}

/// Yazı ayarı: aileler ve gövde metninin boyutu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Typography {
    pub family: Family,
    pub mono: Mono,
    /// Gövde metninin boyutu (piksel); diğer boyutlar ve metni taşıyan
    /// ölçüler buna göre belirlenir.
    pub size: f32,
}

impl Typography {
    pub const DEFAULT: Self = Self {
        family: Family::PlusJakartaSans,
        mono: Mono::IbmPlexMono,
        size: 13.0,
    };

    /// Gövde metninin alabileceği boyutlar.
    pub const SIZES: RangeInclusive<f32> = 11.0..=18.0;

    /// Boyutu [`Typography::SIZES`] içine alır.
    pub fn clamped(self) -> Self {
        Self {
            size: self.size.clamp(*Self::SIZES.start(), *Self::SIZES.end()),
            ..self
        }
    }

    pub fn ui(&self) -> Font {
        match self.family {
            // The system's own sans serif, as fontconfig gives it.
            Family::System => Font::DEFAULT,
            family => Font::with_name(family.name()),
        }
    }

    pub fn ui_strong(&self) -> Font {
        Font {
            weight: Weight::Semibold,
            ..self.ui()
        }
    }

    pub fn mono(&self) -> Font {
        Font::with_name(self.mono.name())
    }

    pub fn mono_strong(&self) -> Font {
        Font {
            weight: Weight::Semibold,
            ..self.mono()
        }
    }

    pub fn caption(&self) -> f32 {
        self.size - 1.0
    }

    pub fn body(&self) -> f32 {
        self.size
    }

    pub fn heading(&self) -> f32 {
        self.size + 1.0
    }

    pub fn title(&self) -> f32 {
        self.size + 2.0
    }

    pub fn figure(&self) -> f32 {
        (self.size * 5.0 / 3.0).round()
    }

    /// Varsayılan yazı boyutunda (13 piksel) tasarlanmış ölçünün bu ayardaki karşılığı.
    pub fn from_default(&self, px: f32) -> f32 {
        (px * self.size / Self::DEFAULT.size).round()
    }

    /// Gövde metni 12 piksel iken tasarlanmış ölçünün bu ayardaki karşılığı.
    pub fn scaled(&self, px: f32) -> f32 {
        (px * self.size / BASE).round()
    }

    /// Arayüz metninin yaklaşık genişliği; `strong` yarı kalın metin için.
    pub fn text_width(&self, text: &str, size: f32, strong: bool) -> f32 {
        let (normal, semibold) = self.family.advance();
        let advance = if strong { semibold } else { normal };

        chars(text) * size * advance * WIDTH_MARGIN
    }
}

impl Default for Typography {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Bileşenlerin ölçüleri gövde metni bu boyuttayken tasarlandı.
const BASE: f32 = 12.0;

/// Eş aralıklı ailelerin harf genişliği (em); ikisinde de aynıdır.
const MONO_ADVANCE: f32 = 0.6;

/// Genişlik tahminlerindeki pay: geniş harfleri çok olan sözcüklerde de
/// tahmin metinden dar kalmasın.
const WIDTH_MARGIN: f32 = 1.15;

static FAMILY: AtomicU8 = AtomicU8::new(0);
static MONO: AtomicU8 = AtomicU8::new(0);
static SIZE: AtomicU32 = AtomicU32::new(Typography::DEFAULT.size.to_bits());

thread_local! {
    /// Bu iş parçacığının verdiği yazı ayarı. Arayüzü kuran iş parçacığı
    /// kendi verdiğini okur; süreç genelindeki değer ayar vermemiş iş
    /// parçacıklarınındır. Böylece aynı süreçte birden çok arayüz (sınamalar)
    /// birbirinin yazı boyutunu değiştirmez (docs/adr/9400 BK-97).
    static OWN: std::cell::Cell<Option<Typography>> = const { std::cell::Cell::new(None) };
}

/// Yazı ayarını değiştirir; boyut [`Typography::SIZES`] içinde tutulur.
/// Sonraki çizimde bütün metinler yeni ayarla kurulur: bu iş parçacığında
/// verilen ayarla, öbürlerinde süreç genelindekiyle.
pub fn set(typography: Typography) {
    let typography = typography.clamped();
    OWN.set(Some(typography));
    let position = |index: Option<usize>| index.unwrap_or_default() as u8;

    FAMILY.store(
        position(
            Family::ALL
                .iter()
                .position(|family| *family == typography.family),
        ),
        Ordering::Relaxed,
    );
    MONO.store(
        position(Mono::ALL.iter().position(|mono| *mono == typography.mono)),
        Ordering::Relaxed,
    );
    SIZE.store(typography.size.to_bits(), Ordering::Relaxed);
}

/// Geçerli yazı ayarı: bu iş parçacığının verdiği, yoksa süreç genelindeki.
pub fn current() -> Typography {
    OWN.get().unwrap_or_else(shared)
}

/// Süreç genelindeki yazı ayarı: en son verilen.
fn shared() -> Typography {
    Typography {
        family: Family::ALL[usize::from(FAMILY.load(Ordering::Relaxed)) % Family::ALL.len()],
        mono: Mono::ALL[usize::from(MONO.load(Ordering::Relaxed)) % Mono::ALL.len()],
        size: f32::from_bits(SIZE.load(Ordering::Relaxed)),
    }
}

/// Arayüz metni.
pub fn ui() -> Font {
    current().ui()
}

/// Başlıklar ve vurgulu etiketler.
pub fn ui_strong() -> Font {
    current().ui_strong()
}

/// Koordinatlar, ölçüler ve komutlar için eş aralıklı yazı tipi.
pub fn mono() -> Font {
    current().mono()
}

/// Komut adları: yazılabilen anahtar sözcükler (ör. CIZGI).
pub fn mono_strong() -> Font {
    current().mono_strong()
}

/// Kontroller ve gövde metni.
pub fn body() -> f32 {
    current().body()
}

/// Açıklamalar, grup adları, tablo başlıkları, meta bilgisi.
pub fn caption() -> f32 {
    current().caption()
}

/// Menü komutları ve marka adı.
pub fn heading() -> f32 {
    current().heading()
}

/// İletişim kutusu ve seçili öğe başlıkları.
pub fn title() -> f32 {
    current().title()
}

/// Öne çıkan tek bir değer (ör. toplam uzunluk).
pub fn figure() -> f32 {
    current().figure()
}

/// Gövde metni 12 piksel iken tasarlanmış bir ölçünün (satır yüksekliği,
/// metin sütunu genişliği) o anki yazı boyutundaki karşılığı; tam piksele
/// yuvarlanır.
pub fn scaled(px: f32) -> f32 {
    current().scaled(px)
}

/// Varsayılan yazı boyutunda verilmiş bir ölçünün o anki boyuttaki
/// karşılığı: web'in `px × var(--ui-scale)`'i (ör. bilgi kartının en çok
/// 280 piksellik genişliği, DESIGN.md §7.4.2); tam piksele yuvarlanır.
pub fn from_default(px: f32) -> f32 {
    (px * current().size / Typography::DEFAULT.size).round()
}

/// [`scaled`]'ın tersi: o anki yazı boyutundaki bir ölçünün 12 piksellik
/// gövde metnindeki karşılığı (ör. kullanıcının sürükleyerek verdiği panel
/// genişliğini yazı boyutundan bağımsız saklamak için).
pub fn unscaled(px: f32) -> f32 {
    px * BASE / body()
}

/// Sabit uzunluğu [`scaled`] ile ölçekler; esnek uzunluklar (`Fill`,
/// `Shrink`) olduğu gibi kalır.
pub fn length(length: Length) -> Length {
    match length {
        Length::Fixed(px) => Length::Fixed(scaled(px)),
        other => other,
    }
}

/// Arayüz yazı tipiyle yazılmış metnin yaklaşık genişliği (piksel): ailenin
/// ortalama harf genişliğine göre, küçük bir payla. Genişliği içeriğine göre
/// belirlenen açılır listeler ve menüler için.
pub fn text_width(text: &str, size: f32) -> f32 {
    current().text_width(text, size, false)
}

/// Metin `room` genişliğine (piksel) sığmazsa sonunu “…” ile kısaltır (web'in
/// `text-overflow: ellipsis`'i); sığan metin olduğu gibi döner. Genişlik
/// [`text_width`]'in geniş tutan tahminiyledir: kısaltılan metin sığar.
pub fn elide(text: &str, size: f32, room: f32) -> std::borrow::Cow<'_, str> {
    if text_width(text, size) <= room {
        return std::borrow::Cow::Borrowed(text);
    }
    let one = text_width("a", size).max(f32::EPSILON);
    // Room for the characters and the ellipsis itself.
    let keep = ((room / one).floor() as usize).saturating_sub(1);
    let kept: String = text.chars().take(keep).collect();
    std::borrow::Cow::Owned(format!("{}…", kept.trim_end()))
}

/// Arayüz metninin gerçek genişliği (piksel): metin geçerli yazı tipiyle
/// dizilerek ölçülür, web'in ölçtüğü gibi; `strong` yarı kalın metin için.
/// Her metin, yazı tipi ve boyut için bir kez dizilir. Şerit panellerini
/// sığdırmak için: [`text_width`]'in payı şeridi web'den erken küçültür.
pub fn measured_width(text: &str, size: f32, strong: bool) -> f32 {
    let font = if strong { ui_strong() } else { ui() };
    measured_font_width(text, size, font)
}

/// Exact cached shaping for an explicitly chosen font (including numeric readouts).
pub(crate) fn measured_font_width(text: &str, size: f32, font: Font) -> f32 {
    MEASURED.with(|cache| {
        let mut cache = cache.borrow_mut();
        let widths = cache.entry((font, size.to_bits())).or_default();
        if let Some(width) = widths.get(text) {
            return *width;
        }
        let width = shaped_width(text, size, font);
        // The ribbon's words are few; a runaway cache is only emptied.
        if widths.len() >= MEASURED_MAX {
            widths.clear();
        }
        widths.insert(text.to_owned(), width);
        width
    })
}

/// Ölçülen genişliklerin bir yazı tipi ve boyuttaki en çok sayısı.
const MEASURED_MAX: usize = 4096;

type Measured = std::collections::HashMap<(Font, u32), std::collections::HashMap<String, f32>>;

thread_local! {
    static MEASURED: std::cell::RefCell<Measured> = std::cell::RefCell::default();
}

fn shaped_width(text: &str, size: f32, font: Font) -> f32 {
    use iced::advanced::text::{self as core, Paragraph as _};
    type Paragraph = <iced::Renderer as core::Renderer>::Paragraph;
    Paragraph::with_text(core::Text {
        content: text,
        bounds: iced::Size::INFINITE,
        size: iced::Pixels(size),
        line_height: iced::widget::text::LineHeight::default(),
        font,
        align_x: core::Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: core::Shaping::Advanced,
        wrapping: iced::widget::text::Wrapping::None,
    })
    .min_width()
}

/// Yarı kalın arayüz metninin yaklaşık genişliği.
pub fn strong_width(text: &str, size: f32) -> f32 {
    current().text_width(text, size, true)
}

/// Eş aralıklı metnin genişliği.
pub fn mono_width(text: &str, size: f32) -> f32 {
    chars(text) * size * MONO_ADVANCE
}

fn chars(text: &str) -> f32 {
    text.chars().count() as f32
}

/// Gömülü yazı tipleri: her ailenin normal ve yarı kalın kesimi.
#[cfg(feature = "fonts")]
pub const FONTS: [&[u8]; 16] = [
    include_bytes!("../../../../paket/fonts/arayuz/IBMPlexSans-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/IBMPlexSans-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/Inter-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/Inter-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/PlusJakartaSans-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/PlusJakartaSans-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/SourceSans3-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/SourceSans3-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/NotoSans-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/NotoSans-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/Roboto-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/Roboto-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/IBMPlexMono-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/IBMPlexMono-SemiBold.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/JetBrainsMono-Regular.ttf"),
    include_bytes!("../../../../paket/fonts/arayuz/JetBrainsMono-SemiBold.ttf"),
];

/// Gömülü yazı tiplerini iced'in yazı tipi sistemine yükler. Uygulama açılmadan
/// önce bir kez çağrılır; tekrar çağırmak bir şey yapmaz. `fonts` özelliği
/// kapalıysa aileler makinede kurulu olmalıdır.
///
/// Yalnız ilk çağrı yükler: her yükleme yazı tipi sisteminin sürümünü artırır
/// ve o an çizilen bütün metinler yeniden kurulur; aynı süreçteki başka bir
/// arayüzün (sınamaların) yerleşimi işin ortasında değişirdi (docs/adr/9400
/// BK-97).
pub fn load() {
    #[cfg(feature = "fonts")]
    {
        static LOADED: std::sync::Once = std::sync::Once::new();
        LOADED.call_once(|| {
            let mut system = iced::advanced::graphics::text::font_system()
                .write()
                .expect("yazı tipi sistemi kilitlenemedi");

            for font in FONTS {
                system.load_font(std::borrow::Cow::Borrowed(font));
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Testler genel ayarı değiştirmez: paralel çalışan diğer testler
    // ölçüleri okur. Hesaplar ayar değeri üzerinde denenir.

    #[test]
    fn scale_follows_the_body_size() {
        let large = Typography {
            family: Family::Inter,
            mono: Mono::JetBrainsMono,
            size: 15.0,
        };

        assert_eq!(large.mono(), Font::with_name("JetBrains Mono"));
        assert_eq!(
            (
                large.caption(),
                large.body(),
                large.heading(),
                large.title()
            ),
            (14.0, 15.0, 16.0, 17.0)
        );
        assert_eq!(large.figure(), 25.0);
        assert_eq!(large.scaled(24.0), 30.0);
        assert_eq!(large.ui_strong().weight, Weight::Semibold);

        assert_eq!(Typography::DEFAULT.figure(), 22.0);
        assert_eq!(Typography::DEFAULT.scaled(1.0), 1.0);
        assert_eq!(
            Typography {
                size: 40.0,
                ..large
            }
            .clamped()
            .size,
            18.0
        );
    }

    #[test]
    fn a_long_text_is_cut_with_an_ellipsis_to_fit() {
        // Reads the setting, as the ribbon's fields do; changes nothing.
        let size = 12.0;
        assert_eq!(elide("Taslak", size, 1000.0), "Taslak");
        let room = text_width("Katmana", size);
        let cut = elide("Katmana göre", size, room);
        assert!(cut.ends_with('…') && cut.starts_with("Katman"), "{cut}");
        assert!(text_width(&cut, size) <= room, "{cut}");
        assert_eq!(elide("Katmana göre", size, 0.0), "…");
    }

    #[test]
    fn widths_are_estimated_per_character() {
        let typography = Typography::DEFAULT;

        assert!((mono_width("CIZGI", 10.0) - 30.0).abs() < 1e-3);
        assert!(typography.text_width("Aa", 13.0, true) > typography.text_width("Aa", 13.0, false));

        // Aynı metin Inter'de IBM Plex Sans'tan geniştir.
        let inter = Typography {
            family: Family::Inter,
            ..typography
        };
        assert!(
            inter.text_width("Katman", 13.0, false) > typography.text_width("Katman", 13.0, false)
        );
    }

    #[cfg(feature = "fonts")]
    #[test]
    fn embedded_fonts_carry_the_family_names() {
        let names = [
            Family::IbmPlexSans.name(),
            Family::Inter.name(),
            Family::PlusJakartaSans.name(),
            Family::SourceSans3.name(),
            Family::NotoSans.name(),
            Family::Roboto.name(),
            Mono::IbmPlexMono.name(),
            Mono::JetBrainsMono.name(),
        ];

        for (index, font) in FONTS.iter().enumerate() {
            let name = names[index / 2];
            let needle = name
                .encode_utf16()
                .flat_map(u16::to_be_bytes)
                .collect::<Vec<_>>();

            assert!(
                font.windows(needle.len()).any(|window| window == needle),
                "{name} adı {index}. dosyada yok"
            );
        }
    }
}
