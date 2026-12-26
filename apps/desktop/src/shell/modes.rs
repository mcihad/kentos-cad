//! The ribbon's tabs in sight: the chosen one, and the one a selection opens by its objects' kinds (docs/adr/0622 §4).

use crate::app::App;
use crate::catalog::{Tab, catalog};

/// The contextual tab a selection opened, by what it was worked out from: the
/// drawing's session, the selection's change count and the drawing's (docs/adr/0622 §4).
pub(crate) type SelectionTab = (u64, u64, u64, Option<&'static str>);

impl App {
    /// The ribbon's tabs.
    pub(crate) fn ribbon_tabs(&self) -> impl Iterator<Item = &'static Tab> {
        catalog().tabs().filter(|t| !t.contextual)
    }

    /// The contextual tabs, shown while something is selected.
    pub(crate) fn contextual_tabs(&self) -> impl Iterator<Item = &'static Tab> {
        catalog().contextual()
    }

    /// The contextual tab the selection opens (docs/adr/0622 §4): its
    /// objects' kind's (Çizgi, Alan, Duvar …), Seçim for a mixed selection;
    /// none without a selection. Kept until the selection or the drawing changes.
    pub fn selection_tab(&self) -> Option<&'static Tab> {
        let doc = self.document.as_ref()?;
        if self.selection.is_empty() {
            return None;
        }
        let key = (
            doc.session,
            self.selection.version(),
            doc.model.generation(),
        );
        let id = match self.selection_tab_cache.get() {
            Some((s, v, g, id)) if (s, v, g) == key => id,
            _ => {
                let mut kinds: Vec<&'static str> = Vec::new();
                for slot in self.selection.ids() {
                    if let Some(e) = doc.model.get(*slot) {
                        // An open elliptical arc opens the curves' tab (UR-007).
                        let kind = crate::selection_fit::tab_kind(e);
                        if !kinds.contains(&kind) {
                            kinds.push(kind);
                        }
                    }
                }
                let id = catalog().contextual_for(&kinds).map(|t| t.id);
                self.selection_tab_cache
                    .set(Some((key.0, key.1, key.2, id)));
                id
            }
        };
        let id = id?;
        self.contextual_tabs().find(|t| t.id == id)
    }

    /// The selection tab's name: the line tab, which several kinds share, by the kind when every selected object is
    /// one kind (a lone arc's tab says Yay, not Çizgi); every other tab by its own name.
    pub(crate) fn selection_tab_label(&self, tab: &'static Tab) -> &'static str {
        if tab.id != "ctx.line" {
            return tab.label;
        }
        let Some(doc) = self.document.as_ref() else {
            return tab.label;
        };
        let mut names = self
            .selection
            .ids()
            .iter()
            .filter_map(|s| doc.model.get(*s))
            .map(kentos_interaction::data_search::kind_name);
        match names.next() {
            Some(first) if names.all(|n| n == first) => first,
            _ => tab.label,
        }
    }

    /// After a message: a selection made or changed brings its tab to the
    /// front (docs/adr/0622 §4), one cleared
    /// takes it away and the chosen tab shows again.
    pub fn follow_selection_tab(&mut self) {
        let stamp = self
            .document
            .as_ref()
            .map(|d| (d.session, self.selection.version()));
        if stamp == self.ribbon_follows {
            return;
        }
        self.ribbon_follows = stamp;
        let follow =
            self.settings.effective("drafting.contextualTabs") != serde_json::Value::Bool(false);
        if self.selection.is_empty() {
            self.ribbon_context = false;
        } else if follow && self.regular_tab() == self.starting_tab() && self.selection_leads() {
            // Only over the starting tab (UR-010): a tab the user opened keeps the front, so its buttons stay where
            // they were seen; the selection's tab shows beside it, its colour marking it, one click away.
            self.ribbon_context = true;
        }
    }

    /// Whether the selection's tab comes to the front by itself (docs/adr/9504): for a hatch, a picture and Mimari's
    /// objects, whose tools are only there. Lines, texts and the other drawing objects keep Giriş, where a CAD user
    /// looks for their tools; their tab shows beside it.
    fn selection_leads(&self) -> bool {
        self.selection_tab().is_some_and(|t| {
            !matches!(
                t.id,
                "selection"
                    | "ctx.point"
                    | "ctx.line"
                    | "ctx.area"
                    | "ctx.text"
                    | "ctx.dimension"
                    | "ctx.leader"
                    | "ctx.block"
                    | "ctx.table"
            )
        })
    }

    /// The tab the ribbon starts on: the first.
    fn starting_tab(&self) -> &'static str {
        self.ribbon_tabs().next().map_or("home", |t| t.id)
    }

    /// The tab shown: the going work's own (cad/activity.rs), else the selection's contextual tab while it is open and
    /// something is selected, else the chosen tab ([`App::regular_tab`]).
    pub(crate) fn shown_tab(&self) -> &'static str {
        if let Some(activity) = self.activity_shown() {
            return activity.tab();
        }
        if self.ribbon_context
            && let Some(tab) = self.selection_tab()
        {
            return tab.id;
        }
        self.regular_tab()
    }

    /// A click on a tab: the contextual tab opens over
    /// the chosen one, which stays for when the selection is gone; another
    /// becomes the chosen one.
    pub(crate) fn choose_tab(&mut self, id: &'static str) {
        if self.choose_activity(id) {
            return;
        }
        if self.contextual_tabs().any(|t| t.id == id) {
            self.ribbon_context = self.selection_tab().is_some_and(|t| t.id == id);
        } else {
            self.tab = id;
            self.ribbon_context = false;
        }
    }

    /// The chosen tab: the chosen one, else Giriş.
    pub fn regular_tab(&self) -> &'static str {
        // An extension's tab while it is there (extensions/ribbon.rs).
        if let Some(tab) = self.extension_tab(self.tab) {
            return tab.id;
        }
        let first = self.starting_tab();
        self.ribbon_tabs()
            .find(|t| t.id == self.tab)
            .map_or(first, |t| t.id)
    }
}

