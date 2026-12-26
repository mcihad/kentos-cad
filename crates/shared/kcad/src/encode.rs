//! Document schemas 2 to 6 written from the contract (docs/specs/kcad-v2.md
//! §6) in KentOS CBOR profile 1: the oldest schema that holds what the drawing
//! has (`schema_of`). The writer keeps the rules the reader enforces, so it
//! never writes a file a reader refuses: finite floats, the length and depth
//! limits, unique non-nil ids, no holes on a polyline,
//! the block rules (`kentos_contracts::blocks`); otherwise it stops with the
//! place and the reason.
//!
//! Keys are written in their encoded order (RFC 8949 §4.2.1): by hand in the
//! maps whose keys are fixed, sorted per object for the objects, whose fields
//! depend on the kind; the reader checks that order, and the fixtures hold the
//! bytes the independent Python writer gives. The objects are written in
//! `objects.rs`, the block definitions in `blocks.rs`, the enumerations'
//! names in `names.rs`.

mod arch_maps;
mod arrays;
mod attachments;
mod blocks;
mod crs;
mod names;
mod objects;
mod requests;
mod sheets;
mod styles;
mod ucs;
mod variables;
mod views;

use kentos_contracts::{
    AnnotationHeights, AnnotationKind, DOCUMENT_FORMAT, DOCUMENT_VERSION, DOCUMENT_VERSION_2,
    DimensionStyle, DimensionStyleDef, DocumentSnapshotV2, Entity, HeightKind, HeightReference,
    LayerField, LayerNode, LayerNodeType, LayerSnap, LayerState, LayerStateNode, LayerStyle,
    LengthStyle, MigrationSource, ProjectSettings, Vec2, Workspace, layer_fields_problem,
    layer_states_problem,
};
use serde_json::Value;

use crate::cbor::{MAX_DEPTH, MAX_ITEMS, MAX_STRING, Seg, Writer, key_order, render};
use crate::error::{Code, KcadError};
use crate::watch::{Step, Watch, report};
use crate::{
    ModuleVersions, SCHEMA_WITH_ANNOTATION, SCHEMA_WITH_ARRAYS, SCHEMA_WITH_ATTACHMENTS,
    SCHEMA_WITH_BLOCKS, SCHEMA_WITH_CUSTOM_CRS, SCHEMA_WITH_DIMENSION_REFS, SCHEMA_WITH_DIMENSIONS,
    SCHEMA_WITH_DRAWING_UNIT, SCHEMA_WITH_ELEVATIONS, SCHEMA_WITH_HATCH_PATTERNS,
    SCHEMA_WITH_IMAGES, SCHEMA_WITH_IMPERIAL, SCHEMA_WITH_LAYER_FIELDS, SCHEMA_WITH_LAYER_SNAP,
    SCHEMA_WITH_LAYER_STATES, SCHEMA_WITH_LEADERS, SCHEMA_WITH_LINE_PARTS,
    SCHEMA_WITH_LINE_WEIGHTS, SCHEMA_WITH_LINKED_TEXTS, SCHEMA_WITH_LOOK, SCHEMA_WITH_NURBS,
    SCHEMA_WITH_PARAGRAPHS, SCHEMA_WITH_PARTS, SCHEMA_WITH_POLYLINE_EXTRAS, SCHEMA_WITH_REQUESTS,
    SCHEMA_WITH_SHEETS, SCHEMA_WITH_STYLES, SCHEMA_WITH_SUBREF_EXTRAS, SCHEMA_WITH_TABLES,
    SCHEMA_WITH_TEXT_EXTRAS, SCHEMA_WITH_TEXT_PATHS, SCHEMA_WITH_UCS, SCHEMA_WITH_VARIABLES,
    SCHEMA_WITH_VIEWS,
};
use names::{
    angle_unit, area_unit, drawing_font, drawing_unit, length_style, line_type, point_symbol,
    workspace,
};

