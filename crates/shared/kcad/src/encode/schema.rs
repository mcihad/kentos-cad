//! Which document schema a payload needs (docs/specs/kcad-v2.md): the newest of the features it holds, checked
//! from the newest down, with the predicates the reader shares.

use super::*;

// The chain's older half (plan/bakim.md BK-40).
mod older;

/// The oldest schema that holds the drawing: 39 when an object of it or of a
/// block definition has a vertex measure (docs/adr/0224), 35 when a layer has a filter
/// (docs/adr/0211), 34 when a layer has a time
/// setting, a group is a scenario or a layer stands for a base layer
/// (docs/adr/0210), 33 when the project has a
/// network (docs/adr/0209), 32 when a layer is drawn from a
/// service or has a feed, or the project has connections (docs/adr/0208), 31
/// when it has a point cloud or a raster read from an address
/// (docs/adr/0207), 30 when the project has
/// annotation heights or a dimension style lines, or a dimension of it or of
/// a block definition has lines or a leader an arrowhead size or one of
/// the DXF arrowheads (docs/adr/0205), 29 when it has a raster
/// (docs/adr/0204 §2), 28 when its survey settings
/// name an a priori standard deviation (docs/adr/0203 §1), 27 when the
/// project has topology settings (docs/adr/0202 §7), 26 when a layer has fields
/// (docs/adr/0199 §1), 25 when a text of it or of a block definition has a
/// curve (docs/adr/0196), 24 when it has a picture (docs/adr/0192), 23 when a
/// hatch has a pattern, a gradient or a tie (docs/adr/0186), 22 when it has a table
/// (docs/adr/0184), 21 when the project has a text
/// or a dimension style or a text or a dimension of it or of a block
/// definition a face or a look (docs/adr/0183), 20 when a text of it or of a
/// block definition has a box, a line spacing or letter formats
/// (docs/adr/0182 §1), 19 when the project has layer
/// states (docs/adr/0177 §4), 18 when a text of it writes an
/// object's label (`labelOf`, `labelScale`), 17 when a polyline or a point,
/// of it or of a block definition, has parts, 16 when its survey settings
/// name the ground, 15 when they name a traverse tolerance, 14 when the project has survey settings, 13 when it has its own systems or datum choices, 12 when it has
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
    // From the newest field down, in four parts in their order (plan/bakim.md BK-40).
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
    // Schema 256 (docs/adr/9198): a node's place on the mobile clients.
    if mobile(&doc.layers) {
        return Some(crate::SCHEMA_WITH_LAYER_MOBILE);
    }
    // Schema 255 (usage review UR-003): the layer each annotation tool draws on.
    if !doc.settings.tool_layers.is_empty() {
        return Some(crate::SCHEMA_WITH_TOOL_LAYERS);
    }
    // Schema 253 (docs/adr/5220): the monitoring reviews the project keeps.
    if !doc.settings.monitoring_reviews.is_empty() {
        return Some(crate::SCHEMA_WITH_MONITORING_REVIEWS);
    }
    // Schema 252 (docs/adr/5200): the adjustments the project keeps.
    if !doc.settings.survey_adjustments.is_empty() {
        return Some(crate::SCHEMA_WITH_KEPT_ADJUSTMENTS);
    }
    // Schema 251 (docs/adr/5100): a point cloud file's place in the drawing.
    if objs
        .iter()
        .any(|e| matches!(e, Entity::PointCloud(c) if c.cloud.placed()))
    {
        return Some(crate::SCHEMA_WITH_CLOUD_POSES);
    }
    // Schema 250 (docs/adr/5040): a zoning plan's kept symbol choices and plan change drafts.
    if doc.settings.zoning_plan.is_some() {
        return Some(crate::SCHEMA_WITH_ZONING_DRAFTS);
    }
    // Schema 249 (docs/adr/5020): the parcel register's stated lengths, drafts or an approval.
    if doc
        .settings
        .parcel_register
        .as_ref()
        .is_some_and(kentos_contracts::ParcelRegister::has_drafts)
    {
        return Some(crate::SCHEMA_WITH_PARCEL_DRAFTS);
    }
    // Schema 248 (docs/adr/4920): a GNSS archive's baseline sessions, kept limits, a network point's velocity.
    if doc
        .settings
        .map_survey
        .as_ref()
        .is_some_and(kentos_contracts::MapSurvey::has_sessions)
    {
        return Some(crate::SCHEMA_WITH_GNSS_SESSIONS);
    }
    // Schema 247 (docs/adr/4880): a map work item's typed layers' profile.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_profiles)
    {
        return Some(crate::SCHEMA_WITH_WORK_PROFILES);
    }
    // Schema 246 (docs/adr/4740): a sheet's contour lines kept as a drawing, a layer as a drawing's source, drawing
    // again whole.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_sheet_contour_drawings)
    {
        return Some(crate::SCHEMA_WITH_SHEET_CONTOUR_DRAWINGS);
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
    // Schema 216 (docs/adr/4220): the parcel register.
    if doc.settings.parcel_register.is_some() {
        return Some(crate::SCHEMA_WITH_PARCEL_REGISTER);
    }
    // Schema 215 (docs/adr/4140): a review note recording a decision.
    if kentos_contracts::review_notes_have_decisions(&doc.settings.review_notes) {
        return Some(crate::SCHEMA_WITH_REVIEW_DECISIONS);
    }
    // Schema 214 (docs/adr/3920): a terrain surface's edit that pastes another surface.
    if doc.settings.road.as_ref().is_some_and(road_has_pastes) {
        return Some(crate::SCHEMA_WITH_SURFACE_PASTES);
    }
    // Schema 213 (docs/adr/3680): a map work item's approval with its objects' values.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_approved_values)
    {
        return Some(crate::SCHEMA_WITH_APPROVED_VALUES);
    }
    // Schema 212 (docs/adr/3560): a pipe run profile kept as a drawing, a network its source.
    if doc.settings.road.as_ref().is_some_and(|r| {
        r.drawings.iter().any(|d| {
            d.command == "cad.pipes.profile"
                || d.sources
                    .iter()
                    .any(|s| s.kind == kentos_contracts::RoadSourceKind::Network)
        })
    }) {
        return Some(crate::SCHEMA_WITH_PIPE_PROFILE_DRAWINGS);
    }
    // Schema 211 (docs/adr/3280): a map work item's approval with its objects' parts' digests.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_approved_parts)
    {
        return Some(crate::SCHEMA_WITH_APPROVED_PARTS);
    }
    // Schema 210 (docs/adr/2880): a map work item's approval with its objects' digests.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_approved_objects)
    {
        return Some(crate::SCHEMA_WITH_APPROVED_OBJECTS);
    }
    // Schema 209 (docs/adr/2840): a road drawing's record with the version that drew it or the revision its write made.
    if doc.settings.road.as_ref().is_some_and(|r| {
        r.drawings
            .iter()
            .any(|d| d.version.is_some() || d.revision.is_some())
    }) {
        return Some(crate::SCHEMA_WITH_DRAWING_PROVENANCE);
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
    // Schema 207 (docs/adr/2520): a known point's own velocity.
    if doc
        .settings
        .map_survey
        .as_ref()
        .is_some_and(kentos_contracts::MapSurvey::has_velocities)
    {
        return Some(crate::SCHEMA_WITH_KNOWN_VELOCITIES);
    }
    // Schema 206 (docs/adr/2080): a map work item's approval stamp, a derivation from an item without a file.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_stamps)
    {
        return Some(crate::SCHEMA_WITH_WORK_STAMPS);
    }
    // Schema 205 (docs/adr/1840): two surfaces' cut and fill zones kept as a drawing.
    if doc.settings.road.as_ref().is_some_and(|r| {
        r.drawings
            .iter()
            .any(|d| d.command == "road.terrains.cutfill")
    }) {
        return Some(crate::SCHEMA_WITH_CUTFILL_DRAWINGS);
    }
    // Schema 204 (docs/adr/1041): a volume approval's sources and algorithm.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_approval_sources)
    {
        return Some(crate::SCHEMA_WITH_ROAD_APPROVAL_SOURCES);
    }
    // Schema 203 (docs/adr/1032): a cloud record's heights as the call said them.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_cloud_conversions)
    {
        return Some(crate::SCHEMA_WITH_ROAD_CLOUD_CONVERSIONS);
    }
    // Schema 202 (docs/adr/1029): a cloud record's vertical system.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_cloud_heights)
    {
        return Some(crate::SCHEMA_WITH_ROAD_CLOUD_HEIGHTS);
    }
    // Schema 201 (docs/adr/1028): an alignment's places beyond its ends.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_places)
    {
        return Some(crate::SCHEMA_WITH_ROAD_PLACES);
    }
    // Schema 200 (docs/adr/0985): an alignment's design speed or a PI's own.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_speed)
    {
        return Some(crate::SCHEMA_WITH_ROAD_SPEED);
    }
    // Schema 199 (docs/adr/1740): a GNSS archive's baselines, known points, network adjustments and network points.
    if doc
        .settings
        .map_survey
        .as_ref()
        .is_some_and(kentos_contracts::MapSurvey::has_network)
    {
        return Some(crate::SCHEMA_WITH_GNSS_NETWORK);
    }
    // Schema 198 (docs/adr/1720): a map project's drawings, and its drawing them again by itself; a zero line's drawing in
    // any project.
    if doc.settings.road.as_ref().is_some_and(|r| {
        r.drawings
            .iter()
            .any(|d| d.command == "road.terrains.zeroline")
    }) || doc.settings.cad_work == Some(kentos_contracts::CadWork::Map)
        && doc
            .settings
            .road
            .as_ref()
            .is_some_and(|r| !r.drawings.is_empty() || r.auto_rebuild)
    {
        return Some(crate::SCHEMA_WITH_MAP_DRAWINGS);
    }
    // Schema 197 (docs/adr/1580): a map project's graded pads.
    if doc.settings.cad_work == Some(kentos_contracts::CadWork::Map)
        && doc
            .settings
            .road
            .as_ref()
            .is_some_and(|r| !r.platforms.is_empty())
    {
        return Some(crate::SCHEMA_WITH_MAP_PLATFORMS);
    }
    // Schema 196 (docs/adr/1560): a terrain surface's edits.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(|r| r.surfaces.iter().any(|s| !s.edits.is_empty()))
    {
        return Some(crate::SCHEMA_WITH_SURFACE_EDITS);
    }
    // Schema 195 (docs/adr/1520): a map project's terrain surfaces.
    if doc.settings.road.is_some() && doc.settings.cad_work == Some(kentos_contracts::CadWork::Map)
    {
        return Some(crate::SCHEMA_WITH_MAP_SURFACES);
    }
    // Schema 194 (docs/adr/1340 §5): a map project's GNSS archive.
    if doc.settings.map_survey.is_some() {
        return Some(crate::SCHEMA_WITH_MAP_SURVEY);
    }
    None
}

/// [`schema_of`]'s part 2: from schema 193 down to the one newer than 150; none when the
/// drawing has none of their fields.
fn schema_newer(doc: &DocumentSnapshotV2, objs: Objs<'_>) -> Option<u32> {
    // Schema 193 (docs/adr/1201 §1): a map work item's file with its relative path.
    if doc
        .settings
        .map_work
        .as_ref()
        .is_some_and(kentos_contracts::MapWork::has_relative)
    {
        return Some(crate::SCHEMA_WITH_MAP_WORK_RELATIVE);
    }
    // Schema 192 (docs/adr/0979): an alignment PI's ove.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_ove)
    {
        return Some(crate::SCHEMA_WITH_ROAD_OVE);
    }
    // Schema 191 (docs/adr/0977): a road project's grades as rise over run (a reader of 190 would take them for percent).
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(kentos_contracts::RoadSettings::has_grades)
    {
        return Some(crate::SCHEMA_WITH_ROAD_GRADES);
    }
    // Schema 190 (docs/adr/1129): standards findings the project accepts.
    if !doc.settings.standard_exceptions.is_empty() {
        return Some(crate::SCHEMA_WITH_STANDARD_EXCEPTIONS);
    }
    // Schema 189 (docs/adr/1260): the topology quality profile, an exception's review fields.
    if doc.settings.topology.as_ref().is_some_and(|t| {
        t.profile.is_some()
            || t.exceptions.iter().any(|x| {
                x.decision.is_some()
                    || x.reason.is_some()
                    || x.rule_digest.is_some()
                    || x.scope.is_some()
            })
    }) {
        return Some(crate::SCHEMA_WITH_TOPOLOGY_REVIEWS);
    }
    // Schema 188 (docs/adr/1200 §2): a map project's work structure.
    if doc.settings.map_work.is_some() {
        return Some(crate::SCHEMA_WITH_MAP_WORK);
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
    // Schema 179 (docs/adr/0974): an earthwork volume on a grid and its cell.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_volume_grid)
    {
        return Some(crate::SCHEMA_WITH_VOLUME_GRID);
    }
    // Schema 178 (docs/adr/0960): a corridor region's slope transition.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_slope_transitions)
    {
        return Some(crate::SCHEMA_WITH_SLOPE_TRANSITIONS);
    }
    // Schema 177 (docs/adr/0958): a template side's cut and fill slope benches.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_cut_benches)
    {
        return Some(crate::SCHEMA_WITH_CUT_BENCHES);
    }
    // Schema 176 (docs/adr/0957): a volume factor row's densities and source.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_volume_states)
    {
        return Some(crate::SCHEMA_WITH_VOLUME_STATES);
    }
    // Schema 175 (docs/adr/0955): a mass haul diagram's haul road network and its sites off the road.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_haul_network)
    {
        return Some(crate::SCHEMA_WITH_HAUL_NETWORK);
    }
    // Schema 174 (docs/adr/0954): a mass haul diagram's approved plan and its history.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_haul_approval)
    {
        return Some(crate::SCHEMA_WITH_HAUL_APPROVAL);
    }
    // Schema 173 (docs/adr/0950): a volume's numbered approvals and their history.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_volume_history)
    {
        return Some(crate::SCHEMA_WITH_VOLUME_HISTORY);
    }
    // Schema 172 (docs/adr/0946): a profile's crossings.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_profile_crossings)
    {
        return Some(crate::SCHEMA_WITH_PROFILE_CROSSINGS);
    }
    // Schema 171 (docs/adr/0944): a mass haul diagram's unsuitable cut or barriers.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_haul_sorting)
    {
        return Some(crate::SCHEMA_WITH_HAUL_SORTING);
    }
    // Schema 170 (docs/adr/0939): a corridor's vertical chord height or sampling check.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_corridor_sampling)
    {
        return Some(crate::SCHEMA_WITH_CORRIDOR_SAMPLING);
    }
    // Schema 169 (docs/adr/0934 §2): an earthwork volume's curve correction.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_volume_curve)
    {
        return Some(crate::SCHEMA_WITH_VOLUME_CURVE);
    }
    // Schema 168 (docs/adr/0933 §3): a sample line set's clip, breaks method or curve step.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_section_breaks)
    {
        return Some(crate::SCHEMA_WITH_SECTION_BREAKS);
    }
    // Schema 167 (docs/adr/0931 §2): a superelevation's axis of rotation.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_pivot)
    {
        return Some(crate::SCHEMA_WITH_ROAD_PIVOT);
    }
    // Schema 166 (docs/adr/0975 §2): a road template's pavement or a volume's rule.
    if doc
        .settings
        .road
        .as_ref()
        .is_some_and(crate::decode::road_has_pavement)
    {
        return Some(crate::SCHEMA_WITH_ROAD_PAVEMENT);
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
    // Schema 162 (plan/road.md Y1.1): a road project's work.
    if doc.settings.cad_work == Some(kentos_contracts::CadWork::Road) {
        return Some(crate::SCHEMA_WITH_ROAD_WORK);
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

// The layer tree's and the drawing's tests schema_of asks (they were items inside it; plan/bakim.md BK-40).
fn mobile(nodes: &[kentos_contracts::LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.mobile.is_some() || mobile(&n.children))
}

fn indexed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| !n.indexes.is_empty() || indexed(&n.children))
}

fn checked(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| {
        n.fields
            .iter()
            .any(|f| f.column.as_ref().is_some_and(|c| c.check.is_some()))
            || checked(&n.children)
    })
}

fn columns(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.fields.iter().any(|f| f.column.is_some()) || columns(&n.children))
}

fn snaps(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| n.snap.is_some() || snaps(&n.children))
}

