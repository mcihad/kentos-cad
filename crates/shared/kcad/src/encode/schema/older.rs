//! The older half of the schema chain (schema.rs's `schema_of`, plan/bakim.md BK-40): from schema 150 down to 2.

use super::*;

/// [`schema_of`]'s part 3: from schema 150 down to the one newer than 66; none when the
/// drawing has none of their fields.
pub(super) fn schema_older(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> Option<u32> {
    // Schema 150 (docs/adr/0792): a three- or four-leaf sliding door or window, its tracks, a schedule of them.
    let multi = |list: Objs<'_>| list.iter().any(kentos_contracts::needs_multi_slide);
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_multi_slide)
        || multi(objs)
        || doc.blocks.iter().any(|b| multi(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_MULTI_SLIDE);
    }
    // Schema 149 (docs/adr/0788): design option sets, a view recipe's options.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_options)
        || doc
            .settings
            .named_views
            .iter()
            .any(|v| v.recipe.as_ref().is_some_and(|r| !r.options.is_empty()))
    {
        return Some(crate::SCHEMA_WITH_OPTIONS);
    }
    // Schema 148 (docs/adr/0785): the project's materials, a component or a slab bound to one.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_materials)
        || objs.iter().any(materials)
        || doc
            .blocks
            .iter()
            .any(|b| Objs::Plain(&b.entities).iter().any(materials))
        || doc
            .settings
            .wall_styles
            .iter()
            .any(|s| s.components.iter().any(|c| c.material_id.is_some()))
    {
        return Some(crate::SCHEMA_WITH_MATERIALS);
    }
    // Schema 147 (docs/adr/0784): the program's shares, a building's or a wing's levels, a schedule's share fields.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| a.program.has_shares())
        || objs.iter().any(program_shares)
        || doc
            .blocks
            .iter()
            .any(|b| Objs::Plain(&b.entities).iter().any(program_shares))
    {
        return Some(crate::SCHEMA_WITH_PROGRAM_SHARES);
    }
    // Schema 146 (docs/adr/0783): view templates, a recipe's pens, black and white or template.
    if !doc.settings.view_templates.is_empty()
        || doc.settings.named_views.iter().any(|v| {
            v.recipe
                .as_ref()
                .is_some_and(|r| !r.pens.is_empty() || r.mono || r.template.is_some())
        })
    {
        return Some(crate::SCHEMA_WITH_VIEW_TEMPLATES);
    }
    // Schema 145 (docs/adr/0779): a module instance's building-program group.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| kentos_contracts::modules_have_units(&a.modules))
    {
        return Some(crate::SCHEMA_WITH_MODULE_UNITS);
    }
    // Schema 144 (docs/adr/0777): a revolving, pocket or folding door, a sliding door's track, a schedule of them.
    let special = |list: Objs<'_>| list.iter().any(kentos_contracts::needs_special_doors);
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_special_doors)
        || special(objs)
        || doc.blocks.iter().any(|b| special(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_SPECIAL_DOORS);
    }
    // Schema 143 (docs/adr/0781): a view recipe's walls' detail or crop.
    if doc.settings.named_views.iter().any(|v| {
        v.recipe
            .as_ref()
            .is_some_and(|r| r.detail.is_some() || r.crop)
    }) {
        return Some(crate::SCHEMA_WITH_RECIPE_DETAIL);
    }
    // Schema 142 (docs/adr/0775): room modules and their instances.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_modules)
    {
        return Some(crate::SCHEMA_WITH_MODULES);
    }
    // Schema 141 (docs/adr/0774): a named view's recipe.
    if doc.settings.named_views.iter().any(|v| v.recipe.is_some()) {
        return Some(crate::SCHEMA_WITH_VIEW_RECIPES);
    }
    // Schema 140 (docs/adr/0773): the building program, a space's group, a schedule's program field.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| !a.program.is_empty())
        || objs.iter().any(building_program)
        || doc
            .blocks
            .iter()
            .any(|b| Objs::Plain(&b.entities).iter().any(building_program))
    {
        return Some(crate::SCHEMA_WITH_BUILDING_PROGRAM);
    }
    // Schema 139 (docs/adr/0772): door and window types, an opening following one or built, a schedule of widths.
    let opening_typed = |list: Objs<'_>| list.iter().any(kentos_contracts::needs_opening_types);
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_opening_types)
        || opening_typed(objs)
        || doc
            .blocks
            .iter()
            .any(|b| opening_typed(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_OPENING_TYPES);
    }
    // Schema 138 (docs/adr/0771): a turning wall component, a node decision, a bound slab.
    if objs.iter().any(building_parts)
        || doc
            .blocks
            .iter()
            .any(|b| Objs::Plain(&b.entities).iter().any(building_parts))
        || doc
            .settings
            .wall_styles
            .iter()
            .any(|s| s.components.iter().any(|c| c.wrap))
    {
        return Some(crate::SCHEMA_WITH_BUILDING_PARTS);
    }
    // Schema 137 (docs/adr/0770): a constraint naming a wall's line or an opening's jamb.
    if doc
        .constraints
        .constraints
        .iter()
        .any(|c| kentos_contracts::rule_is_architectural(&c.rule))
    {
        return Some(crate::SCHEMA_WITH_ARCH_BONDS);
    }
    // Schema 136 (docs/adr/0758): a layer's indexes.
    if indexed(&doc.layers) {
        return Some(crate::SCHEMA_WITH_LAYER_INDEXES);
    }
    // Schema 135 (docs/adr/0801): what a CAD project is drawn for.
    if doc.settings.cad_work.is_some() {
        return Some(crate::SCHEMA_WITH_CAD_WORK);
    }
    // Schema 134 (docs/adr/0755): a bound table's constraints in its link, a field's list from one of them.
    if checked(&doc.layers)
        || doc
            .settings
            .sources
            .iter()
            .any(|s| !s.checks.is_empty() || !s.uniques.is_empty())
    {
        return Some(crate::SCHEMA_WITH_TABLE_CONSTRAINTS);
    }
    // Schema 133 (docs/adr/0753): a layer field's bound column, what the table makes and refers to.
    if columns(&doc.layers) {
        return Some(crate::SCHEMA_WITH_FIELD_COLUMNS);
    }
    // Schema 132 (docs/adr/0735): the data profiles and mappings the project carries.
    if !doc.settings.profile_files.is_empty() {
        return Some(crate::SCHEMA_WITH_PROFILE_FILES);
    }
    // Schema 131 (docs/adr/0733): a block insert's level and phase, a space's skirting finish, a schedule's fixtures,
    // new fields, type filter, headings or subtotals.
    let fixtures = |es: Objs<'_>| {
        es.iter().any(|e| match e {
            Entity::Insert(i) => !i.arch.is_empty(),
            Entity::Space(s) => s.space.finishes.base.is_some(),
            Entity::Table(t) => matches!(
                &t.source,
                Some(kentos_contracts::TableSource::Schedule { of, columns, filter, sort, .. })
                    if kentos_contracts::schedule_extras(*of, columns, filter.as_ref(), sort)
            ),
            _ => false,
        })
    };
    if fixtures(objs)
        || doc
            .blocks
            .iter()
            .any(|b| fixtures(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_FIXTURES);
    }
    // Schema 130 (docs/adr/0732 §3): Mimari denetim's exceptions.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_audit_exceptions)
    {
        return Some(crate::SCHEMA_WITH_AUDIT_EXCEPTIONS);
    }
    // Schema 129 (docs/adr/0730): a dimension recipe's sheet scales, its values shifted, a member's value placed.
    if doc.dimension_sets.iter().any(|s| {
        !s.scales.is_empty() || !s.tight.is_keep() || s.members.iter().any(|m| m.shift.is_some())
    }) {
        return Some(crate::SCHEMA_WITH_DIMENSION_SET_SCALES);
    }
    // Schema 128 (docs/adr/0729): a façade's or a space's dimension recipe.
    if doc.dimension_sets.iter().any(|s| s.span.is_some()) {
        return Some(crate::SCHEMA_WITH_DIMENSION_SET_SPANS);
    }
    // Schema 127 (docs/adr/0727): the kitchen runs.
    if !doc.casework.is_empty() {
        return Some(crate::SCHEMA_WITH_CASEWORK);
    }
    // Schema 126 (docs/adr/0725): a gapped grid, an anchored or an L column.
    if objs.iter().any(|e| match e {
        Entity::Grid(g) => g.grid.ends.is_some(),
        Entity::Column(c) => {
            c.column.anchor != kentos_contracts::ColumnAnchor::Center
                || c.column.legs.is_some()
                || c.column.shape == kentos_contracts::ColumnShape::LShape
        }
        _ => false,
    }) {
        return Some(crate::SCHEMA_WITH_GRID_COLUMN_FORMS);
    }
    // Schema 125 (docs/adr/0724): a stair whose rise is its level's height, or with a centre post.
    if objs.iter().any(
        |e| matches!(e, Entity::Stair(s) if s.stair.height_from_level || s.stair.post.is_some()),
    ) {
        return Some(crate::SCHEMA_WITH_STAIR_LEVELS);
    }
    // Schema 124 (docs/adr/0723 §2): a ramp bound to its level.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Ramp(r) if r.ramp.base_offset.is_some()))
    {
        return Some(crate::SCHEMA_WITH_RAMP_LEVELS);
    }
    // Schema 123 (docs/adr/0722): a slab.
    if objs.iter().any(|e| matches!(e, Entity::Slab(_))) {
        return Some(crate::SCHEMA_WITH_SLABS);
    }
    // Schema 122 (docs/adr/0721 §4): a block schedule with further columns (of the drawing or a block).
    let columned = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Table(t)
                if matches!(&t.source, Some(kentos_contracts::TableSource::Blocks { columns, .. }) if !columns.is_empty()))
        })
    };
    if columned(objs)
        || doc
            .blocks
            .iter()
            .any(|b| columned(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_SCHEDULE_COLUMNS);
    }
    // Schema 121 (docs/adr/0721): a Kot bound to a level (of the drawing or a block).
    let levelled = |list: Objs<'_>| {
        list.iter()
            .any(|e| matches!(e, Entity::Dimension(d) if d.level.is_some()))
    };
    if levelled(objs)
        || doc
            .blocks
            .iter()
            .any(|b| levelled(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_DIMENSION_LEVELS);
    }
    // Schema 120 (docs/adr/0720): the level and view the drawing opens with.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_level_state)
    {
        return Some(crate::SCHEMA_WITH_LEVEL_STATE);
    }
    // Schema 119 (docs/adr/0719): a niche or flue, an opening too deep for its wall or a schedule of niches (of the
    // drawing or a block).
    let recessed = |list: Objs<'_>| list.iter().any(kentos_contracts::needs_recesses);
    if recessed(objs)
        || doc
            .blocks
            .iter()
            .any(|b| recessed(Objs::Plain(&b.entities)))
    {
        return Some(crate::SCHEMA_WITH_RECESSES);
    }
    // Schema 118 (docs/adr/0711): a dimension (of the drawing or of a block) whose references follow a cut.
    let crossed = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Dimension(d)
                if d.refs.as_ref().is_some_and(|r| r.rule == Some(kentos_contracts::DimensionRule::Cross)))
        })
    };
    if crossed(objs) || doc.blocks.iter().any(|b| crossed(Objs::Plain(&b.entities))) {
        return Some(crate::SCHEMA_WITH_DIMENSION_CROSS);
    }
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Stair(s) if s.stair.bulges.is_some()))
    {
        return Some(crate::SCHEMA_WITH_STAIR_ARCS);
    }
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Space(s) if s.space.void))
    {
        return Some(crate::SCHEMA_WITH_SPACE_VOIDS);
    }
    if objs.iter().any(|e| match e {
        Entity::Stair(s) => s.stair.railings.is_some(),
        Entity::Ramp(r) => r.ramp.railings.is_some(),
        _ => false,
    }) {
        return Some(crate::SCHEMA_WITH_RAILINGS);
    }
    if doc.dimension_sets.iter().any(|s| s.edge.is_some()) {
        return Some(crate::SCHEMA_WITH_DIMENSION_SET_EDGES);
    }
    if !doc.dimension_sets.is_empty() {
        return Some(crate::SCHEMA_WITH_DIMENSION_SETS);
    }
    // Schema 90 (docs/adr/0537): a layer time's system time attributes.
    // Schema 112 (docs/adr/0690): the project's room names, usages and level prefixes.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(kentos_contracts::ArchSettings::has_space_choices)
    {
        return Some(crate::SCHEMA_WITH_SPACE_CHOICES);
    }
    // Schema 111 (docs/adr/0679): a polyline's virtual room separator role.
    let separator = |e: &Entity| matches!(e, Entity::Polyline(p) | Entity::Polygon(p) if p.space_separator.is_some());
    if objs.iter().any(separator) || doc.blocks.iter().any(|b| b.entities.iter().any(separator)) {
        return Some(crate::SCHEMA_WITH_SPACE_SEPARATORS);
    }
    // Schema 110 (docs/adr/0678): a space's chosen sources.
    if objs.iter().any(|e| {
        matches!(e, Entity::Space(s) if s.space.sources.is_some()
            || s.space.broken == Some(kentos_contracts::SpaceBreak::SourceUnavailable))
    }) {
        return Some(crate::SCHEMA_WITH_SPACE_SOURCES);
    }
    // Schema 109 (docs/adr/0674): a space's source scope.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Space(s) if !s.space.scope.is_project()))
    {
        return Some(crate::SCHEMA_WITH_SPACE_SCOPE);
    }
    // Schema 108 (docs/adr/0672): a space's column deduction and its new break reasons.
    if objs.iter().any(|e| {
        matches!(e, Entity::Space(s) if !s.space.columns.is_ignore()
            || s.space.broken.is_some_and(|b| b != kentos_contracts::SpaceBreak::LostEnclosure))
    }) {
        return Some(crate::SCHEMA_WITH_SPACE_COLUMNS);
    }
    // Schema 104 (docs/adr/0629 §5): a layer field of a kind of its own.
    // Schema 107 (docs/adr/0638 §5): a layer field whose values do not leave the drawing.
    if withheld(&doc.layers) {
        return Some(crate::SCHEMA_WITH_WITHHELD_FIELDS);
    }
    // Schema 106 (docs/adr/0633 §3): a layer's dataset description or derivation record.
    if described(&doc.layers) {
        return Some(crate::SCHEMA_WITH_DATASETS);
    }
    // Schema 105 (docs/adr/0632 §4): a join view reading a source's table or summing its joined records.
    if doc
        .settings
        .join_views
        .iter()
        .any(|v| v.source.is_some() || !v.aggregates.is_empty())
    {
        return Some(crate::SCHEMA_WITH_JOIN_SOURCES);
    }
    if wide(&doc.layers) {
        return Some(crate::SCHEMA_WITH_FIELD_KINDS);
    }
    // Schema 103 (docs/adr/0627 §3): a raster showing a GeoPackage tile table.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Raster(r) if r.raster.tiles.is_some()))
    {
        return Some(crate::SCHEMA_WITH_RASTER_TILES);
    }
    // Schema 102 (docs/adr/0622 §5): a layer's type, the project's Otomatik seçim.
    if doc.settings.auto_select.is_some() || typed(&doc.layers) {
        return Some(crate::SCHEMA_WITH_LAYER_GEOMETRY);
    }
    // Schema 101 (docs/adr/0598 §1): what the split and merged objects came from.
    if !doc.settings.lineage.is_empty() {
        return Some(crate::SCHEMA_WITH_LINEAGE);
    }
    // Schema 100 (docs/adr/0594 §1): a georeference record's targets' system as a definition.
    if objs.iter().any(
        |e| matches!(e, Entity::Raster(r) if r.raster.georef.as_ref().is_some_and(|g| g.crs.is_some())),
    ) {
        return Some(crate::SCHEMA_WITH_GEOREF_CRS);
    }
    // Schema 99 (docs/adr/0589): a topology exception's geometry digest.
    if doc
        .settings
        .topology
        .as_ref()
        .is_some_and(|t| t.exceptions.iter().any(|x| x.digest.is_some()))
    {
        return Some(crate::SCHEMA_WITH_EXCEPTION_DIGESTS);
    }
    // Schema 98 (docs/adr/0583): a layer's source system, the map's system.
    if doc.settings.map_srid.is_some() || source_crs(&doc.layers) {
        return Some(crate::SCHEMA_WITH_SOURCE_CRS);
    }
    // Schema 97 (docs/adr/0569): the project's links of event layers to their routes.
    if !doc.settings.linear_events.is_empty() {
        return Some(crate::SCHEMA_WITH_LINEAR_EVENTS);
    }
    // Schema 96 (docs/adr/0568): a closure's weekdays or hours.
    if doc
        .settings
        .networks
        .iter()
        .filter_map(|n| n.closures.as_ref())
        .any(|c| c.days.is_some() || c.hours.is_some())
    {
        return Some(crate::SCHEMA_WITH_TIMED_CLOSURES);
    }
    // Schema 95 (docs/adr/0567): a network's vehicle profiles or dated closures.
    if doc
        .settings
        .networks
        .iter()
        .any(|n| !n.profiles.is_empty() || n.closures.is_some())
    {
        return Some(crate::SCHEMA_WITH_NETWORK_PROFILES);
    }
    // Schema 94 (docs/adr/0562): a device's configurations, the subnetworks' keepCurrent.
    if doc.settings.networks.iter().any(|n| {
        n.terminals.as_ref().is_some_and(|t| {
            t.devices
                .iter()
                .any(|d| d.by.is_some() || !d.configs.is_empty())
        }) || n.subnetworks.as_ref().is_some_and(|s| s.keep_current)
    }) {
        return Some(crate::SCHEMA_WITH_NETWORK_CONFIGS);
    }
    // Schema 93 (docs/adr/0557): a network's terminals or subnetworks.
    if doc
        .settings
        .networks
        .iter()
        .any(|n| n.terminals.is_some() || n.subnetworks.is_some())
    {
        return Some(crate::SCHEMA_WITH_NETWORK_TERMINALS);
    }
    // Schema 91 (docs/adr/0538 §1): the bound layers' bases.
    if doc.settings.source_bases.iter().any(|b| b.fields.is_some()) {
        return Some(crate::SCHEMA_WITH_SOURCE_FIELD_BASES);
    }
    if !doc.settings.source_bases.is_empty() {
        return Some(crate::SCHEMA_WITH_SOURCE_BASES);
    }
    if recorded(&doc.layers) {
        return Some(crate::SCHEMA_WITH_RECORDED_TIME);
    }
    // Schema 89 (docs/adr/0527): the project's join views.
    if !doc.settings.join_views.is_empty() {
        return Some(crate::SCHEMA_WITH_JOIN_VIEWS);
    }
    // Schema 88 (docs/adr/0518 §1): a raster's georeference record.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Raster(r) if r.raster.georef.is_some()))
    {
        return Some(crate::SCHEMA_WITH_GEOREF);
    }
    // Schema 87 (docs/adr/0521): a network's turns or levels, a speed cost's time profile.
    if doc.settings.networks.iter().any(|n| {
        n.turns.is_some() || n.levels.is_some() || n.costs.iter().any(|c| !c.periods.is_empty())
    }) {
        return Some(crate::SCHEMA_WITH_NETWORK_TURNS);
    }
    // Schema 86 (docs/adr/0519 §1): what the elevations are, the coordinates' epoch.
    if doc.settings.heights.is_some() || doc.settings.coordinate_epoch.is_some() {
        return Some(crate::SCHEMA_WITH_HEIGHTS);
    }
    // Schema 85 (docs/adr/0351): an insert's clipping, a PDF underlay.
    let clipped = |es: Objs<'_>| {
        es.iter()
            .any(|e| matches!(e, Entity::Insert(i) if i.clipping.is_some()))
    };
    if clipped(objs)
        || doc.blocks.iter().any(|b| {
            clipped(Objs::Plain(&b.entities))
                || b.xref
                    .as_ref()
                    .is_some_and(|x| x.page.is_some() || x.underlay.is_some())
        })
    {
        return Some(crate::SCHEMA_WITH_CLIPPING);
    }
    // Schema 84 (docs/adr/0349 §1): the external references' search paths.
    if !doc.settings.xref_paths.is_empty() {
        return Some(crate::SCHEMA_WITH_XREF_PATHS);
    }
    // Schema 83 (docs/adr/0348 §1): an external reference.
    if doc.blocks.iter().any(|b| b.xref.is_some()) {
        return Some(crate::SCHEMA_WITH_XREFS);
    }
    // Schema 82 (docs/adr/0346 §2): the project's phase view.
    if doc
        .settings
        .arch
        .as_ref()
        .is_some_and(|a| a.phase_view.is_some())
    {
        return Some(crate::SCHEMA_WITH_PHASES);
    }
    // Schema 81 (docs/adr/0345): a view mark, or a named view with its own id.
    if objs.iter().any(|e| matches!(e, Entity::ViewMark(_)))
        || doc.settings.named_views.iter().any(|v| !v.id.is_empty())
    {
        return Some(crate::SCHEMA_WITH_VIEWMARKS);
    }
    // Schema 80 (docs/adr/0344): a tag, or a table's schedule of the drawing's objects.
    let scheduled = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Tag(_))
                || matches!(e, Entity::Table(t) if matches!(t.source, Some(kentos_contracts::TableSource::Schedule { .. })))
        })
    };
    if scheduled(objs) {
        return Some(crate::SCHEMA_WITH_TAGS);
    }
    // Schema 79 (docs/adr/0343): a grid, a column, a stair or a ramp.
    if objs.iter().any(|e| {
        matches!(
            e,
            Entity::Grid(_) | Entity::Column(_) | Entity::Stair(_) | Entity::Ramp(_)
        )
    }) {
        return Some(crate::SCHEMA_WITH_ARCH_ELEMENTS);
    }
    // Schema 78 (docs/adr/0342): a space, or the project's space method.
    if objs.iter().any(|e| matches!(e, Entity::Space(_)))
        || doc
            .settings
            .arch
            .as_ref()
            .is_some_and(|a| a.space_method.is_some())
    {
        return Some(crate::SCHEMA_WITH_SPACES);
    }
    // Schema 77 (docs/adr/0341): an opening.
    if objs.iter().any(|e| matches!(e, Entity::Opening(_))) {
        return Some(crate::SCHEMA_WITH_OPENINGS);
    }
    // Schema 76 (docs/adr/0340): a wall's joins or cleanup, a component's priority.
    let ranked = |cs: &[kentos_contracts::WallComponent]| cs.iter().any(|c| c.priority.is_some());
    if objs.iter().any(|e| {
        matches!(e, Entity::Wall(w) if !w.wall.joins.is_auto() || !w.wall.cleanup || ranked(&w.wall.components))
    }) || doc.settings.wall_styles.iter().any(|s| ranked(&s.components))
    {
        return Some(crate::SCHEMA_WITH_WALL_JOINS);
    }
    // Schema 75 (docs/adr/0339): a wall, a wall style or the architectural settings.
    if objs.iter().any(|e| matches!(e, Entity::Wall(_)))
        || !doc.settings.wall_styles.is_empty()
        || doc.settings.arch.is_some()
    {
        return Some(crate::SCHEMA_WITH_WALLS);
    }
    // Schema 74 (docs/adr/0503): a layer bound to its source.
    if !doc.settings.sources.is_empty() {
        return Some(crate::SCHEMA_WITH_SOURCES);
    }
    // Schema 72 (docs/adr/0401, 0405, 0408, 0410, 0412, 0413, 0418, 0430): a form, a value list or a relation of the
    // project, a layer field's stable id, its several values, its link to a list, a retired value or its date-and-time
    // or time kind, a layer's table rules, or a record without a geometry.
    // Schema 73 (docs/adr/0334): constraints or parameters.
    if !doc.constraints.is_empty() {
        return Some(crate::SCHEMA_WITH_CONSTRAINTS);
    }
    // The project's value lists and relations and a field's link to a list are schema 72's too (docs/adr/0430, 0405).
    if !doc.settings.forms.is_empty()
        || !doc.settings.domains.is_empty()
        || !doc.settings.relations.is_empty()
        || keyed(&doc.layers)
        || objs.iter().any(|e| matches!(e, Entity::Record(_)))
    {
        return Some(crate::SCHEMA_WITH_FORMS);
    }
    // Schema 71 (docs/adr/0331): the project's hatch patterns, a pattern's own origin, an annotative hatch.
    if !doc.settings.hatch_patterns.is_empty()
        || objs.iter().any(|e| {
            matches!(e, Entity::Hatch(h) if h.pattern.origin.is_some() || h.annotative.is_some())
        })
        || doc.blocks.iter().any(|b| {
            b.entities.iter().any(|e| {
                matches!(e, Entity::Hatch(h) if h.pattern.origin.is_some() || h.annotative.is_some())
            })
        })
    {
        return Some(crate::SCHEMA_WITH_HATCH_EXTRAS);
    }
    // Schema 70 (docs/adr/0329 §3): a face's tie closed across gaps.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Hatch(h) if h.assoc.as_ref().is_some_and(|a| a.gap.is_some())))
    {
        return Some(crate::SCHEMA_WITH_HATCH_GAPS);
    }
    // Schema 69 (docs/adr/0328): a hatch's exact boundary or a tie to a face's line work.
    let bounded = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Hatch(h)
                if h.boundary.is_some() || h.assoc.as_ref().is_some_and(|a| !a.bounds.is_empty()))
        })
    };
    if bounded(objs) || doc.blocks.iter().any(|b| bounded(Objs::Plain(&b.entities))) {
        return Some(crate::SCHEMA_WITH_HATCH_BOUNDARIES);
    }
    // Schema 68 (docs/adr/0327): a table's styles, formulas, fields, linked file or block schedule.
    let tabled = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Table(t)
                if !t.styles.is_empty()
                    || !t.formulas.is_empty()
                    || !t.fields.is_empty()
                    || matches!(&t.source, Some(kentos_contracts::TableSource::Blocks { .. }))
                    || matches!(&t.source, Some(kentos_contracts::TableSource::File { path, digest, copy, overrides, key_column, .. })
                        if path.is_some() || digest.is_some() || copy.is_some() || !overrides.is_keep() || key_column.is_some()))
        })
    };
    if tabled(objs) {
        return Some(crate::SCHEMA_WITH_TABLE_CELLS);
    }
    // Schema 67 (docs/adr/0326): a leader's arms, tip, blocks or style, or the project's leader styles.
    let multi = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Leader(l)
                if !l.arms.is_empty() || l.tip.is_some() || !l.blocks.is_empty() || l.leader_style.is_some())
        })
    };
    if multi(objs)
        || doc.blocks.iter().any(|b| multi(Objs::Plain(&b.entities)))
        || !doc.settings.leader_styles.is_empty()
    {
        return Some(crate::SCHEMA_WITH_MULTILEADER);
    }
    None
}

