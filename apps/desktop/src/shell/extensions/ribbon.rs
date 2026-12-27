//! What the extensions add to the ribbon (docs/adr/8057 §3).
//!
//! A vertical extension's tab, registered under its lease when the user granted `ui.ribbonTab`, joins the
//! ribbon when it is made for KentOS Mimari. Its buttons do what needs no extension code: a KentOS command
//! (`builtin`). A button that runs the extension's Python before it is ready opens the window that gets it ready and
//! then runs it (setup.rs). The tabs are rebuilt from the registry whenever it changes, so a disabled or removed
//! extension leaves no tab and no button behind.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use kentos_extension_host::ContributionKind;
use kentos_extensions::manifest::{ItemSize, Manifest, MenuTarget, RibbonItem};
use kentos_ui::icon::Icon;
use kentos_ui::widget::ribbon::{Button, Group};
use kentos_ui::widget::{Menu, Tip};

use super::setup::{Pressed, SetupEvent};
use super::{Event, msg};
use crate::app::{App, Message};
use crate::catalog::catalog;

/// A string kept for the program's lifetime, once per distinct value: tab ids and command ids are `&'static str` in
/// the ribbon's messages. The extensions' ids are few and kept as long as the program runs.
pub(crate) fn intern(text: &str) -> &'static str {
    static KEPT: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let mut kept = KEPT
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(found) = kept.get(text) {
        return found;
    }
    let leaked: &'static str = Box::leak(text.to_owned().into_boxed_str());
    kept.insert(leaked);
    leaked
}

/// What a button of an extension's tab does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Action {
    /// A KentOS command.
    Builtin(&'static str),
    /// The extension's panel, in the dock's Eklenti tab: (extension, its local id) (panels.rs).
    OpenPanel(String, String),
    /// The extension's Python, run in its own process: (extension, kind as the process is told, its local id)
    /// (runner.rs).
    Python(String, String, String),
    /// The same before its Python is ready: got ready first, with one press (setup.rs), then run; and why it does not run
    /// now.
    Prepare(String, String, String, String),
    /// Shown, not pressable: why.
    Unavailable(String),
}

#[derive(Clone, Debug)]
pub(crate) struct ExtItem {
    pub(crate) label: String,
    pub(crate) icon: Icon,
    pub(crate) large: bool,
    pub(crate) action: Action,
    /// What it does, in its extension's words (the command's `description`): the button's tip.
    pub(crate) does: Option<String>,
    /// Its extension, and when it can be pressed (the manifest's `when`, checked as the window is drawn).
    pub(crate) ext: String,
    pub(crate) when: Option<kentos_extensions::manifest::When>,
}

#[derive(Clone, Debug)]
pub(crate) struct ExtPanel {
    pub(crate) label: String,
    pub(crate) items: Vec<ExtItem>,
}

/// An extension's ribbon tab.
#[derive(Clone, Debug)]
pub(crate) struct ExtTab {
    /// `ext.<extension>.<tab>`, kept for the ribbon's messages.
    pub(crate) id: &'static str,
    pub(crate) label: String,
    pub(crate) extension: String,
    pub(crate) panels: Vec<ExtPanel>,
}

/// A right-click menu's item an extension adds (`ui.contextMenu`): which menu, and what it does.
#[derive(Clone, Debug)]
pub(crate) struct ExtMenuItem {
    pub(crate) target: MenuTarget,
    pub(crate) item: ExtItem,
}

/// An icon a manifest names: a built-in one by its name, or a 20×20 SVG file in the package, checked when the package
/// was installed (kentos_extensions::icon) and with the package's files before it ran; drawn in the theme's colour.
/// A package file that cannot be read now falls back to `fallback`.
pub(crate) fn icon_of(
    registry: &kentos_extension_host::Registry,
    ext: &str,
    name: &str,
    fallback: Icon,
) -> Icon {
    if !name.contains('/') && !name.contains('.') {
        // A built-in icon as a manifest writes it (`space-number`) is the set's `spaceNumber` (docs/adr/8057 §21).
        return crate::icons::from_web(Some(&kentos_extensions::icon_names::web_name(name)));
    }
    registry
        .package_file(ext, name)
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .map_or(fallback, |text| Icon::Svg(intern(&text)))
}

