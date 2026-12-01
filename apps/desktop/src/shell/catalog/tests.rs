/// Each typed name (a command's alias or title, a method's alias) names one command or one method
/// (docs/adr/0281): the command line runs what it names, never the first of several.
#[test]
fn no_typed_name_names_two_things() {
    use std::collections::BTreeMap;
    let mut names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    // A name means one thing in its context: the sheet designer's commands apart from the drawing's.
    let key = |id: &str, name: String| {
        if id.starts_with("sheet.") {
            format!("pafta: {name}")
        } else {
            name
        }
    };
    for c in super::catalog().commands() {
        let mut own: Vec<String> = c.aliases.iter().map(|a| crate::app::fold(a)).collect();
        own.sort();
        own.dedup();
        for name in own {
            names
                .entry(key(c.id, name))
                .or_default()
                .push(c.id.to_owned());
        }
    }
    for tab in super::catalog().every_tab() {
        for panel in &tab.panels {
            for item in &panel.items {
                if let super::Item::Split { entries, .. } = item {
                    for e in entries.iter().filter(|e| e.option.is_some()) {
                        for a in e.aliases {
                            let at = format!("{} {}", e.id, e.option.unwrap_or(""));
                            let list = names.entry(crate::app::fold(a)).or_default();
                            if !list.contains(&at) {
                                list.push(at);
                            }
                        }
                    }
                }
            }
        }
    }
    // A tool and its own method by the method's name are one thing: the method is meant.
    let base = |id: &String| id.split(' ').next().unwrap_or("").to_owned();
    let clashes: Vec<String> = names
        .into_iter()
        .filter(|(_, ids)| ids.iter().any(|id| base(id) != base(&ids[0])))
        .map(|(name, ids)| format!("{name}: {}", ids.join(", ")))
        .collect();
    assert!(
        clashes.is_empty(),
        "{} names name several:\n{}",
        clashes.len(),
        clashes.join("\n")
    );
}

use super::*;

#[test]
fn the_embedded_catalog_reads_and_every_ribbon_command_is_known() {
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    assert!(
        catalog.commands().len() > 100,
        "the catalog has more commands than this"
    );
    assert!(catalog.tabs().count() >= 5);
    for tab in catalog.tabs() {
        for panel in &tab.panels {
            for item in &panel.items {
                let ids = match item {
                    Item::Command { id, .. } => vec![*id],
                    Item::Split { entries, .. } => entries.iter().map(|e| e.id).collect(),
                    Item::Menu { ids, .. } => ids.clone(),
                    Item::Builtin(_) => vec![],
                };
                for id in ids {
                    assert!(
                        catalog.get(id).is_some(),
                        "{} › {}: {id} is not a command",
                        tab.label,
                        panel.label
                    );
                }
            }
        }
    }
}

/// A tool's methods keep their names and options (Daire ▾: 2 nokta is
/// the circle tool, then 2N), a family's tools their titles (docs/adr/0032).
#[test]
fn split_entries_keep_their_methods() {
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    // Whichever project type's ribbon shows them (CBS has no Dikdörtgen).
    let splits: Vec<&Vec<Entry>> = catalog
        .every_tab()
        .flat_map(|tab| tab.panels.iter())
        .flat_map(|panel| panel.items.iter())
        .filter_map(|item| match item {
            Item::Split { entries, .. } => Some(entries),
            _ => None,
        })
        .collect();
    let of = |id: &str| {
        let entries = splits
            .iter()
            .find(|entries| entries[0].id == id)
            .unwrap_or_else(|| panic!("a split button starts with {id}"));
        entries
            .iter()
            .map(|e| (e.id, e.label, e.option))
            .collect::<Vec<_>>()
    };
    // Daire's family (usage review G30-44): the circle's methods first, its other circles after them.
    let circle = "tool.circle";
    assert_eq!(
        of(circle)[..6],
        [
            (circle, "Merkez, yarıçap", None),
            (circle, "2 nokta", Some("2N")),
            (circle, "3 nokta", Some("3N")),
            (circle, "Teğet, teğet, yarıçap", Some("TTY")),
            (circle, "Teğet, teğet, teğet", Some("TTT")),
            // The additions' (docs/adr/0287).
            (circle, "Merkez, çap", Some("MÇ")),
        ]
    );
    assert!(
        of(circle)[6..]
            .iter()
            .all(|(id, _, option)| *id != circle && option.is_none())
    );
    let arc = "tool.arc";
    assert_eq!(
        of(arc),
        [
            (arc, "3 nokta", None),
            (arc, "Merkez, başlangıç, bitiş", Some("M")),
            (arc, "Devam", Some("D")),
            (arc, "Başlangıç, merkez, bitiş", Some("BMS")),
            (arc, "Başlangıç, merkez, açı", Some("BMA")),
            (arc, "Başlangıç, merkez, uzunluk", Some("BMU")),
            (arc, "Başlangıç, bitiş, açı", Some("BSA")),
            (arc, "Başlangıç, bitiş, yön", Some("BSY")),
            (arc, "Başlangıç, bitiş, yarıçap", Some("BSR")),
            (arc, "Merkez, başlangıç, açı", Some("MBA")),
            (arc, "Merkez, başlangıç, uzunluk", Some("MBU")),
        ]
    );
    assert_eq!(
        of("tool.rectangle"),
        [
            ("tool.rectangle", "Dikdörtgen", None),
            ("tool.rectangle", "Dikdörtgen, boyutlarla", Some("BOYUT")),
            ("tool.rectangle", "Dikdörtgen, alanla", Some("ALAN")),
            ("tool.rectangle3", "Döndürülmüş dikdörtgen", None),
            ("tool.regularPolygon", "Düzgün çokgen", None),
            (
                "tool.regularPolygon",
                "Düzgün çokgen, çember içinde",
                Some("İÇ")
            ),
            (
                "tool.regularPolygon",
                "Düzgün çokgen, çember dışında",
                Some("DIŞ")
            ),
            ("tool.regularPolygon", "Düzgün çokgen, kenardan", Some("K")),
        ]
    );
    // A tool's plain button becomes a split of its methods (docs/adr/0287).
    let ellipse = "tool.ellipse";
    assert_eq!(
        of(ellipse),
        [
            (ellipse, "Eksen, uç", None),
            (ellipse, "Merkez", Some("M")),
            (ellipse, "Eliptik yay", Some("Y")),
        ]
    );
    let cloud = "tool.revcloud";
    assert_eq!(
        of(cloud),
        [
            (cloud, "Revizyon bulutu", None),
            (cloud, "Dikdörtgen", Some("D")),
            (cloud, "Çokgen", Some("Ç")),
            (cloud, "Nesne", Some("N")),
        ]
    );
}

