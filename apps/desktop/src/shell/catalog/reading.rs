//! The catalog read from its embedded file and the ribbon: commands placed, methods added, split buttons resolved,
//! entries flattened.

use super::*;

impl Catalog {
    /// Reads the embedded catalog and the ribbon. The strings live as long as the program (the catalog is built
    /// once), which the command line's borrowed suggestions need.
    pub(super) fn load(text: &str, ribbon: &str) -> Result<Self, String> {
        let file: kentos_commands::UiCatalog =
            serde_json::from_str(text).map_err(|e| format!("katalog okunamadı: {e}"))?;
        if let Some(problem) = file.problem() {
            return Err(format!("katalog tutarsız: {problem}"));
        }
        let raw: RawCatalog =
            serde_json::from_str(text).map_err(|e| format!("katalog okunamadı: {e}"))?;
        // Before the commands and panels take their icons.
        icons::keep_web_set(
            file.icons
                .into_iter()
                .map(|(name, markup)| (leak(name), leak(markup)))
                .collect(),
        );

        let commands: Vec<Command> = file.commands.into_iter().map(command).collect();
        let by_id = commands
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id, i))
            .collect();

        // The tools' methods (docs/adr/0287), as split entries.
        let methods: Vec<Entry> = file
            .methods
            .into_iter()
            .map(|m| {
                let title = commands
                    .iter()
                    .find(|c| c.id == m.command)
                    .map_or("", |c| c.title);
                Entry {
                    id: leak(m.command),
                    title,
                    label: leak(m.label),
                    option: m.option.map(leak),
                    description: m.description.map(leak),
                    aliases: leak_list(m.aliases),
                    icon: m.icon.map(leak),
                    group: None,
                }
            })
            .collect();
        // The catalog's split buttons by key: the desktop's ribbon names them (docs/adr/0622 §3).
        let splits = raw.layout.splits;
        let ribbon: RawRibbon =
            serde_json::from_str(ribbon).map_err(|e| format!("şerit okunamadı: {e}"))?;
        if ribbon.format != "kentos.ribbon" || ribbon.version != 2 {
            return Err(format!(
                "şeridin biçimi tanınmadı: {} sürüm {}",
                ribbon.format, ribbon.version
            ));
        }
        let mut tabs: Vec<Tab> = ribbon
            .tabs
            .into_iter()
            .map(|t| tab(t.id, t.label, false, Vec::new(), t.panels, &splits))
            .chain(
                ribbon
                    .contextual
                    .into_iter()
                    .map(|c| tab(c.id, c.label, true, c.kinds, c.panels, &splits)),
            )
            .collect();
        place_methods(&mut tabs, &methods);
        fn tab(
            id: String,
            label: String,
            contextual: bool,
            kinds: Vec<String>,
            panels: Vec<RawPanel>,
            splits: &HashMap<String, RawItem>,
        ) -> Tab {
            Tab {
                id: leak(id),
                label: leak(label),
                contextual,
                kinds: leak_list(kinds),
                panels: panels
                    .into_iter()
                    .map(|panel| {
                        let (overflow, overflow_heads) = corner(panel.overflow);
                        Panel {
                            label: leak(panel.label),
                            icon: icons::from_web(panel.icon.as_deref()),
                            items: panel
                                .items
                                .into_iter()
                                .map(|raw| item(resolve(raw, splits)))
                                .collect(),
                            overflow,
                            overflow_heads,
                            keep: panel.keep,
                            steady: panel.steady,
                            launcher: panel.launcher.map(|l| Launcher {
                                title: leak(l.title),
                                target: match (l.tab, l.command) {
                                    (Some(tab), _) => LauncherTarget::Tab(leak(tab)),
                                    (None, command) => {
                                        LauncherTarget::Command(leak(command.unwrap_or_default()))
                                    }
                                },
                            }),
                        }
                    })
                    .collect(),
            }
        }

        Ok(Self {
            commands,
            by_id,
            tabs,
            quick: raw.layout.quick_access.into_iter().map(leak).collect(),
            menus: raw
                .layout
                .menus
                .into_iter()
                .map(|menu| {
                    let blocks = menu
                        .blocks
                        .into_iter()
                        .map(|block| flatten(vec![block]))
                        .collect();
                    (leak(menu.id), blocks)
                })
                .collect(),
            methods,
        })
    }
}

