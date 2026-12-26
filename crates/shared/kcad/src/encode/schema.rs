//! Which document schema a payload needs (docs/specs/kcad-v2.md): the newest of the features it holds, checked
//! from the newest down, with the predicates the reader shares.

use super::*;

// The chain's older half.
mod older;

/// The oldest schema that holds the drawing: 39 when an object of it or of a
/// block definition has a vertex measure, 31
/// when it has a point cloud or a raster read from an address,
/// 30 when the project has
/// annotation heights or a dimension style lines, or a dimension of it or of
/// a block definition has lines or a leader an arrowhead size or one of
/// the DXF arrowheads (docs/adr/0205), 29 when it has a raster, 26 when a layer has fields,
/// 25 when a text of it or of a block definition has a
/// curve (docs/adr/0196), 24 when it has a picture (docs/adr/0192), 23 when a
/// hatch has a pattern, a gradient or a tie (docs/adr/0186), 22 when it has a table
/// (docs/adr/0184), 21 when the project has a text
/// or a dimension style or a text or a dimension of it or of a block
/// definition a face or a look (docs/adr/0183), 20 when a text of it or of a
/// block definition has a box, a line spacing or letter formats
/// (docs/adr/0182 §1), 19 when the project has layer
/// states (docs/adr/0177 §4), 18 when a text of it writes an
/// object's label (`labelOf`, `labelScale`), 17 when a polyline or a point,
/// of it or of a block definition, has parts, 13 when it has its own systems or datum choices, 12 when it has
/// a second system, 11 when it names a drawing unit, 10 when a layer has its own
/// snapping, 9 when a dimension of it or of
/// a block definition has one of schema 9's kinds or fields, 8 when it or a
/// block definition has a leader, 7 when a text or an attribute definition has an
/// alignment, a width factor or a mask, 6 when it has block definitions, 5
/// when an area has parts, 4 when an object has a vertex elevation, 3 when
/// one has its own line weight, else 2. A drawing without any stays as it
/// always was, byte for byte. (An insert needs a definition: one without is
/// refused before the schema is written.)
pub(super) fn schema_of(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> u32 {
    // From the newest field down, in four parts in their order.
    schema_newest(doc, objs)
        .or_else(|| schema_newer(doc, objs))
        .or_else(|| older::schema_older(doc, objs))
        .unwrap_or_else(|| older::schema_oldest(doc, objs))
}

/// [`schema_of`]'s part 1: from schema 257 down to the one newer than 193; none when the
/// drawing has none of their fields.
fn schema_newest(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> Option<u32> {
    // Schema 257 (docs/adr/9314): a point's name, a text linked without a scale.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Text(t) if t.label_of.is_some() && t.label_scale.is_none()))
    {
        return Some(crate::SCHEMA_WITH_NAME_LINKS);
    }
    // Schema 255 (usage review UR-003): the layer each annotation tool draws on.
    if !doc.settings.tool_layers.is_empty() {
        return Some(crate::SCHEMA_WITH_TOOL_LAYERS);
    }
    // Schema 251: a point cloud file's place in the drawing.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::PointCloud(c) if c.cloud.placed()))
    {
        return Some(crate::SCHEMA_WITH_CLOUD_POSES);
    }
    // Schema 245 (docs/adr/8050): a room module's columns, stairs, ramps, slabs, room separators and kitchen runs.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| kentos_contracts::modules_have_scope(&a.modules))
    {
        return Some(crate::SCHEMA_WITH_MODULE_SCOPE);
    }
    // Schema 244 (docs/adr/8049 §3): a constraint naming a column's side.
    if doc
        .constraints
        .constraints
        .iter()
        .any(|c| kentos_contracts::rule_names_column_side(&c.rule))
    {
        return Some(crate::SCHEMA_WITH_COLUMN_SIDE_BONDS);
    }
    // Schema 243 (docs/adr/8049 §2): a constraint naming a grid's line.
    if doc
        .constraints
        .constraints
        .iter()
        .any(|c| kentos_contracts::rule_names_grid(&c.rule))
    {
        return Some(crate::SCHEMA_WITH_GRID_BONDS);
    }
    // Schema 242 (docs/adr/8045 §3): a railing.
    if objs.iter().any(|e| matches!(e, Entity::Railing(_))) {
        return Some(crate::SCHEMA_WITH_RAILING_OBJECTS);
    }
    // Schema 241 (docs/adr/8045 §1): a balanced stair's winders.
    if objs.iter().any(kentos_contracts::needs_stair_winders) {
        return Some(crate::SCHEMA_WITH_STAIR_WINDERS);
    }
    // Schema 240 (docs/adr/8044 §8): a roof's downpipes.
    if objs.iter().any(kentos_contracts::needs_roof_downpipes) {
        return Some(crate::SCHEMA_WITH_ROOF_DOWNPIPES);
    }
    // Schema 239 (docs/adr/8044 §8): a roof's gutter and snow guard.
    if objs.iter().any(kentos_contracts::needs_roof_edges) {
        return Some(crate::SCHEMA_WITH_ROOF_EDGES);
    }
    // Schema 238 (docs/adr/8044 §6): a roof's chimneys, vents and windows.
    if objs.iter().any(kentos_contracts::needs_roof_parts) {
        return Some(crate::SCHEMA_WITH_ROOF_PARTS);
    }
    // Schema 237 (docs/adr/8044 §1): a roof.
    if objs.iter().any(|e| matches!(e, Entity::Roof(_))) {
        return Some(crate::SCHEMA_WITH_ROOFS);
    }
    // Schema 236 (docs/adr/8041 §3): a beam's role or its base over its storey's floor.
    if objs.iter().any(kentos_contracts::needs_beam_roles) {
        return Some(crate::SCHEMA_WITH_BEAM_ROLES);
    }
    // Schema 235 (docs/adr/8041 §2): a column's material.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Column(c) if c.column.material.is_some()))
    {
        return Some(crate::SCHEMA_WITH_COLUMN_MATERIAL);
    }
    // Schema 234 (docs/adr/8041 §1): a beam.
    if objs.iter().any(|e| matches!(e, Entity::Beam(_))) {
        return Some(crate::SCHEMA_WITH_BEAMS);
    }
    // Schema 233 (docs/adr/8040 §3): a room's floor offset or asma tavan.
    if objs.iter().any(kentos_contracts::needs_room_heights) {
        return Some(crate::SCHEMA_WITH_ROOM_HEIGHTS);
    }
    // Schema 232 (docs/adr/8040 §2): a slab's layers besides its structure.
    let slab_layers = |e: &Entity| matches!(e, Entity::Slab(s) if !s.slab.layers.is_empty());
    if objs.iter().any(slab_layers)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(slab_layers))
    {
        return Some(crate::SCHEMA_WITH_SLAB_LAYERS);
    }
    // Schema 231 (docs/adr/8039 §5): the Tadilat projesi view, the project's or a named view's recipe's.
    let renovation = Some(kentos_contracts::PhaseView::Renovation);
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| a.phase_view == renovation)
        || doc
            .settings
            .named_views
            .iter()
            .any(|v| v.recipe.as_ref().is_some_and(|r| r.phase == renovation))
    {
        return Some(crate::SCHEMA_WITH_RENOVATION_VIEW);
    }
    // Schema 230 (docs/adr/8039): a door's or window's own phase.
    let opening_phase = |e: &Entity| matches!(e, Entity::Opening(o) if o.opening.phase.is_some());
    if objs.iter().any(opening_phase)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(opening_phase))
    {
        return Some(crate::SCHEMA_WITH_OPENING_PHASES);
    }
    // Schema 229 (docs/adr/8038): a door or window type's frame and leaves and its U value.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_opening_specs)
    {
        return Some(crate::SCHEMA_WITH_OPENING_SPECS);
    }
    // Schema 228 (docs/adr/8038): the room list's finishes and columns.
    if objs.iter().any(kentos_contracts::needs_room_list)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(kentos_contracts::needs_room_list))
    {
        return Some(crate::SCHEMA_WITH_ROOM_LIST);
    }
    // Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı.
    let provision_table = |e: &Entity| {
        matches!(e, Entity::Table(t)
            if matches!(t.source, Some(kentos_contracts::TableSource::Parking {} | kentos_contracts::TableSource::Shelter {})))
    };
    if objs.iter().any(provision_table)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(provision_table))
    {
        return Some(crate::SCHEMA_WITH_PROVISION_TABLES);
    }
    // Schema 226 (docs/adr/8035): the building's sprinkler system.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_sprinklers)
    {
        return Some(crate::SCHEMA_WITH_SPRINKLERS);
    }
    // Schema 225 (docs/adr/8034): the municipality's regulation.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_local_rules)
    {
        return Some(crate::SCHEMA_WITH_LOCAL_RULES);
    }
    // Schema 224 (docs/adr/8032): the site plan.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_site)
    {
        return Some(crate::SCHEMA_WITH_SITE_PLAN);
    }
    // Schema 223 (docs/adr/8031): kat irtifakı's program fields and schedule columns.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| a.program.has_land_shares())
        || objs.iter().any(kentos_contracts::needs_land_shares)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(kentos_contracts::needs_land_shares))
    {
        return Some(crate::SCHEMA_WITH_LAND_SHARES);
    }
    // Schema 222 (docs/adr/8030): the parcel's zoning, a brief's floor area ratio count, Emsal ve TAKS tablosu.
    let zoning_table = |e: &Entity| matches!(e, Entity::Table(t) if matches!(t.source, Some(kentos_contracts::TableSource::Zoning {})));
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| a.has_zoning() || a.program.has_emsal())
        || objs.iter().any(zoning_table)
        || doc
            .blocks
            .iter()
            .flat_map(|b| &b.entities)
            .any(zoning_table)
    {
        return Some(crate::SCHEMA_WITH_ZONING);
    }
    // Schema 221 (docs/adr/8029): a units schedule's regulation areas.
    if objs.iter().any(kentos_contracts::needs_paiy_areas)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(kentos_contracts::needs_paiy_areas))
    {
        return Some(crate::SCHEMA_WITH_PAIY_AREAS);
    }
    // Schema 220 (docs/adr/8028): a type's joinery code, a tag naming it or an opening's size.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_opening_codes)
        || objs.iter().any(kentos_contracts::needs_opening_codes)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(kentos_contracts::needs_opening_codes))
    {
        return Some(crate::SCHEMA_WITH_OPENING_CODES);
    }
    // Schema 219 (docs/adr/8027): a tag framed by an ellipse (a room's number, Mimarlar Odası's).
    if objs.iter().any(kentos_contracts::needs_ellipse_tags)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(kentos_contracts::needs_ellipse_tags))
    {
        return Some(crate::SCHEMA_WITH_ELLIPSE_TAGS);
    }
    // Schema 218 (docs/adr/8013): how the project's plan lines are weighted.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_line_groups)
    {
        return Some(crate::SCHEMA_WITH_LINE_GROUPS);
    }
    // Schema 217 (docs/adr/8012): the project's plan cut height.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_plan_cut)
    {
        return Some(crate::SCHEMA_WITH_PLAN_CUT);
    }
    // Schema 215: a review note recording a decision.
    if kentos_contracts::review_notes_have_decisions(&doc.settings.review_notes) {
        return Some(crate::SCHEMA_WITH_REVIEW_DECISIONS);
    }
    // Schema 208 (docs/adr/2580): a constraint naming a boundary edge, a map bond.
    if doc
        .constraints
        .constraints
        .iter()
        .any(|c| kentos_contracts::rule_is_map_bond(&c.rule))
    {
        return Some(crate::SCHEMA_WITH_BOUNDARY_BONDS);
    }
    None
}