fn services(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.service.is_some() || n.feed.is_some() || services(&n.children))
}

fn temporal(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| {
        n.time.is_some() || n.scenario.is_some() || n.replaces.is_some() || temporal(&n.children)
    })
}

fn filters(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.filter.is_some() || filters(&n.children))
}

fn labelled(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| {
        n.style.labels.is_some()
            || n.style
                .label
                .as_ref()
                .is_some_and(labels::has_engine_fields)
            || labelled(&n.children)
    })
}

fn informed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| !n.actions.is_empty() || n.card.is_some() || informed(&n.children))
}

fn composed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.compose.is_some() || composed(&n.children))
}

fn recorded(nodes: &[LayerNode]) -> bool {
    nodes.iter().any(|n| {
        n.time
            .as_ref()
            .is_some_and(kentos_contracts::LayerTime::recorded)
            || recorded(&n.children)
    })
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

fn described(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.dataset.is_some() || n.derivation.is_some() || described(&n.children))
}

fn typed(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.geometry.is_some() || typed(&n.children))
}

fn source_crs(nodes: &[LayerNode]) -> bool {
    nodes
        .iter()
        .any(|n| n.source_crs.is_some() || source_crs(&n.children))
}

fn keyed(nodes: &[LayerNode]) -> bool {
    let later = |f: &kentos_contracts::LayerField| {
        f.id.is_some()
            || f.multiple
            || f.domain.is_some()
            || f.values
                .as_ref()
                .is_some_and(|v| v.iter().any(|c| c.retired))
            || f.split.is_some()
            || f.merge.is_some()
            || f.unique
            || f.min_exclusive
            || f.max_exclusive
            || f.unit.is_some()
            || f.values.as_ref().is_some_and(|v| {
                v.iter()
                    .any(|c| c.description.is_some() || c.from.is_some() || c.until.is_some())
            })
            || matches!(
                f.kind,
                kentos_contracts::LayerFieldKind::DateTime | kentos_contracts::LayerFieldKind::Time
            )
    };
    nodes.iter().any(|n| {
        n.fields.iter().any(later)
            || !n.table_styles.is_empty()
            || n.subtypes.is_some()
            || !n.contingents.is_empty()
            || !n.rules.is_empty()
            || keyed(&n.children)
    })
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
