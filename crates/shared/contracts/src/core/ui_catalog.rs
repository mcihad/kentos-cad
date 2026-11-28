//! The interface catalog (`catalog/v1/desktop.json`; docs/adr/0228 §4, docs/adr/9400): every interface command with
//! its title, icon, description, aliases and keys and whether it runs yet; the tools' methods; the icons' markup. One
//! file holds what the frozen inventory of the removed web application, the additions made beside it and the
//! desktop's own corrections held apart. A client embeds it (the desktop does; a mobile shell will read the same
//! file); the rules here are the ones the desktop's test checks it by.
//!
//! The file has more than these types read: the menus, the split buttons, the project types, the tools and the
//! İşlemler tools are the desktop's layout and the CAD manifest's to read. The ribbon's placement is its own file
//! (`catalog/v1/ribbon.json`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

pub const UI_CATALOG_FORMAT: &str = "kentos.desktop-catalog";
pub const UI_CATALOG_VERSION: u32 = 1;

/// The catalog's commands, methods and icons.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiCatalog {
    pub format: String,
    pub version: u32,
    /// In the catalog's order: a command line's list and Komut ara show them so.
    pub commands: Vec<UiCommand>,
    /// The tools' methods (docs/adr/0287): a tool's split button offers them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<UiMethod>,
    /// Icon name → the elements of its 20 × 20 grid, without the `<svg>` element.
    pub icons: BTreeMap<String, String>,
}

/// One interface command.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiCommand {
    pub id: String,
    pub title: String,
    /// The name tight places use (a ribbon button); the title when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// The command line's spellings; the first is the shown name.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// Key chords (`Ctrl+S`, `Shift+H`, `F2`).
    #[serde(default)]
    pub shortcuts: Vec<String>,
    /// Those of them that work while a text field has the keyboard too.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shortcuts_in_input: Vec<String>,
    /// What Komut ara says of a command no ribbon holds (“Dosya”, “Çizim”).
    pub category: String,
    pub status: UiStatus,
    /// Why a pending command does not run yet (“Yakında”); a running one has none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pending_note: Option<String>,
}

/// Whether a command runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum UiStatus {
    Implemented,
    Pending,
}

/// A way a tool is started: its split button's entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UiMethod {
    /// The tool's command (`tool.arc`).
    pub command: String,
    pub label: String,
    /// The option the tool starts with; none for the tool's own way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
}