/// The required extensions a drawing's payload uses (spec §3.6.1), for its header: `kentos.pens` when the project names
/// a pen (docs/adr/9369), `kentos.symbol-places` when a point has its own symbol size (docs/adr/9377),
/// `kentos.symbol-of` when a point's symbol reads another object (docs/adr/9378), `kentos.hatch-backgrounds` when a
/// hatch has a background (docs/adr/9382), `kentos.hatch-tiles` when a hatch or a project pattern is a tile pattern
/// (docs/adr/9388), `kentos.hatch-pattern-categories` when a project pattern has a category (docs/adr/9389),
/// `kentos.annotative-inserts` when an insert has scales (docs/adr/9385), `kentos.working-elevation` when the project
/// names its working elevation (docs/adr/9407 §4), `kentos.attribute-looks` when an insert writes an attribute its own
/// way (docs/adr/9510), `kentos.layer-properties`
/// when a layer or an object has what it brings (docs/adr/9507); none otherwise, so every other drawing's bytes are as
/// before.
pub(crate) fn extensions(doc: &DocumentSnapshotV2, objects: Objs<'_>) -> Vec<&'static str> {
    let mut out = Vec::new();
    if !doc.settings.pens.is_empty() {
        out.push(crate::header::PENS);
    }
    // A point's own symbol size and turn (docs/adr/9377), in the drawing or a block definition.
    let placed = |e: &Entity| e.base().look.symbol_place.is_some();
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(placed))
        || doc.blocks.iter().any(|b| b.entities.iter().any(placed))
    {
        out.push(crate::header::SYMBOL_PLACES);
    }
    // A point whose symbol reads another object's attributes (docs/adr/9378): the drawing's only.
    let bound = |e: &Entity| e.base().look.symbol_of.is_some();
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(bound)) {
        out.push(crate::header::SYMBOL_OF);
    }
    // A hatch with a background, the drawing's or a block's (docs/adr/9382).
    let filled = |e: &Entity| e.base().look.background.is_some();
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(filled))
        || doc.blocks.iter().any(|b| b.entities.iter().any(filled))
    {
        out.push(crate::header::HATCH_BACKGROUNDS);
    }
    // A tile pattern (docs/adr/9388): a hatch's, the drawing's or a block's, or one of the project's patterns.
    let tiled = |e: &Entity| matches!(e, Entity::Hatch(h) if h.pattern.tile.is_some());
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(tiled))
        || doc.blocks.iter().any(|b| b.entities.iter().any(tiled))
        || doc.settings.hatch_patterns.iter().any(|d| d.tile.is_some())
    {
        out.push(crate::header::HATCH_TILES);
    }
    // A project pattern's category (docs/adr/9389).
    if doc
        .settings
        .hatch_patterns
        .iter()
        .any(|d| d.category.is_some())
    {
        out.push(crate::header::PATTERN_CATEGORIES);
    }
    // An insert with scales (docs/adr/9385).
    let scaled = |e: &Entity| matches!(e, Entity::Insert(i) if i.annotative.is_some());
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(scaled))
        || doc.blocks.iter().any(|b| b.entities.iter().any(scaled))
    {
        out.push(crate::header::ANNOTATIVE_INSERTS);
    }
    if doc.settings.working_elevation.is_some() {
        out.push(crate::header::WORKING_ELEVATION);
    }
    // A plane's Z, a spline's or a NURBS curve's Zs (docs/adr/9407 decision 18), the drawing's or a block's.
    let raised = |e: &Entity| {
        e.plane_z().is_some()
            || match e {
                Entity::Spline(s) => s.zs.is_some(),
                Entity::Nurbs(n) => n.zs.is_some() || n.fit_zs.is_some(),
                _ => false,
            }
    };
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(raised))
        || doc.blocks.iter().any(|b| b.entities.iter().any(raised))
    {
        out.push(crate::header::XYZ);
    }
    // An insert with attributes written its own way (docs/adr/9510), the drawing's or a block's.
    let own = |e: &Entity| matches!(e, Entity::Insert(i) if !i.attribute_looks.is_empty());
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(own))
        || doc.blocks.iter().any(|b| b.entities.iter().any(own))
    {
        out.push(crate::header::ATTRIBUTE_LOOKS);
    }
    if doc.settings.attribute_display.is_some() {
        out.push(crate::header::ATTRIBUTE_DISPLAY);
    }
    if !doc.settings.groups.is_empty() {
        out.push(crate::header::GROUPS);
    }
    // A layer's description, freeze in new viewports, transparency or default weight, a layer state's, or an object's
    // default weight, the drawing's or a block's (docs/adr/9507).
    let default = |e: &Entity| {
        let b = e.base();
        kentos_contracts::default_weight(&b.look, b.line_weight)
    };
    let styled = |s: &kentos_contracts::LayerStyle| s.default_weight() || s.transparency.is_some();
    if doc.layers.iter().any(layer_properties)
        || doc
            .settings
            .layer_states
            .iter()
            .flat_map(|s| &s.nodes)
            .any(|n| n.style.as_ref().is_some_and(styled))
        || (0..objects.len()).any(|i| objects.get(i).is_some_and(default))
        || doc.blocks.iter().any(|b| b.entities.iter().any(default))
    {
        out.push(crate::header::LAYER_PROPERTIES);
    }
    // A dimension's or a dimension style's decimal comma or angle's decimals (docs/adr/9517).
    let marks = |o: &Option<Box<kentos_contracts::DimensionOptions>>| {
        o.as_deref().is_some_and(|o| o.has_number_marks())
    };
    let numbered = |e: &Entity| matches!(e, Entity::Dimension(d) if marks(&d.look.options));
    if (0..objects.len()).any(|i| objects.get(i).is_some_and(numbered))
        || doc.blocks.iter().any(|b| b.entities.iter().any(numbered))
        || doc
            .settings
            .dimension_styles
            .iter()
            .any(|s| marks(&s.options))
    {
        out.push(crate::header::DIMENSION_NUMBERS);
    }
    out
}

/// Whether a node or one under it has what `kentos.layer-properties` brings.
fn layer_properties(n: &kentos_contracts::LayerNode) -> bool {
    n.description.is_some()
        || n.viewport_frozen.is_some()
        || n.style.transparency.is_some()
        || n.style.default_weight()
        || n.children.iter().any(layer_properties)
}

/// The payload of a drawing; `watch` hears the objects as they are written
/// and may stop the writing (docs/adr/0030).
pub(crate) fn payload(
    doc: &DocumentSnapshotV2,
    objects: Objs<'_>,
    watch: &mut dyn Watch,
) -> Result<Vec<u8>, KcadError> {
    let mut e = Encoder {
        w: Writer::default(),
        path: Vec::with_capacity(16),
        depth: 0,
        watch,
        objs: objects,
    };
    e.root(doc)?;
    Ok(e.w.out)
}

/// The module versions a document needs (`modules`, schema 254). A module's new data raises its own version here and in
/// its reader's `MODULE_VERSIONS`; the document schema stays (docs/adr/8054 §10).
fn modules_of(doc: &DocumentSnapshotV2, objects: Objs<'_>) -> ModuleVersions {
    let mut out = ModuleVersions::default();
    // Architecture 1 (docs/adr/8068): fire resistance, exit roles, strengths, the building's performance; 2
    // (docs/adr/8070 §5): a block card's building element; 3 (§7) a curtain wall; 4 (§8) a post, a rail, a column's
    // own height; 5 (§10) a covering; 6 (§11) a beams' or coverings' schedule; 7 (docs/adr/8071 §6) a sloped slab; 8
    // (§8) a roof's layers; 9 (docs/adr/8072 §1) a building's code, use or ±0.00, a shared level.
    let arch = crate::arch_version_of(doc, objects.iter());
    if arch > 0 {
        out.modules.push(("arch".to_owned(), arch));
    }
    out
}

/// A drawing's objects as the writer reads them: the snapshot's own, or the open document's shared ones, which a save
/// does not copy (docs/adr/0654).
#[derive(Clone, Copy)]
pub(crate) enum Objs<'a> {
    Plain(&'a [Entity]),
    Shared(&'a [std::sync::Arc<Entity>]),
}

impl<'a> Objs<'a> {
    pub(crate) fn len(self) -> usize {
        match self {
            Objs::Plain(l) => l.len(),
            Objs::Shared(l) => l.len(),
        }
    }
    pub(crate) fn get(self, i: usize) -> Option<&'a Entity> {
        match self {
            Objs::Plain(l) => l.get(i),
            Objs::Shared(l) => l.get(i).map(|e| &**e),
        }
    }
    pub(crate) fn iter(self) -> impl Iterator<Item = &'a Entity> + Clone {
        (0..self.len()).filter_map(move |i| self.get(i))
    }
    /// `kentos_contracts::blocks::check` over these objects.
    fn blocks_check(
        self,
        blocks: &[kentos_contracts::BlockDefinition],
    ) -> Result<(), kentos_contracts::blocks::BlockFault> {
        match self {
            Objs::Plain(l) => kentos_contracts::blocks::check(blocks, l),
            Objs::Shared(l) => kentos_contracts::blocks::check_of(blocks, l),
        }
    }
}

