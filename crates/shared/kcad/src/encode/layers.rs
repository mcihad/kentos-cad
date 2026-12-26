//! The layer tree as a payload keeps it: layers with their fields, snapping and styles, the layer states, and the
//! project's line types and their pattern elements.

use super::*;

impl<'d> Encoder<'d> {
    /// The project's line types (docs/adr/0313 §1), checked whole as a reader checks them; keys in the canonical
    /// order.
    pub(super) fn line_types(
        &mut self,
        types: &'d [kentos_contracts::LineTypeDef],
    ) -> Result<(), KcadError> {
        if let Some(problem) = kentos_contracts::line_types_problem(types) {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.open(types.len(), false)?;
        for (i, t) in types.iter().enumerate() {
            self.at(Seg::Index(i), |e| {
                let n =
                    3 + usize::from(t.source.is_some()) + usize::from(!t.description.is_empty());
                e.open(n, true)?;
                // name unit (4), source (6), elements (8), description (11).
                e.key("name");
                e.text(&t.name)?;
                e.key("unit");
                e.w.text(match t.unit {
                    kentos_contracts::PatternUnit::Paper => "paper",
                    kentos_contracts::PatternUnit::Drawing => "drawing",
                });
                if let Some(source) = &t.source {
                    e.key("source");
                    e.text(source)?;
                }
                e.key("elements");
                e.at(Seg::Name("elements"), |e| {
                    e.open(t.elements.len(), false)?;
                    for (k, el) in t.elements.iter().enumerate() {
                        e.at(Seg::Index(k), |e| e.pattern_element(el))?;
                    }
                    e.close();
                    Ok(())
                })?;
                if !t.description.is_empty() {
                    e.key("description");
                    e.text(&t.description)?;
                }
                e.close();
                Ok(())
            })?;
        }
        self.close();
        Ok(())
    }

    /// A pattern's element: text (4), shape (5), length (6).
    pub(super) fn pattern_element(
        &mut self,
        el: &'d kentos_contracts::PatternElement,
    ) -> Result<(), KcadError> {
        self.open(
            1 + usize::from(el.text.is_some()) + usize::from(el.shape.is_some()),
            true,
        )?;
        if let Some(t) = &el.text {
            self.key("text");
            self.at(Seg::Name("text"), |e| {
                let place = &t.place;
                e.open(2 + place_count(place), true)?;
                e.place_xy(place)?;
                // text (4), scale style (5), upright (7), absolute rotation (8).
                e.key("text");
                e.text(&t.text)?;
                e.place_scale(place)?;
                e.key("style");
                e.text(&t.style)?;
                e.place_turn(place)?;
                e.close();
                Ok(())
            })?;
        }
        if let Some(s) = &el.shape {
            self.key("shape");
            self.at(Seg::Name("shape"), |e| {
                let place = &s.place;
                e.open(2 + place_count(place), true)?;
                e.place_xy(place)?;
                // file name (4), scale (5), upright (7), absolute rotation (8).
                e.key("file");
                e.text(&s.file)?;
                e.key("name");
                e.text(&s.name)?;
                e.place_scale(place)?;
                e.place_turn(place)?;
                e.close();
                Ok(())
            })?;
        }
        self.key("length");
        self.at(Seg::Name("length"), |e| e.float(el.length))?;
        self.close();
        Ok(())
    }

    pub(super) fn place_xy(&mut self, p: &kentos_contracts::PatternPlace) -> Result<(), KcadError> {
        if p.x != 0.0 {
            self.key("x");
            self.at(Seg::Name("x"), |e| e.float(p.x))?;
        }
        if p.y != 0.0 {
            self.key("y");
            self.at(Seg::Name("y"), |e| e.float(p.y))?;
        }
        Ok(())
    }

    pub(super) fn place_scale(
        &mut self,
        p: &kentos_contracts::PatternPlace,
    ) -> Result<(), KcadError> {
        if p.scale != 1.0 {
            self.key("scale");
            self.at(Seg::Name("scale"), |e| e.float(p.scale))?;
        }
        Ok(())
    }

    pub(super) fn place_turn(
        &mut self,
        p: &kentos_contracts::PatternPlace,
    ) -> Result<(), KcadError> {
        if p.upright {
            self.key("upright");
            self.w.bool(true);
        }
        if p.absolute {
            self.key("absolute");
            self.w.bool(true);
        }
        if p.rotation != 0.0 {
            self.key("rotation");
            self.at(Seg::Name("rotation"), |e| e.float(p.rotation))?;
        }
        Ok(())
    }

    /// The layer states (docs/adr/0177 §4), checked whole as a reader checks
    /// them: `id`, `name`, `nodes`; a node's `node`, `style`, `locked`, `visible`.
    pub(super) fn layer_states(&mut self, states: &'d [LayerState]) -> Result<(), KcadError> {
        if let Some(problem) = layer_states_problem(states) {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.open(states.len(), false)?;
        for (i, state) in states.iter().enumerate() {
            self.at(Seg::Index(i), |e| {
                e.open(3, true)?;
                e.key("id");
                e.text(&state.id)?;
                e.key("name");
                e.text(&state.name)?;
                e.key("nodes");
                e.at(Seg::Name("nodes"), |e| {
                    e.open(state.nodes.len(), false)?;
                    for (j, node) in state.nodes.iter().enumerate() {
                        e.at(Seg::Index(j), |e| e.layer_state_node(node))?;
                    }
                    e.close();
                    Ok(())
                })?;
                e.close();
                Ok(())
            })?;
        }
        self.close();
        Ok(())
    }

    pub(super) fn layer_state_node(&mut self, n: &'d LayerStateNode) -> Result<(), KcadError> {
        self.open(
            2 + usize::from(n.style.is_some())
                + usize::from(n.locked.is_some())
                + usize::from(n.frozen.is_some())
                + usize::from(n.plot.is_some()),
            true,
        )?;
        self.key("node");
        self.text(&n.node)?;
        // Schema 55 (docs/adr/0311 §3): its freeze and printing.
        if let Some(plot) = n.plot {
            self.key("plot");
            self.w.bool(plot);
        }
        if let Some(style) = &n.style {
            self.key("style");
            self.at(Seg::Name("style"), |e| e.layer_style(style))?;
        }
        if let Some(frozen) = n.frozen {
            self.key("frozen");
            self.w.bool(frozen);
        }
        if let Some(locked) = n.locked {
            self.key("locked");
            self.w.bool(locked);
        }
        self.key("visible");
        self.w.bool(n.visible);
        self.close();
        Ok(())
    }

    // ── The layer tree ──────────────────────────────────────────────────

    pub(super) fn layers(&mut self, nodes: &'d [LayerNode]) -> Result<(), KcadError> {
        self.open(nodes.len(), false)?;
        for (i, n) in nodes.iter().enumerate() {
            self.at(Seg::Index(i), |e| e.layer(n))?;
        }
        self.close();
        Ok(())
    }

    pub(super) fn layer(&mut self, n: &'d LayerNode) -> Result<(), KcadError> {
        let fields = !n.fields.is_empty();
        self.open(
            8 + usize::from(n.snap.is_some())
                + usize::from(fields)
                + usize::from(n.plot == Some(false))
                + usize::from(n.frozen == Some(true))
                + usize::from(n.geometry.is_some())
                + usize::from(n.derivation.is_some())
                + usize::from(n.description.is_some())
                + usize::from(n.viewport_frozen.is_some()),
            true,
        )?;
        // id (2), name plot snap type (4), style (5), fields frozen locked (6), visible (7), children expanded
        // geometry (8), derivation (10), description (11), viewportFrozen (14).
        self.key("id");
        self.at(Seg::Name("id"), |e| e.text(&n.id))?;
        self.key("name");
        self.at(Seg::Name("name"), |e| e.text(&n.name))?;
        // Yazdır (docs/adr/0260 §4): only `false` is written.
        match n.plot {
            Some(false) => {
                self.key("plot");
                self.w.bool(false);
            }
            Some(true) => {
                return Err(self.fail(
                    Code::BadValue,
                    "plot yalnız false yazılır; yazdırılan katmanda alan yoktur",
                ));
            }
            None => {}
        }
        if let Some(snap) = &n.snap {
            self.key("snap");
            self.at(Seg::Name("snap"), |e| e.layer_snap(n.kind, snap))?;
        }
        self.key("type");
        self.w.text(match n.kind {
            LayerNodeType::Group => "group",
            LayerNodeType::Layer => "layer",
        });
        self.key("style");
        self.at(Seg::Name("style"), |e| e.layer_style(&n.style))?;
        if fields {
            self.key("fields");
            self.at(Seg::Name("fields"), |e| e.layer_fields(n.kind, &n.fields))?;
        }
        // Dondur (docs/adr/0311 §1): only `true` is written.
        match n.frozen {
            Some(true) => {
                self.key("frozen");
                self.w.bool(true);
            }
            Some(false) => {
                return Err(self.fail(
                    Code::BadValue,
                    "frozen yalnız true yazılır; çözülmüş katmanda alan yoktur",
                ));
            }
            None => {}
        }
        self.key("locked");
        self.w.bool(n.locked);
        self.key("visible");
        self.w.bool(n.visible);
        self.key("children");
        self.at(Seg::Name("children"), |e| e.layers(&n.children))?;
        self.key("expanded");
        self.w.bool(n.expanded);
        // Schema 102 (docs/adr/0622 §5): what the layer holds; a group holds no type.
        if let Some(g) = n.geometry {
            if n.kind == LayerNodeType::Group {
                return Err(self.fail(
                    Code::BadValue,
                    "grubun türü olmaz; nokta, çizgi, alan ya da açıklama yalnız katmanın türüdür",
                ));
            }
            self.key("geometry");
            self.at(Seg::Name("geometry"), |e| {
                e.text(match g {
                    kentos_contracts::LayerGeometry::Point => "point",
                    kentos_contracts::LayerGeometry::Line => "line",
                    kentos_contracts::LayerGeometry::Area => "area",
                    kentos_contracts::LayerGeometry::Annotation => "annotation",
                })
            })?;
        }
        // Schema 106: what a processing tool made the layer from, as its JSON.
        if let Some(d) = &n.derivation {
            self.key("derivation");
            self.at(Seg::Name("derivation"), |e| {
                if n.kind == LayerNodeType::Group {
                    return Err(e.fail(
                        Code::BadValue,
                        "grubun türetim kaydı olmaz; yalnız katmanın olur",
                    ));
                }
                if let Some(problem) = kentos_contracts::derivation_problem(d) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(d)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // The extension `kentos.layer-properties` (docs/adr/9507 §7).
        if let Some(text) = &n.description {
            self.key("description");
            self.at(
                Seg::Name("description"),
                |e| match kentos_contracts::layer_description_problem(text) {
                    Some(problem) => Err(e.fail(Code::BadValue, &problem)),
                    None => e.text(text),
                },
            )?;
        }
        if let Some(frozen) = n.viewport_frozen {
            if !frozen {
                return Err(self.fail(
                    Code::BadValue,
                    "viewportFrozen yalnız true yazılır; öbür katmanda alan yoktur",
                ));
            }
            self.key("viewportFrozen");
            self.w.bool(true);
        }
        self.close();
        Ok(())
    }

    /// A layer's own snapping (docs/adr/0163 §4): `off` or `kinds`, on a layer only.
    pub(super) fn layer_snap(
        &mut self,
        kind: LayerNodeType,
        snap: &'d LayerSnap,
    ) -> Result<(), KcadError> {
        if kind == LayerNodeType::Group {
            return Err(self.fail(
                Code::BadValue,
                "grubun keneti yazılmaz; kenet yalnız katmanındır",
            ));
        }
        if let Some(problem) = snap.problem() {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.open(1, true)?;
        match &snap.kinds {
            None => {
                self.key("off");
                self.w.bool(true);
            }
            Some(kinds) => {
                self.key("kinds");
                self.open(kinds.len(), false)?;
                for (i, k) in kinds.iter().enumerate() {
                    self.at(Seg::Index(i), |e| e.text(k))?;
                }
                self.close();
            }
        }
        self.close();
        Ok(())
    }

    /// A layer's fields, on a layer only, checked whole.
    pub(super) fn layer_fields(
        &mut self,
        kind: LayerNodeType,
        fields: &'d [LayerField],
    ) -> Result<(), KcadError> {
        if kind == LayerNodeType::Group {
            return Err(self.fail(
                Code::BadValue,
                "grubun alanları yazılmaz; alanlar yalnız katmanındır",
            ));
        }
        if let Some(problem) = layer_fields_problem(fields) {
            return Err(self.fail(Code::BadValue, &problem));
        }
        self.open(fields.len(), false)?;
        for (i, f) in fields.iter().enumerate() {
            self.at(Seg::Index(i), |e| e.layer_field(f))?;
        }
        self.close();
        Ok(())
    }

    /// A field: max, min (3), kind, name (4), alias, scale (5), length,
    /// values (6), default (7), multiple, required (8); only what it has.
    pub(super) fn layer_field(&mut self, f: &'d LayerField) -> Result<(), KcadError> {
        let n = 2
            + usize::from(f.id.is_some())
            + usize::from(f.max.is_some())
            + usize::from(f.min.is_some())
            + usize::from(f.alias.is_some())
            + usize::from(f.scale.is_some())
            + usize::from(f.length.is_some())
            + usize::from(f.values.is_some())
            + usize::from(f.default.is_some())
            + usize::from(f.multiple)
            + usize::from(f.required)
            + usize::from(f.min_exclusive)
            + usize::from(f.max_exclusive)
            + usize::from(f.unit.is_some())
            + usize::from(f.withheld);
        self.open(n, true)?;
        if let Some(id) = &f.id {
            self.key("id");
            self.at(Seg::Name("id"), |e| e.text(id))?;
        }
        if let Some(max) = &f.max {
            self.key("max");
            self.at(Seg::Name("max"), |e| e.text(max))?;
        }
        if let Some(min) = &f.min {
            self.key("min");
            self.at(Seg::Name("min"), |e| e.text(min))?;
        }
        self.key("kind");
        self.w.text(f.kind.name());
        self.key("name");
        self.at(Seg::Name("name"), |e| e.text(&f.name))?;
        // Schema 72: the unit, in the keys' canonical order.
        if let Some(unit) = &f.unit {
            self.key("unit");
            self.at(Seg::Name("unit"), |e| e.text(unit))?;
        }
        if let Some(alias) = &f.alias {
            self.key("alias");
            self.at(Seg::Name("alias"), |e| e.text(alias))?;
        }
        if let Some(scale) = f.scale {
            self.key("scale");
            self.w.uint(u64::from(scale));
        }
        if let Some(length) = f.length {
            self.key("length");
            self.w.uint(u64::from(length));
        }
        if let Some(values) = &f.values {
            self.key("values");
            self.at(Seg::Name("values"), |e| {
                e.open(values.len(), false)?;
                for (i, c) in values.iter().enumerate() {
                    e.at(Seg::Index(i), |e| {
                        e.open(
                            2 + usize::from(c.retired) + usize::from(c.description.is_some()),
                            true,
                        )?;
                        // code (4), label (5), retired (7), description (11).
                        e.key("code");
                        e.at(Seg::Name("code"), |e| e.text(&c.code))?;
                        e.key("label");
                        e.at(Seg::Name("label"), |e| e.text(&c.label))?;
                        if c.retired {
                            e.key("retired");
                            e.w.bool(true);
                        }
                        if let Some(d) = &c.description {
                            e.key("description");
                            e.at(Seg::Name("description"), |e| e.text(d))?;
                        }
                        e.close();
                        Ok(())
                    })?;
                }
                e.close();
                Ok(())
            })?;
        }
        if let Some(default) = &f.default {
            self.key("default");
            self.at(Seg::Name("default"), |e| e.text(default))?;
        }
        if f.multiple {
            self.key("multiple");
            self.w.bool(true);
        }
        if f.required {
            self.key("required");
            self.w.bool(true);
        }
        // Schema 107: its values do not leave the drawing.
        if f.withheld {
            self.key("withheld");
            self.w.bool(true);
        }
        if f.max_exclusive {
            self.key("maxExclusive");
            self.w.bool(true);
        }
        if f.min_exclusive {
            self.key("minExclusive");
            self.w.bool(true);
        }
        self.close();
        Ok(())
    }

    pub(super) fn layer_style(&mut self, s: &'d LayerStyle) -> Result<(), KcadError> {
        let n = 3
            + usize::from(s.line_pattern.is_some())
            + usize::from(s.fill.is_some())
            + usize::from(s.point.is_some())
            + usize::from(s.pick_interior.is_some())
            + usize::from(s.transparency.is_some())
            + usize::from(s.default_weight());
        self.open(n, true)?;
        // fill (4), color point (5), lineType (8), lineWeight (10), linePattern (11), pickInterior transparency (12),
        // lineWeightDefault (17).
        if let Some(fill) = &s.fill {
            self.key("fill");
            self.at(Seg::Name("fill"), |e| e.text(fill))?;
        }
        self.key("color");
        self.at(Seg::Name("color"), |e| e.text(&s.color))?;
        if let Some(p) = &s.point {
            self.key("point");
            self.at(Seg::Name("point"), |e| {
                e.open(2, true)?;
                e.key("size");
                e.at(Seg::Name("size"), |e| e.float(p.size))?;
                e.key("symbol");
                e.w.text(point_symbol(p.symbol));
                e.close();
                Ok(())
            })?;
        }
        self.key("lineType");
        self.w.text(line_type(s.line_type));
        self.key("lineWeight");
        self.at(Seg::Name("lineWeight"), |e| e.float(s.line_weight))?;
        if let Some(pattern) = &s.line_pattern {
            self.key("linePattern");
            self.at(Seg::Name("linePattern"), |e| e.text(pattern))?;
        }
        if let Some(pick) = s.pick_interior {
            self.key("pickInterior");
            self.w.bool(pick);
        }
        // The extension `kentos.layer-properties` (docs/adr/9507 §5, §7).
        if let Some(t) = s.transparency {
            if let Some(problem) = kentos_contracts::layer_style_problem(s) {
                return Err(self.fail(Code::BadValue, &problem));
            }
            self.key("transparency");
            self.at(Seg::Name("transparency"), |e| e.float(t))?;
        }
        if s.default_weight() {
            self.key("lineWeightDefault");
            self.w.bool(true);
        }
        self.close();
        Ok(())
    }
}