#[cfg(test)]
mod tests {
    use crate::files_testing::app_with_drawing;

    #[test]
    fn contextual_cache_is_scoped_to_the_open_document() {
        let mut app = app_with_drawing();
        app.selection.set([kentos_domain::Slot(13)]);
        let tab = app.selection_tab().expect("selected hatch").id;
        let cached = app.selection_tab_cache.get().expect("cached");
        app.follow_selection_tab();
        // Back on the starting tab, where a selection's tab comes forward (UR-010).
        let start = app.starting_tab();
        app.choose_tab(start);
        assert_eq!(app.shown_tab(), start);
        // A parked drawing may have the same selection/change counters. Its session must invalidate the cache.
        app.document.as_mut().expect("open").session += 1;
        assert_eq!(app.selection_tab().expect("selected hatch").id, tab);
        assert_ne!(
            app.selection_tab_cache.get().expect("refreshed").0,
            cached.0
        );
        app.follow_selection_tab();
        assert_eq!(
            app.shown_tab(),
            tab,
            "another drawing brings its selection's tab forward"
        );
    }
}

#[cfg(test)]
mod tab_label_tests {
    /// UR-113: a lone arc's contextual tab is named Yay, a line's Çizgi; a line and an arc together the tab's own.
    #[test]
    fn the_line_tab_is_named_by_the_selected_kind() {
        let mut app = crate::files_testing::app_with_drawing();
        let doc = &mut app.document.as_mut().unwrap().model;
        let arc = doc
            .add(
                serde_json::from_value(serde_json::json!({
                    "kind": "arc", "id": 0, "layerId": "cizim", "attrs": {},
                    "c": {"x": 475.0, "y": 0.0}, "r": 10.0, "a0": 0.0, "a1": 5.0
                }))
                .unwrap(),
            )
            .expect("a slot");
        let line = doc
            .add(
                serde_json::from_value(serde_json::json!({
                    "kind": "line", "id": 0, "layerId": "cizim", "attrs": {},
                    "a": {"x": 0.0, "y": 0.0}, "b": {"x": 10.0, "y": 0.0}
                }))
                .unwrap(),
            )
            .expect("a slot");
        let label = |app: &crate::app::App| app.selection_tab().map(|t| app.selection_tab_label(t));
        app.selection.set([arc]);
        assert_eq!(label(&app), Some("Yay"));
        app.selection.set([line]);
        assert_eq!(label(&app), Some("Çizgi"));
        app.selection.set([arc, line]);
        assert_eq!(label(&app), Some("Çizgi"));
    }
}
