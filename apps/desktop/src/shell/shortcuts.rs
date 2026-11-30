//! Fare ve klavye kısayolları (the web's `openShortcutsDialog`,
//! ui/dialogs.ts; docs/inventory/parity-audit.md H1, H2): what each mouse
//! action does, then every command with a key by the web's categories, with
//! its icon and command line names; a search over all of it. The keys are
//! the catalog's as the web binds them, and the user's where they gave their
//! own (keymap.rs, docs/adr/9308: marked “kullanıcının”); Kısayolları
//! değiştir… opens Uygulama ayarları › Kısayollar.

use iced::widget::{Column, Row, column, container, row};
use iced::{Center, Element, Fill, Task, Theme};
use kentos_ui::icon::icon;
use kentos_ui::theme::{Tokens, typography};
use kentos_ui::widget::Dialog;
use kentos_ui::{label, style};

use crate::app::{App, Message};
use crate::catalog::catalog;
use crate::command_rows::{CommandRow, command_row};
use crate::exchange::apply::fold_turkish;

/// The window as the shell knows it (dialogs.rs).
pub static SHORTCUTS: crate::dialogs::Plain =
    crate::dialogs::Plain::shown("shortcuts", "Shortcuts", App::shortcuts_view)
        // Esc in its search box closes it too.
        .escapes();

/// The commands this file runs (command_rows.rs).
pub(crate) static ROWS: &[CommandRow] =
    &[command_row!("help.shortcuts", |app, _id| app.open_shortcuts())];

/// The search field, focused when the window opens.
pub const SEARCH: &str = "shortcuts-search";

/// The platform's command key with a click: Ctrl, ⌘ on macOS.
const COMMAND_CLICK: &str = if cfg!(target_os = "macos") {
    "⌘ + tık"
} else {
    "Ctrl + tık"
};

/// What each mouse action does: its meaning, then the action.
pub const MOUSE_ACTIONS: [(&str, &str); 25] = [
    ("Seç, nokta koy, adımı onayla", "Sol tık"),
    ("Komutu onayla ya da bitir (Enter gibi)", "Sağ tık"),
    (
        "Komut menüsü: seçenekler, tek seferlik kenet, orto",
        "Sağ tuşu basılı tut",
    ),
    (
        "Tek seferlik kenet (uç, orta, kesişim, dik…)",
        "Shift + sağ tık",
    ),
    ("Boştayken bağlam menüsü", "Sağ tık"),
    (
        "Tutamaç menüsü: köşe sil, köşe ekle, yaya dönüştür; esnet, taşı, döndür, ölçekle, aynala",
        "Tutamaca sağ tık",
    ),
    ("Nesnenin türü, katmanı, alanı", "Üzerinde bekle"),
    (
        "İzleme noktası al ya da bırak (nesne izleme)",
        "Kenet noktasında bekle",
    ),
    (
        "Mesafe ya da koordinat (imleç yanında açılır)",
        "Komut sırasında sayı yaz",
    ),
    (
        "Pencere seçimi: tamamen içeride kalanlar",
        "Soldan sağa sürükle",
    ),
    ("Kesişim seçimi: dokunan her şey", "Sağdan sola sürükle"),
    ("Seçime ekle ya da çıkar", "Shift + tık"),
    (
        "Birden çok tutamacı sıcak yap; birine tıklayınca hepsi birlikte düzenlenir",
        "Shift + tutamaca tık",
    ),
    (
        "Alt nesneyi seç: köşe, kenar ya da blok parçası; kimliği ve yeri günlükte",
        COMMAND_CLICK,
    ),
    ("Görünümü kaydır", "Orta tuşla sürükle"),
    ("Yakınlaştır, uzaklaştır", "Tekerlek"),
    ("Tümünü göster", "Orta tuşa çift tık"),
    (
        "Bölünmüş alanda öbür görünümü etkin yap; tekerlek ve orta tuş onu etkin yapmadan taşır",
        "Öbür görünüme tık",
    ),
    ("Yazıyı ya da ölçüyü yerinde düzenle", "Çift tık"),
    ("Buda ve Uzat'ta öbür işlem (budarken uzat)", "Shift + tık"),
    (
        "Buda ve Uzat'ta kesişen pencerenin ilk köşesi",
        "Boş yere tık",
    ),
    (
        "Köşeyi taşı; kenar ortasındaki baklava köşe ekler",
        "Tutamacı sürükle",
    ),
    (
        "Kırpma çerçevesinde görünümün alanı: köşe iki kenarı, kenar ortası bir kenarı, orta bütün çerçeveyi taşır",
        "Çerçeve tutamacını sürükle",
    ),
    (
        "Bağlı duvar ya da açıklık sürüklenirken yoldaki bağlar yerinde işaretlenir; bırakınca kart bağı kaldırmayı önerir",
        "Tutamacı sürükle",
    ),
    (
        "Duvarı kaydır: kenar imleçle kendine dik kayar, ikinci tık yazar",
        "Kenara tık, imleci taşı",
    ),
];

