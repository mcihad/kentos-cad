//! Renk belirteçleri (design tokens).

use iced::Color;

use super::Mode;
use super::accent::{contrast, mix};

/// Arayüzün bütün renkleri.
///
/// Bileşenler hiçbir rengi doğrudan kullanmaz; stil fonksiyonları o anki
/// temadan [`Tokens::of`] ile belirteçleri alır. Böylece dört tema (koyu,
/// aydınlık, gece, yüksek karşıtlık) tek yerden yönetilir. Vurgu rengi
/// temanın `primary` rengidir ([`theme`](super::theme)); vurgunun üzerine
/// gelme tonu ve vurgu zeminindeki yazı ondan türetilir.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tokens {
    /// Belirteçlerin teması.
    pub mode: Mode,
    pub is_dark: bool,

    /// En dış çerçeve: sekme şeridi ve durum çubuğu.
    pub window: Color,
    /// Şerit, paneller ve menülerin gövdesi.
    pub surface: Color,
    /// Tablo hücreleri, özellik değerleri ve ikincil yüzeyler.
    pub surface_alt: Color,
    /// Üzerine gelinen satır ve düğmeler.
    pub surface_hover: Color,
    /// Panel başlıkları ve özellik ızgarasının kategori satırları.
    pub header: Color,
    /// Metin girişleri ve açılır listeler.
    pub field: Color,
    /// Bölücüler ve kenarlar (1 piksellik çizgiler).
    pub border: Color,

    pub text: Color,
    /// İkincil metin: açıklamalar, başlık meta bilgisi, pasif sekmeler.
    pub muted: Color,
    /// Üçüncül metin: küçük notlar, alanların yardımı, sayılar, kısayollar
    /// (web'in `--c-text-3`'ü).
    pub faint: Color,

    /// Etkin araç, seçim ve odak rengi.
    pub accent: Color,
    /// Vurgunun daha güçlü hâli: üzerine gelme ve vurgu zemininde metin.
    pub accent_hover: Color,
    /// Vurgu zemini üzerindeki metin ve ikonlar.
    pub on_accent: Color,

    /// Açılır menüler, ipuçları ve iletişim kutuları.
    pub popover: Color,

    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    /// Bilgi mavisi (web'in `--c-info`'su): sorulan şeyler, ör. model
    /// tasarımcısında girdi kutularının kenarı ve simgesi.
    pub info: Color,
}

impl Tokens {
    /// Koyu grafit: web'in mavi-grafit kabuğu (DESIGN.md §3.1, web'in
    /// `tokens.css`'i; `apps/desktop` bir testle aynı tutar).
    pub const DARK: Self = Self {
        mode: Mode::Dark,
        is_dark: true,

        window: hex(0x181e26),
        surface: hex(0x212932),
        surface_alt: hex(0x252e38),
        surface_hover: hex(0x2d353d),
        header: hex(0x252e38),
        field: hex(0x171c23),
        border: hex(0x2d3641),

        text: hex(0xd6dde5),
        muted: hex(0x9ba7b5),
        faint: hex(0x6d7988),

        accent: hex(0x4c7fe0),
        accent_hover: hex(0x6c96e6),
        on_accent: hex(0xffffff),

        popover: hex(0x27303b),

        success: hex(0x6fd08c),
        warning: hex(0xe9a23b),
        danger: hex(0xef6b61),
        info: hex(0x6db3f2),
    };

    /// Açık pafta: serin, kâğıt paftayı andıran griler (DESIGN.md §3.2).
    pub const LIGHT: Self = Self {
        mode: Mode::Light,
        is_dark: false,

        window: hex(0xe3e7eb),
        surface: hex(0xf4f6f8),
        surface_alt: hex(0xeaeef1),
        surface_hover: hex(0xe7e9ec),
        header: hex(0xeaeef1),
        field: hex(0xffffff),
        border: hex(0xd3d9df),

        text: hex(0x1b232c),
        muted: hex(0x4d5966),
        faint: hex(0x7a8591),

        accent: hex(0x1f4a96),
        accent_hover: hex(0x1a3e7e),
        on_accent: hex(0xffffff),

        popover: hex(0xfbfcfd),

        success: hex(0x1f9d4c),
        warning: hex(0xb76e00),
        danger: hex(0xc8372d),
        info: hex(0x1f6fc4),
    };