/// [`schema_of`]'s last part: schemas 66 down to 2.
pub(super) fn schema_oldest(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> u32 {
    // Schema 66 (docs/adr/0325): a text's fields (of the drawing or of a block).
    let fielded = |list: Objs<'_>| {
        list.iter()
            .any(|e| matches!(e, Entity::Text(t) if !t.paragraph.fields.is_empty()))
    };
    if fielded(objs) || doc.blocks.iter().any(|b| fielded(Objs::Plain(&b.entities))) {
        return crate::SCHEMA_WITH_TEXT_FIELDS;
    }
    // Schema 65 (docs/adr/0324): a text's layout or a stacked fraction (of the drawing or of a block).
    let laid = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Text(t) => {
                t.paragraph.layout.is_some()
                    || t.paragraph
                        .runs
                        .iter()
                        .any(|r| r.script == Some(kentos_contracts::TextScript::Stack))
            }
            _ => false,
        })
    };
    if laid(objs) || doc.blocks.iter().any(|b| laid(Objs::Plain(&b.entities))) {
        return crate::SCHEMA_WITH_PARAGRAPH_LAYOUT;
    }
    // Schema 64 (docs/adr/0323): an annotative text, dimension or leader (of the drawing or of a block); an insert's
    // scales come with the named extension `kentos.annotative-inserts` (docs/adr/9385), not a schema.
    let scaled = |list: Objs<'_>| {
        list.iter().any(|e| {
            !matches!(e, Entity::Insert(_)) && kentos_contracts::annotative_of(e).is_some()
        })
    };
    if scaled(objs) || doc.blocks.iter().any(|b| scaled(Objs::Plain(&b.entities))) {
        return crate::SCHEMA_WITH_ANNOTATIVE;
    }
    // Schema 63 (docs/adr/0322 §5): a text's or a dimension's overrides (of the drawing or of a block).
    let overridden = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Text(t) => !t.face.overrides.is_empty(),
            Entity::Dimension(d) => !d.look.overrides.is_empty(),
            _ => false,
        })
    };
    if overridden(objs)
        || doc
            .blocks
            .iter()
            .any(|b| overridden(Objs::Plain(&b.entities)))
    {
        return crate::SCHEMA_WITH_OVERRIDES;
    }
    // Schema 62 (docs/adr/0322): a centre mark, an axis or a level (of the drawing or of a block), or a pair rule.
    let marked = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Dimension(d)
                if d.style.is_some_and(DimensionStyle::is_schema_62)
                    || d.refs.as_ref().is_some_and(|r| r.rule == Some(kentos_contracts::DimensionRule::Pair)))
        })
    };
    if marked(objs) || doc.blocks.iter().any(|b| marked(Objs::Plain(&b.entities))) {
        return crate::SCHEMA_WITH_DIMENSION_MARKS;
    }
    // Schema 61 (docs/adr/0321): a dimension's options, moved value or breaks (of the drawing or of a block), or a
    // dimension style's options.
    let optioned = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Dimension(d)
                if d.look.options.is_some() || d.text_shift.is_some() || !d.breaks.is_empty())
        })
    };
    if optioned(objs)
        || doc
            .blocks
            .iter()
            .any(|b| optioned(Objs::Plain(&b.entities)))
        || doc
            .settings
            .dimension_styles
            .iter()
            .any(|s| s.options.is_some())
    {
        return crate::SCHEMA_WITH_DIMENSION_OPTIONS;
    }
    // Schema 60 (docs/adr/0320 §1): a dimension's references' rule (in the drawing only: a block's dimensions keep none).
    if objs.iter().any(
        |e| matches!(e, Entity::Dimension(d) if d.refs.as_ref().is_some_and(|r| r.rule.is_some())),
    ) {
        return crate::SCHEMA_WITH_DIMENSION_RULES;
    }
    // Schema 59 (docs/adr/0318): a block's dynamic part or an insert's parameter values, of the drawing or of a block.
    let valued = |list: Objs<'_>| {
        list.iter()
            .any(|e| matches!(e, kentos_contracts::Entity::Insert(i) if !i.parameters.is_empty()))
    };
    if valued(objs)
        || doc
            .blocks
            .iter()
            .any(|b| b.dynamic.is_some() || valued(Objs::Plain(&b.entities)))
    {
        return crate::SCHEMA_WITH_DYNAMIC_BLOCKS;
    }
    // Schema 58 (docs/adr/0317 §1, §4): an attribute definition's option, an insert's moved attribute (of the drawing
    // or of a block definition) or a block's card.
    let placed = |list: Objs<'_>| {
        list.iter().any(
            |e| matches!(e, kentos_contracts::Entity::Insert(i) if !i.attribute_places.is_empty()),
        )
    };
    if placed(objs)
        || doc.blocks.iter().any(|b| {
            b.card.is_some()
                || placed(Objs::Plain(&b.entities))
                || b.attributes
                    .iter()
                    .any(|a| a.options != kentos_contracts::AttributeOptions::default())
        })
    {
        return crate::SCHEMA_WITH_BLOCK_CARDS;
    }
    // Schema 57 (docs/adr/0315 §3, §4): an insert's own y factor, of the drawing or of a block definition, or a
    // block's unit.
    let stretched = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, kentos_contracts::Entity::Insert(i) if i.y_scale.is_some_and(|y| y != i.scale))
        })
    };
    if stretched(objs)
        || doc
            .blocks
            .iter()
            .any(|b| b.units.is_some() || stretched(Objs::Plain(&b.entities)))
    {
        return crate::SCHEMA_WITH_BLOCK_EXTRAS;
    }
    // Schema 56 (docs/adr/0313): a line type with a pattern, a line type scale, a pattern named by a layer, a layer
    // state's style or an object of the drawing or of a block definition.
    let named = |list: Objs<'_>| list.iter().any(|e| e.base().look.line_pattern.is_some());
    if !doc.settings.line_types.is_empty()
        || doc.settings.line_type_scale.is_some()
        || patterned(&doc.layers)
        || doc
            .settings
            .layer_states
            .iter()
            .flat_map(|s| &s.nodes)
            .any(|n| n.style.as_ref().is_some_and(|s| s.line_pattern.is_some()))
        || named(objs)
        || doc.blocks.iter().any(|b| named(Objs::Plain(&b.entities)))
    {
        return crate::SCHEMA_WITH_PATTERNS;
    }
    // Schema 55 (docs/adr/0311): a frozen node, or a layer state keeping freezes and printing.
    if frozen(&doc.layers)
        || doc
            .settings
            .layer_states
            .iter()
            .flat_map(|s| &s.nodes)
            .any(|n| n.frozen.is_some() || n.plot.is_some())
    {
        return crate::SCHEMA_WITH_FROZEN;
    }
    // Schema 54 (docs/adr/0310): an area's mask, a block definition's too.
    let masks = |list: Objs<'_>| list.iter().any(|e| e.base().look.wipeout.is_some());
    if masks(objs) || doc.blocks.iter().any(|b| masks(Objs::Plain(&b.entities))) {
        return crate::SCHEMA_WITH_WIPEOUTS;
    }
    // Schema 53 (docs/adr/0300): an associative array.
    if !doc.arrays.is_empty() {
        return SCHEMA_WITH_ARRAYS;
    }
    // Schema 52 (docs/adr/0285): a named view.
    if !doc.settings.named_views.is_empty() {
        return SCHEMA_WITH_VIEWS;
    }
    // Schema 51 (docs/adr/0263): a dimension's reference along an edge or inside a block.
    let extended = |r: &kentos_contracts::SubRef| {
        matches!(r.place, kentos_contracts::SubPlace::Along { .. }) || !r.path.is_empty()
    };
    if objs.iter().any(|e| {
        matches!(e, kentos_contracts::Entity::Dimension(d)
            if d.refs.as_ref().is_some_and(|r| r.each().any(|(_, s)| extended(s))))
    }) {
        return SCHEMA_WITH_SUBREF_EXTRAS;
    }
    // Schema 50 (docs/adr/0262): an inch or foot drawing, or a length style.
    if doc.settings.drawing_unit.is_some_and(|u| u.imperial())
        || doc.settings.length_style.is_some()
    {
        return SCHEMA_WITH_IMPERIAL;
    }
    // Schema 49 (docs/adr/0261): a user coordinate system, current or named.
    if doc.settings.ucs.is_some() || !doc.settings.named_ucs.is_empty() {
        return SCHEMA_WITH_UCS;
    }
    // Schema 48 (docs/adr/0260): an object's look, a block definition's too, or a layer not printed.
    let looks = |list: Objs<'_>| list.iter().any(|e| !e.base().look.is_empty_in_schema());
    if looks(objs)
        || doc.blocks.iter().any(|b| looks(Objs::Plain(&b.entities)))
        || unprinted(&doc.layers)
    {
        return SCHEMA_WITH_LOOK;
    }
    // Schema 47 (docs/adr/0259): a NURBS curve, a block definition's too.
    let curves = |list: Objs<'_>| list.iter().any(|e| matches!(e, Entity::Nurbs(_)));
    if curves(objs) || doc.blocks.iter().any(|b| curves(Objs::Plain(&b.entities))) {
        return SCHEMA_WITH_NURBS;
    }
    // Schema 46 (docs/adr/0258): a closed or a wide polyline, a block definition's too.
    let extras = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Polyline(p) => p.closed || p.widths.is_some(),
            _ => false,
        })
    };
    if extras(objs) || doc.blocks.iter().any(|b| extras(Objs::Plain(&b.entities))) {
        return SCHEMA_WITH_POLYLINE_EXTRAS;
    }
    // Schema 45 (docs/adr/0253 §6): the requests the drawing executed.
    if !doc.requests.is_empty() {
        return SCHEMA_WITH_REQUESTS;
    }
    // Schema 44 (docs/adr/0251): the project's sheet book.
    if doc.sheets.is_some() {
        return SCHEMA_WITH_SHEETS;
    }
    // Schema 43 (docs/adr/0249 §4): a dimension's references (the drawing's only; a block
    // definition's are refused).
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Dimension(d) if d.refs.is_some()))
    {
        return SCHEMA_WITH_DIMENSION_REFS;
    }
    // Schema 42 (docs/adr/0229 §2): the project's address data.
    if !doc.settings.address_locators.is_empty() {
        return SCHEMA_WITH_ADDRESSES;
    }
    // Schema 41 (docs/adr/0226 §3, §4): a layer's composition.
    if composed(&doc.layers) {
        return SCHEMA_WITH_COMPOSE;
    }
    // Schema 40 (docs/adr/0225): an object's attachment, a layer's action or card.
    if objs.iter().any(|e| !e.base().attachments.is_empty()) || informed(&doc.layers) {
        return SCHEMA_WITH_ATTACHMENTS;
    }
    // Schema 39 (docs/adr/0224): a vertex measure of an object of the drawing or of a block definition.
    if objs.iter().any(has_measure)
        || doc
            .blocks
            .iter()
            .any(|b| b.entities.iter().any(has_measure))
    {
        return SCHEMA_WITH_MEASURES;
    }
    // Schema 38 (docs/adr/0243): a raster showing a NetCDF variable, or a mesh's lines.
    if objs.iter().any(|e| match e {
        Entity::Raster(r) => r.raster.dataset.is_some() || r.raster.style.edges.is_some(),
        _ => false,
    }) {
        return SCHEMA_WITH_MULTIDIM;
    }
    // Schema 37 (docs/adr/0214): the project's variables.
    if !doc.settings.variables.is_empty() {
        return SCHEMA_WITH_VARIABLES;
    }
    // Schema 36 (docs/adr/0212): the label engine's fields, a layer's labelling, an object's pins (a layer
    // state's style counts too).
    if labelled(&doc.layers)
        || objs.iter().any(|e| !e.base().label_pins.is_empty())
        || doc
            .settings
            .layer_states
            .iter()
            .flat_map(|s| &s.nodes)
            .any(|n| {
                n.style.as_ref().is_some_and(|st| {
                    st.labels.is_some() || st.label.as_ref().is_some_and(labels::has_engine_fields)
                })
            })
    {
        return SCHEMA_WITH_LABELS;
    }
    // Schema 35 (docs/adr/0211): a layer's filter.
    if filters(&doc.layers) {
        return SCHEMA_WITH_FILTERS;
    }
    // Schema 34 (docs/adr/0210): a layer's time, a scenario, a scenario layer's base layer.
    if temporal(&doc.layers) {
        return SCHEMA_WITH_TEMPORAL;
    }
    // Schema 33 (docs/adr/0209): the project's networks.
    if !doc.settings.networks.is_empty() {
        return SCHEMA_WITH_NETWORKS;
    }
    // Schema 32 (docs/adr/0208): a layer drawn from a service, a layer's
    // feed, or the project's connections.
    if services(&doc.layers) || !doc.settings.connections.is_empty() {
        return SCHEMA_WITH_SERVICES;
    }
    // Schema 31 (docs/adr/0207): a point cloud, or a raster read from an address; the drawing's only.
    if objs.iter().any(|e| match e {
        Entity::PointCloud(_) => true,
        Entity::Raster(r) => r.raster.url.is_some(),
        _ => false,
    }) {
        return SCHEMA_WITH_POINT_CLOUDS;
    }
    // Schema 30 (docs/adr/0205): annotation heights, a dimension's lines, a
    // leader's arrowhead size or one of the DXF arrowheads.
    let annotated = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Dimension(d) => d.look.has_lines(),
            Entity::Leader(l) => l.arrow_size.is_some() || l.arrow.is_some_and(|a| a.is_added()),
            _ => false,
        })
    };
    if has_heights(&doc.settings)
        || doc
            .settings
            .dimension_styles
            .iter()
            .any(DimensionStyleDef::has_lines)
        || annotated(objs)
        || doc
            .blocks
            .iter()
            .any(|b| annotated(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_ANNOTATION;
    }
    // A raster is the drawing's only (docs/adr/0204 §2).
    if objs.iter().any(|e| matches!(e, Entity::Raster(_))) {
        return SCHEMA_WITH_RASTERS;
    }
    if doc
        .settings
        .survey
        .as_ref()
        .is_some_and(SurveySettings::has_sigmas)
    {
        return SCHEMA_WITH_SURVEY_SIGMAS;
    }
    if doc.settings.topology.is_some() {
        return SCHEMA_WITH_TOPOLOGY;
    }
    if schemas(&doc.layers) {
        return SCHEMA_WITH_LAYER_FIELDS;
    }
    let line_parts = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Polyline(p) => p.parts.is_some(),
            Entity::Point(p) => p.parts.is_some(),
            _ => false,
        })
    };
    let paragraphs = |list: Objs<'_>| {
        list.iter()
            .any(|e| matches!(e, Entity::Text(t) if !t.paragraph.is_plain()))
    };
    let styled = |list: Objs<'_>| {
        list.iter().any(|e| match e {
            Entity::Text(t) => !t.face.is_plain(),
            Entity::Dimension(d) => !d.look.is_plain(),
            _ => false,
        })
    };
    let patterned = |list: Objs<'_>| {
        list.iter().any(
            |e| matches!(e, Entity::Hatch(h) if h.pattern.has_definition() || h.assoc.is_some()),
        )
    };
    let curved = |list: Objs<'_>| {
        list.iter()
            .any(|e| matches!(e, Entity::Text(t) if t.path.is_some()))
    };
    if curved(objs) || doc.blocks.iter().any(|b| curved(Objs::Plain(&b.entities))) {
        return SCHEMA_WITH_TEXT_PATHS;
    }
    // A picture is the drawing's only (docs/adr/0192 §1).
    if objs.iter().any(|e| matches!(e, Entity::Image(_))) {
        return SCHEMA_WITH_IMAGES;
    }
    if patterned(objs)
        || doc
            .blocks
            .iter()
            .any(|b| patterned(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_HATCH_PATTERNS;
    }
    if objs.iter().any(|e| matches!(e, Entity::Table(_))) {
        return SCHEMA_WITH_TABLES;
    }
    if !doc.settings.text_styles.is_empty()
        || !doc.settings.dimension_styles.is_empty()
        || styled(objs)
        || doc.blocks.iter().any(|b| styled(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_STYLES;
    }
    if paragraphs(objs)
        || doc
            .blocks
            .iter()
            .any(|b| paragraphs(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_PARAGRAPHS;
    }
    if !doc.settings.layer_states.is_empty() {
        return SCHEMA_WITH_LAYER_STATES;
    }
    // A block definition's texts have no link: only the drawing's (docs/adr/0175 §4).
    if objs
        .iter()
        .any(|e| matches!(e, Entity::Text(t) if t.label_of.is_some() || t.label_scale.is_some()))
    {
        return SCHEMA_WITH_LINKED_TEXTS;
    }
    if line_parts(objs)
        || doc
            .blocks
            .iter()
            .any(|b| line_parts(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_LINE_PARTS;
    }
    let s = &doc.settings;
    if s.survey.as_ref().is_some_and(SurveySettings::has_ground) {
        return SCHEMA_WITH_GROUND;
    }
    if s.survey.as_ref().is_some_and(SurveySettings::has_traverse) {
        return SCHEMA_WITH_TRAVERSE_TOLERANCES;
    }
    if s.survey.is_some() {
        return SCHEMA_WITH_SURVEY;
    }
    if s.custom_crs.is_some() || s.second_custom_crs.is_some() || !s.datum_transforms.is_empty() {
        return SCHEMA_WITH_CUSTOM_CRS;
    }
    if doc.settings.second_srid.is_some() {
        return SCHEMA_WITH_SECOND_SRID;
    }
    if doc.settings.drawing_unit.is_some() {
        return SCHEMA_WITH_DRAWING_UNIT;
    }
    if snaps(&doc.layers) {
        return SCHEMA_WITH_LAYER_SNAP;
    }
    let dimensions = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Dimension(d) if d.mask
                || d.za.is_some()
                || d.zb.is_some()
                || d.style.is_some_and(DimensionStyle::is_schema_9))
        })
    };
    if dimensions(objs)
        || doc
            .blocks
            .iter()
            .any(|b| dimensions(Objs::Plain(&b.entities)))
    {
        return SCHEMA_WITH_DIMENSIONS;
    }
    let leaders = |list: Objs<'_>| list.iter().any(|e| matches!(e, Entity::Leader(_)));
    if leaders(objs) || doc.blocks.iter().any(|b| leaders(Objs::Plain(&b.entities))) {
        return SCHEMA_WITH_LEADERS;
    }
    let extras = |list: Objs<'_>| {
        list.iter().any(|e| {
            matches!(e, Entity::Text(t) if t.align.is_some() || t.width_factor.is_some() || t.mask)
        })
    };
    if extras(objs)
        || doc.blocks.iter().any(|b| {
            extras(Objs::Plain(&b.entities))
                || b.attributes
                    .iter()
                    .any(|a| a.align.is_some() || a.width_factor.is_some())
        })
    {
        return SCHEMA_WITH_TEXT_EXTRAS;
    }
    if !doc.blocks.is_empty() {
        return SCHEMA_WITH_BLOCKS;
    }
    let mut schema = DOCUMENT_VERSION_2;
    for e in objs.iter() {
        if matches!(e, Entity::Polygon(p) if p.parts.is_some()) {
            // The newest: nothing later in the drawing can change it.
            return SCHEMA_WITH_PARTS;
        }
        if has_elevation(e) {
            schema = SCHEMA_WITH_ELEVATIONS;
        } else if e.base().line_weight.is_some() {
            schema = schema.max(SCHEMA_WITH_LINE_WEIGHTS);
        }
    }
    schema
}
