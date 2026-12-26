//! Uygulama menüsü (the web's `ui/appmenu/AppMenu.ts`, DESIGN.md §7.1.1):
//! the KentOS mark at the ribbon's corner opens it, as a desktop
//! application menu. The file commands run down the left; the right side
//! shows what the pointed row holds (the import and export formats) or, at first, the drawing on screen with the recent files. Rows
//! run the same command ids as the ribbon and the command line, so a row
//! does exactly what they do; one the desktop does not run yet is dimmed
//! and says why, as in the ribbon. The keyboard walks the rows (↑ ↓, →
//! into the right side, ← back), Enter runs the row, Esc closes the menu.

use std::path::PathBuf;

use iced::Task;
use kentos_ui::icon::Icon;

use crate::app::{App, Message};
use crate::catalog::{Standing, catalog};

/// What the right side shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Pane {
    /// Bu çizim: the drawing on screen, four quick starts and the recent files.
    #[default]
    Overview,
    Import,
    Export,
    /// Yayınla: the sheets in one job, the drawing with the files it needs.
    Publish,
    /// Çizim araçları: what checks, cleans and sets the drawing up.
    Tools,
}

/// A row of the left column: a command, or a pane to show.
struct Nav {
    label: &'static str,
    /// None: its command's own.
    icon: Option<Icon>,
    target: Target,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Command(&'static str),
    Pane(Pane),
}

/// The left column.
const NAV: [Nav; 13] = [
    Nav {
        label: "Yeni",
        icon: Some(Icon::DocumentNew),
        target: Target::Command("file.new"),
    },
    Nav {
        label: "Aç",
        icon: Some(Icon::Open),
        target: Target::Command("file.open"),
    },
    Nav {
        label: "Kaydet",
        icon: Some(Icon::Save),
        target: Target::Command("file.save"),
    },
    Nav {
        label: "Farklı kaydet",
        icon: Some(Icon::SaveAs),
        target: Target::Command("file.saveAs"),
    },
    Nav {
        label: "Seçimi dosyaya kaydet",
        icon: None,
        target: Target::Command("file.saveSelection"),
    },
    Nav {
        label: "İçe aktar",
        icon: Some(Icon::Import),
        target: Target::Pane(Pane::Import),
    },
    Nav {
        label: "Dışa aktar",
        icon: Some(Icon::Export),
        target: Target::Pane(Pane::Export),
    },
    Nav {
        label: "Yazdır ve pafta",
        icon: Some(Icon::Print),
        target: Target::Command("file.print"),
    },
    Nav {
        label: "Yayınla",
        icon: None,
        target: Target::Pane(Pane::Publish),
    },
    Nav {
        label: "Çizim araçları",
        icon: None,
        target: Target::Pane(Pane::Tools),
    },
    Nav {
        label: "Proje ayarları",
        icon: Some(Icon::Folder),
        target: Target::Command("file.settings"),
    },
    Nav {
        label: "Başlangıç ekranı",
        icon: Some(Icon::Home),
        target: Target::Command("file.start"),
    },
    Nav {
        label: "Çizimi kapat",
        icon: Some(Icon::Close),
        target: Target::Command("file.closeTab"),
    },
];

/// The commands the menu's left column runs (the catalog's test of places reads them).
#[cfg(test)]
pub(crate) fn commands() -> impl Iterator<Item = &'static str> {
    NAV.iter()
        .filter_map(|n| match n.target {
            Target::Command(id) => Some(id),
            Target::Pane(_) => None,
        })
        .chain(PUBLISHES.iter().map(|f| f.id))
}

/// A format of İçe aktar or Dışa aktar: its command and what it takes or gives.
struct Format {
    id: &'static str,
    label: &'static str,
    detail: &'static str,
    badge: &'static str,
}

const IMPORTS: [Format; 4] = [
    Format {
        id: "file.import.dwg",
        label: "DWG",
        detail: "R14–2018 binary biçimleri; temel 2D kapsamı ve kayıp raporu",
        badge: "DWG",
    },
    Format {
        id: "file.import.dxf",
        label: "DXF",
        detail: "DXF/DWG R12–2018: katmanlar, bloklar, ölçüler ve taramalar",
        badge: "DXF",
    },
    Format {
        id: "file.import.ncz",
        label: "NCZ çizimi",
        detail: "NCZ dosyası",
        badge: "NCZ",
    },
    // Every program's: a drawing's sheet into the drawing (docs/adr/0352).
    Format {
        id: "file.import.pdf",
        label: "PDF",
        detail: "Sayfanın çizgileri, dolguları ve yazıları; ölçekle ve katmanlarıyla",
        badge: "PDF",
    },
];

const EXPORTS: [Format; 3] = [
    Format {
        id: "file.export.dwg",
        label: "DWG",
        detail: "Seçilen DWG biçim sürümünde; doğrulanan dosya tek adımda yazılır",
        badge: "DWG",
    },
    Format {
        id: "file.export.dxf",
        label: "DXF",
        detail: "DXF R2007: ölçüler DXF ölçüsü, Türkçe yazılar UTF-8",
        badge: "DXF",
    },
    Format {
        id: "file.export.pdf",
        label: "PDF pafta",
        detail: "Ölçekli pafta çıktısı",
        badge: "PDF",
    },
];

/// Yayınla's rows.
const PUBLISHES: [Format; 2] = [
    Format {
        id: "file.publish.sheets",
        label: "Paftaları yayınla",
        detail: "Seçilen paftalar tek işte PDF'e ya da yazıcıya",
        badge: "PDF",
    },
    Format {
        id: "file.package",
        label: "Paketle",
        detail: "Çizim ve bağlı dosyaları tek pakette, göndermek için",
        badge: "ZIP",
    },
];