    /// Gece çalışması için: mavimsi, çok koyu yüzeyler ve daha az parlak
    /// yazı; gözü yormaz, karanlık odada ekran parlamaz.
    pub const NIGHT: Self = Self {
        mode: Mode::Night,
        is_dark: true,

        window: hex(0x0b0d11),
        surface: hex(0x12151b),
        surface_alt: hex(0x171b22),
        surface_hover: hex(0x20252e),
        header: hex(0x191d24),
        field: hex(0x0a0c10),
        border: hex(0x272d36),

        text: hex(0xb9c1ca),
        muted: hex(0x77808c),
        faint: hex(0x5b636e),

        accent: hex(0x4589cb),
        accent_hover: hex(0x60a0d8),
        on_accent: hex(0xffffff),

        popover: hex(0x151920),

        success: hex(0x4fae5a),
        warning: hex(0xd6ae3a),
        danger: hex(0xd4544b),
        info: hex(0x6db3f2),
    };

    /// Yüksek karşıtlık: siyah zemin, beyaz yazı, parlak kenarlar. Bölgeler
    /// zemin tonlarıyla değil kenarlarla ayrılır; yazılar en az 7:1
    /// karşıtlıktadır.
    pub const HIGH_CONTRAST: Self = Self {
        mode: Mode::HighContrast,
        is_dark: true,

        window: hex(0x000000),
        surface: hex(0x000000),
        surface_alt: hex(0x0d0d0d),
        surface_hover: hex(0x2a2a2a),
        header: hex(0x161616),
        field: hex(0x000000),
        border: hex(0xb3b3b3),

        text: hex(0xffffff),
        muted: hex(0xd6d6d6),
        faint: hex(0xd6d6d6),

        accent: hex(0x6cb4ff),
        accent_hover: hex(0x8fc6ff),
        on_accent: hex(0x000000),

        popover: hex(0x0a0a0a),

        success: hex(0x6ee07a),
        warning: hex(0xffd84a),
        danger: hex(0xff6b61),
        info: hex(0x8fd0ff),
    };