struct Encoder<'d> {
    w: Writer,
    path: Vec<Seg<'d>>,
    depth: usize,
    watch: &'d mut dyn Watch,
    objs: Objs<'d>,
}

impl<'d> Encoder<'d> {
    fn fail(&self, code: Code, what: &str) -> KcadError {
        KcadError::unwritable(code, &render(&self.path), what)
    }

    /// Tells the watcher how far the writing is; stops when it says so.
    fn report(&mut self, step: Step<'_>) -> Result<(), KcadError> {
        report(self.watch, step)
    }

    fn at<T>(
        &mut self,
        seg: Seg<'d>,
        write: impl FnOnce(&mut Self) -> Result<T, KcadError>,
    ) -> Result<T, KcadError> {
        self.path.push(seg);
        let out = write(self)?;
        self.path.pop();
        Ok(out)
    }

    fn text(&mut self, s: &str) -> Result<(), KcadError> {
        if s.len() as u64 > MAX_STRING {
            return Err(self.fail(
                Code::TooLong,
                &format!("metin {} bayt, en çok {MAX_STRING} olabilir", s.len()),
            ));
        }
        self.w.text(s);
        Ok(())
    }

    fn float(&mut self, x: f64) -> Result<(), KcadError> {
        if !x.is_finite() {
            return Err(self.fail(
                Code::NonFinite,
                "sayı NaN ya da sonsuz; yalnız sonlu sayılar yazılır",
            ));
        }
        self.w.float(x);
        Ok(())
    }

    /// Opens an array or a map of `n` entries (depth and length limits).
    fn open(&mut self, n: usize, map: bool) -> Result<(), KcadError> {
        if self.depth + 1 > MAX_DEPTH {
            return Err(self.fail(
                Code::TooDeep,
                &format!("iç içe derinlik {MAX_DEPTH}'ı aşıyor"),
            ));
        }
        if n as u64 > MAX_ITEMS {
            return Err(self.fail(
                Code::TooLong,
                &format!("{n} öğe, en çok {MAX_ITEMS} olabilir"),
            ));
        }
        if map {
            self.w.map(n);
        } else {
            self.w.array(n);
        }
        self.depth += 1;
        Ok(())
    }

    fn close(&mut self) {
        self.depth -= 1;
    }

    /// A key of a map whose keys are fixed; the caller writes them in order.
    fn key(&mut self, k: &'static str) {
        self.w.text(k);
    }

    fn point(&mut self, p: &Vec2) -> Result<(), KcadError> {
        self.open(2, false)?;
        self.float(p.x)?;
        self.float(p.y)?;
        self.close();
        Ok(())
    }

    fn points(&mut self, list: &'d [Vec2]) -> Result<(), KcadError> {
        self.open(list.len(), false)?;
        for (i, p) in list.iter().enumerate() {
            self.at(Seg::Index(i), |e| e.point(p))?;
        }
        self.close();
        Ok(())
    }

    fn floats(&mut self, list: &'d [f64]) -> Result<(), KcadError> {
        self.open(list.len(), false)?;
        for (i, x) in list.iter().enumerate() {
            self.at(Seg::Index(i), |e| e.float(*x))?;
        }
        self.close();
        Ok(())
    }

    fn id(&mut self, id: &[u8; 16]) -> Result<(), KcadError> {
        if *id == [0; 16] {
            return Err(self.fail(Code::BadValue, "kimlik boş (nil) olamaz"));
        }
        self.w.bytes(id);
        Ok(())
    }

    // ── The root and the document ───────────────────────────────────────

    fn root(&mut self, doc: &'d DocumentSnapshotV2) -> Result<(), KcadError> {
        if doc.format != DOCUMENT_FORMAT || doc.version != DOCUMENT_VERSION_2 {
            return Err(self.fail(
                Code::BadValue,
                &format!(
                    "çizim {} sürüm {}; KCAD 2 yalnız {DOCUMENT_FORMAT} sürüm {DOCUMENT_VERSION_2} taşır",
                    doc.format, doc.version
                ),
            ));
        }
        self.root_with(doc, &modules_of(doc, self.objs))
    }

    /// The root with the module versions `modules` (none: the three keys of schemas 2–253). `modules` sorts before
    /// `version` and `document`, so a reader knows a newer module's data before it reads the document (§6.1).
    fn root_with(
        &mut self,
        doc: &'d DocumentSnapshotV2,
        modules: &ModuleVersions,
    ) -> Result<(), KcadError> {
        let mut schema = schema_of(doc, self.objs);
        if !modules.is_empty() {
            schema = schema.max(crate::SCHEMA_WITH_MODULE_VERSIONS);
        }
        self.open(if modules.is_empty() { 3 } else { 4 }, true)?;
        self.key("format");
        self.w.text(DOCUMENT_FORMAT);
        if !modules.is_empty() {
            self.key("modules");
            self.module_versions(modules)?;
        }
        self.key("version");
        self.w.uint(u64::from(schema));
        self.key("document");
        self.at(Seg::Name("document"), |e| e.body(doc))?;
        self.close();
        Ok(())
    }

    /// `modules`: the modules' versions, then the extensions' under `ext`, keys in canonical order (length, then bytes).
    fn module_versions(&mut self, m: &ModuleVersions) -> Result<(), KcadError> {
        let canonical = |a: &(String, u16), b: &(String, u16)| {
            (a.0.len(), a.0.as_bytes()).cmp(&(b.0.len(), b.0.as_bytes()))
        };
        let mut entries: Vec<(String, u16)> = m.modules.clone();
        let ext = !m.extensions.is_empty();
        if ext {
            // A placeholder that sorts where `ext` does; its value is the extensions' map.
            entries.push(("ext".to_owned(), 0));
        }
        entries.sort_by(canonical);
        self.open(entries.len(), true)?;
        for (key, version) in &entries {
            self.w.text(key);
            if key == "ext" && ext {
                let mut list = m.extensions.clone();
                list.sort_by(canonical);
                self.open(list.len(), true)?;
                for (id, v) in &list {
                    self.w.text(id);
                    self.w.uint(u64::from(*v));
                }
                self.close();
            } else {
                self.w.uint(u64::from(*version));
            }
        }
        self.close();
        Ok(())
    }