/// Every method the catalog gives a tool (docs/adr/0287) names an option its tool takes before its first
/// point: the tool, started as the ribbon starts it, answers it; a method in a ▾ list only (Yardımcı
/// çizgi's) is still known.
#[test]
fn every_added_method_is_an_option_its_tool_takes() {
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    assert!(catalog.added_methods().len() >= 20);
    for m in catalog.added_methods() {
        let Some(option) = m.option else { continue };
        let mut app = crate::files_testing::app_with_drawing();
        let _ = app.run_method(m.id, option, m.label);
        let tool = m.id.strip_prefix("tool.").unwrap_or(m.id);
        assert_eq!(app.session.tool_id(), tool, "{} › {}", m.id, m.label);
        assert!(
            !app.log
                .lines()
                .any(|l| l.level == kentos_interaction::Level::Warn),
            "{} › {} ({option}) is taken",
            m.id,
            m.label
        );
    }
}

/// The catalog's file (catalog/v1/desktop.json, docs/adr/9400) holds by the contract's rules; every command takes
/// its icon, and runs or waits as the file says. (That every element of every icon is drawn is icons.rs's test.)
#[test]
fn the_catalog_file_holds() {
    let file: kentos_commands::UiCatalog =
        serde_json::from_str(CATALOG_FILE).expect("the catalog parses");
    assert_eq!(file.problem(), None);
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    assert_eq!(catalog.commands().len(), file.commands.len());
    for c in &file.commands {
        let got = catalog
            .get(&c.id)
            .unwrap_or_else(|| panic!("{} is in the catalog", c.id));
        assert!(matches!(got.icon, Icon::Svg(_)), "{} takes its icon", c.id);
        assert_eq!(
            got.standing == Standing::Runs,
            c.status == kentos_commands::UiStatus::Implemented
        );
    }
    // Adres (docs/adr/0622 §3): Adres ara in CBS's Harita › Sorgu and a CAD map's Ölçme › Sorgu, the address data
    // in CBS's Analiz › Adres.
    use kentos_commands::Workspace;
    let holds = |mode: Workspace, tab: &str, panel: &str, id: &str| {
        catalog
            .tabs_in(mode)
            .find(|t| t.id == tab)
            .and_then(|t| t.panels.iter().find(|p| p.label == panel))
            .is_some_and(|p| p.commands().contains(&id))
    };
    assert!(holds(Workspace::Gis, "map", "Sorgu", "address.search"));
    assert!(holds(Workspace::Cad, "survey", "Sorgu", "address.search"));
    assert!(holds(Workspace::Gis, "analysis", "Adres", "address.data"));
    // A project not asked its type shows CBS's ribbon.
    assert!(catalog.tabs().any(|t| t.id == "map"));
}

