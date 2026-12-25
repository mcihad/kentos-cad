//! The desktop's interface catalog: command names, aliases, icons and shortcuts, the menus and the split buttons, from
//! `catalog/v1/desktop.json`. Placement is `catalog/v1/ribbon.json`'s: the tabs and the ones a selection opens by its
//! objects' kinds. A command says in the file whether it runs; a pending one keeps its reason.

use std::collections::HashMap;
use std::sync::OnceLock;

use kentos_ui::icon::Icon;
use serde::Deserialize;

use crate::icons;

/// The catalog, embedded when the desktop is built: the commands, the tools' methods, the menus,
/// the split buttons by key and the icons.
const CATALOG_FILE: &str = include_str!("../../../../catalog/v1/desktop.json");

/// The desktop's ribbon (docs/adr/0622 §3–§4): its tabs and the tabs a selection's kinds open. Its split buttons by key take the
/// catalog's (a tool's methods, a family's tools).
const RIBBON: &str = include_str!("../../../../catalog/v1/ribbon.json");

/// The product commands each desktop command and tool goes through (`via`, docs/adr/0244; hand-kept beside their
/// levels): what an agent on the program's link may run (docs/adr/8056 §1).
const OPERATIONS: &str = include_str!("../../../../catalog/v1/operations.json");

/// The Python console's command (python/, docs/adr/0132).
pub const PYTHON_CONSOLE: &str = "python.console";

/// Where a command stands, from the desktop's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// It runs.
    Runs,
    /// Not built yet.
    Pending,
}

/// One interface command.
#[derive(Debug, Clone)]
pub struct Command {
    pub id: &'static str,
    pub title: &'static str,
    /// Short name for tight places (ribbon buttons); the title otherwise.
    pub short: &'static str,
    pub description: &'static str,
    /// What the command line's list says of it: where it stands first, when
    /// it does not run here, then what it does (the list has two lines).
    pub line_note: &'static str,
    /// Command line spellings: the first is the shown name.
    pub aliases: &'static [&'static str],
    /// Key chords as the catalog writes them (`Ctrl+S`, `Shift+H`, `F2`).
    pub shortcuts: &'static [&'static str],
    /// Those of them that work while a text field has the keyboard too (the catalog's `shortcutsInInput`).
    pub shortcuts_in_input: &'static [&'static str],
    pub icon: Icon,
    pub standing: Standing,
    /// Why a pending command does not run yet (e.g. “Yakında”).
    pub pending_note: Option<&'static str>,
    /// The catalog's category (“Dosya”, “Çizim”): Komut ara says it of a command
    /// the ribbon does not have.
    pub category: &'static str,
}

impl Command {
    /// The name the command line shows and accepts first.
    pub fn name(&self) -> &'static str {
        self.aliases.first().copied().unwrap_or(self.id)
    }

    /// Tooltip body: what it does, and where it stands on the desktop.
    pub fn note(&self) -> String {
        let standing = match self.standing {
            Standing::Runs => String::new(),
            Standing::Pending => self
                .pending_note
                .map_or("Geliştirme aşamasında.".to_owned(), |note| {
                    format!("{note}.")
                }),
        };
        match (self.description.is_empty(), standing.is_empty()) {
            (true, _) => standing,
            (false, true) => self.description.to_owned(),
            (false, false) => format!("{}\n\n{standing}", self.description),
        }
    }
}

/// A ribbon tab and its panels, in the web's order.
#[derive(Debug, Clone)]
pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    /// Shown only in a context (the web's Seçim tab, while something is
    /// selected; `contextual_in`), left out of `tabs` and `tabs_in`.
    pub contextual: bool,
    /// A contextual tab's object kinds (`point`, `polygon` …): it opens when
    /// every selected object is of one of them; `*` for any selection no
    /// other tab takes (docs/adr/0622 §4).
    pub kinds: &'static [&'static str],
    pub panels: Vec<Panel>,
}

impl Tab {
    /// Every command the tab offers: its panels' (`Panel::commands`).
    pub fn commands(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.panels.iter().flat_map(Panel::commands)
    }
}