/// What an item points at, its words and icon, and what pressing it does.
fn item_of(
    registry: &kentos_extension_host::Registry,
    manifest: &Manifest,
    item: &RibbonItem,
    registered: &[&kentos_extension_host::Registered],
    python: Option<&str>,
) -> ExtItem {
    let ext = manifest.id.as_str();
    let e = &manifest.entrypoints;
    let has = |kind: ContributionKind, local: &str| {
        let id = format!("ext.{ext}.{local}");
        registered.iter().any(|r| r.kind == kind && r.id == id)
    };
    let not_granted = || {
        Action::Unavailable(
            "Bu katkının istediği yetenek kurulurken verilmedi; Eklentiler penceresinden yeniden kurup izin verin."
                .to_owned(),
        )
    };
    let (label, icon, action): (String, Icon, Action) = if let Some(id) = &item.builtin {
        match catalog().get(id) {
            Some(command) => (
                command.short.to_owned(),
                command.icon,
                Action::Builtin(command.id),
            ),
            None => (
                id.clone(),
                Icon::Button,
                Action::Unavailable(format!("“{id}” bu KentOS'ta bir komut değil.")),
            ),
        }
    } else {
        // The extension's code: a command, a drawing tool, an audit or a panel.
        let (kind, local, title, icon) = if let Some(local) = &item.command {
            let c = e.commands.iter().find(|c| c.id == *local);
            (
                ContributionKind::Command,
                local,
                c.map(|c| c.title.clone()),
                c.and_then(|c| c.icon.clone()),
            )
        } else if let Some(local) = &item.drawing_tool {
            let t = e.drawing_tools.iter().find(|t| t.id == *local);
            (
                ContributionKind::DrawingTool,
                local,
                t.map(|t| t.title.clone()),
                t.and_then(|t| t.icon.clone()),
            )
        } else if let Some(local) = &item.audit {
            let a = e.audits.iter().find(|a| a.id == *local);
            (
                ContributionKind::Audit,
                local,
                a.map(|a| a.title.clone()),
                Some("standardsCheck".to_owned()),
            )
        } else if let Some(local) = &item.panel {
            let p = e.panels.iter().find(|p| p.id == *local);
            (
                ContributionKind::Panel,
                local,
                p.map(|p| p.title.clone()),
                Some("panelRight".to_owned()),
            )
        } else {
            return ExtItem {
                label: "?".to_owned(),
                icon: Icon::Button,
                large: false,
                action: Action::Unavailable("Öğe bir katkı göstermiyor.".to_owned()),
                does: None,
                ext: ext.to_owned(),
                when: None,
            };
        };
        let title = title.unwrap_or_else(|| local.clone());
        // How the process is told what runs: a command, a drawing tool or an audit rule.
        let told = match kind {
            ContributionKind::Command => Some("command"),
            ContributionKind::DrawingTool => Some("drawingTool"),
            ContributionKind::Audit => Some("audit"),
            _ => None,
        };
        let action = match (has(kind, local), python) {
            (false, _) => not_granted(),
            // A panel is declared: it opens without Python; its buttons say why they wait (panels.rs).
            (true, _) if kind == ContributionKind::Panel => {
                Action::OpenPanel(ext.to_owned(), local.clone())
            }
            // Its environment ready, it runs in the extension's process (runner.rs): a command; a drawing tool, which
            // draws the shape it asks for first (capture.rs); an audit rule, its findings to Eklenti denetimi
            // (audits.rs). Not ready (Python off, uv missing, its environment not prepared: environment.rs), it is got
            // ready first.
            (true, why) => match (told, why) {
                (Some(told), None) => {
                    Action::Python(ext.to_owned(), told.to_owned(), local.clone())
                }
                (Some(told), Some(why)) => Action::Prepare(
                    ext.to_owned(),
                    told.to_owned(),
                    local.clone(),
                    why.to_owned(),
                ),
                (None, _) => Action::Unavailable(format!(
                    "“{title}”: bu katkı türü KentOS'un bu sürümünde çalışmaz."
                )),
            },
        };
        let fallback = crate::icons::from_web(Some("processing"));
        let icon = icon.map_or(fallback, |name| icon_of(registry, ext, &name, fallback));
        (title, icon, action)
    };
    let icon = match item.icon.as_deref() {
        Some(name) => icon_of(registry, ext, name, icon),
        None => icon,
    };
    ExtItem {
        label: item.label.clone().unwrap_or(label),
        icon,
        large: item.size == ItemSize::Large,
        action,
        does: item
            .command
            .as_ref()
            .and_then(|local| e.commands.iter().find(|c| c.id == *local))
            .and_then(|c| c.description.clone()),
        ext: ext.to_owned(),
        when: item.when.clone(),
    }
}