/// [`schema_of`]'s part 2: from schema 193 down to the one newer than 150; none when the
/// drawing has none of their fields.
fn schema_newer(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> Option<u32> {
    // Schema 190 (docs/adr/1129): standards findings the project accepts.
    if !doc.settings.standard_exceptions.is_empty() {
        return Some(crate::SCHEMA_WITH_STANDARD_EXCEPTIONS);
    }
    // Schema 187 (docs/adr/1025): a leader style that names the text style of its note.
    if doc
        .settings
        .leader_styles
        .iter()
        .any(|s| s.text_style.is_some())
    {
        return Some(crate::SCHEMA_WITH_LEADER_TEXT_STYLES);
    }
    // Schema 186 (docs/adr/1023): a dimension style that names the text style of its value.
    if doc
        .settings
        .dimension_styles
        .iter()
        .any(|s| s.text_style.is_some())
    {
        return Some(crate::SCHEMA_WITH_DIMENSION_TEXT_STYLES);
    }
    // Schema 185 (docs/adr/1126 §2–§3): the project's table styles, a table that follows one.
    if !doc.settings.table_styles.is_empty()
        || objs
            .iter()
            .any(|e| matches!(e, Entity::Table(t) if t.table_style.is_some()))
    {
        return Some(crate::SCHEMA_WITH_TABLE_STYLES);
    }
    // Schema 184 (docs/adr/1120 §4): a Big Font beside a text style's font, an SHX unifont or Big Font resource.
    if doc
        .settings
        .text_styles
        .iter()
        .any(|s| s.big_font_file.is_some())
        || doc
            .styles
            .items
            .iter()
            .any(kentos_contracts::shape_resource::is_font_form)
    {
        return Some(crate::SCHEMA_WITH_SHX_FONTS);
    }
    // Schema 183 (docs/adr/1100 §3): the approved sheet template revisions.
    if !doc.settings.approved_sheet_templates.is_empty() {
        return Some(crate::SCHEMA_WITH_APPROVED_SHEET_TEMPLATES);
    }
    // Schema 182 (docs/adr/1030): a table's parts, a cell of several lines or a data extraction table.
    let extracted = |e: &Entity| {
        matches!(e, Entity::Table(t)
            if t.breaks.is_some()
                || matches!(t.source, Some(kentos_contracts::TableSource::Extraction(_)))
                || t.cells.iter().flatten().any(|w| w.contains('\n')))
    };
    if objs.iter().any(extracted) || doc.blocks.iter().flat_map(|b| &b.entities).any(extracted) {
        return Some(crate::SCHEMA_WITH_EXTRACTION);
    }
    // Schema 181 (docs/adr/1001 §1): a pattern past a LIN file's 12 elements.
    if kentos_contracts::has_long_patterns(&doc.settings.line_types) {
        return Some(crate::SCHEMA_WITH_LONG_PATTERNS);
    }
    // Schema 180 (docs/adr/1000 §2): review notes.
    if !doc.settings.review_notes.is_empty() {
        return Some(crate::SCHEMA_WITH_REVIEW_NOTES);
    }
    if !doc.settings.standard_docs.is_empty() {
        return Some(crate::SCHEMA_WITH_STANDARD_DOCS);
    }
    if doc
        .styles
        .items
        .iter()
        .any(kentos_contracts::shape_resource::is_resource)
    {
        return Some(crate::SCHEMA_WITH_SHAPE_RESOURCES);
    }
    let new_text = |e: &Entity| {
        matches!(e, Entity::Text(t)
        if t.paragraph.layout.as_ref().is_some_and(|l| l.engine.is_some()))
    };
    if objs.iter().any(new_text) || doc.blocks.iter().any(|b| b.entities.iter().any(new_text)) {
        return Some(crate::SCHEMA_WITH_TEXT_ENGINE);
    }
    if doc
        .arrays
        .iter()
        .any(|a| matches!(a.layout, kentos_contracts::ArrayLayout::Lattice { .. }))
    {
        return Some(crate::SCHEMA_WITH_LATTICE_ARRAYS);
    }
    if doc.blocks.iter().any(|b| {
        b.dynamic
            .as_ref()
            .is_some_and(|d| !d.type_parameters.is_empty() || !d.type_values.is_empty())
    }) {
        return Some(crate::SCHEMA_WITH_BLOCK_TYPE_VALUES);
    }
    if doc.blocks.iter().any(|b| {
        b.dynamic
            .as_ref()
            .is_some_and(|d| !d.parameter_groups.is_empty())
    }) {
        return Some(crate::SCHEMA_WITH_BLOCK_PARAMETER_GROUPS);
    }
    if doc
        .blocks
        .iter()
        .any(|b| b.card.as_ref().is_some_and(|c| c.publication.is_some()))
    {
        return Some(crate::SCHEMA_WITH_BLOCK_PUBLICATIONS);
    }
    if doc.constraints.constraints.iter().any(|c| {
        c.rule
            .elements()
            .iter()
            .any(|r| matches!(r.element, kentos_contracts::CadElement::ArcEdge { .. }))
    }) {
        return Some(crate::SCHEMA_WITH_ARC_EDGE_BONDS);
    }
    // Schema 155 (docs/adr/0811): a module instance holding one storey only.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| kentos_contracts::modules_have_instance_storeys(&a.modules))
    {
        return Some(crate::SCHEMA_WITH_INSTANCE_STOREYS);
    }
    // Schema 154 (docs/adr/0808): combinations of design options, a view recipe's combination.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| !a.option_combos.is_empty())
        || doc
            .settings
            .named_views
            .iter()
            .any(|v| v.recipe.as_ref().is_some_and(|r| r.combo.is_some()))
    {
        return Some(crate::SCHEMA_WITH_OPTION_COMBOS);
    }
    // Schema 153 (docs/adr/0807): an XOX slide, two unequal sliding leaves.
    let more = |list: Objs<'_>| list.iter().any(kentos_contracts::needs_slide_more);
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_slide_more)
        || more(objs)
        || doc.blocks.iter().any(|b| more(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_SLIDE_MORE);
    }
    // Schema 152 (docs/adr/0796): a module member on a storey above its instance's base level.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| kentos_contracts::modules_have_storeys(&a.modules))
    {
        return Some(crate::SCHEMA_WITH_MODULE_STOREYS);
    }
    // Schema 151 (docs/adr/0795): a schedule of the program's units, its fields, filter or rows' units.
    if objs.iter().any(unit_schedules)
        || doc
            .blocks
            .iter()
            .any(|b| Objs::Plain(&b.entities).iter().any(unit_schedules))
    {
        return Some(crate::SCHEMA_WITH_UNIT_SCHEDULES);
    }
    None
}