#[derive(Debug, Clone)]
pub struct Panel {
    pub label: &'static str,
    /// The icon of the button the panel folds into when the window is narrow.
    pub icon: Icon,
    pub items: Vec<Item>,
    /// Seldom used commands: under the corner of the panel (usage review G30-44).
    pub overflow: Vec<&'static str>,
    /// The section title before each of `overflow`'s commands that starts one (G30-45, the catalog's
    /// `{"header": …}`); none where the list goes on.
    pub overflow_heads: Vec<Option<&'static str>>,
    /// Keeps its large buttons until the tab's other panels show icons only.
    pub keep: bool,
    /// Keeps its place with every button off (Pano); another such panel folds (usage review G30-47).
    pub steady: bool,
    /// The corner button of the title (↘): another tab, or a command.
    pub launcher: Option<Launcher>,
}

impl Panel {
    /// Every command the panel offers: its buttons, a family's tools, a menu's items, its seldom used ones and its
    /// launcher's command.
    pub fn commands(&self) -> Vec<&'static str> {
        let mut ids = Vec::new();
        for item in &self.items {
            match item {
                Item::Command { id, .. } => ids.push(*id),
                Item::Split { entries, .. } => ids.extend(entries.iter().map(|e| e.id)),
                Item::Menu { ids: menu, .. } => ids.extend(menu.iter().copied()),
                Item::Builtin(_) => {}
            }
        }
        ids.extend(self.overflow.iter().copied());
        if let Some(Launcher {
            target: LauncherTarget::Command(id),
            ..
        }) = &self.launcher
        {
            ids.push(id);
        }
        ids
    }
}

/// A panel's launcher.
#[derive(Debug, Clone)]
pub struct Launcher {
    pub title: &'static str,
    pub target: LauncherTarget,
}

#[derive(Debug, Clone)]
pub enum LauncherTarget {
    Tab(&'static str),
    /// A command (the web may pass it a settings section; the desktop's
    /// settings window opens whole).
    Command(&'static str),
}

/// How large a ribbon button is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Large,
    /// A panel's lead (Ölçülendirme): large while the panel shows labels,
    /// small only when it is down to icons (DESIGN.md §7.3.1).
    Lead,
    Small,
}

#[derive(Debug, Clone)]
pub enum Item {
    /// A command button.
    Command { id: &'static str, size: Size },
    /// A family of tools behind one button (Dikdörtgen ▾), or one tool's
    /// methods (Daire ▾: 2 nokta, 3 nokta …): the last chosen is shown
    /// (the layout's `ribbonSplits`, by `key`: the family or the tool).
    Split {
        key: &'static str,
        entries: Vec<Entry>,
        size: Size,
    },
    /// A drop-down button with a submenu of commands.
    Menu {
        label: &'static str,
        /// Every command of its blocks and submenus, in order.
        ids: Vec<&'static str>,
        /// Its blocks, by title ('' for none), each block's commands in order.
        blocks: Vec<(&'static str, Vec<&'static str>)>,
        /// A list ticked one row after another (the web's
        /// `SubmenuSpec.checklist`, docs/adr/0187 §5): short names with
        /// icons, titled blocks under headers, open as rows are ticked.
        checklist: bool,
        size: Size,
    },
    /// A panel the web draws itself, by its name: `layers` (the active
    /// layer), `properties` (the current properties, the plot scale),
    /// `selection` (the selection's summary); ribbon_panels.rs draws them.
    Builtin(&'static str),
}

/// One entry of a split button's menu (docs/adr/0032).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub id: &'static str,
    /// The button's text: the tool's name (a method does not rename it).
    pub title: &'static str,
    /// Its name in the menu: a family's tool by its title (`Düzgün çokgen`),
    /// a method by its own (`2 nokta`).
    pub label: &'static str,
    /// What a method gives the tool once it runs, as if typed (`2N`); none
    /// for a tool's default method and for a family's tools.
    pub option: Option<&'static str>,
    /// What it does (the method's hint).
    pub description: Option<&'static str>,
    /// Typed names that start the tool with this method (`DOR`: Ölçülendirme
    /// as Koordinat; the web's `ToolMethod.aliases`, docs/adr/0147 §7).
    pub aliases: &'static [&'static str],
    /// The method's own icon (Ölçülendirme's kinds);
    /// none: its command's.
    pub icon: Option<&'static str>,
    /// The section of a family's list it reads under (a tool's methods under the tool's name, Ölçülendirme's kinds
    /// under Ölçü türü; usage review G30-45); none: no title over it.
    pub group: Option<&'static str>,
}

/// The catalog: commands by id and the ribbon.
#[derive(Debug, Default)]
pub struct Catalog {
    commands: Vec<Command>,
    by_id: HashMap<&'static str, usize>,
    /// The ribbon's tabs, the contextual ones after them.
    tabs: Vec<Tab>,
    quick: Vec<&'static str>,
    /// The menu bar's menus by id: their blocks of command ids, in order.
    menus: Vec<(&'static str, Vec<Vec<&'static str>>)>,
    /// The tools' methods the additions give (docs/adr/0287): in the ribbon's
    /// splits, and typed by their names wherever the tool's button is.
    methods: Vec<Entry>,
}

impl Catalog {
    /// A menu bar menu's blocks of command ids (`help` is the ribbon's ?).
    pub fn menu(&self, id: &str) -> &[Vec<&'static str>] {
        self.menus
            .iter()
            .find(|(menu, _)| *menu == id)
            .map_or(&[], |(_, blocks)| blocks.as_slice())
    }

