//! The installed extensions as the agents' common catalog reads them
//! (docs/adr/8057 §109): each with what it is, where it stands, the capabilities it asks and was given, the Python it
//! needs and whether that is ready, and its contributions with how an agent uses each. The link's `extensions`
//! request (Asistan's and an agent's on the desktop link alike); `catalog.search` and `catalog.describe` read it.

use kentos_extension_host::ContributionKind;
use serde_json::{Value, json};

use super::agent_runs::offered;
use super::audit_agents::local_of;
use crate::app::App;

/// A contribution's kind as the catalog names it and how an agent uses it; none for the interface's own parts (a tab,
/// a menu item), which the user meets with the contributions they hold.
pub(crate) fn kind_words(kind: ContributionKind) -> Option<(&'static str, &'static str)> {
    Some(match kind {
        ContributionKind::Audit => (
            "rule",
            "Denetim kuralı: audit.run çalıştırır, audit.apply_fix bulgusunu onarır.",
        ),
        ContributionKind::Command => (
            "command",
            "Eklenti komutu: extension.run çalıştırır, çoğu yalnız command ister; alabildiği bilgileri \
             catalog.describe (command) söyler.",
        ),
        ContributionKind::Panel => ("panel", "Panel: kullanıcının ekranında açılır."),
        ContributionKind::DrawingTool => {
            ("drawingTool", "Çizim aracı: kullanıcı çizimde kullanır.")
        }
        ContributionKind::RibbonTab | ContributionKind::ContextMenuItem => return None,
    })
}

impl App {
    /// The link's `extensions`: every installed extension as the catalog reads it; why there are none when the
    /// extension store is not open.
    pub(crate) fn ext_catalog(&self) -> Value {
        let Some(registry) = self.extensions.registry.as_ref() else {
            return json!({ "extensions": [], "why": self.extensions.missing });
        };
        let contributions = registry.contributions();
        let list: Vec<Value> = registry
            .extensions()
            .into_iter()
            .map(|view| {
                let manifest = registry.manifest(&view.id);
                let grant = registry.grant(&view.id);
                let capabilities: Vec<Value> = manifest
                    .map(|m| {
                        m.requested_capabilities
                            .iter()
                            .map(|c| {
                                // Its words as the install dialog says them: an agent left with the id alone
                                // said `audit.provider` as "eğitim" (the real window, 17 Nov).
                                json!({
                                    "id": c.id,
                                    "title": c.id.title(),
                                    "reason": c.reason,
                                    "granted": grant.is_some_and(|g| g.capabilities.contains(&c.id)),
                                })
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                let python = manifest.and_then(|m| m.python.as_ref()).map(|project| {
                    let requirements = registry
                        .package_file(&view.id, &project.project_file)
                        .and_then(|bytes| String::from_utf8(bytes).ok())
                        .map(|text| kentos_extensions::declared_requirements(&text))
                        .unwrap_or_default();
                    let why = self.extensions.python_reasons.get(&view.id).cloned().flatten();
                    json!({
                        "requirements": requirements,
                        "allowed": grant.is_some_and(|g| g.python),
                        "ready": why.is_none(),
                        "why": why,
                    })
                });
                let held: Vec<Value> = contributions
                    .iter()
                    .filter(|c| c.lease.extension == view.id)
                    .filter(|c| {
                        c.kind != ContributionKind::Command
                            || manifest.is_none_or(|m| {
                                offered(registry, m, &view.id, local_of(&c.id, &view.id))
                            })
                    })
                    .filter_map(|c| {
                        let (kind, use_words) = kind_words(c.kind)?;
                        let mut part = json!({
                            "kind": kind,
                            "id": c.id,
                            "title": c.title,
                            "python": c.needs_python,
                            "use": use_words,
                        });
                        let local = local_of(&c.id, &view.id);
                        let does = manifest
                            .filter(|_| c.kind == ContributionKind::Command)
                            .and_then(|m| m.entrypoints.commands.iter().find(|e| e.id == local))
                            .and_then(|e| e.description.as_deref());
                        if let Some(does) = does {
                            part["description"] = json!(does);
                        }
                        Some(part)
                    })
                    .collect();
                // What it was written for, judged on this computer (docs/adr/8057 §113, ECO-API-11).
                let compatibility = manifest.map(|m| {
                    let c = &m.compatibility;
                    let fits = kentos_extensions::compatible(c, &super::host());
                    json!({
                        "sdkProtocol": { "min": c.sdk_protocol.min, "max": c.sdk_protocol.max,
                                         "here": kentos_extensions::SDK_PROTOCOL },
                        "kentos": c.kentos.as_ref().map(|k| json!({ "min": k.min, "maxExclusive": k.max_exclusive })),
                        "here": env!("CARGO_PKG_VERSION"),
                        "systems": c.operating_systems.iter().map(|o| o.id()).collect::<Vec<_>>(),
                        "runtimes": m.runtimes,
                        "fitsHere": fits.is_ok(),
                        "why": fits.err().map(|p| p.message),
                        "deprecated": m.deprecation.as_ref().map(|d| json!({
                            "message": d.message, "replacedBy": d.replaced_by })),
                    })
                });
                json!({
                    "id": view.id,
                    "name": view.name,
                    "version": view.version,
                    "summary": manifest.map(|m| m.summary.clone()),
                    "publisher": manifest.and_then(|m| m.publisher_id.clone()),
                    "keywords": manifest.map(|m| m.keywords.clone()).unwrap_or_default(),
                    "state": view.state_label,
                    "enabled": view.enabled,
                    "trust": view.trust_label,
                    "source": view.source.kind.words(),
                    "capabilities": capabilities,
                    "python": python,
                    "compatibility": compatibility,
                    "contributions": held,
                    "problem": view.problem.as_ref().map(|r| r.message.clone()),
                })
            })
            .collect();
        json!({ "extensions": list })
    }
}