/// Keys a running tool reads that no command is bound to (docs/adr/0268, 0271): their meaning, then the keys.
pub const DRAWING_KEYS: [(&str, &str); 11] = [
    (
        "Seçimi sil (Mac klavyesi; seçim varken ve komut sürmezken)",
        "⌫",
    ),
    (
        "Kenet adayları arasında ileri ve geri (imleç dururken)",
        "Tab / Shift+Tab",
    ),
    (
        "Orto'yu o an çevir (nokta isteyen araçta)",
        "Shift'i basılı tut",
    ),
    (
        "Sıcak tutamağın kipi: Esnet, Taşı, Döndür, Ölçekle, Aynala",
        "E / T / D / L / A",
    ),
    (
        "Sıcak tutamakta taban noktası, referans, kopya",
        "B / R / K",
    ),
    (
        "Buda ve Uzat: Kesişen pencere, sınırların uzantıları, Sil (Buda), Çit",
        "K / U / R / C",
    ),
    (
        "Paralel kaydır: hedef alan, referans kenar, Bu uzaklığı koru (Enter şimdiki uzaklığı korur)",
        "A / R / K",
    ),
    (
        "Seçeneği adıyla seç: tam adı ya da başı (kopya, kop)",
        "Adını yazıp Enter",
    ),
    (
        "Komutu bitirmeden kaydır, yakınlaştır, ölç; Esc ya da Enter komuta döner",
        "Kaydır / Pencere / Ölç",
    ),
    (
        "Duvarı kaydır'da kaydırma uzaklığı (kenarın soluna artı, sağına eksi)",
        "Sayı yazıp Enter",
    ),
    (
        "Tabloyu düzenle'de hücrenin içinde yeni satır (Enter hücreyi yazar)",
        "Shift+Enter / Alt+Enter",
    ),
];

/// A chord as menus and tooltips write it.
pub fn chord(text: &str) -> String {
    // UR-002: as this platform shows it (⌘ on macOS).
    crate::keys::shown(&plain_chord(text))
}