/// Çizim araçları' rows: set up, check, clean.
const TOOLS: [Format; 6] = [
    Format {
        id: "file.settings",
        label: "Birimler ve proje ayarları",
        detail: "Çizim birimi, gösterim basamakları, ölçek, koordinat sistemi",
        badge: "BRM",
    },
    Format {
        id: "tool.audit",
        label: "Denetle",
        detail: "Kopan bağları ve bozuk nesneleri bulur, düzeltilebilenleri düzeltir",
        badge: "DNT",
    },
    Format {
        id: "layer.purge",
        label: "Kullanılmayanları temizle",
        detail: "Boş katmanlar, kullanılmayan bloklar ve stiller",
        badge: "TMZ",
    },
    Format {
        id: "tool.cleanup",
        label: "Yinelenenleri sil",
        detail: "Üst üste binen nesneler, sıfır uzunluklar, yinelenen köşeler",
        badge: "YNL",
    },
    Format {
        id: "file.exchangeCheck",
        label: "Dışa aktarma kaybı denetimi",
        detail: "Dosyaya yazılınca neyin değişeceğini önceden söyler",
        badge: "KYP",
    },
    Format {
        id: "file.openReport",
        label: "Açılış raporu",
        detail: "Dosyadan alınmayan ve değiştirilen nesneler",
        badge: "RPR",
    },
];

/// The quick starts under the drawing.
const TILES: [(&str, Icon, &str); 3] = [
    ("file.new", Icon::DocumentNew, "Yeni proje"),
    ("file.open", Icon::Open, "Dosya aç"),
    ("file.import.dxf", Icon::Import, "DXF içe aktar"),
];

/// The recent files the menu lists (the start screen lists them all).
const RECENT: usize = 5;
/// Commands that need a drawing on screen.
const NEEDS_DRAWING: [&str; 14] = [
    "file.publish.sheets",
    "tool.audit",
    "layer.purge",
    "tool.cleanup",
    "file.exchangeCheck",
    "file.saveSelection",
    "file.package",
    "file.closeTab",
    "file.save",
    "file.saveAs",
    "file.settings",
    "file.print",
    "file.export.dxf",
    "file.export.dwg",
];

/// Where the keyboard is: a row of the left column or of the right side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Focus {
    Nav(usize),
    Pane(usize),
}

/// The open menu.
#[derive(Default)]
pub struct State {
    pane: Pane,
    focus: Option<Focus>,
}

#[derive(Debug, Clone)]
pub enum Event {
    /// The KentOS mark: opens the menu, or closes it.
    Toggle,
    /// A click beside the menu.
    Dismiss,
    /// The pointer on a row with ▸.
    Show(Pane),
    /// A command (a row, a tile, a format, a footer button): the menu closes, the command runs.
    Run(&'static str),
    /// A recent file: the drawing on screen is left, then it opens.
    OpenRecent(PathBuf),
    /// × beside a recent file.
    Forget(PathBuf),
}

fn event(e: Event) -> Message {
    Message::AppMenu(e)
}

impl App {
    pub(crate) fn app_menu_event(&mut self, e: Event) -> Task<Message> {
        match e {
            Event::Toggle => {
                if self.app_menu.take().is_none() {
                    self.app_menu = Some(State::default());
                }
            }
            Event::Dismiss => self.app_menu = None,
            Event::Show(pane) => self.show_pane(pane, None),
            Event::Run(id) => {
                self.app_menu = None;
                return self.run(id);
            }
            Event::OpenRecent(path) => {
                self.app_menu = None;
                return self.open_recent(path);
            }
            Event::Forget(path) => self.recent.remove(&path),
        }
        Task::none()
    }

    /// Shows `pane` on the right.
    fn show_pane(&mut self, pane: Pane, focus: Option<Focus>) {
        if let Some(s) = &mut self.app_menu {
            s.pane = pane;
            if focus.is_some() {
                s.focus = focus;
            }
        }
    }

    /// The commands of İçe aktar (`export`: Dışa aktar) in their order (the tests read them).
    #[cfg(any(test, feature = "testing"))]
    pub fn listed_formats(&self, export: bool) -> Vec<&'static str> {
        let formats: &[Format] = if export { &EXPORTS } else { &IMPORTS };
        formats.iter().map(|f| f.id).collect()
    }

    /// Whether a row of the left column runs.
    fn nav_enabled(&self, i: usize) -> bool {
        match NAV[i].target {
            Target::Command(id) => self.menu_runs(id),
            Target::Pane(_) => true,
        }
    }

    /// Whether a command runs from the menu: on the desktop, possible now,
    /// and with a drawing when it needs one.
    fn menu_runs(&self, id: &str) -> bool {
        catalog()
            .get(id)
            .is_some_and(|c| c.standing == Standing::Runs)
            && self.available(id)
            && (self.document.is_some() || !NEEDS_DRAWING.contains(&id))
    }

    /// Why a command does not run from the menu, in a few words.
    fn menu_why(&self, id: &str) -> Option<&'static str> {
        let command = catalog().get(id)?;
        match command.standing {
            Standing::Pending => Some("Geliştirme aşamasında"),
            Standing::Runs if self.document.is_none() && NEEDS_DRAWING.contains(&id) => {
                Some("Açık çizim yok")
            }
            Standing::Runs => None,
        }
    }
}

mod keys;
#[cfg(test)]
mod layout_tests;
mod panes;
#[cfg(test)]
mod tests;