/// Puts the tools' methods in a ribbon (docs/adr/0287): after the tool's last
/// entry in a split that has it, the entries it has already left out; a
/// tool's plain button becomes a split of its methods, the default first (the
/// method without an option, else one named by the tool's title).
pub(super) fn place_methods(tabs: &mut [Tab], methods: &[Entry]) {
    for panel in tabs.iter_mut().flat_map(|t| t.panels.iter_mut()) {
        for item in &mut panel.items {
            match item {
                // Only chosen methods, none of them the tool itself: the list is as written (Geometrik and Boyutsal
                // part one tool's between them, docs/adr/9509).
                Item::Split { entries, .. } if entries.iter().all(|e| e.option.is_some()) => {}
                Item::Split { entries, .. } => {
                    for m in methods.iter().filter(|m| m.option.is_some()) {
                        let Some(last) = entries.iter().rposition(|e| e.id == m.id) else {
                            continue;
                        };
                        if entries.iter().any(|e| e.id == m.id && e.option == m.option) {
                            continue;
                        }
                        // Under the section of the tool's own entry (a family's tool with methods, G30-45).
                        let group = entries[last].group;
                        entries.insert(last + 1, Entry { group, ..m.clone() });
                    }
                }
                Item::Command { id, size } => {
                    let own: Vec<&Entry> = methods.iter().filter(|m| m.id == *id).collect();
                    if !own.iter().any(|m| m.option.is_some()) {
                        continue;
                    }
                    let mut entries: Vec<Entry> = Vec::new();
                    if !own.iter().any(|m| m.option.is_none()) {
                        let title = own[0].title;
                        entries.push(Entry {
                            id: own[0].id,
                            title,
                            label: title,
                            option: None,
                            description: None,
                            aliases: &[],
                            icon: None,
                            group: None,
                        });
                    }
                    entries.extend(own.iter().map(|m| (*m).clone()));
                    let key = id.strip_prefix("tool.").unwrap_or(id);
                    *item = Item::Split {
                        key,
                        entries,
                        size: *size,
                    };
                }
                _ => {}
            }
        }
    }
}

/// A command of the catalog: it runs unless it waits.
fn command(c: kentos_commands::UiCommand) -> Command {
    let standing = match c.status {
        kentos_commands::UiStatus::Implemented => Standing::Runs,
        kentos_commands::UiStatus::Pending => Standing::Pending,
    };
    let title = leak(c.title);
    let description = leak(c.description);
    let pending_note = c.pending_note.map(leak);
    Command {
        id: leak(c.id),
        title,
        short: c.short.map_or(title, leak),
        description,
        line_note: line_note(standing, pending_note, description),
        aliases: leak_list(c.aliases),
        shortcuts: leak_list(c.shortcuts),
        shortcuts_in_input: leak_list(c.shortcuts_in_input),
        icon: icons::from_web(c.icon.as_deref()),
        standing,
        pending_note,
        category: leak(c.category),
    }
}

/// A split button named by its key made the catalog's, with this size (docs/adr/0622 §3); any other item as it is.
pub(super) fn resolve(raw: RawItem, splits: &HashMap<String, RawItem>) -> RawItem {
    match raw {
        RawItem::SplitRef { split, size } => match splits.get(&split) {
            Some(RawItem::Split {
                split: entries,
                key,
                ..
            }) => RawItem::Split {
                split: entries.clone(),
                key: key.clone(),
                size,
            },
            // A key the catalog lacks: a test keeps every key known; a broken build still opens.
            _ => RawItem::Builtin {
                builtin: String::new(),
            },
        },
        other => other,
    }
}

