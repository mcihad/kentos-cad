//! What a payload's schema lets an object hold (`Features`): one flag a schema, and the fields each kind
//! may carry under it.

use super::*;

/// What a payload's schema lets an object hold beyond schema 2's fields.
#[derive(Clone, Copy)]
pub(crate) struct Features {
    /// Schema 3 and up: an object's own line weight (`lineWeight`).
    pub(super) weights: bool,
    /// Schema 4 and up: the vertex elevations (`za`, `zb`, `zs`).
    pub(super) elevations: bool,
    /// Schema 5 and up: an area's parts (`parts`).
    pub(super) parts: bool,
    /// Schema 6 and up: block definitions and the `insert` kind.
    pub(crate) blocks: bool,
    /// Schema 7 and up: a text's alignment, width factor and mask, an
    /// attribute definition's alignment and width factor.
    pub(crate) texts: bool,
    /// Schema 8 and up: the `leader` kind.
    pub(super) leaders: bool,
    /// Schema 9: the dimension's new kinds, `mask`, `za` and `zb`.
    pub(super) dimensions: bool,
    /// Schema 10: a layer's own snapping (`snap`).
    pub(crate) layer_snap: bool,
    /// Schema 11: a local project's drawing unit (the settings' `drawingUnit`).
    pub(crate) drawing_unit: bool,
    /// Schema 12: the project's second coordinate system (the settings' `secondSrid`).
    pub(crate) second_srid: bool,
    /// Schema 13: the project's own systems and datum choices (the settings'
    /// `customCrs`, `secondCustomCrs`, `datumTransforms`).
    pub(crate) custom_crs: bool,
    /// Schema 19: the settings' layer states (docs/adr/0177 §4).
    pub(crate) layer_states: bool,
    /// Schema 17: a polyline's and a point's parts (`parts`, docs/adr/0174).
    pub(crate) line_parts: bool,
    /// Schema 18: a text's link to the object whose label it writes
    /// (`labelOf`, `labelScale`, docs/adr/0175 §4).
    pub(crate) linked_texts: bool,
    /// Schema 20: a multi-line text's `boxWidth`, `lineSpacing` and `runs` (docs/adr/0182).
    pub(crate) paragraphs: bool,
    /// Schema 21: the settings' text and dimension styles, a text's face and a
    /// dimension's look (docs/adr/0183).
    pub(crate) styles: bool,
    /// Schema 22: the `table` kind (docs/adr/0184).
    pub(super) tables: bool,
    /// Schema 23: a hatch's pattern and gradient fields and its tie (docs/adr/0186).
    pub(super) hatches: bool,
    /// Schema 24: the `image` kind (docs/adr/0192).
    pub(super) images: bool,
    /// Schema 25: a text's curve, `path` (docs/adr/0196).
    pub(super) text_paths: bool,
    /// Schema 26: a layer's fields, `fields`.
    pub(crate) layer_fields: bool,
    /// Schema 29: the `raster` kind.
    pub(super) rasters: bool,
    /// Schema 31: the `pointcloud` kind and a raster's `url`.
    pub(super) point_clouds: bool,
    /// Schema 37: the settings' `variables`.
    pub(crate) variables: bool,
    /// Schema 38: a raster's `dataset` and its look's `edges`.
    pub(super) multidim: bool,
    /// Schema 39: the vertex measures (`ma`, `mb`, a polyline's and its parts' `ms`).
    pub(super) measures: bool,
    /// Schema 40: an object's `attachments`, a layer's `actions` and `card` (docs/adr/0225).
    pub(crate) attachments: bool,
    /// Schema 41: a layer's `compose` (docs/adr/0226 §3, §4).
    pub(crate) compose: bool,
    /// Schema 43: a dimension's `refs` (docs/adr/0249 §4).
    pub(super) dimension_refs: bool,
    /// Schema 44: the document's `sheets` (docs/adr/0251).
    pub(crate) sheets: bool,
    /// Schema 45: the document's `requests` (docs/adr/0253 §6).
    pub(crate) requests: bool,
    /// Schema 46: a polyline's `closed` and `widths` (docs/adr/0258).
    pub(super) polyline_extras: bool,
    /// Schema 47: the NURBS curve (docs/adr/0259).
    pub(super) nurbs: bool,
    /// Schema 75: the wall and the settings' `wallStyles` and `arch` (docs/adr/0339).
    pub(crate) walls: bool,
    pub(crate) wall_joins: bool,
    /// Schema 254 (docs/adr/8054 §10): the modules' own versions; a curtain wall's grid (architecture data 3) is written
    /// since.
    pub(crate) module_versions: bool,
    /// Schema 77: the opening (docs/adr/0341).
    pub(super) openings: bool,
    /// Schema 78: the space (docs/adr/0342).
    pub(crate) spaces: bool,
    pub(super) space_columns: bool,
    pub(super) space_scope: bool,
    pub(super) space_sources: bool,
    pub(super) space_separators: bool,
    pub(crate) space_choices: bool,
    pub(crate) space_voids: bool,
    pub(crate) dimension_sets: bool,
    /// Schema 114: a dimension recipe's edge (docs/adr/0700).
    pub(crate) dimension_set_edges: bool,
    /// Schema 115: a stair's and a ramp's railings (docs/adr/0705).
    pub(super) railings: bool,
    /// Schema 117: a curved stair's arc (docs/adr/0709).
    pub(super) stair_arcs: bool,
    /// Schema 118: a dimension's references' rule `cross` (docs/adr/0711).
    pub(super) dimension_cross: bool,
    /// Schema 119: a niche, a flue, an opening's depth and inset and the break `tooDeep` (docs/adr/0719).
    pub(super) recesses: bool,
    /// Schema 120: the architectural settings' active level and level view (docs/adr/0720).
    pub(crate) level_state: bool,
    /// Schema 121: a Kot's level (`level`, docs/adr/0721 §2).
    pub(super) dimension_levels: bool,
    /// Schema 122: a block schedule's further columns (`columns`, docs/adr/0721 §4).
    pub(super) schedule_columns: bool,
    /// Schema 123: the slab kind (docs/adr/0722).
    pub(super) slabs: bool,
    /// Schema 124: a ramp bound to its level (`baseOffset`, docs/adr/0723 §2).
    pub(super) ramp_levels: bool,
    /// Schema 125: a stair's `heightFromLevel` and `post` (docs/adr/0724).
    pub(super) stair_levels: bool,
    /// Schema 126: a grid's `ends`, a column's `anchor`, an L column (docs/adr/0725).
    pub(super) grid_column_forms: bool,
    /// Schema 127: the kitchen runs (docs/adr/0727).
    pub(crate) casework: bool,
    /// Schema 128: a façade's or a space's dimension recipe (docs/adr/0729).
    pub(crate) dimension_set_spans: bool,
    /// Schema 129: a dimension recipe's sheet scales and its values' places (docs/adr/0730).
    pub(crate) dimension_set_scales: bool,
    /// Schema 130 (docs/adr/0732 §3): Mimari denetim's exceptions.
    pub(crate) audit_exceptions: bool,
    /// Schema 131 (docs/adr/0733): a block insert's level and phase, a space's skirting finish, a schedule's fixtures,
    /// new fields, type filter, headings and subtotals.
    pub(crate) fixtures: bool,
    pub(crate) standard_docs: bool,
    /// Schema 180 (docs/adr/1000 §2): review notes.
    pub(crate) review_notes: bool,
    /// Schema 181 (docs/adr/1001 §1): patterns past 12 elements.
    pub(crate) long_patterns: bool,
    /// Schema 184 (docs/adr/1120 §4): a text style's Big Font file.
    pub(crate) shx_fonts: bool,
    /// Schema 185 (docs/adr/1126 §2–§3): the project's table styles and a table's `tableStyle`.
    pub(crate) table_styles: bool,
    /// Schema 186 (docs/adr/1023): a dimension style's text style.
    pub(crate) dimension_text_styles: bool,
    /// Schema 187 (docs/adr/1025): a leader style's text style.
    pub(crate) leader_text_styles: bool,
    /// Schema 190 (docs/adr/1129): the accepted standards findings.
    pub(crate) standard_exceptions: bool,
    /// Schema 79: the grid, column, stair and ramp (docs/adr/0343).
    pub(super) arch_elements: bool,
    /// Schema 80: the tag and a table's schedule of the drawing's objects (docs/adr/0344).
    pub(super) tags: bool,
    /// Schema 81: the view mark and a named view's id (docs/adr/0345).
    pub(crate) viewmarks: bool,
    /// Schema 82: the architectural settings' phase view (docs/adr/0346).
    pub(crate) phases: bool,
    pub(crate) xrefs: bool,
    pub(crate) xref_paths: bool,
    /// Schema 98: the map's system.
    pub(crate) map_srid: bool,
    /// Schema 102: a layer's type and the project's Otomatik seçim (docs/adr/0622 §5).
    pub(crate) layer_geometry: bool,
    /// Schema 100: a georeference record's `crs` (docs/adr/0594 §1).
    pub(crate) georef_crs: bool,
    /// Schema 85: an insert's clipping and a PDF underlay's page and look (docs/adr/0351).
    pub(crate) clipping: bool,
    /// Schema 86: the settings' heights and coordinate epoch (docs/adr/0519).
    pub(crate) heights: bool,
    /// Schema 88: a raster's georeference record.
    pub(crate) georef: bool,
    /// Schema 103: a raster's GeoPackage tile table.
    pub(crate) raster_tiles: bool,
    /// Schema 104: a layer field's kinds of docs/adr/0629 §2.
    pub(crate) field_kinds: bool,
    pub(crate) withheld_fields: bool,
    /// Schema 135: what a CAD project is drawn for.
    pub(crate) cad_work: bool,
    /// Schema 251: a point cloud file's place in the drawing.
    pub(crate) cloud_poses: bool,
    /// Schema 255: the layer each annotation tool draws on (usage review UR-003).
    pub(crate) tool_layers: bool,
    /// Schema 257: a text linked to a point without a scale, its name (docs/adr/9314).
    pub(crate) name_links: bool,
    /// The extension `kentos.pens` (docs/adr/9369): the project's named pens; set from the file's header, not the
    /// schema.
    pub(crate) pens: bool,
    /// The extension `kentos.symbol-places` (docs/adr/9377): a point's own symbol size and turn; set from the file's
    /// header, not the schema.
    pub(crate) symbol_places: bool,
    /// The extension `kentos.symbol-of` (docs/adr/9378): the object a point's symbol reads; set from the header.
    pub(crate) symbol_of: bool,
    /// The extension `kentos.hatch-backgrounds` (docs/adr/9382): a hatch's background; set from the header.
    pub(crate) hatch_backgrounds: bool,
    /// The extension `kentos.annotative-inserts` (docs/adr/9385): an insert's scales; set from the header.
    pub(crate) annotative_inserts: bool,
    /// The extension `kentos.hatch-tiles` (docs/adr/9388): a tile pattern's drawing; set from the header.
    pub(crate) hatch_tiles: bool,
    /// The extension `kentos.hatch-pattern-categories` (docs/adr/9389): a project pattern's category; from the header.
    pub(crate) pattern_categories: bool,
    /// The extension `kentos.working-elevation` (docs/adr/9407 §4): the project's working elevation; from the header.
    pub(crate) working_elevation: bool,
    /// The extension `kentos.xyz` (docs/adr/9407 decision 18): a plane's Z, a spline's and a NURBS curve's Zs; from the
    /// header.
    pub(crate) xyz: bool,
    /// Schema 215: a review note's decision.
    pub(crate) review_decisions: bool,
    /// Schema 208: a constraint naming a boundary edge, a map bond (docs/adr/2580).
    pub(crate) boundary_bonds: bool,
    /// Schema 217 (docs/adr/8012): the project's plan cut height.
    pub(crate) plan_cut: bool,
    /// Schema 218 (docs/adr/8013): how the project's plan lines are weighted.
    pub(crate) line_groups: bool,
    /// Schema 182: a table's parts, cells of several lines and a data extraction table (docs/adr/1030).
    pub(crate) extraction: bool,
    /// Schema 183 (docs/adr/1100 §3): the approved sheet template revisions.
    pub(crate) approved_sheet_templates: bool,
    /// Schema 137 (docs/adr/0770): constraints naming a wall's line or a jamb.
    pub(crate) arch_bonds: bool,
    pub(crate) arc_edge_bonds: bool,
    pub(crate) block_publications: bool,
    pub(crate) block_parameter_groups: bool,
    pub(crate) block_type_values: bool,
    /// Schema 138 (docs/adr/0771): turning wall components, node decisions, bound slabs.
    pub(crate) building_parts: bool,
    /// Schema 148 (docs/adr/0785): the project's materials, a component's or a slab's binding.
    pub(crate) materials: bool,
    /// Schema 150 (docs/adr/0792): three- and four-leaf sliding doors, their tracks, a schedule of them.
    pub(crate) multi_slide: bool,
    pub(crate) opening_types: bool,
    pub(crate) special_doors: bool,
    pub(crate) ellipse_tags: bool,
    pub(crate) opening_codes: bool,
    pub(crate) paiy_areas: bool,
    pub(crate) zoning: bool,
    /// Schema 223 (docs/adr/8031): kat irtifakı's program fields and schedule columns.
    pub(crate) land_shares: bool,
    /// Schema 224 (docs/adr/8032): the site plan.
    pub(crate) site_plan: bool,
    /// Schema 225 (docs/adr/8034): the municipality's regulation.
    pub(crate) local_rules: bool,
    /// Schema 226 (docs/adr/8035): the building's sprinkler system.
    pub(crate) sprinklers: bool,
    /// Schema 227 (docs/adr/8036): Otopark and Sığınak hesabı.
    pub(crate) provision_tables: bool,
    /// Schema 228 (docs/adr/8038): the room list's finishes and columns.
    pub(crate) room_list: bool,
    /// Schema 229 (docs/adr/8038): a door or window type's frame and leaves and its U value.
    pub(crate) opening_specs: bool,
    /// Schema 230 (docs/adr/8039): a door's or window's own phase.
    pub(crate) opening_phases: bool,
    /// Schema 232 (docs/adr/8040 §2): a slab's layers besides its structure.
    pub(crate) slab_layers: bool,
    /// Schema 233 (docs/adr/8040 §3): a room's floor offset and asma tavan.
    pub(crate) room_heights: bool,
    /// Schema 234 (docs/adr/8041 §1): beams.
    pub(crate) beams: bool,
    pub(crate) roofs: bool,
    pub(crate) roof_parts: bool,
    /// Schema 239 (docs/adr/8044 §8): a roof's gutter and snow guard.
    pub(crate) roof_edges: bool,
    /// Schema 240 (docs/adr/8044 §8): a roof's downpipes.
    pub(crate) roof_downpipes: bool,
    /// Schema 241 (docs/adr/8045 §1): a balanced stair's winders.
    pub(crate) stair_winders: bool,
    /// Schema 242 (docs/adr/8045 §3): free-standing railings.
    pub(crate) railing_objects: bool,
    /// Schema 243 (docs/adr/8049 §2): a constraint naming a grid's line.
    pub(crate) grid_bonds: bool,
    /// Schema 244 (docs/adr/8049 §3): a constraint naming a column's side.
    pub(crate) column_side_bonds: bool,
    /// Schema 245 (docs/adr/8050): a room module's new kinds and its kitchen runs.
    pub(crate) module_scope: bool,
    /// Schema 235 (docs/adr/8041 §2): a column's material.
    pub(crate) column_material: bool,
    /// Schema 236 (docs/adr/8041 §3): a beam's role and base.
    pub(crate) beam_roles: bool,
    /// Schema 231 (docs/adr/8039 §5): the Tadilat projesi view.
    pub(crate) renovation_view: bool,
    /// Schema 140 (docs/adr/0773): the building program, a space's group, a schedule's program fields.
    pub(crate) building_program: bool,
    /// Schema 141 (docs/adr/0774): a named view's recipe.
    pub(crate) view_recipes: bool,
    /// Schema 142 (docs/adr/0775): room modules.
    pub(crate) modules: bool,
    pub(crate) recipe_detail: bool,
    /// Schema 145 (docs/adr/0779): a module instance's group.
    pub(crate) module_units: bool,
    /// Schema 152 (docs/adr/0796): a module member's storey.
    pub(crate) module_storeys: bool,
    /// Schema 153 (docs/adr/0807): an XOX slide, two unequal sliding leaves.
    pub(crate) slide_more: bool,
    /// Schema 154 (docs/adr/0808): combinations of design options, a recipe's combination.
    pub(crate) option_combos: bool,
    pub(crate) instance_storeys: bool,
    /// Schema 146 (docs/adr/0783): view templates and a recipe's pens, black and white and template.
    pub(crate) view_templates: bool,
    /// Schema 147 (docs/adr/0784): the program's shares, levels of buildings and wings, a schedule's share fields.
    pub(crate) program_shares: bool,
    /// Schema 149 (docs/adr/0788): design option sets and a recipe's options.
    pub(crate) options: bool,
    /// Schema 151 (docs/adr/0795): a schedule of the program's units.
    pub(crate) unit_schedules: bool,
    /// Schema 106: a layer's derivation record.
    pub(crate) derivations: bool,
    /// Schema 51: a reference's `along` place and block `path` (docs/adr/0263).
    pub(super) subref_extras: bool,
    /// Schema 54: an object's `wipeout` (docs/adr/0310).
    pub(super) wipeouts: bool,
    /// Schema 55: a layer's `frozen`, a layer state node's `frozen` and `plot` (docs/adr/0311 §1, §3).
    pub(crate) frozen: bool,
    /// Schema 56: the settings' `lineTypes` and `lineTypeScale`, a layer style's and an object's `pattern`
    /// (docs/adr/0313 §1).
    pub(crate) patterns: bool,
    /// Schema 57: an insert's `yScale` and a block definition's `units` (docs/adr/0315 §3, §4).
    pub(crate) block_extras: bool,
    /// Schema 58: an attribute definition's options, an insert's `attributePlaces` and a block's `card`
    /// (docs/adr/0317 §1, §4).
    pub(crate) block_cards: bool,
    /// Schema 59: a block definition's `dynamic` and an insert's `parameters` (docs/adr/0318).
    pub(crate) dynamic_blocks: bool,
    /// Schema 60: a dimension's references' `rule` (docs/adr/0320 §1).
    pub(super) dimension_rules: bool,
    /// Schema 61: a dimension's `options`, `textShift` and `breaks` (docs/adr/0321).
    pub(crate) dimension_options: bool,
    /// Schema 62: a dimension's kinds `centerMark`, `centerLine`, `elevation` and the rule `pair` (docs/adr/0322).
    pub(super) dimension_marks: bool,
    /// Schema 63: a text's and a dimension's `overrides` (docs/adr/0322 §5).
    pub(super) overrides: bool,
    /// Schema 64: a text's, a dimension's and a leader's `annotative` (docs/adr/0323).
    pub(super) annotative: bool,
    /// Schema 65: a text's `layout` and a run's `stack` script (docs/adr/0324).
    pub(super) paragraph_layout: bool,
    pub(super) text_engine: bool,
    /// Schema 66: a text's `fields` (docs/adr/0325).
    pub(super) text_fields: bool,
    /// Schema 67: a leader's `arms`, `tip`, `blocks` and `leaderStyle` (docs/adr/0326).
    pub(crate) multileader: bool,
    /// Schema 68: a table's `styles`, `formulas`, `fields`, `link` and `schedule` (docs/adr/0327).
    pub(crate) table_cells: bool,
    /// Schema 69: a hatch's `boundary` and its tie's `bounds` (docs/adr/0328).
    pub(crate) hatch_boundaries: bool,
    /// Schema 70: a face's tie's `gap` (docs/adr/0329 §3).
    pub(crate) hatch_gaps: bool,
    pub(crate) hatch_extras: bool,
    /// Schema 72: a layer field's `id`, its several values and its rules.
    pub(crate) field_rules: bool,
    /// Schema 73: the document's `constraints` (docs/adr/0334).
    pub(crate) constraints: bool,
    /// Schema 48: an object's `lineType`, `lineTypeScale`, `transparency`,
    /// `order` and a block's object's `byLayer` (docs/adr/0260).
    pub(crate) look: bool,
    /// Schema 49: the settings' `ucs` and `namedUcs` (docs/adr/0261).
    pub(crate) ucs: bool,
    /// Schema 52: the settings' `namedViews` (docs/adr/0285).
    pub(crate) views: bool,
    /// Schema 53: the document's `arrays` (docs/adr/0300).
    pub(crate) arrays: bool,
    /// Schema 50: the drawing units `in` and `ft` and the settings' `lengthStyle` (docs/adr/0262).
    pub(crate) imperial: bool,
    /// Schema 30: the settings' annotation heights, a dimension's and a
    /// dimension style's line fields, a leader's `arrowSize` and the DXF
    /// arrowheads (docs/adr/0205).
    pub(crate) annotation: bool,
    /// Whether an object has its persistent id (`uid`): the drawing's do, a
    /// block definition's do not.
    pub(super) uids: bool,
}

