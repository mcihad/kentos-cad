//! A layer's Görünüş ▸.

use super::*;

impl App {
    /// Görünüş ▸: the layer's colour, line type and weight, and what a change would
    /// reach.
    pub(super) fn layer_look_menu(&self, node: &LayerNode) -> Menu<Message> {
        let icon = |name: &str| crate::icons::from_web(Some(name));
        Menu::new()
            .submenu("Renk", self.layer_colors(node))
            .icon(icon("color"))
            .submenu("Çizgi tipi", self.layer_line_types(node))
            .icon(icon("lineType"))
            .submenu("Kalınlık", self.layer_weights(node))
            .icon(icon("lineWeight"))
            .submenu("Saydamlık", self.layer_transparencies(node))
            .icon(icon("viewTransparency"))
            // Değişikliğin etkisi (docs/adr/0314 §4): what a change of its look would reach.
            .separator()
            .item(
                "Değişikliğin etkisi…",
                crate::style_impact::msg(crate::style_impact::Event::Open(
                    kentos_commands::ImpactTarget::Layer,
                    node.id.clone(),
                )),
            )
            .icon(icon("styleImpact"))
    }

    /// The line types: the built-in ones, the project's, and their window.
    pub(crate) fn layer_line_types(&self, node: &LayerNode) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let style = &node.style;
        // One of each group.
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
        };
        types
            .separator()
            .item("Çizgi tipleri…", Some(Message::Run("lineTypes.manage")))
    }

    /// The weights: the drawing's default, the pens and the series.
    pub(crate) fn layer_weights(&self, node: &LayerNode) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let style = &node.style;
        // The shared list (docs/adr/9369): the project's pens, the series, DXF's others and Diğer….
        let pens = self
            .document
            .as_ref()
            .map(|d| d.settings().pens.clone())
            .unwrap_or_default();
        let look = |change: fn(&mut LayersEdit)| {
            let mut input = LayersEdit::new(LayerEditOperation::Style);
            input.layer = Some(id.clone());
            change(&mut input);
            event(Event::Edit(Box::new(input)))
        };
        // Varsayılan is not 0,25 mm chosen by hand, though drawn alike (docs/adr/9507 §5).
        let default = Menu::new()
            .radio(
                "Varsayılan",
                style.default_weight(),
                look(|i| i.line_weight_default = true),
            )
            .separator();
        crate::ribbon_panels::weights::weight_items(
            default,
            &pens,
            (!style.default_weight()).then_some(style.line_weight),
            |w| event(Event::LineWeight(id.clone(), w)),
            Some(Message::WeightAsk(crate::weight_ask::Event::Open(
                crate::weight_ask::Target::Layer(id.clone()),
                Some(style.line_weight),
            ))),
        )
    }

    /// The transparencies.
    pub(crate) fn layer_transparencies(&self, node: &LayerNode) -> Menu<Message> {
        let id = node.id.clone();
        let event = |e: Event| Message::Cad(crate::cad::Event::Layer(e));
        let style = &node.style;
        // Tenths, as a transparency is asked for; one between them is the one in use alone.
        let now = style.transparency.unwrap_or(0.0);
        let own = (now * 10.0).fract() != 0.0;
        let steps = (0..=9u8).map(|n| f64::from(n) / 10.0);
        steps
            .chain(own.then_some(now))
            .fold(Menu::new(), |menu, t| {
                let mut input = LayersEdit::new(LayerEditOperation::Style);
                input.layer = Some(id.clone());
                input.transparency = Some(t);
                let words = if t == 0.0 {
                    "Saydam değil".to_owned()
                } else {
                    format!("%{}", (t * 100.0).round())
                };
                menu.radio(words, t == now, event(Event::Edit(Box::new(input))))
            })
    }
}
