//! Leases and what an active extension adds.
//!
//! Every activation takes an [`ExtensionLease`]: the extension, its version and a generation no other activation in
//! this process shares. Everything it adds (a ribbon tab, a menu item, a command, a drawing tool, an audit, a panel) is
//! registered under the lease, so revoking the lease removes all of it at once and leaves nothing. A late callback that
//! comes with an older generation is not applied.

use kentos_extensions::manifest::{Capability, Manifest};
use serde::Serialize;

use crate::store::Grant;

/// An activation of an extension's version.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionLease {
    pub extension: String,
    pub version: String,
    pub generation: u64,
}

/// What a contribution is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ContributionKind {
    RibbonTab,
    ContextMenuItem,
    Command,
    DrawingTool,
    Audit,
    Panel,
}

/// A contribution of an active extension, in the host's namespace.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Registered {
    pub lease: ExtensionLease,
    pub kind: ContributionKind,
    /// `ext.<extension>.<local id>` (a menu item: `ext.<extension>.menu.<n>`).
    pub id: String,
    pub title: String,
    /// Runs Python when called: the process starts then (D6), the environment is ADIM 18A's.
    pub needs_python: bool,
}

/// A contribution left out at activation, and why.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub id: String,
    pub reason: String,
}

/// What an extension's manifest adds under `lease`, given what the user granted: the registered contributions, and
/// the ones left out (a capability not granted, Python not chosen; the extension's other parts work).
pub fn contributions(
    manifest: &Manifest,
    grant: &Grant,
    lease: &ExtensionLease,
) -> (Vec<Registered>, Vec<Skipped>) {
    let granted = |c: Capability| grant.capabilities.contains(&c);
    let name = |local: &str| format!("ext.{}.{local}", manifest.id);
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    let mut add =
        |kind: ContributionKind, id: String, title: &str, needs: &[Capability], python: bool| {
            // Said by the capabilities' titles (docs/adr/8057 §122).
            let missing: Vec<String> = needs
                .iter()
                .filter(|c| !granted(**c))
                .map(|c| format!("“{}”", c.title()))
                .collect();
            if !missing.is_empty() {
                skipped.push(Skipped {
                    id,
                    reason: format!("Verilmeyen yetenek: {}.", missing.join(", ")),
                });
            } else if python && !grant.python {
                skipped.push(Skipped {
                    id,
                    reason: "Python katkıları kurulumda seçilmedi.".to_owned(),
                });
            } else {
                out.push(Registered {
                    lease: lease.clone(),
                    kind,
                    id,
                    title: title.to_owned(),
                    needs_python: python,
                });
            }
        };
    let e = &manifest.entrypoints;
    let k = &manifest.contributions;
    let has_python = manifest.python.is_some();
    for tab in &k.ribbon_tabs {
        add(
            ContributionKind::RibbonTab,
            name(&tab.id),
            &tab.label,
            &[Capability::UiRibbonTab],
            false,
        );
    }
    for (i, item) in k.context_menus.iter().enumerate() {
        let id = name(&format!("menu.{i}"));
        // Its own words, else those of what it shows: a menu item of a command read empty (kek dump, the MCP).
        let shown = || -> Option<String> {
            if let Some(c) = &item.command {
                return e
                    .commands
                    .iter()
                    .find(|x| x.id == *c)
                    .map(|x| x.title.clone());
            }
            if let Some(t) = &item.drawing_tool {
                return e
                    .drawing_tools
                    .iter()
                    .find(|x| x.id == *t)
                    .map(|x| x.title.clone());
            }
            if let Some(a) = &item.audit {
                return e
                    .audits
                    .iter()
                    .find(|x| x.id == *a)
                    .map(|x| x.title.clone());
            }
            if let Some(p) = &item.panel {
                return e
                    .panels
                    .iter()
                    .find(|x| x.id == *p)
                    .map(|x| x.title.clone());
            }
            None
        };
        let fallback = shown().unwrap_or_default();
        let title = item.label.as_deref().unwrap_or(&fallback);
        add(
            ContributionKind::ContextMenuItem,
            id,
            title,
            &[Capability::UiContextMenu],
            false,
        );
    }
    for panel in &e.panels {
        add(
            ContributionKind::Panel,
            name(&panel.id),
            &panel.title,
            &[Capability::UiPanel],
            has_python,
        );
    }
    for command in &e.commands {
        add(
            ContributionKind::Command,
            name(&command.id),
            &command.title,
            &[],
            true,
        );
    }
    for tool in &e.drawing_tools {
        add(
            ContributionKind::DrawingTool,
            name(&tool.id),
            &tool.title,
            &[Capability::DrawingTool],
            true,
        );
    }
    for audit in &e.audits {
        add(
            ContributionKind::Audit,
            name(&audit.id),
            &audit.title,
            &[Capability::AuditProvider],
            true,
        );
    }
    (out, skipped)
}
