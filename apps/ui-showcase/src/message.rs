//! Uygulama mesajları ve arayüzün sabit seçenek listeleri.

use std::fmt;

use kentos_ui::theme::typography::Typography;
use kentos_ui::theme::{Accent, Mode};
use kentos_ui::widget::toast;

use crate::gallery::{Demo, Page};

/// Kullanıcının yaptığı her şey.
#[derive(Debug, Clone)]
pub enum Message {
    AiStudio(crate::ai::Event),
    PythonStudio(crate::python::Event),
    GalleryPageSelected(Page),
    Gallery(Demo),

    // Şerit
    RibbonTabSelected(RibbonTab),
    /// Şeridi daraltır ya da gösterir (Ctrl+F1).
    RibbonCollapsed,

    // Komut kutusu
    CommandInput(String),
    CommandSubmitted,
    /// Öneri listesinden seçilen komut, adıyla.
    CommandRun(String),
    /// Komut kutusu odakta değilken yazılan metin; kutuya eklenir.
    CommandTyped(String),
    /// Komut geçmişini açar ya da kapatır.
    CommandHistoryToggled,
    CommandListRequested,

    // Görünüm
    /// Temayı değiştirir: koyu, aydınlık, gece, yüksek karşıtlık.
    ThemeSelected(Mode),
    ToggleTheme,
    /// Vurgu rengini değiştirir: hazır renk ya da #RRGGBB.
    AccentChanged(Accent),
    /// Yazı ayarını değiştirir: aile, eş aralıklı aile ya da boyut.
    TypographyChanged(Typography),
    /// Yazıyı bir adım büyütür, küçültür ya da varsayılana döndürür.
    TextSize(SizeStep),

    /// Bildirim kapandı: süresi doldu, kapatıldı ya da eylemi yapıldı.
    ToastClosed(toast::Id),

    /// F2: ağaç örneğinde seçili satır varsa yeniden adlandırır, yoksa komut
    /// geçmişini açar.
    F2Pressed,
    Escape,
    Quit,
}

/// Yazı boyutunun adımı (Ctrl +, Ctrl −, Ctrl 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeStep {
    Larger,
    Smaller,
    Default,
}

/// Seçenek bekleyen komut: istem seçenekleri gösterir, seçilince biter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    /// YAZITIPI: yazı ailesi ya da eş aralıklı aile.
    Typeface,
    /// PUNTO: gövde metninin boyutu.
    TextSize,
    /// VURGU: vurgu rengi; hazır renk ya da #RRGGBB.
    Accent,
}

/// Şerit sekmeleri: bileşen kataloğu ve arayüzün görünümü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibbonTab {
    Gallery,
    View,
}

impl RibbonTab {
    pub const ALL: [RibbonTab; 2] = [RibbonTab::Gallery, RibbonTab::View];
}

impl fmt::Display for RibbonTab {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            RibbonTab::Gallery => "Galeri",
            RibbonTab::View => "Görünüm",
        })
    }
}
