//! Komut kutusu: komut kataloğu ve yazılanın çözümlenmesi.
//!
//! Komutlar büyük/küçük harf ve Türkçe karakter duyarsızdır: "yazıtipi",
//! "Yazıtipi" ve "YAZITIPI" aynı komuttur.

use kentos_ui::icon::Icon;
use kentos_ui::theme::Mode;
use kentos_ui::widget::command_line;

/// Çözümlenmiş komut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// `None` temayı değiştirir.
    Theme(Option<Mode>),
    /// Vurgu rengini seçtirir.
    Accent,
    /// Yazı ailesini seçtirir.
    Typeface,
    /// Yazı boyutunu seçtirir.
    TextSize,
    Quit,
}

type Info = command_line::Command<'static>;

/// Komutlar ve komut kutusundaki karşılıkları: ad, okunur ad, kısaltmalar,
/// ikon ve açıklama. Tablonun sırası öneri listesinin sırasıdır.
const COMMANDS: &[(Command, Info)] = &[
    (
        Command::Theme(None),
        Info::new("TEMA", "Temayı değiştir")
            .aliases(&["THEME"])
            .icon(Icon::Contrast)
            .description("Koyu ve aydınlık tema arasında geçer."),
    ),
    (
        Command::Theme(Some(Mode::Light)),
        Info::new("AYDINLIK", "Aydınlık tema")
            .aliases(&["LIGHT"])
            .icon(Icon::Contrast)
            .description("Kâğıt zeminli aydınlık temaya geçer."),
    ),
    (
        Command::Theme(Some(Mode::Night)),
        Info::new("GECE", "Gece teması")
            .aliases(&["NIGHT"])
            .icon(Icon::Contrast)
            .description("Çok koyu, az parlak temaya geçer; karanlık odada göz yormaz."),
    ),
    (
        Command::Theme(Some(Mode::HighContrast)),
        Info::new("KARSITLIK", "Yüksek karşıtlık")
            .aliases(&["YUKSEKKARSITLIK", "CONTRAST"])
            .icon(Icon::Contrast)
            .description(
                "Siyah zemin, beyaz yazı ve parlak kenarlarla yüksek karşıtlıklı temaya geçer.",
            ),
    ),
    (
        Command::Theme(Some(Mode::Dark)),
        Info::new("KOYU", "Koyu tema")
            .aliases(&["DARK"])
            .icon(Icon::Contrast)
            .description("Grafit renkli koyu temaya geçer."),
    ),
    (
        Command::Accent,
        Info::new("VURGU", "Vurgu rengi")
            .aliases(&["ACCENT", "RENK"])
            .icon(Icon::Drop)
            .description(
                "Seçim, etkin araç ve düğmelerin rengini seçtirir: sekiz hazır renk ya da #RRGGBB.",
            ),
    ),
    (
        Command::Typeface,
        Info::new("YAZITIPI", "Yazı tipi")
            .aliases(&["FONT"])
            .icon(Icon::Type)
            .description("Arayüzün ve sayıların yazı ailesini seçtirir."),
    ),
    (
        Command::TextSize,
        Info::new("PUNTO", "Yazı boyutu")
            .aliases(&["YAZIBOYUTU", "FONTSIZE"])
            .icon(Icon::Type)
            .description(
                "Arayüz metninin boyutunu seçtirir. Kısayolları Ctrl +, Ctrl − ve Ctrl 0.",
            ),
    ),
    (
        Command::Quit,
        Info::new("CIKIS", "Çıkış")
            .aliases(&["QUIT"])
            .icon(Icon::Power)
            .description("Vitrini kapatır."),
    ),
];

/// Yazılan komutu çözümler; tanınmayan komutta `None`.
pub fn parse(input: &str) -> Option<Command> {
    COMMANDS
        .iter()
        .find(|(_, info)| info.is_spelled(input))
        .map(|(command, _)| *command)
}

/// Komutun adı, komut kutusunda yazıldığı gibi.
pub fn name(command: Command) -> &'static str {
    COMMANDS
        .iter()
        .find(|(candidate, _)| *candidate == command)
        .map_or("", |(_, info)| info.name)
}

/// Öneri listesinin komutları.
pub fn catalog() -> impl Iterator<Item = Info> {
    COMMANDS.iter().map(|(_, info)| *info)
}

/// Boşlukları kırpar, Türkçe harfleri ASCII karşılıklarına çevirir ve büyük
/// harfe dönüştürür; tanınmayan komutu gösterirken kullanılır.
pub fn normalize(input: &str) -> String {
    input
        .trim()
        .chars()
        .map(|character| match character {
            'ç' | 'Ç' => 'C',
            'ğ' | 'Ğ' => 'G',
            'ı' | 'İ' | 'i' => 'I',
            'ö' | 'Ö' => 'O',
            'ş' | 'Ş' => 'S',
            'ü' | 'Ü' => 'U',
            other => other.to_ascii_uppercase(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_spelling_and_case_are_ignored() {
        for input in ["yazıtipi", "YazıTipi", "YAZITIPI", "  yazitipi "] {
            assert_eq!(parse(input), Some(Command::Typeface), "{input}");
        }

        assert_eq!(parse("çıkış"), Some(Command::Quit));
        assert_eq!(parse("font"), Some(Command::Typeface));
    }

    #[test]
    fn unknown_commands_are_rejected() {
        assert_eq!(parse("merhaba"), None);
        assert_eq!(parse(""), None);
    }

    #[test]
    fn every_spelling_belongs_to_one_command() {
        let mut spellings: Vec<String> = catalog()
            .flat_map(|info| std::iter::once(info.name).chain(info.aliases.iter().copied()))
            .map(normalize)
            .collect();
        let count = spellings.len();

        spellings.sort_unstable();
        spellings.dedup();

        assert_eq!(spellings.len(), count);
        assert_eq!(name(Command::Accent), "VURGU");
        assert!(catalog().all(|info| !info.title.is_empty() && !info.description.is_empty()));
    }
}