    pub fn get(&self, id: &str) -> Option<&Command> {
        self.by_id.get(id).map(|&i| &self.commands[i])
    }

    /// The tool's method a typed name starts (an entry of a ribbon split
    /// with that alias and an option), folded as command names are.
    pub fn method_by_alias(&self, text: &str) -> Option<&Entry> {
        let folded = crate::app::fold(text);
        self.tabs()
            .flat_map(|tab| tab.panels.iter())
            .flat_map(|panel| panel.items.iter())
            .filter_map(|item| match item {
                Item::Split { entries, .. } => Some(entries.iter()),
                _ => None,
            })
            .flatten()
            .chain(self.methods.iter())
            .find(|e| e.option.is_some() && e.aliases.iter().any(|a| crate::app::fold(a) == folded))
    }

    /// The tools' methods the additions give (docs/adr/0287).
    #[cfg(test)]
    pub fn added_methods(&self) -> &[Entry] {
        &self.methods
    }

    pub fn commands(&self) -> &[Command] {
        &self.commands
    }

    /// Ribbon tabs, the contextual ones left out.
    pub fn tabs(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter().filter(|tab| !tab.contextual)
    }

    /// The contextual tabs: a selection opens one by its objects' kinds (docs/adr/0622 §4).
    pub fn contextual(&self) -> impl Iterator<Item = &Tab> {
        self.tabs.iter().filter(|tab| tab.contextual)
    }

    /// The contextual tab a selection of these kinds opens (docs/adr/0622 §4):
    /// the first whose kinds hold every one of them, else the one for any
    /// selection (`*`); none without kinds.
    pub fn contextual_for(&self, kinds: &[&str]) -> Option<&Tab> {
        if kinds.is_empty() {
            return None;
        }
        self.contextual()
            .find(|tab| kinds.iter().all(|k| tab.kinds.contains(k)))
            .or_else(|| self.contextual().find(|tab| tab.kinds.contains(&"*")))
    }

    /// Quick access bar (Kaydet, Geri al, Yinele).
    pub fn quick(&self) -> &[&'static str] {
        &self.quick
    }
}

/// A product command → the desktop commands that go through it, a tool as its button (`tool.<id>`).
fn product_routes() -> &'static HashMap<String, Vec<String>> {
    #[derive(Default, Deserialize)]
    struct Operations {
        #[serde(default)]
        commands: HashMap<String, Operation>,
        #[serde(default)]
        tools: HashMap<String, Operation>,
    }
    #[derive(Deserialize)]
    struct Operation {
        #[serde(default)]
        via: Vec<String>,
    }
    static ROUTES: OnceLock<HashMap<String, Vec<String>>> = OnceLock::new();
    ROUTES.get_or_init(|| {
        let operations: Operations = serde_json::from_str(OPERATIONS).unwrap_or_else(|error| {
            // The embedded file is checked by a test; a broken build still opens, every product command offered.
            eprintln!("{error}");
            Operations::default()
        });
        let mut routes: HashMap<String, Vec<String>> = HashMap::new();
        for (id, operation) in operations.commands {
            for product in operation.via {
                routes.entry(product).or_default().push(id.clone());
            }
        }
        for (id, operation) in operations.tools {
            for product in operation.via {
                routes
                    .entry(product)
                    .or_default()
                    .push(format!("tool.{id}"));
            }
        }
        routes
    })
}