/// Whether an object has a vertex measure (a line's end, a polyline's or a
/// part's `ms`, even one whose every vertex is without): schema 39's fields.
pub(super) fn has_measure(e: &Entity) -> bool {
    match e {
        Entity::Line(l) => l.ma.is_some() || l.mb.is_some(),
        Entity::Polyline(p) | Entity::Polygon(p) => {
            p.ms.is_some()
                || p.parts
                    .as_ref()
                    .is_some_and(|parts| parts.iter().any(|q| q.ms.is_some()))
        }
        _ => false,
    }
}

/// Whether an object writes schema 4's fields: a line's end with a Z, a path's or a hole's `zs`, even one whose every
/// vertex is without. Not whether it has a Z ([`Entity::has_z`]): a written column of nulls needs the schema too
/// (docs/adr/9407 decision 53).
pub(super) fn schema4_zs(e: &Entity) -> bool {
    match e {
        Entity::Line(l) => l.za.is_some() || l.zb.is_some(),
        Entity::Polyline(p) | Entity::Polygon(p) => {
            p.zs.is_some()
                || p.holes
                    .as_ref()
                    .is_some_and(|holes| holes.iter().any(|h| h.zs.is_some()))
        }
        _ => false,
    }
}

/// Whether an object needs schema 138 (docs/adr/0771): a wall with a turning component or a node decision, a bound
/// slab.
pub(crate) fn building_parts(e: &Entity) -> bool {
    match e {
        Entity::Wall(w) => {
            w.wall.components.iter().any(|c| c.wrap)
                || w.wall.joins.start_pass.is_some()
                || w.wall.joins.end_pass.is_some()
        }
        Entity::Slab(s) => s.slab.bound.is_some(),
        _ => false,
    }
}