impl Features {
    pub(crate) fn of(schema: u32) -> Self {
        Self {
            weights: schema >= SCHEMA_WITH_LINE_WEIGHTS,
            elevations: schema >= SCHEMA_WITH_ELEVATIONS,
            parts: schema >= SCHEMA_WITH_PARTS,
            blocks: schema >= SCHEMA_WITH_BLOCKS,
            texts: schema >= SCHEMA_WITH_TEXT_EXTRAS,
            leaders: schema >= SCHEMA_WITH_LEADERS,
            dimensions: schema >= SCHEMA_WITH_DIMENSIONS,
            layer_snap: schema >= SCHEMA_WITH_LAYER_SNAP,
            drawing_unit: schema >= SCHEMA_WITH_DRAWING_UNIT,
            second_srid: schema >= SCHEMA_WITH_SECOND_SRID,
            custom_crs: schema >= SCHEMA_WITH_CUSTOM_CRS,
            layer_states: schema >= SCHEMA_WITH_LAYER_STATES,
            line_parts: schema >= SCHEMA_WITH_LINE_PARTS,
            linked_texts: schema >= SCHEMA_WITH_LINKED_TEXTS,
            paragraphs: schema >= SCHEMA_WITH_PARAGRAPHS,
            styles: schema >= SCHEMA_WITH_STYLES,
            tables: schema >= SCHEMA_WITH_TABLES,
            hatches: schema >= SCHEMA_WITH_HATCH_PATTERNS,
            images: schema >= SCHEMA_WITH_IMAGES,
            text_paths: schema >= SCHEMA_WITH_TEXT_PATHS,
            layer_fields: schema >= SCHEMA_WITH_LAYER_FIELDS,
            rasters: schema >= SCHEMA_WITH_RASTERS,
            point_clouds: schema >= SCHEMA_WITH_POINT_CLOUDS,
            multidim: schema >= SCHEMA_WITH_MULTIDIM,
            measures: schema >= SCHEMA_WITH_MEASURES,
            attachments: schema >= SCHEMA_WITH_ATTACHMENTS,
            compose: schema >= SCHEMA_WITH_COMPOSE,
            dimension_refs: schema >= SCHEMA_WITH_DIMENSION_REFS,
            sheets: schema >= SCHEMA_WITH_SHEETS,
            requests: schema >= SCHEMA_WITH_REQUESTS,
            polyline_extras: schema >= SCHEMA_WITH_POLYLINE_EXTRAS,
            look: schema >= crate::SCHEMA_WITH_LOOK,
            ucs: schema >= crate::SCHEMA_WITH_UCS,
            views: schema >= crate::SCHEMA_WITH_VIEWS,
            arrays: schema >= crate::SCHEMA_WITH_ARRAYS,
            wipeouts: schema >= crate::SCHEMA_WITH_WIPEOUTS,
            frozen: schema >= crate::SCHEMA_WITH_FROZEN,
            patterns: schema >= crate::SCHEMA_WITH_PATTERNS,
            block_extras: schema >= crate::SCHEMA_WITH_BLOCK_EXTRAS,
            block_cards: schema >= crate::SCHEMA_WITH_BLOCK_CARDS,
            dynamic_blocks: schema >= crate::SCHEMA_WITH_DYNAMIC_BLOCKS,
            dimension_rules: schema >= crate::SCHEMA_WITH_DIMENSION_RULES,
            dimension_options: schema >= crate::SCHEMA_WITH_DIMENSION_OPTIONS,
            dimension_marks: schema >= crate::SCHEMA_WITH_DIMENSION_MARKS,
            overrides: schema >= crate::SCHEMA_WITH_OVERRIDES,
            annotative: schema >= crate::SCHEMA_WITH_ANNOTATIVE,
            paragraph_layout: schema >= crate::SCHEMA_WITH_PARAGRAPH_LAYOUT,
            text_engine: schema >= crate::SCHEMA_WITH_TEXT_ENGINE,
            text_fields: schema >= crate::SCHEMA_WITH_TEXT_FIELDS,
            multileader: schema >= crate::SCHEMA_WITH_MULTILEADER,
            table_cells: schema >= crate::SCHEMA_WITH_TABLE_CELLS,
            hatch_boundaries: schema >= crate::SCHEMA_WITH_HATCH_BOUNDARIES,
            hatch_gaps: schema >= crate::SCHEMA_WITH_HATCH_GAPS,
            hatch_extras: schema >= crate::SCHEMA_WITH_HATCH_EXTRAS,
            field_rules: schema >= crate::SCHEMA_WITH_FIELD_RULES,
            constraints: schema >= crate::SCHEMA_WITH_CONSTRAINTS,
            imperial: schema >= crate::SCHEMA_WITH_IMPERIAL,
            subref_extras: schema >= crate::SCHEMA_WITH_SUBREF_EXTRAS,
            nurbs: schema >= SCHEMA_WITH_NURBS,
            walls: schema >= crate::SCHEMA_WITH_WALLS,
            wall_joins: schema >= crate::SCHEMA_WITH_WALL_JOINS,
            module_versions: schema >= crate::SCHEMA_WITH_MODULE_VERSIONS,
            openings: schema >= crate::SCHEMA_WITH_OPENINGS,
            spaces: schema >= crate::SCHEMA_WITH_SPACES,
            space_columns: schema >= crate::SCHEMA_WITH_SPACE_COLUMNS,
            space_scope: schema >= crate::SCHEMA_WITH_SPACE_SCOPE,
            space_sources: schema >= crate::SCHEMA_WITH_SPACE_SOURCES,
            space_separators: schema >= crate::SCHEMA_WITH_SPACE_SEPARATORS,
            space_choices: schema >= crate::SCHEMA_WITH_SPACE_CHOICES,
            space_voids: schema >= crate::SCHEMA_WITH_SPACE_VOIDS,
            dimension_sets: schema >= crate::SCHEMA_WITH_DIMENSION_SETS,
            dimension_set_edges: schema >= crate::SCHEMA_WITH_DIMENSION_SET_EDGES,
            railings: schema >= crate::SCHEMA_WITH_RAILINGS,
            stair_arcs: schema >= crate::SCHEMA_WITH_STAIR_ARCS,
            dimension_cross: schema >= crate::SCHEMA_WITH_DIMENSION_CROSS,
            recesses: schema >= crate::SCHEMA_WITH_RECESSES,
            level_state: schema >= crate::SCHEMA_WITH_LEVEL_STATE,
            dimension_levels: schema >= crate::SCHEMA_WITH_DIMENSION_LEVELS,
            schedule_columns: schema >= crate::SCHEMA_WITH_SCHEDULE_COLUMNS,
            slabs: schema >= crate::SCHEMA_WITH_SLABS,
            ramp_levels: schema >= crate::SCHEMA_WITH_RAMP_LEVELS,
            stair_levels: schema >= crate::SCHEMA_WITH_STAIR_LEVELS,
            grid_column_forms: schema >= crate::SCHEMA_WITH_GRID_COLUMN_FORMS,
            casework: schema >= crate::SCHEMA_WITH_CASEWORK,
            dimension_set_spans: schema >= crate::SCHEMA_WITH_DIMENSION_SET_SPANS,
            dimension_set_scales: schema >= crate::SCHEMA_WITH_DIMENSION_SET_SCALES,
            audit_exceptions: schema >= crate::SCHEMA_WITH_AUDIT_EXCEPTIONS,
            fixtures: schema >= crate::SCHEMA_WITH_FIXTURES,
            standard_docs: schema >= crate::SCHEMA_WITH_STANDARD_DOCS,
            review_notes: schema >= crate::SCHEMA_WITH_REVIEW_NOTES,
            long_patterns: schema >= crate::SCHEMA_WITH_LONG_PATTERNS,
            shx_fonts: schema >= crate::SCHEMA_WITH_SHX_FONTS,
            table_styles: schema >= crate::SCHEMA_WITH_TABLE_STYLES,
            dimension_text_styles: schema >= crate::SCHEMA_WITH_DIMENSION_TEXT_STYLES,
            leader_text_styles: schema >= crate::SCHEMA_WITH_LEADER_TEXT_STYLES,
            standard_exceptions: schema >= crate::SCHEMA_WITH_STANDARD_EXCEPTIONS,
            arch_elements: schema >= crate::SCHEMA_WITH_ARCH_ELEMENTS,
            tags: schema >= crate::SCHEMA_WITH_TAGS,
            viewmarks: schema >= crate::SCHEMA_WITH_VIEWMARKS,
            phases: schema >= crate::SCHEMA_WITH_PHASES,
            xrefs: schema >= crate::SCHEMA_WITH_XREFS,
            xref_paths: schema >= crate::SCHEMA_WITH_XREF_PATHS,
            map_srid: schema >= crate::SCHEMA_WITH_MAP_SRID,
            layer_geometry: schema >= crate::SCHEMA_WITH_LAYER_GEOMETRY,
            georef_crs: schema >= crate::SCHEMA_WITH_GEOREF_CRS,
            clipping: schema >= crate::SCHEMA_WITH_CLIPPING,
            heights: schema >= crate::SCHEMA_WITH_HEIGHTS,
            georef: schema >= crate::SCHEMA_WITH_GEOREF,
            raster_tiles: schema >= crate::SCHEMA_WITH_RASTER_TILES,
            field_kinds: schema >= crate::SCHEMA_WITH_FIELD_KINDS,
            withheld_fields: schema >= crate::SCHEMA_WITH_WITHHELD_FIELDS,
            cad_work: schema >= crate::SCHEMA_WITH_CAD_WORK,
            cloud_poses: schema >= crate::SCHEMA_WITH_CLOUD_POSES,
            tool_layers: schema >= crate::SCHEMA_WITH_TOOL_LAYERS,
            name_links: schema >= crate::SCHEMA_WITH_NAME_LINKS,
            pens: false,
            symbol_places: false,
            symbol_of: false,
            hatch_backgrounds: false,
            annotative_inserts: false,
            hatch_tiles: false,
            pattern_categories: false,
            working_elevation: false,
            xyz: false,
            review_decisions: schema >= crate::SCHEMA_WITH_REVIEW_DECISIONS,
            boundary_bonds: schema >= crate::SCHEMA_WITH_BOUNDARY_BONDS,
            plan_cut: schema >= crate::SCHEMA_WITH_PLAN_CUT,
            line_groups: schema >= crate::SCHEMA_WITH_LINE_GROUPS,
            extraction: schema >= crate::SCHEMA_WITH_EXTRACTION,
            approved_sheet_templates: schema >= crate::SCHEMA_WITH_APPROVED_SHEET_TEMPLATES,
            arch_bonds: schema >= crate::SCHEMA_WITH_ARCH_BONDS,
            arc_edge_bonds: schema >= crate::SCHEMA_WITH_ARC_EDGE_BONDS,
            block_publications: schema >= crate::SCHEMA_WITH_BLOCK_PUBLICATIONS,
            block_parameter_groups: schema >= crate::SCHEMA_WITH_BLOCK_PARAMETER_GROUPS,
            block_type_values: schema >= crate::SCHEMA_WITH_BLOCK_TYPE_VALUES,
            building_parts: schema >= crate::SCHEMA_WITH_BUILDING_PARTS,
            materials: schema >= crate::SCHEMA_WITH_MATERIALS,
            multi_slide: schema >= crate::SCHEMA_WITH_MULTI_SLIDE,
            opening_types: schema >= crate::SCHEMA_WITH_OPENING_TYPES,
            special_doors: schema >= crate::SCHEMA_WITH_SPECIAL_DOORS,
            ellipse_tags: schema >= crate::SCHEMA_WITH_ELLIPSE_TAGS,
            opening_codes: schema >= crate::SCHEMA_WITH_OPENING_CODES,
            paiy_areas: schema >= crate::SCHEMA_WITH_PAIY_AREAS,
            zoning: schema >= crate::SCHEMA_WITH_ZONING,
            land_shares: schema >= crate::SCHEMA_WITH_LAND_SHARES,
            site_plan: schema >= crate::SCHEMA_WITH_SITE_PLAN,
            local_rules: schema >= crate::SCHEMA_WITH_LOCAL_RULES,
            sprinklers: schema >= crate::SCHEMA_WITH_SPRINKLERS,
            provision_tables: schema >= crate::SCHEMA_WITH_PROVISION_TABLES,
            room_list: schema >= crate::SCHEMA_WITH_ROOM_LIST,
            opening_specs: schema >= crate::SCHEMA_WITH_OPENING_SPECS,
            opening_phases: schema >= crate::SCHEMA_WITH_OPENING_PHASES,
            slab_layers: schema >= crate::SCHEMA_WITH_SLAB_LAYERS,
            room_heights: schema >= crate::SCHEMA_WITH_ROOM_HEIGHTS,
            beams: schema >= crate::SCHEMA_WITH_BEAMS,
            roofs: schema >= crate::SCHEMA_WITH_ROOFS,
            roof_parts: schema >= crate::SCHEMA_WITH_ROOF_PARTS,
            roof_edges: schema >= crate::SCHEMA_WITH_ROOF_EDGES,
            roof_downpipes: schema >= crate::SCHEMA_WITH_ROOF_DOWNPIPES,
            stair_winders: schema >= crate::SCHEMA_WITH_STAIR_WINDERS,
            railing_objects: schema >= crate::SCHEMA_WITH_RAILING_OBJECTS,
            grid_bonds: schema >= crate::SCHEMA_WITH_GRID_BONDS,
            column_side_bonds: schema >= crate::SCHEMA_WITH_COLUMN_SIDE_BONDS,
            module_scope: schema >= crate::SCHEMA_WITH_MODULE_SCOPE,
            column_material: schema >= crate::SCHEMA_WITH_COLUMN_MATERIAL,
            beam_roles: schema >= crate::SCHEMA_WITH_BEAM_ROLES,
            renovation_view: schema >= crate::SCHEMA_WITH_RENOVATION_VIEW,
            building_program: schema >= crate::SCHEMA_WITH_BUILDING_PROGRAM,
            view_recipes: schema >= crate::SCHEMA_WITH_VIEW_RECIPES,
            modules: schema >= crate::SCHEMA_WITH_MODULES,
            recipe_detail: schema >= crate::SCHEMA_WITH_RECIPE_DETAIL,
            module_units: schema >= crate::SCHEMA_WITH_MODULE_UNITS,
            module_storeys: schema >= crate::SCHEMA_WITH_MODULE_STOREYS,
            slide_more: schema >= crate::SCHEMA_WITH_SLIDE_MORE,
            option_combos: schema >= crate::SCHEMA_WITH_OPTION_COMBOS,
            instance_storeys: schema >= crate::SCHEMA_WITH_INSTANCE_STOREYS,
            view_templates: schema >= crate::SCHEMA_WITH_VIEW_TEMPLATES,
            program_shares: schema >= crate::SCHEMA_WITH_PROGRAM_SHARES,
            options: schema >= crate::SCHEMA_WITH_OPTIONS,
            unit_schedules: schema >= crate::SCHEMA_WITH_UNIT_SCHEDULES,
            derivations: schema >= crate::SCHEMA_WITH_DERIVATIONS,
            variables: schema >= SCHEMA_WITH_VARIABLES,
            annotation: schema >= SCHEMA_WITH_ANNOTATION,
            uids: true,
        }
    }