    /// Temanın vurgusuz, sabit belirteçleri.
    pub const fn base(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self::DARK,
            Mode::Light => Self::LIGHT,
            Mode::Night => Self::NIGHT,
            Mode::HighContrast => Self::HIGH_CONTRAST,
        }
    }

    /// Temanın belirteçleri: temanın seti ([`Mode::of`]), vurgu rengiyle.
    pub fn of(theme: &iced::Theme) -> Self {
        Self::base(Mode::of(theme)).with_accent(theme.palette().primary)
    }

    /// Vurgu rengi verilmiş belirteçler. Üzerine gelme tonu koyu temada
    /// açılarak, aydınlıkta koyulaşarak bulunur. Vurgu zeminindeki yazı
    /// beyazdır; vurgu beyazla okunamayacak kadar açıksa koyu olur. Yüksek
    /// karşıtlıkta hangisi daha okunaklıysa o seçilir.
    pub fn with_accent(self, accent: Color) -> Self {
        let accent_hover = if self.is_dark {
            mix(accent, Color::WHITE, 0.18)
        } else {
            mix(accent, Color::BLACK, 0.16)
        };

        let dark = hex(0x16181b);
        let white = contrast(Color::WHITE, accent);

        let on_accent = match self.mode {
            Mode::HighContrast if contrast(Color::BLACK, accent) > white => Color::BLACK,
            Mode::HighContrast => Color::WHITE,
            _ if white >= 2.8 => Color::WHITE,
            _ => dark,
        };

        Self {
            accent,
            accent_hover,
            on_accent,
            ..self
        }
    }

    /// Seçili satır, etkin araç ve açık alt menü zemini (web'in
    /// `--c-accent-soft`'u).
    pub fn selection(&self) -> Color {
        self.accent.scale_alpha(match self.mode {
            Mode::HighContrast => 0.4,
            Mode::Light => 0.12,
            Mode::Dark => 0.18,
            Mode::Night => 0.22,
        })
    }

    /// Zeminin ne olduğundan bağımsız, hafif bir durum katmanı: koyu temada
    /// açık, aydınlık temada koyu. Üzerine gelinen ya da basılı öğeler için.
    pub fn layer(&self, alpha: f32) -> Color {
        if self.is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, alpha)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, alpha)
        }
    }

    /// Yakalama işaretleri ve kılavuzları: model alanında nesne yakalaması,
    /// kayan pencerelerde kenar yakalaması aynı sarıyla çizilir.
    pub fn snap(&self) -> Color {
        self.warning
    }

    /// Belirgin kenar: menülerin ve açılır panellerin çerçevesi, üzerine
    /// gelinen alanın kenarı (web'in `--c-line-strong`'u; web'de olmayan
    /// temalarda kenardan yazıya doğru).
    pub fn border_strong(&self) -> Color {
        match self.mode {
            Mode::Dark => hex(0x3d4856),
            Mode::Light => hex(0xb5bfc9),
            Mode::Night | Mode::HighContrast => mix(
                self.border,
                self.text,
                if self.is_dark { 0.14 } else { 0.16 },
            ),
        }
    }

    /// Okunması gereken ikincil yazı: açıklama, birim, küçük not, sütun başlığı.
    /// İkincil ile üçüncül tonun arasında, panelde en az 4,5:1 (DESIGN.md §11);
    /// üçüncül ton ([`faint`](Self::faint)) çizgi ve işaretler içindir.
    pub fn soft(&self) -> Color {
        mix(self.muted, self.faint, 0.33)
    }

    /// Pencerenin çekilebilen köşesinin kavisi: çerçeveden biraz belirgin, vurgu değil.
    pub fn border_grip(&self) -> Color {
        mix(self.border_strong(), self.muted, 0.45)
    }

    /// Seçili satırın imleç üstündeki zemini.
    pub fn selection_hover(&self) -> Color {
        self.accent.scale_alpha(match self.mode {
            Mode::HighContrast => 0.5,
            Mode::Light => 0.18,
            Mode::Dark => 0.26,
            Mode::Night => 0.3,
        })
    }

    /// Tablo başlığının bandı (docs/adr/9519): özellik ızgarasının bölüm başlığıyla aynı zemin, tablo panelin parçası
    /// görünür.
    pub fn table_head(&self) -> Color {
        self.header
    }

    /// Özellik ızgarasında bölüm başlığından bir basamak belirgin başlık.
    pub fn part_head(&self) -> Color {
        match self.mode {
            Mode::HighContrast => self.header,
            Mode::Light => mix(self.header, self.text, 0.035),
            Mode::Dark | Mode::Night => mix(self.header, self.text, 0.05),
        }
    }

    /// Izgaranın, tablonun ve listenin ince çizgisi: panelin üstünde, sessiz.
    pub fn rule(&self) -> Color {
        self.border.scale_alpha(match self.mode {
            Mode::HighContrast => 1.0,
            _ => 0.75,
        })
    }

    /// Yazılabilir hücrenin zemini (docs/adr/0804): panelden gömük, koyu temada
    /// panelle alan arasında, açık temada kâğıt beyazı.
    pub fn cell(&self) -> Color {
        match self.mode {
            Mode::Light | Mode::HighContrast => self.field,
            Mode::Dark | Mode::Night => mix(self.surface, self.field, 0.55),
        }
    }

    /// İmleç üstündeki yazılabilir hücrenin zemini.
    pub fn cell_hover(&self) -> Color {
        let over = if self.is_dark {
            Color::WHITE
        } else {
            Color::BLACK
        };
        mix(self.cell(), over, if self.is_dark { 0.05 } else { 0.03 })
    }

    /// Odaklanan alanın ve "değişecek" durumun kenarı: vurgu, biraz
    /// saydam (web'in `--c-accent-line`'ı); yüksek karşıtlıkta tam.
    pub fn accent_line(&self) -> Color {
        self.accent.scale_alpha(match self.mode {
            Mode::HighContrast => 1.0,
            _ => 0.8,
        })
    }

    /// Bir yuvanın içinde kalkık duran yüzey: parçalı seçimin seçili
    /// parçası. Koyu temada yuvadan bir ton açık; aydınlıkta kâğıt beyazı,
    /// gri yuvanın üstünde.
    pub fn raised(&self) -> Color {
        match self.mode {
            Mode::Light => self.field,
            Mode::HighContrast => self.header,
            Mode::Dark | Mode::Night => mix(self.header, self.text, 0.06),
        }
    }

    /// Parçalı seçimin ve benzeri yuvaların zemini: kalkık yüzeyin altında
    /// gömük durur (koyu temada alan zemini, aydınlıkta başlık grisi).
    pub fn well(&self) -> Color {
        match self.mode {
            Mode::Light => self.header,
            _ => self.field,
        }
    }

    /// Devre dışı öğelerin metni ve ikonları.
    pub fn disabled(&self) -> Color {
        self.muted.scale_alpha(0.55)
    }

    /// Açılır menü ve iletişim kutularının gölgesi.
    pub fn shadow(&self) -> Color {
        Color::from_rgba(0.0, 0.0, 0.0, if self.is_dark { 0.4 } else { 0.14 })
    }

    /// Kalıcı (modal) iletişim kutularının arkasındaki karartma.
    pub fn scrim(&self) -> Color {
        Color::from_rgba(0.0, 0.0, 0.0, 0.25)
    }

    /// A chart's `k`th series (DESIGN.md §7.17, `--chart-1` … `--chart-8`): in order, never cycling; past the eighth
    /// the muted ink. Every chart's series take these.
    pub fn series(&self, k: usize) -> Color {
        let series = if self.is_dark {
            &DARK_SERIES
        } else {
            &LIGHT_SERIES
        };
        series.get(k).map_or(self.muted, |c| hex(*c))
    }

    /// A chart's “Diğer” (`--chart-other`).
    pub fn series_other(&self) -> Color {
        hex(if self.is_dark {
            DARK_OTHER
        } else {
            LIGHT_OTHER
        })
    }
}