/// Whether an object needs schema 147 (docs/adr/0784): a schedule with a share field.
pub(crate) fn program_shares(e: &Entity) -> bool {
    matches!(
        e,
        Entity::Table(t) if matches!(
            &t.source,
            Some(kentos_contracts::TableSource::Schedule { columns, .. }) if columns.iter().any(|c| c.field.is_share())
        )
    )
}

/// Whether an object needs schema 151 (docs/adr/0795): a schedule of the program's units, a units field or filter, its
/// rows' units.
pub(crate) fn unit_schedules(e: &Entity) -> bool {
    matches!(
        e,
        Entity::Table(t) if matches!(
            &t.source,
            Some(kentos_contracts::TableSource::Schedule { of, columns, filter, units, .. })
                if kentos_contracts::schedule_units(*of, columns, filter.as_ref(), units)
        )
    )
}

/// Whether an object needs schema 148 (docs/adr/0785): a wall component or a slab bound to a project material.
pub(crate) fn materials(e: &Entity) -> bool {
    match e {
        Entity::Wall(w) => w.wall.components.iter().any(|c| c.material_id.is_some()),
        Entity::Slab(s) => s.slab.material_id.is_some(),
        _ => false,
    }
}

/// Whether an object needs schema 140 (docs/adr/0773): a space in a group, a schedule with a program field.
pub(crate) fn building_program(e: &Entity) -> bool {
    match e {
        Entity::Space(s) => s.space.unit.is_some(),
        Entity::Table(t) => matches!(
            &t.source,
            Some(kentos_contracts::TableSource::Schedule { columns, .. }) if columns.iter().any(|c| c.field.is_program())
        ),
        _ => false,
    }
}