pub(super) fn item(raw: RawItem) -> Item {
    let size = |size: &str| match size {
        "large" => Size::Large,
        "lead" => Size::Lead,
        _ => Size::Small,
    };
    match raw {
        RawItem::Command {
            command, size: s, ..
        } => Item::Command {
            id: leak(command),
            size: size(&s),
        },
        // A family the program shows with one tool is that tool's plain button (usage review G30-44): no list of
        // one; a tool with methods becomes their split again (`place_methods`).
        RawItem::Split { split, size: s, .. } if split.len() == 1 && split[0].option.is_none() => {
            Item::Command {
                id: leak(split[0].command.clone()),
                size: size(&s),
            }
        }
        RawItem::Split {
            split,
            key,
            size: s,
            ..
        } => Item::Split {
            entries: split
                .into_iter()
                .map(|s| {
                    let label = leak(s.label);
                    Entry {
                        id: leak(s.command),
                        title: s.title.map_or(label, leak),
                        label,
                        option: s.option.map(leak),
                        description: s.description.map(leak),
                        aliases: leak_list(s.aliases),
                        icon: s.icon.map(leak),
                        group: s.group.map(leak),
                    }
                })
                .collect(),
            key: leak(key),
            size: size(&s),
        },
        RawItem::Menu {
            menu,
            size: s,
            blocks,
            checklist,
            ..
        } => {
            let blocks: Vec<(&'static str, Vec<&'static str>)> = blocks
                .into_iter()
                .map(|block| (leak(block.label), entries(block.items)))
                .collect();
            Item::Menu {
                label: leak(menu),
                ids: blocks
                    .iter()
                    .flat_map(|(_, ids)| ids.iter().copied())
                    .collect(),
                blocks,
                checklist,
                size: size(&s),
            }
        }
        RawItem::Builtin { builtin } => Item::Builtin(leak(builtin)),
        // Resolved before (`resolve`).
        RawItem::SplitRef { .. } => Item::Builtin(""),
    }
}

/// Every command id of a menu's blocks and submenus, in order.
pub(super) fn flatten(blocks: Vec<RawBlock>) -> Vec<&'static str> {
    blocks
        .into_iter()
        .flat_map(|block| entries(block.items))
        .collect()
}

/// Every command id of a block's entries and their submenus, in order.
pub(super) fn entries(items: Vec<RawEntry>) -> Vec<&'static str> {
    items
        .into_iter()
        .flat_map(|entry| match entry {
            RawEntry::Command(id) => vec![leak(id)],
            RawEntry::Submenu { items, .. } => flatten(items),
        })
        .collect()
}

/// The command line list's note of a command (`Command::line_note`).
pub(super) fn line_note(
    standing: Standing,
    pending_note: Option<&'static str>,
    description: &'static str,
) -> &'static str {
    let standing = match standing {
        Standing::Runs => return description,
        Standing::Pending => format!("{}.", pending_note.unwrap_or("Geliştirme aşamasında")),
    };
    leak(if description.is_empty() {
        standing
    } else {
        format!("{standing} {description}")
    })
}

/// A panel's corner list: its commands and the section title before each that starts one; a title with no command
/// after it goes.
pub(super) fn corner(raw: Vec<RawOverflow>) -> (Vec<&'static str>, Vec<Option<&'static str>>) {
    let (mut ids, mut heads) = (Vec::new(), Vec::new());
    let mut pending = None;
    for entry in raw {
        match entry {
            RawOverflow::Header { header } => pending = Some(leak(header)),
            RawOverflow::Id(id) => {
                ids.push(leak(id));
                heads.push(pending.take());
            }
        }
    }
    (ids, heads)
}

pub(super) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

pub(super) fn leak_list(list: Vec<String>) -> &'static [&'static str] {
    Box::leak(
        list.into_iter()
            .map(leak)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}