    fn body(&mut self, doc: &'d DocumentSnapshotV2) -> Result<(), KcadError> {
        if doc.uids.len() != self.objs.len() {
            return Err(self.fail(
                Code::BadValue,
                &format!(
                    "{} nesne ama {} kalıcı kimlik var; her nesnenin bir kimliği olmalı",
                    self.objs.len(),
                    doc.uids.len()
                ),
            ));
        }
        if let Err(fault) = self.objs.blocks_check(&doc.blocks) {
            let said = crate::blocks::said(&fault, &doc.blocks);
            self.path.push(Seg::Name(said.list));
            self.path.extend(said.path);
            return Err(self.fail(said.code, &said.what));
        }
        let optional = usize::from(!doc.arrays.is_empty())
            + usize::from(!doc.blocks.is_empty())
            + usize::from(doc.home_view.is_some())
            + usize::from(doc.project_id.is_some())
            + usize::from(doc.migrated_from.is_some())
            + usize::from(doc.sheets.is_some())
            + usize::from(!doc.requests.is_empty())
            + usize::from(!doc.dimension_sets.is_empty())
            + usize::from(!doc.casework.is_empty())
            + usize::from(!doc.constraints.is_empty());
        self.open(7 + optional, true)?;
        // name (4), arrays blocks layers origin sheets styles (6), casework entities homeView requests settings (8),
        // projectId (9), activeLayer constraints (11), migratedFrom (12), dimensionSets (13).
        self.key("name");
        self.at(Seg::Name("name"), |e| e.text(&doc.name))?;
        if !doc.arrays.is_empty() {
            self.key("arrays");
            self.at(Seg::Name("arrays"), |e| e.arrays(&doc.arrays, &doc.blocks))?;
        }
        if !doc.blocks.is_empty() {
            self.key("blocks");
            self.at(Seg::Name("blocks"), |e| e.blocks(&doc.blocks))?;
        }
        self.key("layers");
        self.at(Seg::Name("layers"), |e| e.layers(&doc.layers))?;
        self.key("origin");
        self.at(Seg::Name("origin"), |e| e.point(&doc.origin))?;
        if let Some(sheets) = &doc.sheets {
            self.key("sheets");
            self.at(Seg::Name("sheets"), |e| e.sheets(sheets))?;
        }
        self.key("styles");
        self.at(Seg::Name("styles"), |e| {
            if let Err(error) = kentos_contracts::shape_resource::check_items(&doc.styles.items) {
                return Err(e.fail(Code::BadValue, &error));
            }
            e.open(2, true)?;
            e.key("items");
            e.at(Seg::Name("items"), |e| e.opaque_list(&doc.styles.items))?;
            e.key("categories");
            e.at(Seg::Name("categories"), |e| {
                e.opaque_list(&doc.styles.categories)
            })?;
            e.close();
            Ok(())
        })?;
        // Schema 127 (docs/adr/0727): the kitchen runs, written whole and held to the contract's rules.
        if !doc.casework.is_empty() {
            self.key("casework");
            self.at(Seg::Name("casework"), |e| {
                if let Some((index, why)) = kentos_contracts::casework_problem(&doc.casework) {
                    return Err(e.fail(Code::BadValue, &format!("[{index}]: {why}")));
                }
                let value = serde_json::to_value(&doc.casework)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        self.key("entities");
        self.at(Seg::Name("entities"), |e| e.objects(doc))?;
        if let Some(b) = &doc.home_view {
            self.key("homeView");
            self.at(Seg::Name("homeView"), |e| {
                e.open(4, false)?;
                for x in [b.min_x, b.min_y, b.max_x, b.max_y] {
                    e.float(x)?;
                }
                e.close();
                Ok(())
            })?;
        }
        if !doc.requests.is_empty() {
            self.key("requests");
            self.at(Seg::Name("requests"), |e| e.requests(&doc.requests))?;
        }
        self.key("settings");
        self.at(Seg::Name("settings"), |e| e.settings(&doc.settings))?;
        if let Some(id) = &doc.project_id {
            self.key("projectId");
            self.at(Seg::Name("projectId"), |e| e.id(&id.0))?;
        }
        self.key("activeLayer");
        self.at(Seg::Name("activeLayer"), |e| e.text(&doc.active_layer))?;
        // Schema 73 (docs/adr/0334): the constraints, written whole and checked against the objects.
        if !doc.constraints.is_empty() {
            self.key("constraints");
            self.at(Seg::Name("constraints"), |e| {
                let uids: std::collections::HashSet<kentos_contracts::EntityId> =
                    doc.uids.iter().copied().collect();
                if let Some((at, problem)) =
                    kentos_contracts::constraints_problem(&doc.constraints, Some(&uids))
                {
                    return Err(e.fail(Code::BadValue, &format!("{at}: {problem}")));
                }
                let value = serde_json::to_value(&doc.constraints)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        if let Some(source) = &doc.migrated_from {
            self.key("migratedFrom");
            self.at(Seg::Name("migratedFrom"), |e| e.source(source))?;
        }
        if !doc.dimension_sets.is_empty() {
            self.key("dimensionSets");
            self.at(Seg::Name("dimensionSets"), |e| {
                if let Some((index, why)) =
                    kentos_contracts::dimension_sets_problem(&doc.dimension_sets)
                {
                    return Err(e.fail(Code::BadValue, &format!("[{index}]: {why}")));
                }
                let value = serde_json::to_value(&doc.dimension_sets)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        self.close();
        Ok(())
    }

    fn settings(&mut self, s: &'d ProjectSettings) -> Result<(), KcadError> {
        let n = 6
            + usize::from(s.workspace.is_some())
            + usize::from(s.cad_work.is_some())
            + usize::from(!s.xref_paths.is_empty())
            + usize::from(s.heights.is_some())
            + usize::from(s.working_elevation.is_some())
            + usize::from(s.attribute_display.is_some())
            + usize::from(s.drawing_font.is_some())
            + usize::from(s.drawing_unit.is_some())
            + usize::from(s.length_style.is_some())
            + usize::from(s.custom_crs.is_some())
            + usize::from(!s.layer_states.is_empty())
            + usize::from(!s.text_styles.is_empty())
            + usize::from(!s.dimension_styles.is_empty())
            + usize::from(!s.leader_styles.is_empty())
            + usize::from(!s.wall_styles.is_empty())
            + usize::from(s.arch.is_some())
            + usize::from(has_heights(s))
            + usize::from(!s.variables.is_empty())
            + usize::from(s.ucs.is_some())
            + usize::from(!s.named_ucs.is_empty())
            + usize::from(!s.named_views.is_empty())
            + usize::from(!s.view_templates.is_empty())
            + usize::from(!s.standard_docs.is_empty())
            + usize::from(!s.review_notes.is_empty())
            + usize::from(!s.tool_layers.is_empty())
            + usize::from(!s.pens.is_empty())
            + usize::from(!s.groups.is_empty())
            + usize::from(!s.approved_sheet_templates.is_empty())
            + usize::from(!s.table_styles.is_empty())
            + usize::from(!s.standard_exceptions.is_empty())
            + usize::from(!s.line_types.is_empty())
            + usize::from(!s.hatch_patterns.is_empty())
            + usize::from(s.line_type_scale.is_some())
            + usize::from(s.auto_select.is_some());
        self.open(n, true)?;
        if let Some(u) = &s.ucs {
            self.key("ucs");
            self.at(Seg::Name("ucs"), |e| e.ucs(u))?;
        }
        // Schema 75 (docs/adr/0339 §3): the levels and the walls' detail, as their JSON.
        if let Some(a) = &s.arch {
            self.key("arch");
            self.at(Seg::Name("arch"), |e| {
                if a.is_empty() {
                    return Err(e.fail(Code::BadValue, "boş mimari ayar yazılmaz"));
                }
                if let Some((field, words)) = a.problem() {
                    return Err(e.fail(Code::BadValue, &format!("{field}: {words}")));
                }
                e.json(&serde_json::to_value(a).unwrap_or_default())
            })?;
        }
        // The extension `kentos.pens` (docs/adr/9369): the project's named pens, as their JSON (after `arch`, before
        // `road`, bytewise); the header names the extension when they are written (`extensions`).
        if !s.pens.is_empty() {
            self.key("pens");
            self.at(Seg::Name("pens"), |e| {
                if let Some(problem) = kentos_contracts::pens_problem(&s.pens) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.pens)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        self.key("srid");
        self.w.uint(u64::from(s.srid));
        // The extension `kentos.groups` (docs/adr/9508 §5): the object groups, as their JSON (6 letters: before the 7).
        if !s.groups.is_empty() {
            self.key("groups");
            self.at(Seg::Name("groups"), |e| {
                if let Some(problem) = kentos_contracts::groups_problem(&s.groups) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.groups)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // Schema 135: what a CAD project is drawn for (the first of the 7-letter keys); a CAD
        // project's only.
        if let Some(w) = s.cad_work {
            self.key("cadWork");
            if s.workspace != Some(Workspace::Cad) {
                return Err(self.fail(
                    Code::BadValue,
                    "cadWork yalnız CAD projesinde (workspace cad) yazılır",
                ));
            }
            self.w.text(w.id());
        }
        // Schema 85 (docs/adr/0519 §1): what the elevations are.
        if let Some(h) = &s.heights {
            self.key("heights");
            self.at(Seg::Name("heights"), |e| e.heights(s, h))?;
        }
        // Schema 188: a map project's work structure, as its JSON; a map project's
        self.key("areaUnit");
        self.w.text(area_unit(s.area_unit));
        if !s.named_ucs.is_empty() {
            self.key("namedUcs");
            self.at(Seg::Name("namedUcs"), |e| e.named_ucs(&s.named_ucs))?;
        }
        self.key("angleUnit");
        self.w.text(angle_unit(s.angle_unit));
        if let Some(d) = &s.custom_crs {
            self.key("customCrs");
            self.at(Seg::Name("customCrs"), |e| {
                if s.srid != 0 {
                    return Err(e.fail(
                        Code::BadValue,
                        "projenin kendi tanımı yalnız EPSG kodu olmayan (srid 0) projede olur",
                    ));
                }
                e.crs_definition(d)
            })?;
        }
        if !s.line_types.is_empty() {
            self.key("lineTypes");
            self.at(Seg::Name("lineTypes"), |e| e.line_types(&s.line_types))?;
        }
        self.key("plotScale");
        self.at(Seg::Name("plotScale"), |e| e.float(s.plot_scale))?;
        if !s.variables.is_empty() {
            self.key("variables");
            self.at(Seg::Name("variables"), |e| e.variables(&s.variables))?;
        }
        if let Some(w) = s.workspace {
            self.key("workspace");
            self.w.text(workspace(w));
        }
        // Schema 84 (docs/adr/0349 §1): the external references' search paths, as kept.
        if !s.xref_paths.is_empty() {
            self.key("xrefPaths");
            self.at(Seg::Name("xrefPaths"), |e| {
                if kentos_contracts::sanitized_xref_paths(s.xref_paths.clone()) != s.xref_paths {
                    return Err(e.fail(
                        Code::BadValue,
                        "arama yolları kırpılmış, boş olmayan ve yinelenmeyen en çok 64 yol olmalı",
                    ));
                }
                e.w.array(s.xref_paths.len());
                for p in &s.xref_paths {
                    e.text(p)?;
                }
                Ok(())
            })?;
        }
        if let Some(a) = s.annotation.as_ref().filter(|_| has_heights(s)) {
            self.key("annotation");
            self.at(Seg::Name("annotation"), |e| e.annotation(a))?;
        }
        // Schema 102 (docs/adr/0622 §5): Otomatik seçim, only when the project chose it.
        if let Some(on) = s.auto_select {
            self.key("autoSelect");
            self.w.bool(on);
        }
        if !s.named_views.is_empty() {
            self.key("namedViews");
            self.at(Seg::Name("namedViews"), |e| e.named_views(&s.named_views))?;
        }
        if !s.text_styles.is_empty() {
            self.key("textStyles");
            self.at(Seg::Name("textStyles"), |e| e.text_styles(&s.text_styles))?;
        }
        // Schema 255 (usage review UR-003): the layer each annotation tool draws on, as their JSON (after textStyles,
        // bytewise).
        if !s.tool_layers.is_empty() {
            self.key("toolLayers");
            self.at(Seg::Name("toolLayers"), |e| {
                if let Some(problem) = kentos_contracts::tool_layers_problem(&s.tool_layers) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.tool_layers)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // Schema 75 (docs/adr/0339 §2): the wall styles, as their JSON.
        if !s.wall_styles.is_empty() {
            self.key("wallStyles");
            self.at(Seg::Name("wallStyles"), |e| {
                if let Some(problem) = kentos_contracts::wall_styles_problem(&s.wall_styles) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                e.json(&serde_json::to_value(&s.wall_styles).unwrap_or_default())
            })?;
        }
        if let Some(f) = s.drawing_font {
            self.key("drawingFont");
            self.w.text(drawing_font(f));
        }
        if let Some(u) = s.drawing_unit {
            self.key("drawingUnit");
            self.w.text(drawing_unit(u));
        }
        if !s.layer_states.is_empty() {
            self.key("layerStates");
            self.at(Seg::Name("layerStates"), |e| {
                e.layer_states(&s.layer_states)
            })?;
        }
        if let Some(style) = s.length_style {
            self.key("lengthStyle");
            self.at(Seg::Name("lengthStyle"), |e| {
                if style == LengthStyle::Decimal || !s.drawing_unit.is_some_and(|u| u.imperial()) {
                    return Err(e.fail(
                        Code::BadValue,
                        "ayak ve inç biçimi yalnız inç ya da ayak birimli projede olur; ondalık biçim yazılmaz",
                    ));
                }
                e.w.text(length_style(style));
                Ok(())
            })?;
        }
        // Schema 180 (docs/adr/1000 §2): the review notes, as their JSON.
        if !s.review_notes.is_empty() {
            self.key("reviewNotes");
            self.at(Seg::Name("reviewNotes"), |e| {
                if let Some(problem) = kentos_contracts::review_notes_problem(&s.review_notes) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.review_notes)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // Schema 185 (docs/adr/1126 §2): the table styles, as their JSON.
        if !s.table_styles.is_empty() {
            self.key("tableStyles");
            self.at(Seg::Name("tableStyles"), |e| {
                if let Some(problem) = kentos_contracts::table_style_defs_problem(&s.table_styles) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.table_styles)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        self.key("areaDecimals");
        self.w.uint(u64::from(s.area_decimals));
        // Schema 67 (docs/adr/0326 §4): the leader styles, as their JSON.
        if !s.leader_styles.is_empty() {
            self.key("leaderStyles");
            self.at(Seg::Name("leaderStyles"), |e| {
                if let Some((field, words)) = s
                    .leader_styles
                    .iter()
                    .find_map(kentos_contracts::LeaderStyleDef::problem)
                {
                    return Err(e.fail(Code::BadValue, &format!("{field}: {words}")));
                }
                e.json(&serde_json::to_value(&s.leader_styles).unwrap_or_default())
            })?;
        }
        if !s.standard_docs.is_empty() {
            self.key("standardDocs");
            self.at(Seg::Name("standardDocs"), |e| {
                if let Some(problem) = kentos_contracts::project_standards_problem(&s.standard_docs)
                {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.standard_docs)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // Schema 71 (docs/adr/0331 §1): the project's own hatch patterns, as their JSON.
        if !s.hatch_patterns.is_empty() {
            self.key("hatchPatterns");
            self.at(Seg::Name("hatchPatterns"), |e| {
                if let Some(problem) = kentos_contracts::hatch_patterns_problem(&s.hatch_patterns) {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                e.json(&serde_json::to_value(&s.hatch_patterns).unwrap_or_default())
            })?;
        }
        if let Some(scale) = s.line_type_scale {
            self.key("lineTypeScale");
            self.at(Seg::Name("lineTypeScale"), |e| {
                if !(scale > 0.0 && scale <= kentos_contracts::MAX_LINE_TYPE_SCALE) || scale == 1.0
                {
                    return Err(e.fail(
                        Code::BadValue,
                        "çizgi tipi ölçeği 0'dan büyük ve en çok 1000 olmalı; 1 yazılmaz",
                    ));
                }
                e.float(scale)
            })?;
        }
        // Schema 146 (docs/adr/0783 §2): the project's view templates, as their JSON; "viewTemplates" sorts after
        // "lineTypeScale".
        if !s.view_templates.is_empty() {
            self.key("viewTemplates");
            self.at(Seg::Name("viewTemplates"), |e| {
                if let Some(problem) =
                    kentos_contracts::templates_problem(&s.view_templates, &s.named_views)
                {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                e.json(&serde_json::to_value(&s.view_templates).unwrap_or_default())
            })?;
        }
        self.key("lengthDecimals");
        self.w.uint(u64::from(s.length_decimals));
        if !s.dimension_styles.is_empty() {
            self.key("dimensionStyles");
            self.at(Seg::Name("dimensionStyles"), |e| {
                e.dimension_styles(&s.dimension_styles)
            })?;
        }
        // The extension `kentos.attribute-display` (docs/adr/9510): which attributes show (16 letters, before the next).
        if let Some(display) = s.attribute_display {
            self.key("attributeDisplay");
            if display == kentos_contracts::AttributeDisplay::Normal {
                return Err(self.fail(Code::BadValue, "“normal” öntanımlıdır, yazılmaz"));
            }
            self.w.text(display.name());
        }
        // The extension `kentos.working-elevation` (docs/adr/9407 §4): the project's working elevation (16 letters:
        // after the 15, before the 17); the header names the extension when it is written (`extensions`).
        if let Some(z) = s.working_elevation {
            self.key("workingElevation");
            self.at(Seg::Name("workingElevation"), |e| {
                if let Some(why) = kentos_contracts::working_elevation_problem(z) {
                    return Err(e.fail(Code::BadValue, why));
                }
                e.float(z)
            })?;
        }
        // Schema 190 (docs/adr/1129): the accepted standards findings, as their JSON (18 letters: before the longest).
        if !s.standard_exceptions.is_empty() {
            self.key("standardExceptions");
            self.at(Seg::Name("standardExceptions"), |e| {
                if let Some(problem) =
                    kentos_contracts::standard_exceptions_problem(&s.standard_exceptions)
                {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.standard_exceptions)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        // Schema 183 (docs/adr/1100 §3): the approved sheet template revisions, as their JSON (the longest key, last).
        if !s.approved_sheet_templates.is_empty() {
            self.key("approvedSheetTemplates");
            self.at(Seg::Name("approvedSheetTemplates"), |e| {
                if let Some(problem) =
                    kentos_contracts::approved_sheet_templates_problem(&s.approved_sheet_templates)
                {
                    return Err(e.fail(Code::BadValue, &problem));
                }
                let value = serde_json::to_value(&s.approved_sheet_templates)
                    .map_err(|err| e.fail(Code::BadValue, &err.to_string()))?;
                e.plain(&value)
            })?;
        }
        self.close();
        Ok(())
    }

    /// The v1 document a drawing was migrated from.
    fn source(&mut self, s: &MigrationSource) -> Result<(), KcadError> {
        let digest = parse_hex32(&s.source_sha256);
        let Some(digest) =
            digest.filter(|_| s.format == DOCUMENT_FORMAT && s.version == DOCUMENT_VERSION)
        else {
            return Err(self.fail(
                Code::BadValue,
                "göç kaynağı kentos.document sürüm 1 ve 64 küçük onaltılık haneli bir SHA-256 olmalı",
            ));
        };
        self.open(3, true)?;
        self.key("format");
        self.w.text(DOCUMENT_FORMAT);
        self.key("version");
        self.w.uint(u64::from(DOCUMENT_VERSION));
        self.key("sourceSha256");
        self.w.bytes(&digest);
        self.close();
        Ok(())
    }

    // ── Opaque parts (§6.7) ─────────────────────────────────────────────

    fn opaque_list(&mut self, list: &'d [Value]) -> Result<(), KcadError> {
        self.open(list.len(), false)?;
        for (i, v) in list.iter().enumerate() {
            self.at(Seg::Index(i), |e| e.opaque(v))?;
        }
        self.close();
        Ok(())
    }

    /// A JSON value made here (a contract's part written as its JSON, docs/adr/0318): as `opaque`, keys canonical.
    pub(super) fn json(&mut self, v: &Value) -> Result<(), KcadError> {
        match v {
            Value::Null => self.w.null(),
            Value::Bool(b) => self.w.bool(*b),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    self.w.uint(u);
                } else if let Some(i) = n.as_i64() {
                    self.w.int(i);
                } else if let Some(x) = n.as_f64() {
                    self.float(x)?;
                } else {
                    return Err(self.fail(Code::BadValue, "sayı okunamadı"));
                }
            }
            Value::String(s) => self.text(s)?,
            Value::Array(list) => {
                self.open(list.len(), false)?;
                for v in list {
                    self.json(v)?;
                }
                self.close();
            }
            Value::Object(map) => {
                let mut pairs: Vec<(&String, &Value)> = map.iter().collect();
                pairs.sort_by(|a, b| key_order(a.0, b.0));
                self.open(pairs.len(), true)?;
                for (k, v) in pairs {
                    self.text(k)?;
                    self.json(v)?;
                }
                self.close();
            }
        }
        Ok(())
    }

    /// A value the contract serialized for the file (the project's forms): written as [`opaque`]
    /// writes it, its place named by the key above it only.
    fn plain(&mut self, v: &Value) -> Result<(), KcadError> {
        match v {
            Value::Null => self.w.null(),
            Value::Bool(b) => self.w.bool(*b),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    self.w.uint(u);
                } else if let Some(i) = n.as_i64() {
                    self.w.int(i);
                } else if let Some(x) = n.as_f64() {
                    self.float(x)?;
                } else {
                    return Err(self.fail(Code::BadValue, "sayı okunamadı"));
                }
            }
            Value::String(s) => self.text(s)?,
            Value::Array(list) => {
                self.open(list.len(), false)?;
                for v in list {
                    self.plain(v)?;
                }
                self.close();
            }
            Value::Object(map) => {
                let mut pairs: Vec<(&String, &Value)> = map.iter().collect();
                pairs.sort_by(|a, b| key_order(a.0, b.0));
                self.open(pairs.len(), true)?;
                for (k, v) in pairs {
                    self.text(k)?;
                    self.plain(v)?;
                }
                self.close();
            }
        }
        Ok(())
    }

    fn opaque(&mut self, v: &'d Value) -> Result<(), KcadError> {
        match v {
            Value::Null => self.w.null(),
            Value::Bool(b) => self.w.bool(*b),
            Value::Number(n) => {
                if let Some(u) = n.as_u64() {
                    self.w.uint(u);
                } else if let Some(i) = n.as_i64() {
                    self.w.int(i);
                } else if let Some(x) = n.as_f64() {
                    self.float(x)?;
                } else {
                    return Err(self.fail(Code::BadValue, "sayı okunamadı"));
                }
            }
            Value::String(s) => self.text(s)?,
            Value::Array(list) => self.opaque_list(list)?,
            Value::Object(map) => {
                let mut pairs: Vec<(&'d String, &'d Value)> = map.iter().collect();
                pairs.sort_by(|a, b| key_order(a.0, b.0));
                self.open(pairs.len(), true)?;
                for (k, v) in pairs {
                    self.text(k)?;
                    self.at(Seg::Key(k), |e| e.opaque(v))?;
                }
                self.close();
            }
        }
        Ok(())
    }
}

/// How many of a complex element's placing's keys are written: those other than their defaults.
fn place_count(p: &kentos_contracts::PatternPlace) -> usize {
    usize::from(p.x != 0.0)
        + usize::from(p.y != 0.0)
        + usize::from(p.scale != 1.0)
        + usize::from(p.upright)
        + usize::from(p.absolute)
        + usize::from(p.rotation != 0.0)
}

/// Whether the settings give an annotation height (docs/adr/0205 §1): a
/// field with none is not written.
fn has_heights(s: &ProjectSettings) -> bool {
    s.annotation
        .as_ref()
        .is_some_and(|a| *a != AnnotationHeights::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fixed_keys_are_in_encoded_order() {
        // The maps whose keys the writer writes by hand, in the order it writes them.
        let maps: [&[&str]; 28] = [
            &["format", "version", "document"],
            &["format", "modules", "version", "document"],
            &["ext", "arch"],
            &[
                "name",
                "blocks",
                "layers",
                "origin",
                "styles",
                "entities",
                "homeView",
                "settings",
                "projectId",
                "activeLayer",
                "migratedFrom",
            ],
            &[
                "srid",
                "areaUnit",
                "angleUnit",
                "customCrs",
                "plotScale",
                "workspace",
                "drawingFont",
                "drawingUnit",
                "layerStates",
                "areaDecimals",
                "lengthDecimals",
            ],
            &["format", "version", "sourceSha256"],
            // A layer state and its node (docs/adr/0177 §4).
            &["id", "name", "nodes"],
            &["node", "style", "locked", "visible"],
            &[
                "id", "name", "snap", "type", "style", "fields", "locked", "visible", "children",
                "expanded",
            ],
            &["off", "kinds"],
            // A layer's field and its value list's entry.
            &[
                "id",
                "max",
                "min",
                "kind",
                "name",
                "unit",
                "alias",
                "scale",
                "length",
                "values",
                "default",
                "multiple",
                "required",
                "withheld",
                "maxExclusive",
                "minExclusive",
            ],
            &["code", "label", "retired", "description"],
            &[
                "fill",
                "color",
                "point",
                "lineType",
                "lineWeight",
                "pickInterior",
            ],
            &["items", "categories"],
            &["type", "angle", "spacing"],
            // A polygon's hole (docs/adr/0142).
            &["zs", "pts", "bulges"],
            // A polygon's or a polyline's part (docs/adr/0143, 0174).
            &["zs", "pts", "holes", "bulges"],
            // A block definition and an attribute definition (docs/adr/0144).
            &[
                "id",
                "base",
                "name",
                "entities",
                "attributes",
                "description",
            ],
            &["p", "tag", "value", "height", "prompt", "rotation"],
            // The project's own systems and datum choices (docs/adr/0168).
            &["name", "system"],
            &[
                "kind",
                "datum",
                "customDatum",
                "scaleFactor",
                "falseEasting",
                "falseNorthing",
                "centralMeridian",
                "latitudeOfOrigin",
            ],
            &["kind", "datum", "customDatum"],
            &["base", "kind", "plane"],
            &["srid", "definition"],
            &["name", "toWgs84", "ellipsoid"],
            &["name", "semiMajor", "inverseFlattening"],
            &["east", "kind", "north", "scale", "rotation"],
            &["a", "b", "c", "d", "e", "f", "kind"],
        ];
        for keys in maps {
            assert!(
                keys.windows(2).all(|w| key_order(w[0], w[1]).is_lt()),
                "{keys:?}"
            );
        }
        assert!(key_order("size", "symbol").is_lt());
        assert!(key_order("pts", "bulges").is_lt());
    }

    /// Module versions (docs/adr/8054 §10): `modules` written between `format` and `version` with schema 254, its keys
    /// in canonical order and the extensions under `ext`; a reader that does not know the module's version refuses the
    /// file as written by a newer KentOS, before its document.
    #[test]
    fn module_versions_come_before_the_document_and_a_newer_one_is_refused() {
        let doc = crate::decode(include_bytes!("../../../../fixtures/kcad/v2/minimal.kcad"))
            .expect("the minimal drawing");
        let write = |modules: &ModuleVersions| {
            let mut quiet = crate::watch::Quiet;
            let mut e = Encoder {
                w: Writer::default(),
                path: Vec::new(),
                depth: 0,
                watch: &mut quiet,
                objs: Objs::Plain(&doc.entities),
            };
            e.root_with(&doc, modules).expect("written");
            crate::header::write(&e.w.out, &[]).expect("a file")
        };
        // None: the file of schemas 2–253, byte for byte.
        assert_eq!(
            write(&ModuleVersions::default()),
            crate::encode(&doc).expect("encoded")
        );
        let raised = ModuleVersions {
            modules: vec![("arch".into(), 4000)],
            extensions: vec![("mahal-listesi".into(), 3)],
        };
        let file = write(&raised);
        // A key as CBOR writes it (its text head, then its bytes): `document` is also in the format's value.
        let at = |key: &str| {
            let mut coded = vec![0x60 + key.len() as u8];
            coded.extend_from_slice(key.as_bytes());
            file.windows(coded.len())
                .position(|w| w == coded.as_slice())
                .expect(key)
        };
        assert!(
            at("format") < at("modules")
                && at("modules") < at("version")
                && at("version") < at("document")
        );
        assert!(at("ext") < at("arch"), "canonical keys: ext, arch");
        let refused = crate::decode(&file).expect_err("a newer module");
        assert_eq!(refused.code, Code::SchemaVersion);
        assert!(
            refused.message.contains("mimari verisi"),
            "{}",
            refused.message
        );
        // An extension's data alone is refused by its name.
        let ext = ModuleVersions {
            modules: Vec::new(),
            extensions: vec![("mahal-listesi".into(), 1)],
        };
        // Architecture data 2 (docs/adr/8070 §5): a block card's building element in a file that names version 1 only.
        let mut furnished = doc.clone();
        furnished.blocks.push(
            serde_json::from_value(serde_json::json!({
                "id": "0192f5b0-0000-7000-8000-0000000000aa", "name": "Masa", "base": {"x": 0.0, "y": 0.0},
                "entities": [{"kind": "line", "id": 1, "layerId": "", "attrs": {},
                              "a": {"x": 0.0, "y": 0.0}, "b": {"x": 1.0, "y": 0.0}}],
                "card": {"version": 1, "element": {"class": "furniture", "predefined": "TABLE", "height": 0.75}}
            }))
            .expect("a block"),
        );
        let written = crate::encode(&furnished).expect("encoded");
        assert_eq!(crate::decode(&written).expect("read back"), furnished);
        let one = ModuleVersions {
            modules: vec![("arch".into(), 1)],
            extensions: Vec::new(),
        };
        let file = {
            let mut quiet = crate::watch::Quiet;
            let mut e = Encoder {
                w: Writer::default(),
                path: Vec::new(),
                depth: 0,
                watch: &mut quiet,
                objs: Objs::Plain(&furnished.entities),
            };
            e.root_with(&furnished, &one).expect("written");
            crate::header::write(&e.w.out, &[]).expect("a file")
        };
        let refused = crate::decode(&file).expect_err("architecture data 2 named 1");
        assert!(refused.message.contains("sürüm 2"), "{}", refused.message);
        // Architecture data 4 (docs/adr/8070 §8): a post in a file that names version 3 only.
        let mut posted = crate::decode(include_bytes!(
            "../../../../fixtures/arch/v1/section-building.kcad"
        ))
        .expect("the section building");
        if let Some(Entity::Column(c)) = posted
            .entities
            .iter_mut()
            .find(|e| matches!(e, Entity::Column(_)))
        {
            c.column.member = Some(kentos_contracts::Member::post());
        }
        let three = ModuleVersions {
            modules: vec![("arch".into(), 3)],
            extensions: Vec::new(),
        };
        let file = {
            let mut quiet = crate::watch::Quiet;
            let mut e = Encoder {
                w: Writer::default(),
                path: Vec::new(),
                depth: 0,
                watch: &mut quiet,
                objs: Objs::Plain(&posted.entities),
            };
            e.root_with(&posted, &three).expect("written");
            crate::header::write(&e.w.out, &[]).expect("a file")
        };
        let refused = crate::decode(&file).expect_err("architecture data 4 named 3");
        assert!(refused.message.contains("sürüm 4"), "{}", refused.message);
        let refused = crate::decode(&write(&ext)).expect_err("an extension's data");
        assert_eq!(refused.code, Code::SchemaVersion);
        assert!(
            refused.message.contains("`mahal-listesi` eklentisinin"),
            "{}",
            refused.message
        );
    }
}

/// 32 bytes from 64 lowercase hexadecimal digits.
fn parse_hex32(text: &str) -> Option<[u8; 32]> {
    let raw = text.as_bytes();
    if raw.len() != 64 {
        return None;
    }
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        _ => None,
    };
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = (digit(raw[2 * i])? << 4) | digit(raw[2 * i + 1])?;
    }
    Some(out)
}

mod schema;
pub(crate) use schema::*;

mod layers;

mod heights;