impl UiCatalog {
    /// What is wrong with the file; none when it holds.
    pub fn problem(&self) -> Option<String> {
        if self.format != UI_CATALOG_FORMAT || self.version != UI_CATALOG_VERSION {
            return Some(format!(
                "biçimi “{}” {}; {UI_CATALOG_FORMAT} {UI_CATALOG_VERSION} olmalı",
                self.format, self.version
            ));
        }
        let icon = |name: &str| self.icons.contains_key(name);
        let mut seen = std::collections::BTreeSet::new();
        for (i, c) in self.commands.iter().enumerate() {
            if c.id.trim().is_empty() || c.id.trim() != c.id {
                return Some(format!("{}. komutun kimliği boş ya da kırpılmamış", i + 1));
            }
            if !seen.insert(c.id.as_str()) {
                return Some(format!("“{}” komutu iki kez var", c.id));
            }
            if c.title.trim().is_empty() {
                return Some(format!("“{}” komutunun başlığı boş", c.id));
            }
            if c.category.trim().is_empty() {
                return Some(format!("“{}” komutunun kategorisi boş", c.id));
            }
            if let Some(i) = c.icon.as_deref().filter(|i| !icon(i)) {
                return Some(format!("“{}” komutunun ikonu “{i}” yok", c.id));
            }
            if c.status == UiStatus::Implemented && c.pending_note.is_some() {
                return Some(format!(
                    "“{}” komutu çalışıyor; bekleme notu yazılmaz",
                    c.id
                ));
            }
            if let Some(key) = c
                .shortcuts_in_input
                .iter()
                .find(|k| !c.shortcuts.contains(k))
            {
                return Some(format!(
                    "“{}” komutunun “{key}” tuşu metin alanında da geçerli deniyor, ama tuşları arasında yok",
                    c.id
                ));
            }
        }
        for (name, markup) in &self.icons {
            let m = markup.trim();
            if m.is_empty() || !m.starts_with('<') || m.contains("<svg") {
                return Some(format!(
                    "“{name}” ikonu kataloğun biçiminde değil: 20 × 20'lik ızgaranın öğeleri yazılır, <svg> öğesi yazılmaz"
                ));
            }
        }
        for (i, m) in self.methods.iter().enumerate() {
            let at = format!("{}. yöntem", i + 1);
            if !m.command.starts_with("tool.") || !seen.contains(m.command.as_str()) {
                return Some(format!("{at}: “{}” bir araç komutu değil", m.command));
            }
            if m.label.trim().is_empty() {
                return Some(format!("{at}: adı boş"));
            }
            if m.option
                .as_deref()
                .is_some_and(|o| o.trim().is_empty() || o.trim() != o)
            {
                return Some(format!("{at}: seçeneği boş ya da kırpılmamış"));
            }
            if self.methods[..i]
                .iter()
                .any(|o| o.command == m.command && (o.option == m.option || o.label == m.label))
            {
                return Some(format!(
                    "{at}: “{}” aracının aynı seçenekli ya da aynı adlı yöntemi iki kez var",
                    m.command
                ));
            }
            if let Some(name) = m.icon.as_deref().filter(|i| !icon(i)) {
                return Some(format!("{at}: ikonu “{name}” yok"));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> UiCatalog {
        UiCatalog {
            format: UI_CATALOG_FORMAT.into(),
            version: UI_CATALOG_VERSION,
            commands: vec![
                UiCommand {
                    id: "address.search".into(),
                    title: "Adres ara".into(),
                    short: None,
                    icon: Some("addressSearch".into()),
                    description: "Adres arar.".into(),
                    aliases: vec!["ADRES".into()],
                    shortcuts: vec!["Ctrl+Shift+A".into()],
                    shortcuts_in_input: Vec::new(),
                    category: "Harita".into(),
                    status: UiStatus::Implemented,
                    pending_note: None,
                },
                UiCommand {
                    id: "tool.arc".into(),
                    title: "Yay".into(),
                    short: None,
                    icon: None,
                    description: String::new(),
                    aliases: vec!["YAY".into()],
                    shortcuts: Vec::new(),
                    shortcuts_in_input: Vec::new(),
                    category: "Çizim".into(),
                    status: UiStatus::Pending,
                    pending_note: Some("Yakında".into()),
                },
            ],
            methods: vec![UiMethod {
                command: "tool.arc".into(),
                label: "Başlangıç, merkez, açı".into(),
                option: Some("BMA".into()),
                description: None,
                aliases: Vec::new(),
                icon: Some("addressSearch".into()),
            }],
            icons: [(
                "addressSearch".to_owned(),
                "<circle cx=\"8.5\" cy=\"8.5\" r=\"5\"/>".to_owned(),
            )]
            .into_iter()
            .collect(),
        }
    }

    #[test]
    fn a_file_that_holds_has_no_problem_and_reads_back() {
        let f = file();
        assert_eq!(f.problem(), None);
        let text = serde_json::to_string(&f).expect("JSON");
        assert_eq!(serde_json::from_str::<UiCatalog>(&text).expect("reads"), f);
        // What the types do not read (the layout, the tools) is left alone.
        let more = text.replacen('{', "{\"layout\":{\"menus\":[]},", 1);
        assert_eq!(serde_json::from_str::<UiCatalog>(&more).expect("reads"), f);
    }

    #[test]
    fn a_command_is_named_once_with_a_title_a_category_and_an_icon_of_the_file() {
        let mut f = file();
        f.format = "kentos.catalog-additions".into();
        assert!(f.problem().is_some_and(|p| p.contains("biçimi")));
        let mut f = file();
        f.commands[1].id = "address.search".into();
        assert!(f.problem().is_some_and(|p| p.contains("iki kez")));
        let mut f = file();
        f.commands[0].id = " address.search".into();
        assert!(f.problem().is_some_and(|p| p.contains("kırpılmamış")));
        let mut f = file();
        f.commands[0].title = " ".into();
        assert!(f.problem().is_some_and(|p| p.contains("başlığı")));
        let mut f = file();
        f.commands[0].category = String::new();
        assert!(f.problem().is_some_and(|p| p.contains("kategorisi")));
        let mut f = file();
        f.commands[0].icon = Some("yok".into());
        assert!(f.problem().is_some_and(|p| p.contains("ikonu “yok”")));
    }

    #[test]
    fn a_running_command_has_no_pending_note_and_its_input_keys_are_its_keys() {
        let mut f = file();
        f.commands[0].pending_note = Some("Yakında".into());
        assert!(f.problem().is_some_and(|p| p.contains("bekleme notu")));
        let mut f = file();
        f.commands[0].shortcuts_in_input = vec!["F2".into()];
        assert!(f.problem().is_some_and(|p| p.contains("metin alanında")));
        let mut f = file();
        f.commands[0].shortcuts_in_input = vec!["Ctrl+Shift+A".into()];
        assert_eq!(f.problem(), None);
    }

    #[test]
    fn an_icon_is_the_grid_s_elements() {
        for markup in ["", "çizgi", "<svg><path d=\"M0 0\"/></svg>"] {
            let mut f = file();
            f.icons.insert("addressSearch".into(), markup.into());
            assert!(
                f.problem().is_some_and(|p| p.contains("biçiminde değil")),
                "{markup}"
            );
        }
    }

    #[test]
    fn methods_name_a_tool_once_each() {
        assert_eq!(file().problem(), None);
        let mut f = file();
        f.methods[0].command = "address.search".into();
        assert!(f.problem().is_some_and(|p| p.contains("araç komutu değil")));
        let mut f = file();
        f.methods[0].command = "tool.yok".into();
        assert!(f.problem().is_some_and(|p| p.contains("araç komutu değil")));
        let mut f = file();
        f.methods.push(f.methods[0].clone());
        assert!(f.problem().is_some_and(|p| p.contains("iki kez")));
        let mut f = file();
        f.methods[0].option = Some(" BMA".into());
        assert!(f.problem().is_some_and(|p| p.contains("seçeneği")));
        let mut f = file();
        f.methods[0].icon = Some("yok".into());
        assert!(f.problem().is_some_and(|p| p.contains("ikonu")));
    }
}