// The layer tree's and the drawing's tests schema_of asks (they were items inside it).

fn snaps(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| n.snap.is_some() || snaps(&n.children))
}

fn composed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.compose.is_some() || composed(&n.children))
}

fn wide(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.fields.iter().any(|f| f.kind.is_wide()) || wide(&n.children))
}

fn withheld(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.fields.iter().any(|f| f.withheld) || withheld(&n.children))
}

fn derived(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.derivation.is_some() || derived(&n.children))
}

fn typed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.geometry.is_some() || typed(&n.children))
}

fn keyed(nodes: &[LayerNode]) -> bool {
    let later = |f: &kentos_contracts::LayerField| {
        f.id.is_some()
            || f.multiple
            || f.values
                .as_ref()
                .is_some_and(|v| v.iter().any(|c| c.retired))
            || f.min_exclusive
            || f.max_exclusive
            || f.unit.is_some()
            || f.values
                .as_ref()
                .is_some_and(|v| v.iter().any(|c| c.description.is_some()))
            || matches!(
                f.kind,
                kentos_contracts::LayerFieldKind::DateTime | kentos_contracts::LayerFieldKind::Time
            )
    };
    nodes
        .iter()
        .any(|n| n.fields.iter().any(later) || keyed(&n.children))
}

fn patterned(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.style.line_pattern.is_some() || patterned(&n.children))
}

fn frozen(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.frozen == Some(true) || frozen(&n.children))
}

fn unprinted(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.plot == Some(false) || unprinted(&n.children))
}

fn schemas(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| !n.fields.is_empty() || schemas(&n.children))
}