/// The chart series' order on the dark surface (DESIGN.md §7.17).
pub const DARK_SERIES: [u32; 8] = [
    0x3987e5, 0xd95926, 0x199e70, 0xc98500, 0xd55181, 0x008300, 0x9085e9, 0xe66767,
];
/// “Diğer” on the dark surface.
pub const DARK_OTHER: u32 = 0x5d6875;
/// The same hues on the light surface.
pub const LIGHT_SERIES: [u32; 8] = [
    0x2a78d6, 0xeb6834, 0x1baf7a, 0xeda100, 0xe87ba4, 0x008300, 0x4a3aa7, 0xe34948,
];
/// “Diğer” on the light surface.
pub const LIGHT_OTHER: u32 = 0x9aa3ad;

/// `0xRRGGBB` biçimindeki rengi çözer.
pub const fn hex(rgb: u32) -> Color {
    Color::from_rgb(
        ((rgb >> 16) & 0xff) as f32 / 255.0,
        ((rgb >> 8) & 0xff) as f32 / 255.0,
        (rgb & 0xff) as f32 / 255.0,
    )
}

/// `0xRRGGBB` biçimindeki rengi verilen saydamlıkla çözer.
pub const fn hexa(rgb: u32, alpha: f32) -> Color {
    let color = hex(rgb);

    Color::from_rgba(color.r, color.g, color.b, alpha)
}