    /// The same for a block definition's objects.
    pub(crate) fn without_uids(self) -> Self {
        Self {
            uids: false,
            ..self
        }
    }
}

/// Whether a kind's map may hold `key` (the fields every kind has, then its
/// own, then what the payload's schema adds).
pub(super) fn allowed(kind: Kind, key: &str, has: Features) -> bool {
    matches!(key, "attrs" | "color" | "label" | "symbol" | "layerId")
        || (has.uids && key == "uid")
        // Photos and documents: the drawing's objects only (a definition's are not picked one by one).
        || (has.attachments && has.uids && key == "attachments")
        || (has.weights && key == "lineWeight")
        // An object's look (docs/adr/0260): its order the drawing's objects', `byLayer` a definition's.
        || (has.look && matches!(key, "lineType" | "lineTypeScale" | "transparency"))
        || (has.look && has.uids && key == "order")
        || (has.look && !has.uids && key == "byLayer")
        || (has.wipeouts && key == "wipeout")
        || (has.symbol_places && key == "symbolPlace")
        // The drawing's objects only: a definition's object names no object of the drawing.
        || (has.symbol_of && has.uids && key == "symbolOf")
        || (has.hatch_backgrounds && key == "background")
        || (has.patterns && key == "linePattern")
        || (has.xyz && xyz_allowed(kind, key))
        || match kind {
            Kind::Point => matches!(key, "p" | "z") || (has.line_parts && key == "parts"),
            Kind::Line => {
                matches!(key, "a" | "b")
                    || (has.elevations && matches!(key, "za" | "zb"))
                    || (has.measures && matches!(key, "ma" | "mb"))
            }
            Kind::Polyline => {
                matches!(key, "pts" | "bulges")
                    || (has.space_separators && key == "spaceSeparator")
                    || (has.elevations && key == "zs")
                    || (has.line_parts && key == "parts")
                    || (has.measures && key == "ms")
                    || (has.polyline_extras && matches!(key, "closed" | "widths"))
            }
            Kind::Polygon => {
                matches!(key, "pts" | "bulges" | "holes")
                    || (has.elevations && key == "zs")
                    || (has.parts && key == "parts")
            }
            Kind::Circle => matches!(key, "c" | "r"),
            Kind::Arc => matches!(key, "c" | "r" | "a0" | "a1"),
            Kind::Ellipse => matches!(key, "c" | "major" | "ratio" | "t0" | "t1"),
            Kind::Spline => matches!(key, "pts" | "closed"),
            Kind::Nurbs => matches!(
                key,
                "degree" | "ctrl" | "knots" | "weights" | "closed" | "periodic" | "fit" | "tangents" | "fitTolerance"
            ),
            Kind::Xline | Kind::Ray => matches!(key, "p" | "dir"),
            Kind::Wall => matches!(
                key,
                "pts" | "bulges" | "closed" | "width" | "justify" | "offset" | "style" | "components" | "caps" | "fill"
                    | "height" | "arch"
            ) || (has.wall_joins && matches!(key, "joins" | "cleanup"))
                || (has.module_versions && key == "curtain"),
            Kind::Opening => matches!(key, "host" | "at" | "width" | "place" | "opening"),
            Kind::Space => matches!(key, "parts" | "space"),
            Kind::Grid => key == "grid",
            Kind::Column => key == "column",
            Kind::Stair => key == "stair",
            Kind::Ramp => key == "ramp",
            Kind::Tag => key == "tag",
            Kind::ViewMark => key == "viewmark",
            Kind::Slab => key == "slab",
            Kind::Beam => key == "beam",
            Kind::Roof => key == "roof",
            Kind::Railing => key == "railing",
            Kind::Mass => key == "mass",
            Kind::Text => {
                matches!(key, "p" | "text" | "height" | "rotation")
                    || (has.texts && matches!(key, "align" | "widthFactor" | "mask"))
                    || (has.linked_texts && has.uids && matches!(key, "labelOf" | "labelScale"))
                    || (has.paragraphs && matches!(key, "boxWidth" | "lineSpacing" | "runs"))
                    || (has.paragraph_layout && key == "layout")
                    || (has.text_fields && key == "fields")
                    || (has.styles
                        && matches!(key, "textStyle" | "font" | "bold" | "italic" | "oblique"))
                    || (has.text_paths && key == "path")
                    || (has.overrides && key == "overrides")
                    || (has.annotative && key == "annotative")
            }
            Kind::Dimension => {
                matches!(
                    key,
                    "a" | "b" | "c" | "text" | "angle" | "style" | "height" | "offset"
                ) || (has.dimensions && matches!(key, "mask" | "za" | "zb"))
                    || (has.styles
                        && matches!(
                            key,
                            "dimStyle"
                                | "arrow"
                                | "arrowSize"
                                | "extOffset"
                                | "extBeyond"
                                | "textGap"
                                | "textPlace"
                                | "decimals"
                                | "unit"
                                | "prefix"
                                | "suffix"
                                | "font"
                        ))
                    || (has.annotation
                        && matches!(
                            key,
                            "dimLineColor"
                                | "dimLineWeight"
                                | "dimLineType"
                                | "extColor"
                                | "extWeight"
                                | "extLineType"
                                | "textColor"
                        ))
                    // What its points follow names objects: only the drawing's dimensions (docs/adr/0249 §4).
                    || (has.dimension_refs && has.uids && key == "refs")
                    || (has.dimension_options && matches!(key, "options" | "textShift" | "breaks"))
                    || (has.overrides && key == "overrides")
                    || (has.annotative && key == "annotative")
                    || (has.dimension_levels && key == "level")
            }
            // A hatch's tie names objects: only the drawing's hatches (docs/adr/0186 §6).
            Kind::Hatch => {
                matches!(key, "ring" | "holes" | "pattern")
                    || (has.hatches && has.uids && key == "assoc")
                    || (has.hatch_boundaries && key == "boundary")
                    || (has.hatch_extras && key == "annotative")
            }
            Kind::Insert => {
                matches!(key, "block" | "p" | "scale" | "rotation" | "mirror")
                    || (has.block_extras && key == "yScale")
                    || (has.block_cards && key == "attributePlaces")
                    || (has.dynamic_blocks && key == "parameters")
                    || (has.clipping && key == "clipping")
                    || (has.fixtures && key == "arch")
                    || (has.annotative_inserts && key == "annotative")
            }
            Kind::Leader => {
                matches!(
                    key,
                    "pts" | "text" | "height" | "rotation" | "arrow" | "mask"
                ) || (has.annotation && key == "arrowSize")
                    || (has.annotative && key == "annotative")
                    || (has.multileader && matches!(key, "arms" | "tip" | "blocks" | "leaderStyle"))
            }
            Kind::Table => {
                matches!(
                    key,
                    "p" | "rotation"
                        | "height"
                        | "rows"
                        | "columns"
                        | "cells"
                        | "merges"
                        | "aligns"
                        | "header"
                        | "grid"
                        | "frame"
                        | "source"
                        | "textStyle"
                        | "font"
                        | "bold"
                        | "italic"
                        | "oblique"
                ) || (has.table_cells
                    && matches!(key, "styles" | "formulas" | "fields" | "link" | "schedule"))
                    || (has.extraction && key == "breaks")
                    || (has.table_styles && key == "tableStyle")
            }
            Kind::Image => matches!(
                key,
                "p" | "width"
                    | "height"
                    | "rotation"
                    | "mirror"
                    | "asset"
                    | "file"
                    | "clip"
                    | "opacity"
            ),
            Kind::Raster => {
                matches!(
                    key,
                    "affine"
                        | "width"
                        | "height"
                        | "bands"
                        | "sample"
                        | "asset"
                        | "file"
                        | "srid"
                        | "style"
                        | "opacity"
                ) || (has.point_clouds && key == "url")
                    || (has.multidim && key == "dataset")
                    || (has.georef && key == "georef")
                    || (has.raster_tiles && key == "tiles")
            }
            Kind::PointCloud => matches!(
                key,
                "sources" | "bounds" | "count" | "srid" | "style" | "opacity"
            ),
        }
}

/// The keys the extension `kentos.xyz` adds (docs/adr/9407 decision 18): a kind in a plane its plane's Z, a spline its
/// points' Zs, a NURBS curve its control points' and fit points'.
fn xyz_allowed(kind: Kind, key: &str) -> bool {
    match kind {
        Kind::Circle
        | Kind::Arc
        | Kind::Ellipse
        | Kind::Text
        | Kind::Hatch
        | Kind::Insert
        | Kind::Leader
        | Kind::Table
        | Kind::Image => key == "z",
        Kind::Spline => key == "zs",
        Kind::Nurbs => matches!(key, "zs" | "fitZs"),
        _ => false,
    }
}