/// The message that gets an extension ready, then runs what was pressed.
fn prepare(ext: &str, kind: &str, local: &str, on: Option<serde_json::Value>) -> Message {
    msg(Event::Setup(SetupEvent::Open(
        ext.to_owned(),
        Some(Pressed {
            kind: kind.to_owned(),
            local: local.to_owned(),
            on,
        }),
    )))
}

impl App {
    /// The extensions' tabs follow the registry's contributions.
    pub(crate) fn extension_tabs_changed(&mut self) {
        // Why a Python button does not run, each extension's own: its environment too (environment.rs); none: it runs.
        let reasons: std::collections::BTreeMap<String, Option<String>> = self
            .extensions
            .registry
            .as_ref()
            .map(|r| {
                r.extensions()
                    .into_iter()
                    .filter(|e| r.manifest(&e.id).is_some_and(|m| m.python.is_some()))
                    .map(|e| e.id)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
            .into_iter()
            .map(|id| {
                let reason = self.python_reason(&id);
                (id, reason)
            })
            .collect();
        self.extensions.python_reasons = reasons.clone();
        let fallback = self.python_setup.why_not();
        let python_of = |ext: &str| -> Option<&str> {
            reasons.get(ext).map_or(Some(fallback), Option::as_deref)
        };
        let mut tabs = Vec::new();
        if let Some(registry) = self.extensions.registry.as_ref() {
            let contributions = registry.contributions();
            for tab_contribution in contributions
                .iter()
                .filter(|c| c.kind == ContributionKind::RibbonTab)
            {
                let ext = &tab_contribution.lease.extension;
                let Some(manifest) = registry.manifest(ext) else {
                    continue;
                };
                let registered: Vec<&kentos_extension_host::Registered> = contributions
                    .iter()
                    .filter(|c| c.lease == tab_contribution.lease)
                    .collect();
                let prefix = format!("ext.{ext}.");
                let local = tab_contribution
                    .id
                    .strip_prefix(&prefix)
                    .unwrap_or_default();
                let Some(tab) = manifest
                    .contributions
                    .ribbon_tabs
                    .iter()
                    .find(|t| t.id == local)
                else {
                    continue;
                };
                tabs.push(ExtTab {
                    id: intern(&tab_contribution.id),
                    label: tab.label.clone(),
                    extension: ext.clone(),
                    panels: tab
                        .panels
                        .iter()
                        .map(|p| ExtPanel {
                            label: p.label.clone(),
                            items: p
                                .items
                                .iter()
                                .map(|i| {
                                    item_of(registry, manifest, i, &registered, python_of(ext))
                                })
                                .collect(),
                        })
                        .collect(),
                });
            }
        }
        self.extensions.tabs = tabs;
        // The right-click menus' items, under the same leases.
        let mut menus = Vec::new();
        if let Some(registry) = self.extensions.registry.as_ref() {
            let contributions = registry.contributions();
            for c in contributions
                .iter()
                .filter(|c| c.kind == ContributionKind::ContextMenuItem)
            {
                let ext = &c.lease.extension;
                let Some(manifest) = registry.manifest(ext) else {
                    continue;
                };
                let Some(n) =
                    c.id.rsplit('.')
                        .next()
                        .and_then(|n| n.parse::<usize>().ok())
                else {
                    continue;
                };
                let Some(entry) = manifest.contributions.context_menus.get(n) else {
                    continue;
                };
                let registered: Vec<&kentos_extension_host::Registered> = contributions
                    .iter()
                    .filter(|r| r.lease == c.lease)
                    .collect();
                // The menu item points as a ribbon button does.
                let as_button = RibbonItem {
                    command: entry.command.clone(),
                    drawing_tool: entry.drawing_tool.clone(),
                    audit: entry.audit.clone(),
                    panel: entry.panel.clone(),
                    builtin: entry.builtin.clone(),
                    size: ItemSize::Small,
                    label: entry.label.clone(),
                    icon: entry.icon.clone(),
                    when: entry.when.clone(),
                };
                menus.push(ExtMenuItem {
                    target: entry.target,
                    item: item_of(registry, manifest, &as_button, &registered, python_of(ext)),
                });
            }
        }
        self.extensions.menus = menus;
    }

    /// The extensions' items of a right-click menu, after a line, where this program shows their extension. `on` is what
    /// the menu was opened on (a layer's id): a command run from it gets it in its `ctx.params` (`layer`).
    pub(crate) fn extension_menu(
        &self,
        target: MenuTarget,
        on: Option<&str>,
        menu: Menu<Message>,
    ) -> Menu<Message> {
        let items: Vec<&ExtMenuItem> = self
            .extensions
            .menus
            .iter()
            .filter(|m| m.target == target)
            .collect();
        if items.is_empty() {
            return menu;
        }
        let params = match (target, on) {
            (MenuTarget::Layer, Some(layer)) => Some(serde_json::json!({ "layer": layer })),
            _ => None,
        };
        items.into_iter().fold(menu.separator(), |menu, m| {
            let pressed = match (&m.item.action, &params) {
                // A command learns what it was run on (a layer's menu: the layer).
                (Action::Python(ext, kind, local), Some(params))
                    if kind == "command" && self.item_when_why(&m.item).is_none() =>
                {
                    Some(msg(Event::RunOn(
                        ext.clone(),
                        kind.clone(),
                        local.clone(),
                        params.clone(),
                    )))
                }
                (Action::Prepare(ext, kind, local, _), Some(params))
                    if kind == "command" && self.item_when_why(&m.item).is_none() =>
                {
                    Some(prepare(ext, kind, local, Some(params.clone())))
                }
                _ => self.item_on(&m.item),
            };
            menu.item(m.item.label.clone(), pressed).icon(m.item.icon)
        })
    }

    /// Why an item cannot be pressed now by its manifest's `when` (docs/adr/8057 §24): an open drawing, a selection,
    /// a layer of a schema name (the extension's layers set up, §23), a capability granted; none when it can.
    pub(crate) fn item_when_why(&self, item: &ExtItem) -> Option<String> {
        use kentos_extensions::manifest::SelectionWhen;
        let when = item.when.as_ref()?;
        match when.document_open {
            Some(true) if self.document.is_none() => {
                return Some("Açık bir çizim gerekir.".to_owned());
            }
            Some(false) if self.document.is_some() => {
                return Some("Çizim açıkken çalışmaz.".to_owned());
            }
            _ => {}
        }
        match when.selection {
            Some(SelectionWhen::Feature) if self.selection.is_empty() => {
                return Some("Önce bir nesne seçin.".to_owned());
            }
            Some(SelectionWhen::Many) if self.selection.len() < 2 => {
                return Some("Önce birden çok nesne seçin.".to_owned());
            }
            _ => {}
        }
        if let Some(schema) = &when.layer_schema
            && !self
                .document
                .as_ref()
                .is_some_and(|d| d.model.layers().get(schema).is_some())
        {
            return Some(format!(
                "“{schema}” katmanı projede yok: önce eklentinin katmanlarını kurun."
            ));
        }
        if let Some(capability) = when.capability_granted
            && !self
                .extensions
                .registry
                .as_ref()
                .and_then(|r| r.grant(&item.ext))
                .is_some_and(|g| g.capabilities.contains(&capability))
        {
            return Some(format!(
                "Bu öğe “{}” iznini ister; eklentiye verilmedi.",
                capability.title()
            ));
        }
        None
    }

    /// What pressing an item sends now: none while its `when` does not hold or it cannot be pressed here.
    pub(crate) fn item_on(&self, item: &ExtItem) -> Option<Message> {
        if self.item_when_why(item).is_some() {
            return None;
        }
        self.item_message(&item.action)
    }

    /// What pressing an item sends: none when it cannot be pressed here.
    fn item_message(&self, action: &Action) -> Option<Message> {
        match action {
            Action::Builtin(id) => self.offers(id).then_some(Message::Run(id)),
            Action::OpenPanel(ext, local) => {
                Some(msg(Event::OpenPanel(ext.clone(), local.clone())))
            }
            Action::Python(ext, kind, local) => {
                Some(msg(Event::Run(ext.clone(), kind.clone(), local.clone())))
            }
            Action::Prepare(ext, kind, local, _) => Some(prepare(ext, kind, local, None)),
            Action::Unavailable(_) => None,
        }
    }

    /// An extension's tab's key tips' controls: its buttons that can be pressed, in reading order, with their names
    /// (ribbon_keys.rs).
    pub(crate) fn extension_tip_controls(
        &self,
        tab: &str,
    ) -> Vec<(
        crate::ribbon_keys::TipKey,
        String,
        crate::ribbon_keys::TipAction,
    )> {
        let Some(tab) = self.extension_tab(tab) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (p, panel) in tab.panels.iter().enumerate() {
            for (i, item) in panel.items.iter().enumerate() {
                if let Some(message) = self.item_on(item) {
                    out.push((
                        crate::ribbon_keys::TipKey::ExtItem(tab.id, p, i),
                        item.label.clone(),
                        crate::ribbon_keys::TipAction::Run(message),
                    ));
                }
            }
        }
        out
    }

    /// The extensions' tabs this program shows.
    pub(crate) fn extension_tabs(&self) -> impl Iterator<Item = &ExtTab> {
        self.extensions.tabs.iter()
    }

    /// The extension's tab of this id, when this program shows it.
    pub(crate) fn extension_tab(&self, id: &str) -> Option<&ExtTab> {
        self.extension_tabs().find(|t| t.id == id)
    }

    /// An extension's tab's panels, as the ribbon draws them.
    pub(crate) fn extension_groups(&self, tab: &ExtTab) -> Vec<Group<'static, Message>> {
        tab.panels
            .iter()
            .enumerate()
            .map(|(p, panel)| {
                let mut group = Group::new(panel.label.clone());
                if let Some(first) = panel.items.first() {
                    group = group.icon(first.icon);
                }
                for (i, item) in panel.items.iter().enumerate() {
                    // Komut ara's reveal (search.rs).
                    let flash = self.extensions.flash
                        == Some(super::ExtHit {
                            tab: tab.id,
                            panel: p,
                            item: i,
                        });
                    let button = if item.large {
                        Button::large(item.icon, item.label.clone())
                    } else {
                        Button::small(item.icon, item.label.clone())
                    };
                    let on = self.item_on(item);
                    let tip = match &item.action {
                        // Its condition first: why it cannot be pressed now.
                        _ if let Some(why) = self.item_when_why(item) => why,
                        Action::Builtin(id) => {
                            catalog().get(id).map_or_else(String::new, |c| c.description.to_owned())
                        }
                        Action::OpenPanel(..) => "Eklentinin panelini sağdaki Eklenti sekmesinde açar; düğmeleri \
                                                  eklentinin komutlarını panelin değerleriyle çalıştırır."
                            .to_owned(),
                        Action::Python(..) | Action::Prepare(..) if item.does.is_some() => {
                            item.does.clone().unwrap_or_default()
                        }
                        Action::Python(..) => "Eklentinin Python işlevini kendi sürecinde, kendi ortamında \
                                               çalıştırır; çizime yazdıkları tek adımda geri alınır. Ayrı süreç \
                                               korumalı alan değildir: eklenti sizin haklarınızla çalışır."
                            .to_owned(),
                        Action::Prepare(..) => "İlk kullanımda bir kez hazırlanır: basınca ne kurulacağı gösterilir, \
                                                onayınızla kurulur, sonra bu iş kendiliğinden başlar."
                            .to_owned(),
                        Action::Unavailable(why) => why.clone(),
                    };
                    let key_tip =
                        self.key_tip(&crate::ribbon_keys::TipKey::ExtItem(tab.id, p, i));
                    group = group.tool(
                        button
                            .on_press_maybe(on)
                            .flash(flash)
                            .key_tips(key_tip, None)
                            .tip(Tip::new(item.label.clone()).body(format!("{tip} ({})", tab.extension))),
                    );
                }
                group
            })
            .collect()
    }
}
