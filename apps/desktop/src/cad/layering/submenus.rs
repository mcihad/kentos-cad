//! A layer's Görünüş ▸ (docs/adr/0213): each entry where the module and the layer's kind have it
//! (layer_entries.rs, docs/adr/9195 §5).

use super::*;
use crate::layer_entries::LayerKind;

impl App {
    /// Görünüş ▸: the layer's colour, line type and weight, and what a change would
    /// reach; each where the module and the layer's `kind` have it (layer_entries.rs).
    pub(super) fn layer_look_menu(&self, node: &LayerNode, kind: LayerKind) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let icon = |name: &str| crate::icons::from_web(Some(name));
        let has = |entry| self.layer_entry_on(entry, kind);
        let style = &node.style;
        let mut menu = Menu::new();
        if has(LayerEntry::Color) {
            menu = menu
                .submenu("Renk", self.layer_colors(node))
                .icon(icon("color"));
        }
        if has(LayerEntry::LineType) {
            // One of each group, as the web's radio items.
            let types = LINE_TYPES.iter().fold(Menu::new(), |menu, (t, name)| {
                menu.radio(
                    *name,
                    style.line_pattern.is_none() && style.line_type == *t,
                    event(Event::LineType(id.clone(), *t)),
                )
            });
            // The project's types with patterns (docs/adr/0313 §7).
            let patterns = self
                .document
                .as_ref()
                .map(|d| d.model.settings().line_types.clone())
                .unwrap_or_default();
            let types = if patterns.is_empty() {
                types
            } else {
                patterns.iter().fold(types.separator(), |menu, t| {
                    menu.radio(
                        t.name.clone(),
                        style
                            .line_pattern
                            .as_deref()
                            .is_some_and(|p| kentos_commands::same_line_type_name(p, &t.name)),
                        event(Event::LinePattern(id.clone(), t.name.clone())),
                    )
                })
            }
            .separator()
            .item("Çizgi tipleri…", Some(Message::Run("lineTypes.manage")));
            menu = menu.submenu("Çizgi tipi", types).icon(icon("lineType"));
        }
        if has(LayerEntry::LineWeight) {
            // The shared list (docs/adr/9369): the project's pens, the series, DXF's others and Diğer….
            let pens = self
                .document
                .as_ref()
                .map(|d| d.settings().pens.clone())
                .unwrap_or_default();
            let weights = crate::ribbon_panels::weights::weight_items(
                Menu::new(),
                &pens,
                Some(style.line_weight),
                |w| event(Event::LineWeight(id.clone(), w)),
                Some(Message::WeightAsk(crate::weight_ask::Event::Open(
                    crate::weight_ask::Target::Layer(id.clone()),
                    Some(style.line_weight),
                ))),
            );
            menu = menu.submenu("Kalınlık", weights).icon(icon("lineWeight"));
        }
        menu = menu.separator();
        // Değişikliğin etkisi (docs/adr/0314 §4): what a change of its look would reach.
        if has(LayerEntry::Impact) {
            menu = menu
                .separator()
                .item(
                    "Değişikliğin etkisi…",
                    crate::style_impact::msg(crate::style_impact::Event::Open(
                        kentos_commands::ImpactTarget::Layer,
                        id,
                    )),
                )
                .icon(icon("styleImpact"));
        }
        menu
    }
}