/// The running commands that have no place of their own: they run by their name, their key or a place the program
/// builds itself (the account's menu, a tool's own bar). A new command is placed in the ribbon, or is added here on
/// purpose; one that gets a place leaves the list.
const BY_NAME: [&str; 22] = [
    "analysis.slope",
    "arch.colorPlan.off",
    "arch.moduleAddMembers",
    "arch.moduleExcept",
    "arch.moduleRemoveMembers",
    "arch.moduleRestore",
    "cloud.signIn",
    "cloud.signOut",
    "layer.duplicate",
    "map.contours",
    "template.apply",
    "template.draw",
    "template.fromSelection",
    "template.new",
    "tool.cancel",
    "tool.confirm",
    "tool.repeat",
    "tool.scheduleFinishes",
    "view.endObjectIsolation",
    "view.isolateObjects",
    // The theme is Uygulama ayarları' and the window's corner's (view.theme.toggle): the desktop never showed
    // Görünüm's Tema list (usage review G30-46).
    "view.theme.dark",
    "view.theme.light",
];

/// Every command that runs has a place (docs/adr/0622 §3): a tab of some project type's ribbon, a contextual tab,
/// a split, a menu or a ▾ list, a panel's launcher; the status bar's lamps; Yardım's menu; the quick access bar.
/// The sheet designer's commands are on its own ribbon, the drafting locks and snaps in the status bar's menus,
/// İşlemler's tools in the toolbox, the project types in the start window. The rest is [`BY_NAME`], and nothing
/// else: a command taken off the ribbon by mistake shows here.
#[test]
fn every_running_command_has_a_place() {
    use std::collections::BTreeSet;
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    let mut now: BTreeSet<&str> = BTreeSet::new();
    for tab in catalog.mode_tabs.iter().flat_map(|(_, tabs)| tabs.iter()) {
        for panel in &tab.panels {
            now.extend(panel.overflow.iter().copied());
            if let Some(Launcher {
                target: LauncherTarget::Command(id),
                ..
            }) = &panel.launcher
            {
                now.insert(id);
            }
            for item in &panel.items {
                match item {
                    Item::Command { id, .. } => {
                        now.insert(id);
                    }
                    Item::Split { entries, .. } => now.extend(entries.iter().map(|e| e.id)),
                    Item::Menu { ids, .. } => now.extend(ids.iter().copied()),
                    Item::Builtin(_) => {}
                }
            }
        }
    }
    // The drafting aids are the status bar's lamps; Yardım's commands its ? menu and Komut ara.
    now.extend(crate::view::STATUS_AIDS.iter().map(|(id, _)| *id));
    now.extend(catalog.menu("help").iter().flatten().copied());
    now.extend(catalog.quick().iter().copied());
    now.insert("view.commandSearch");
    // The ribbon's own corner: folding it, and the theme.
    now.extend(["view.ribbonCollapse", "view.theme.toggle"]);
    // The scene tool's id opens the Aplikasyon the ribbon places as calc.stakeout (UR2-053).
    if now.contains("calc.stakeout") {
        now.insert("tool.stakeout");
    }
    let elsewhere = |id: &str| {
        ["sheet.", "draft.", "processing.run.", "workspace."]
            .iter()
            .any(|family| id.starts_with(family))
    };
    let unplaced: Vec<&str> = catalog
        .commands()
        .iter()
        .filter(|c| c.standing == Standing::Runs && !now.contains(c.id) && !elsewhere(c.id))
        .map(|c| c.id)
        .collect();
    assert_eq!(unplaced, {
        let mut listed = BY_NAME.to_vec();
        listed.sort_by_key(|id| catalog.by_id.get(id).copied());
        listed
    });
    // And every İşlemler tool whose command runs is a tool the toolbox lists.
    let app = crate::files_testing::app_with_drawing();
    let tools: BTreeSet<String> = app
        .gis
        .processing
        .registry
        .tools()
        .iter()
        .map(|t| t.id.to_string())
        .collect();
    let gone: Vec<&str> = catalog
        .commands()
        .iter()
        .filter(|c| c.standing == Standing::Runs)
        .filter_map(|c| c.id.strip_prefix("processing.run.").map(|t| (c.id, t)))
        .filter(|(_, t)| !tools.contains(*t))
        .map(|(id, _)| id)
        .collect();
    assert!(gone.is_empty(), "not in the toolbox: {gone:?}");
}

/// The chords that pass a text field are the catalog's `shortcutsInInput`: Ctrl+S and the F-keys, not Ctrl+Z
/// (the text field's own), each also a shortcut of its command.
#[test]
fn chords_that_work_in_text_fields_come_from_the_catalog() {
    let catalog = Catalog::load(CATALOG_FILE, RIBBON).expect("the catalog loads");
    let in_input: Vec<&str> = catalog
        .commands()
        .iter()
        .flat_map(|c| c.shortcuts_in_input.iter().copied())
        .collect();
    for chord in ["Ctrl+S", "Ctrl+O", "F8", "Ctrl+,"] {
        assert!(in_input.contains(&chord), "{chord} works in a text field");
    }
    assert!(!in_input.contains(&"Ctrl+Z"));
    for c in catalog.commands() {
        for chord in c.shortcuts_in_input {
            assert!(c.shortcuts.contains(chord), "{}: {chord}", c.id);
        }
    }
}