impl Catalog {
    /// Whether the interface goes through a product command (docs/adr/8056 §1): a desktop command or tool names it in
    /// `via`.
    pub fn routes_offer(&self, product: &str) -> bool {
        product_routes()
            .get(product)
            .is_some_and(|routes| routes.iter().any(|id| self.get(id).is_some()))
    }
}

/// The catalog, built on first use.
pub fn catalog() -> &'static Catalog {
    static CATALOG: OnceLock<Catalog> = OnceLock::new();
    CATALOG.get_or_init(|| {
        Catalog::load(CATALOG_FILE, RIBBON).unwrap_or_else(|error| {
            // The embedded file is checked by a test; a broken build still opens.
            eprintln!("{error}");
            Catalog::default()
        })
    })
}

// ── The catalog file's shape beyond its commands, methods and icons (those are `kentos_commands::UiCatalog`) ──

#[derive(Deserialize)]
struct RawCatalog {
    layout: RawLayout,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawLayout {
    quick_access: Vec<String>,
    /// The menu bar's menus: the ribbon's ? opens Yardım.
    #[serde(default)]
    menus: Vec<RawMenu>,
    /// The split buttons by key: the ribbon names them (`{"split": "circle"}`, docs/adr/0622 §3).
    #[serde(default)]
    splits: HashMap<String, RawItem>,
}

#[derive(Deserialize)]
struct RawMenu {
    id: String,
    blocks: Vec<RawBlock>,
}

/// The desktop's ribbon file (`catalog/v1/ribbon.json`, docs/adr/0622 §3).
#[derive(Deserialize)]
struct RawRibbon {
    format: String,
    version: u32,
    tabs: Vec<RawRibbonTab>,
    /// The tabs a selection opens, by the kinds of its objects (docs/adr/0622 §4).
    #[serde(default)]
    contextual: Vec<RawContextual>,
}

#[derive(Deserialize)]
struct RawRibbonTab {
    id: String,
    label: String,
    panels: Vec<RawPanel>,
}

#[derive(Deserialize)]
struct RawContextual {
    id: String,
    label: String,
    kinds: Vec<String>,
    panels: Vec<RawPanel>,
}

#[derive(Deserialize, Clone)]
struct RawPanel {
    label: String,
    #[serde(default)]
    icon: Option<String>,
    items: Vec<RawItem>,
    #[serde(default)]
    overflow: Vec<RawOverflow>,
    #[serde(default)]
    keep: bool,
    #[serde(default)]
    steady: bool,
    #[serde(default)]
    launcher: Option<RawLauncher>,
}

/// A seldom used command under a panel's corner: its id; or a section's title over the commands after it (usage review
/// G30-45).
#[derive(Deserialize, Clone)]
#[serde(untagged)]
enum RawOverflow {
    Id(String),
    Header { header: String },
}

#[derive(Deserialize, Clone)]
struct RawLauncher {
    title: String,
    tab: Option<String>,
    command: Option<String>,
}

#[derive(Deserialize, Clone)]
#[serde(untagged)]
enum RawItem {
    Command {
        command: String,
        size: String,
    },
    /// The inventory's split button with this key (docs/adr/0622 §3).
    SplitRef {
        split: String,
        size: String,
    },
    Split {
        split: Vec<RawSplit>,
        /// The button's key: the tools' family, or the tool with methods.
        #[serde(default)]
        key: String,
        size: String,
    },
    Menu {
        menu: String,
        size: String,
        blocks: Vec<RawBlock>,
        #[serde(default)]
        checklist: bool,
    },
    Builtin {
        builtin: String,
    },
}

#[derive(Deserialize, Clone)]
struct RawSplit {
    command: String,
    label: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    option: Option<String>,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    icon: Option<String>,
    /// The section it reads under in the family's list (usage review G30-45).
    #[serde(default)]
    group: Option<String>,
}

#[derive(Deserialize, Clone)]
struct RawBlock {
    /// Its title; '' for an untitled block.
    #[serde(default)]
    label: String,
    items: Vec<RawEntry>,
}

#[derive(Deserialize, Clone)]
#[serde(untagged)]
enum RawEntry {
    Command(String),
    Submenu { items: Vec<RawBlock> },
}

#[cfg(test)]
#[path = "catalog/tests.rs"]
mod tests;

#[path = "catalog/reading.rs"]
mod reading;