/// A chord's words as the web's `formatChord` writes them.
fn plain_chord(text: &str) -> String {
    text.split('+')
        .map(|part| match part {
            "Delete" => "Del",
            "Space" => "Boşluk",
            other => other,
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// One command's row: its icon, title, the user's names and its first two command line names, and keys.
struct Line {
    icon: kentos_ui::icon::Icon,
    title: &'static str,
    aliases: Vec<String>,
    chords: Vec<String>,
    /// The keys as the web writes them (`Ctrl+S`): the search finds them too, ⌘ shown on macOS or not.
    plain: Vec<String>,
    /// Its keys or names are the user's (keymap.rs).
    user: bool,
}

/// The commands with keys the program offers (`offers`: a module's program its own, docs/adr/0802; its keys run
/// nothing else), by category in the catalog's order, those the search finds (its title, keys or names).
fn groups(query: &str, offers: impl Fn(&str) -> bool) -> Vec<(&'static str, Vec<Line>)> {
    let keymap = crate::keymap::active();
    let mut out: Vec<(&'static str, Vec<Line>)> = Vec::new();
    for c in catalog().commands() {
        // The keys as they work now: the user's where they gave their own (keymap.rs).
        let keys = keymap.keys_of(c);
        if keys.is_empty() || !offers(c.id) {
            continue;
        }
        let names = keymap.names_of(c.id);
        let user = !names.is_empty() || keymap.keys_source(c.id) == crate::keymap::Source::User;
        let line = Line {
            icon: c.icon,
            title: c.title,
            aliases: names
                .into_iter()
                .chain(c.aliases.iter().take(2).copied())
                .map(str::to_owned)
                .collect(),
            chords: keys.iter().map(|s| chord(s)).collect(),
            plain: keys.iter().map(|s| plain_chord(s)).collect(),
            user,
        };
        let found = query.is_empty()
            || fold_turkish(line.title).contains(query)
            || line
                .chords
                .iter()
                .chain(&line.plain)
                .any(|k| fold_turkish(k).contains(query))
            || line.aliases.iter().any(|a| fold_turkish(a).contains(query));
        if !found {
            continue;
        }
        let category = if c.category.is_empty() {
            "Diğer"
        } else {
            c.category
        };
        match out.iter_mut().find(|(name, _)| *name == category) {
            Some((_, lines)) => lines.push(line),
            None => out.push((category, vec![line])),
        }
    }
    out
}

/// The commands' titles the window lists for a search in this program, in its order (the module tests').
#[cfg(test)]
pub(crate) fn listed(app: &App, query: &str) -> Vec<&'static str> {
    groups(&fold_turkish(query), |id| app.offers(id))
        .into_iter()
        .flat_map(|(_, lines)| lines.into_iter().map(|l| l.title))
        .collect()
}

/// A key as a cap (Kısayollar' keys too, settings_keys.rs).
pub(crate) fn kbd<'a>(key: String) -> Element<'a, Message> {
    container(label::caption(key))
        .padding([1, 6])
        .style(|theme: &Theme| {
            let t = Tokens::of(theme);
            container::Style {
                background: Some(t.surface_alt.into()),
                border: iced::border::rounded(kentos_ui::theme::shape::radius(3.0))
                    .width(1.0)
                    .color(t.border),
                text_color: Some(t.text),
                ..container::Style::default()
            }
        })
        .into()
}

/// A group: its name over its rows.
fn group<'a>(title: &'a str, rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    column![
        label::body(title).font(typography::ui_strong()),
        Column::with_children(rows).spacing(4),
    ]
    .spacing(8)
    .into()
}

impl App {
    /// Opens the window with an empty search, its field focused.
    pub fn open_shortcuts(&mut self) -> Task<Message> {
        self.shortcuts_query.clear();
        self.show(&SHORTCUTS);
        iced::widget::operation::focus(SEARCH)
    }

    /// The window.
    pub(crate) fn shortcuts_view(&self) -> Element<'_, Message> {
        let query = fold_turkish(&self.shortcuts_query);
        let mut blocks: Vec<(usize, Element<'_, Message>)> = Vec::new();
        let mouse: Vec<Element<'_, Message>> = MOUSE_ACTIONS
            .iter()
            .filter(|(what, how)| {
                query.is_empty()
                    || fold_turkish(what).contains(&query)
                    || fold_turkish(how).contains(&query)
            })
            .map(|(what, how)| {
                row![label::body(*what).width(Fill), kbd((*how).to_owned())]
                    .spacing(12)
                    .align_y(Center)
                    .into()
            })
            .collect();
        if !mouse.is_empty() {
            blocks.push((mouse.len(), group("Fare", mouse)));
        }
        let drawing: Vec<Element<'_, Message>> = DRAWING_KEYS
            .iter()
            .filter(|(what, how)| {
                query.is_empty()
                    || fold_turkish(what).contains(&query)
                    || fold_turkish(how).contains(&query)
            })
            .map(|(what, how)| {
                row![label::body(*what).width(Fill), kbd((*how).to_owned())]
                    .spacing(12)
                    .align_y(Center)
                    .into()
            })
            .collect();
        if !drawing.is_empty() {
            blocks.push((drawing.len(), group("Çizerken", drawing)));
        }
        for (category, lines) in groups(&query, |id| self.offers(id)) {
            let count = lines.len();
            let rows = lines
                .into_iter()
                .map(|l| {
                    let mut name = Row::new()
                        .spacing(8)
                        .align_y(Center)
                        .push(icon(l.icon).size(15.0))
                        .push(label::body(l.title));
                    if !l.aliases.is_empty() {
                        name = name.push(
                            label::mono_caption(l.aliases.join(", ")).style(style::text::muted),
                        );
                    }
                    if l.user {
                        name = name.push(label::caption("kullanıcının").style(style::text::muted));
                    }
                    let keys = l
                        .chords
                        .into_iter()
                        .fold(Row::new().spacing(4), |keys, k| keys.push(kbd(k)));
                    row![container(name).width(Fill), keys]
                        .spacing(12)
                        .align_y(Center)
                        .into()
                })
                .collect();
            blocks.push((count, group(category, rows)));
        }
        // This program's own names (module_names.rs, docs/adr/8002): KentOS Mimari's DU, KP, PN, MH …
        if let Some(names) = self.module_names() {
            // The group's name finds the whole group (“mimari”).
            let whole = fold_turkish(names.title).contains(&query);
            let rows: Vec<Element<'_, Message>> = crate::module_names::shortcut_rows(names)
                .into_iter()
                .filter(|(what, how)| {
                    query.is_empty()
                        || whole
                        || fold_turkish(what).contains(&query)
                        || fold_turkish(how).contains(&query)
                })
                .map(|(what, how)| {
                    row![label::body(what).width(Fill), kbd(how)]
                        .spacing(12)
                        .align_y(Center)
                        .into()
                })
                .collect();
            if !rows.is_empty() {
                blocks.push((rows.len(), group(names.title, rows)));
            }
        }
        // The classic CAD command names in the command line, or where to turn them on (docs/adr/0282).
        let classic: Vec<Element<'_, Message>> =
            crate::alias_profile::shortcut_rows(self.classic_names())
                .into_iter()
                .filter(|(what, how)| {
                    query.is_empty()
                        || fold_turkish(what).contains(&query)
                        || fold_turkish(how).contains(&query)
                })
                .map(|(what, how)| {
                    row![label::body(what).width(Fill), kbd(how)]
                        .spacing(12)
                        .align_y(Center)
                        .into()
                })
                .collect();
        if !classic.is_empty() {
            blocks.push((
                classic.len(),
                group("Klasik CAD komut adları (komut satırı)", classic),
            ));
        }
        // Two columns, the groups dealt to the shorter one.
        let (mut left, mut right) = (Column::new().spacing(18), Column::new().spacing(18));
        let (mut left_rows, mut right_rows) = (0, 0);
        let empty = blocks.is_empty();
        for (count, block) in blocks {
            if left_rows <= right_rows {
                left = left.push(block);
                left_rows += count + 2;
            } else {
                right = right.push(block);
                right_rows += count + 2;
            }
        }
        let body: Element<'_, Message> = if empty {
            label::muted("Aramayla eşleşen kısayol yok.").into()
        } else {
            row![left.width(Fill), right.width(Fill)].spacing(28).into()
        };
        let search = kentos_ui::widget::text_field("Komut ya da tuş ara", &self.shortcuts_query)
            .id(SEARCH)
            .on_input(Message::ShortcutsSearch);
        let search = search;
        Dialog::new("Fare ve klavye kısayolları")
                .hint("F1")
                .push(label::muted(
                    "Harf kısayolları klavyenizdeki harfe göre çalışır; Türkçe Q ve F düzeninde de aynı harfe basın. Komutları takma adıyla komut satırına yazıp Enter’a da basabilirsiniz.",
                ))
                .push(search)
                // Room for the scroll bar beside the right column.
                .scroll(container(body).padding(iced::Padding {
                    right: 12.0,
                    ..iced::Padding::ZERO
                }))
                // The user's own keys and names (settings_keys.rs, docs/adr/9308).
                .aside(
                    iced::widget::button(label::body("Kısayolları değiştir…"))
                        .padding(kentos_ui::theme::metrics::action())
                        .on_press(Message::Settings(crate::settings_view::Edit::Keys(
                            crate::settings_keys::KeysEdit::Open,
                        )))
                        .style(style::button::ghost),
                )
                .action(
                    iced::widget::button(iced::widget::text("Kapat"))
.padding(kentos_ui::theme::metrics::action())
                        .on_press(Message::DialogClosed)
                        .style(style::button::secondary),
                )
                .width(880.0)
                .max_height(760.0)
.modal(Message::DialogClosed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chords_are_written_as_the_web_writes_them() {
        assert_eq!(chord("Delete"), "Del");
        // UR-002: ⌘ on macOS.
        assert_eq!(chord("Ctrl+Space"), crate::keys::shown("Ctrl+Boşluk"));
        assert_eq!(chord("Shift+F3"), "Shift+F3");
    }

    /// Every command kentos-cad offers.
    fn every(_: &str) -> bool {
        true
    }

    #[test]
    fn the_search_finds_titles_keys_and_names() {
        let all = groups("", every);
        assert!(!all.is_empty(), "the catalog has keys");
        let save = groups(&fold_turkish("ctrl+s"), every);
        assert!(
            save.iter()
                .flat_map(|(_, lines)| lines)
                .any(|l| l.chords.iter().any(|k| *k == crate::keys::shown("Ctrl+S"))),
            "found by its key"
        );
        let snap = groups(&fold_turkish("kenet"), every);
        assert!(
            snap.iter()
                .flat_map(|(_, lines)| lines)
                .all(|l| fold_turkish(l.title).contains("KENET")
                    || l.aliases.iter().any(|a| fold_turkish(a).contains("KENET"))
                    || l.chords.iter().any(|k| fold_turkish(k).contains("KENET"))),
            "only what it matches"
        );
        assert!(groups("ZZZ-YOK", every).is_empty());
    }

    /// The window for the owner, whole and searched, dark and light, at both
    /// sizes; `.run/shots/kisayollar-*`.
    /// `cargo test -p kentos-desktop shortcuts::tests::screens -- --ignored --nocapture`
    #[test]
    #[ignore = "pictures for the owner, run by hand"]
    fn screens() {
        use iced::Size;
        use kentos_ui::snapshot::Snapshot;

        let out = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.run/shots");
        std::fs::create_dir_all(&out).expect("a folder for the pictures");
        for (mode, suffix) in [("dark", ""), ("light", "-acik")] {
            for (width, height) in [(1440.0, 900.0), (1100.0, 650.0)] {
                for (name, query) in [("tumu", ""), ("arama", "kenet")] {
                    let mut app = crate::files_testing::app_with_drawing();
                    let _ = app
                        .settings
                        .choose(&[("appearance.theme", serde_json::Value::from(mode))]);
                    app.apply_settings();
                    let mut snapshot = Snapshot::new(Size::new(width, height)).expect("a renderer");
                    let mut update = |app: &mut App, message| {
                        let _ = app.update(message);
                    };
                    snapshot.settle(&mut app, App::view, &mut update);
                    let _ = app.run("help.shortcuts");
                    let _ = app.update(Message::ShortcutsSearch(query.to_owned()));
                    snapshot.settle(&mut app, App::view, &mut update);
                    let file = out.join(format!("kisayollar-{name}-{width}x{height}{suffix}.png"));
                    snapshot
                        .render(app.view(), &app.theme())
                        .save(&file)
                        .expect("writes the picture");
                    println!("{}", file.display());
                }
            }
        }
    }

    #[test]
    fn the_window_opens_with_an_empty_search() {
        let (mut app, _) = App::boot(None);
        app.shortcuts_query = "eski".into();
        let _ = app.run("help.shortcuts");
        assert_eq!(
            app.dialog,
            Some(crate::app::Dialog::Own(crate::dialogs::Shown(&SHORTCUTS)))
        );
        assert!(app.shortcuts_query.is_empty());
        let _ = app.update(Message::ShortcutsSearch("kayd".into()));
        assert_eq!(app.shortcuts_query, "kayd");
    }
}
