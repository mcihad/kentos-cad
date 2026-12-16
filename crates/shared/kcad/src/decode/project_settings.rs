//! The project's settings read (decode.rs re-exports it).

use super::*;

pub(super) fn settings(r: &mut Reader<'_>, has: Features) -> Result<ProjectSettings, KcadError> {
    let (mut srid, mut area_unit, mut angle_unit, mut plot_scale) = (None, None, None, None);
    let (mut drawing_unit, mut second_srid) = (None, None);
    let (mut custom_crs, mut second_custom_crs, mut datum_transforms) = (None, None, Vec::new());
    let mut survey = None;
    let mut layer_states = Vec::new();
    let (mut line_types, mut line_type_scale) = (Vec::new(), None);
    let mut hatch_patterns = Vec::new();
    let mut topology = None;
    let mut annotation = None;
    let mut connections = Vec::new();
    let mut networks = Vec::new();
    let mut variables = Vec::new();
    let mut address_locators = Vec::new();
    let (mut ucs, mut named_ucs) = (None, Vec::new());
    let mut named_views = Vec::new();
    let mut view_templates = Vec::new();
    let mut forms = Vec::new();
    let mut domains = Vec::new();
    let mut relations = Vec::new();
    let mut join_views = Vec::new();
    let mut linear_events = Vec::new();
    let mut profile_files = Vec::new();
    let mut standard_docs = Vec::new();
    let mut review_notes = Vec::new();
    let mut approved_sheet_templates = Vec::new();
    let mut table_styles = Vec::new();
    let mut standard_exceptions = Vec::new();
    let mut lineage = Vec::new();
    let mut map_srid: Option<u32> = None;
    let mut auto_select: Option<bool> = None;
    let mut edit_grouping: Option<kentos_contracts::EditGrouping> = None;
    let mut source_bases: Vec<kentos_contracts::SourceBase> = Vec::new();
    let mut sources = Vec::new();
    let mut length_style = None;
    let mut xref_paths = Vec::new();
    let (mut heights, mut coordinate_epoch) = (None, None);
    let mut working_elevation = None;
    let (mut text_styles, mut dimension_styles) = (Vec::new(), Vec::new());
    let mut leader_styles = Vec::new();
    let mut wall_styles = Vec::new();
    let mut arch = None;
    let (mut workspace, mut drawing_font, mut area_decimals, mut length_decimals) =
        (None, None, None, None);
    let mut cad_work = None;
    let mut road = None;
    let mut map_work = None;
    let mut map_survey = None;
    let mut parcel_register = None;
    let mut zoning_plan = None;
    let mut survey_adjustments = Vec::new();
    let mut monitoring_reviews = Vec::new();
    let mut tool_layers = Vec::new();
    let mut pens = Vec::new();
    map(r, |r, key| {
        match key {
            "srid" => srid = Some(r.uint(u64::from(u32::MAX))? as u32),
            "areaUnit" => {
                area_unit = Some(named(
                    r,
                    &[
                        ("m2", AreaUnit::M2),
                        ("donum", AreaUnit::Donum),
                        ("ha", AreaUnit::Ha),
                    ],
                )?)
            }
            "angleUnit" => {
                angle_unit = Some(named(
                    r,
                    &[("grad", AngleUnit::Grad), ("deg", AngleUnit::Deg)],
                )?)
            }
            "plotScale" => plot_scale = Some(r.float()?),
            // Schema 72 (docs/adr/0401 §3): the project's forms, read whole and checked.
            "forms" if has.forms => forms = gis::forms(r)?,
            // Schema 72 (docs/adr/0430): the project's value lists, read whole and checked.
            "domains" if has.forms => domains = gis::domains(r)?,
            // Schema 74 (docs/adr/0503): the layers bound to their sources, read whole and checked.
            "sources" if has.sources => sources = gis::sources(r, has)?,
            // Schema 91 (docs/adr/0538 §1): the bound layers' bases, read whole; checked against the links below.
            "sourceBases" if has.source_bases => source_bases = gis::source_bases(r, has)?,
            // Schema 72 (docs/adr/0405 §1): the project's relations, read whole and checked.
            "relations" if has.forms => relations = gis::relations(r, has)?,
            // Schema 89 (docs/adr/0527): the project's join views, read whole and checked.
            "joinViews" if has.join_views => join_views = gis::join_views(r, has)?,
            // Schema 102 (docs/adr/0622 §5): Otomatik seçim.
            "autoSelect" if has.layer_geometry => auto_select = Some(r.bool()?),
            // GIS 3 (docs/adr/9104 §2): the data layers' edit grouping.
            "editGrouping" if has.gis >= crate::GIS_WITH_EDIT_GROUPING => {
                edit_grouping = Some(named(
                    r,
                    &[
                        ("layer", kentos_contracts::EditGrouping::Layer),
                        ("source", kentos_contracts::EditGrouping::Source),
                        ("all", kentos_contracts::EditGrouping::All),
                    ],
                )?)
            }
            // Schema 98 (docs/adr/0583 §3): the map's system.
            // Schema 188 (docs/adr/1200 §2): a map project's work structure, read whole and checked.
            // Schema 194 (docs/adr/1340 §5): a map project's GNSS archive, read whole and checked.
            // Schema 216 (docs/adr/4220): the parcel register, read whole and checked.
            "parcelRegister" if has.parcel_register => {
                parcel_register = map::parcel_register(r, has)?
            }
            // Schema 250 (docs/adr/5040): a zoning plan's kept symbol choices and plan change drafts, read whole and
            // checked.
            "zoningPlan" if has.zoning_drafts => zoning_plan = map::zoning_plan(r, has)?,
            // Schema 252 (docs/adr/5200): the adjustments the project keeps, read whole and checked.
            // Schema 253 (docs/adr/5220): the reviews the project keeps of its monitoring jobs, read whole and checked.
            "monitoringReviews" if has.monitoring_reviews => {
                monitoring_reviews = map::monitoring_reviews(r)?
            }
            // Schema 255 (usage review UR-003): the layer each annotation tool draws on, read whole and checked.
            "toolLayers" if has.tool_layers => tool_layers = map::tool_layers(r)?,
            // The extension `kentos.pens` (docs/adr/9369): the project's named pens, read whole and checked.
            "pens" if has.pens => pens = map::pens(r)?,
            "surveyAdjustments" if has.kept_adjustments => {
                survey_adjustments = map::survey_adjustments(r)?
            }
            "mapSurvey" if has.map_survey => map_survey = map::map_survey(r, has)?,
            "mapWork" if has.map_work => map_work = map::map_work(r, has)?,
            "mapSrid" if has.source_crs => {
                let at = r.position();
                let v = r.uint(u64::from(u32::MAX))?;
                // `srid` comes first in the encoded order: the project's own system is known.
                let own = srid;
                let map = u32::try_from(v)
                    .ok()
                    .filter(|&m| m > 0 && Some(m) != own && own != Some(0))
                    .ok_or_else(|| {
                        r.fail_at(
                            Code::BadValue,
                            at,
                            "harita sistemi projeninkinden başka bir EPSG sistemi olmalı; yerel projenin harita sistemi olmaz",
                        )
                    })?;
                map_srid = Some(map);
            }
            // Schema 97 (docs/adr/0569): the project's links of event layers to their routes, read whole and checked.
            "linearEvents" if has.linear_events => linear_events = gis::linear_events(r)?,
            // Schema 132 (docs/adr/0735): the data profiles and mappings the project carries, each its document as text;
            // the text is the profile commands' to judge.
            "profileFiles" if has.profile_files => profile_files = gis::profile_files(r)?,
            "standardDocs" if has.standard_docs => {
                let at = r.position();
                let value = r.opaque()?;
                let list: Vec<kentos_contracts::ProjectStandardDocument> =
                    serde_json::from_value(value).map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(code, at, &format!("standart belgeleri okunamadı: {words}"))
                    })?;
                if list.is_empty() {
                    return Err(r.fail_at(Code::BadValue, at, "boş standart listesi yazılmaz"));
                }
                if let Some(problem) = kentos_contracts::project_standards_problem(&list) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                standard_docs = list;
            }
            // Schema 185 (docs/adr/1126 §2): the table styles, read whole and checked.
            "tableStyles" if has.table_styles => {
                let at = r.position();
                let value = r.opaque()?;
                let list: Vec<kentos_contracts::TableStyleDef> = serde_json::from_value(value)
                    .map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(code, at, &format!("tablo stilleri okunamadı: {words}"))
                    })?;
                if list.is_empty() {
                    return Err(r.fail_at(Code::BadValue, at, "boş tablo stili listesi yazılmaz"));
                }
                if let Some(problem) = kentos_contracts::table_style_defs_problem(&list) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                table_styles = list;
            }
            // Schema 183 (docs/adr/1100 §3): the approved sheet template revisions, read whole and checked.
            // Schema 190 (docs/adr/1129): the accepted standards findings, read whole and checked.
            "standardExceptions" if has.standard_exceptions => {
                let at = r.position();
                let value = r.opaque()?;
                let list: Vec<kentos_contracts::StandardException> = serde_json::from_value(value)
                    .map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(
                            code,
                            at,
                            &format!("kabul edilmiş standart bulguları okunamadı: {words}"),
                        )
                    })?;
                if list.is_empty() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "boş kabul edilmiş bulgu listesi yazılmaz",
                    ));
                }
                if let Some(problem) = kentos_contracts::standard_exceptions_problem(&list) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                standard_exceptions = list;
            }
            "approvedSheetTemplates" if has.approved_sheet_templates => {
                let at = r.position();
                let value = r.opaque()?;
                let list: Vec<kentos_contracts::ApprovedSheetTemplate> =
                    serde_json::from_value(value).map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(
                            code,
                            at,
                            &format!("onaylı pafta şablonları okunamadı: {words}"),
                        )
                    })?;
                if list.is_empty() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "boş onaylı pafta şablonu listesi yazılmaz",
                    ));
                }
                if let Some(problem) = kentos_contracts::approved_sheet_templates_problem(&list) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                approved_sheet_templates = list;
            }
            // Schema 180 (docs/adr/1000 §2): the review notes, read whole and checked.
            "reviewNotes" if has.review_notes => {
                let at = r.position();
                let value = r.opaque()?;
                let list: Vec<kentos_contracts::ReviewNote> = serde_json::from_value(value)
                    .map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(code, at, &format!("inceleme notları okunamadı: {words}"))
                    })?;
                if list.is_empty() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "boş inceleme notu listesi yazılmaz",
                    ));
                }
                // Schema 215 (docs/adr/4140): a note's decision.
                if !has.review_decisions && kentos_contracts::review_notes_have_decisions(&list) {
                    return Err(r.fail_at(
                        Code::UnknownField,
                        at,
                        "inceleme notunda decision (şema 215'ten önce yok)",
                    ));
                }
                if let Some(problem) = kentos_contracts::review_notes_problem(&list) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                review_notes = list;
            }
            // Schema 101 (docs/adr/0598 §1): what the split and merged objects came from, read whole and checked.
            "lineage" if has.lineage => lineage = gis::lineage(r)?,
            // Schema 56 (docs/adr/0313 §1): the project's line types and line type scale.
            "lineTypes" if has.patterns => {
                let at = r.position();
                let value = r.opaque()?;
                let types: Vec<kentos_contracts::LineTypeDef> = serde_json::from_value(value)
                    .map_err(|e| {
                        r.fail_at(Code::BadValue, at, &format!("çizgi tipleri okunamadı: {e}"))
                    })?;
                if types.is_empty() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "boş liste yazılmaz; çizgi tipi yoksa alan hiç yazılmaz",
                    ));
                }
                if let Some(problem) = kentos_contracts::line_types_problem(&types) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                // Before schema 181 (docs/adr/1001 §1) a pattern held at most a LIN file's 12 elements.
                if !has.long_patterns
                    && let Some(t) = types
                        .iter()
                        .find(|t| t.elements.len() > kentos_contracts::MAX_PATTERN_ELEMENTS)
                {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        &format!(
                            "“{}” çizgi tipinin deseni bu şemada en çok {} öğe olur, {} var",
                            t.name,
                            kentos_contracts::MAX_PATTERN_ELEMENTS,
                            t.elements.len()
                        ),
                    ));
                }
                line_types = types;
            }
            // Schema 71 (docs/adr/0331 §1): the project's own hatch patterns, as their JSON.
            "hatchPatterns" if has.hatch_extras => {
                let at = r.position();
                let value = r.opaque()?;
                let defs: Vec<kentos_contracts::HatchPatternDef> = serde_json::from_value(value)
                    .map_err(|e| {
                        r.fail_at(
                            Code::BadValue,
                            at,
                            &format!("tarama desenleri okunamadı: {e}"),
                        )
                    })?;
                if defs.is_empty() {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "boş liste yazılmaz; tarama deseni yoksa alan hiç yazılmaz",
                    ));
                }
                // A category only with the extension `kentos.hatch-pattern-categories` (docs/adr/9389).
                if !has.pattern_categories && defs.iter().any(|d| d.category.is_some()) {
                    return Err(r.fail_at(
                        Code::UnknownField,
                        at,
                        "tarama deseninin “category” alanı kentos.hatch-pattern-categories uzantısı olmadan yazılmaz",
                    ));
                }
                // A tile pattern only with the extension `kentos.hatch-tiles` (docs/adr/9388).
                if !has.hatch_tiles && defs.iter().any(|d| d.tile.is_some()) {
                    return Err(r.fail_at(
                        Code::UnknownField,
                        at,
                        "tarama deseninin “tile” alanı kentos.hatch-tiles uzantısı olmadan yazılmaz",
                    ));
                }
                if let Some(problem) = kentos_contracts::hatch_patterns_problem(&defs) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                hatch_patterns = defs;
            }
            "lineTypeScale" if has.patterns => {
                let at = r.position();
                let s = r.float()?;
                if !(s.is_finite() && s > 0.0 && s <= kentos_contracts::MAX_LINE_TYPE_SCALE)
                    || s == 1.0
                {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "çizgi tipi ölçeği 0'dan büyük ve en çok 1000 olmalı; 1 yazılmaz",
                    ));
                }
                line_type_scale = Some(s);
            }
            // Schema 135 (docs/adr/0801): what a CAD project is drawn for.
            "cadWork" if has.cad_work => {
                // Schema 159 (plan/road.md Y1.1): a road project's work.
                cad_work = Some(if has.road_work {
                    named(
                        r,
                        &[
                            ("architecture", CadWork::Architecture),
                            ("map", CadWork::Map),
                            ("road", CadWork::Road),
                        ],
                    )?
                } else {
                    named(
                        r,
                        &[
                            ("architecture", CadWork::Architecture),
                            ("map", CadWork::Map),
                        ],
                    )?
                })
            }
            "workspace" => {
                workspace = Some(named(
                    r,
                    &[
                        ("cad", Workspace::Cad),
                        ("gis", Workspace::Gis),
                        ("plan3d", Workspace::Plan3d),
                        ("disaster", Workspace::Disaster),
                        // The former Hibrit mode: a type not asked yet (docs/adr/0165 §1).
                        ("hybrid", Workspace::LegacyHybrid),
                    ],
                )?)
            }
            "drawingFont" => drawing_font = Some(font(r)?),
            "drawingUnit" if has.drawing_unit => {
                // Inches and feet are schema 50's (docs/adr/0262 §1).
                let units = [
                    ("mm", DrawingUnit::Mm),
                    ("cm", DrawingUnit::Cm),
                    ("m", DrawingUnit::M),
                    ("in", DrawingUnit::In),
                    ("ft", DrawingUnit::Ft),
                ];
                drawing_unit = Some(named(
                    r,
                    if has.imperial {
                        &units[..]
                    } else {
                        &units[..3]
                    },
                )?)
            }
            "lengthStyle" if has.imperial => {
                length_style = Some(named(
                    r,
                    &[
                        ("architectural", LengthStyle::Architectural),
                        ("engineering", LengthStyle::Engineering),
                        ("fractional", LengthStyle::Fractional),
                    ],
                )?)
            }
            "customCrs" if has.custom_crs => custom_crs = Some(crs::crs_definition(r)?),
            "secondCustomCrs" if has.custom_crs => {
                second_custom_crs = Some(crs::crs_definition(r)?)
            }
            "datumTransforms" if has.custom_crs => datum_transforms = crs::datum_transforms(r)?,
            "survey" if has.survey => survey = Some(survey_settings(r, has)?),
            "layerStates" if has.layer_states => {
                layer_states = layer_states_list(r, has.labels, has.frozen, has.patterns)?
            }
            "topology" if has.topology => {
                topology = Some(topology_settings(
                    r,
                    has.exception_digests,
                    has.topology_reviews,
                )?)
            }
            "annotation" if has.annotation => annotation = Some(annotation_heights(r)?),
            "connections" if has.services => connections = services::connections(r)?,
            "networks" if has.networks => {
                networks = networks::networks(
                    r,
                    has.network_turns,
                    has.network_terminals,
                    has.network_configs,
                    has.network_profiles,
                    has.timed_closures,
                )?
            }
            "variables" if has.variables => variables = variables::variables(r)?,
            "addressLocators" if has.addresses => {
                address_locators = addresses::address_locators(r)?
            }
            "ucs" if has.ucs => ucs = Some(ucs::ucs(r)?),
            "namedUcs" if has.ucs => named_ucs = ucs::named_ucs(r)?,
            "heights" if has.heights => heights = Some(height_reference(r)?),
            "coordinateEpoch" if has.heights => {
                let at = r.position();
                let e = r.float()?;
                if let Some(why) = kentos_contracts::epoch_problem(e) {
                    return Err(r.fail_at(Code::BadValue, at, &why));
                }
                coordinate_epoch = Some(e);
            }
            // The extension `kentos.working-elevation` (docs/adr/9407 §4): the project's working elevation.
            "workingElevation" if has.working_elevation => {
                let at = r.position();
                let z = r.float()?;
                if let Some(why) = kentos_contracts::working_elevation_problem(z) {
                    return Err(r.fail_at(Code::BadValue, at, why));
                }
                working_elevation = Some(z);
            }
            "xrefPaths" if has.xref_paths => {
                let at = r.position();
                let paths = list(r, |r, _| text(r))?;
                if paths.is_empty()
                    || kentos_contracts::sanitized_xref_paths(paths.clone()) != paths
                {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "arama yolları kırpılmış, boş olmayan ve yinelenmeyen en çok 64 yol olmalı",
                    ));
                }
                xref_paths = paths;
            }
            "namedViews" if has.views => {
                let at = r.position();
                named_views = views::named_views(
                    r,
                    has.viewmarks,
                    has.view_recipes,
                    has.recipe_detail,
                    has.view_templates,
                    has.options,
                    has.option_combos,
                )?;
                // Schema 231 (docs/adr/8039 §5): a recipe's Tadilat projesi view.
                if !has.renovation_view
                    && named_views.iter().any(|v| {
                        v.recipe.as_ref().is_some_and(|x| {
                            x.phase == Some(kentos_contracts::PhaseView::Renovation)
                        })
                    })
                {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "görünüm tarifinin Tadilat projesi görünümü (renovation) şema 231 ister",
                    ));
                }
            }
            // Schema 146 (docs/adr/0783 §2): the project's view templates, read whole as the contract's JSON.
            "viewTemplates" if has.view_templates => view_templates = views::view_templates(r)?,
            "textStyles" if has.styles => text_styles = styles::text_styles(r, has.shx_fonts)?,
            // Schema 67 (docs/adr/0326 §4): the leader styles, as their JSON.
            "wallStyles" if has.walls => wall_styles = arch::wall_styles(r, has)?,
            // Schema 159 (plan/road.md Y2.2): a road project's terrain surfaces' definitions.
            "road" if has.road_work => road = road::road(r, has)?,
            "arch" if has.walls => arch = arch::arch(r, has)?,
            "leaderStyles" if has.multileader => {
                let (l, at): (Vec<kentos_contracts::LeaderStyleDef>, usize) =
                    objects::json_part(r, "kılavuz stilleri")?;
                // Schema 187 (docs/adr/1025): a leader style's text style.
                if !has.leader_text_styles && l.iter().any(|s| s.text_style.is_some()) {
                    return Err(r.fail_at(
                        Code::UnknownField,
                        at,
                        "kılavuz stilinin yazı stili belge şeması 187 gerektirir",
                    ));
                }
                if let Some((field, words)) =
                    l.iter().find_map(kentos_contracts::LeaderStyleDef::problem)
                {
                    return Err(r.fail_at(Code::BadValue, at, &format!("{field}: {words}")));
                }
                leader_styles = l;
            }
            "dimensionStyles" if has.styles => {
                dimension_styles = styles::dimension_styles(
                    r,
                    has.annotation,
                    has.dimension_options,
                    has.dimension_text_styles,
                )?
            }
            // `srid` and `customCrs` come first in the encoded order: the project's own system is known.
            "secondSrid" if has.second_srid => {
                let at = r.position();
                let second = r.uint(u64::from(u32::MAX))? as u32;
                if second == 0 || (srid == Some(0) && custom_crs.is_none()) || srid == Some(second)
                {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "ikinci koordinat sistemi projeninkinden başka bir sistem olmalı; yerel projenin ikinci sistemi olmaz",
                    ));
                }
                second_srid = Some(second);
            }
            "areaDecimals" => area_decimals = Some(r.uint(u64::from(u32::MAX))? as u32),
            "lengthDecimals" => length_decimals = Some(r.uint(u64::from(u32::MAX))? as u32),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let srid = required(r, srid, "srid")?;
    // A definition of its own is the system of a project without an EPSG
    // code; a second definition is no second EPSG code, and needs a system to
    // be the second of (docs/adr/0168 §1).
    let relation = |key: &'static str, what: &str, r: &mut Reader<'_>| {
        r.push(Seg::Name(key));
        let e = r.fail(Code::BadValue, what);
        r.pop();
        e
    };
    // A feet-and-inches style is an inch or foot drawing's (docs/adr/0262 §2).
    if length_style.is_some() && !drawing_unit.is_some_and(|u: DrawingUnit| u.imperial()) {
        return Err(relation(
            "lengthStyle",
            "ayak ve inç biçimi yalnız inç ya da ayak birimli projede olur",
            r,
        ));
    }
    if custom_crs.is_some() && srid != 0 {
        return Err(relation(
            "customCrs",
            "projenin kendi tanımı yalnız EPSG kodu olmayan (srid 0) projede olur",
            r,
        ));
    }
    if second_custom_crs.is_some() && (second_srid.is_some() || (srid == 0 && custom_crs.is_none()))
    {
        return Err(relation(
            "secondCustomCrs",
            "ikinci sistem ya EPSG kodu ya tanımdır; koordinat sistemi olmayan projenin ikinci sistemi olmaz",
            r,
        ));
    }
    // Ellipsoidal heights and an epoch rest on a datum: a project without a system has neither (docs/adr/0519 §1).
    let system = srid != 0 || custom_crs.is_some();
    if !system
        && heights
            .as_ref()
            .is_some_and(|h: &HeightReference| h.kind == HeightKind::Ellipsoidal)
    {
        return Err(relation(
            "heights",
            "elipsoit yüksekliği bir koordinat sistemi ister; yerel projede yalnız ortometrik yükseklik olur",
            r,
        ));
    }
    if !system && coordinate_epoch.is_some() {
        return Err(relation(
            "coordinateEpoch",
            "koordinat epoku bir koordinat sistemi ister",
            r,
        ));
    }
    if let Some(problem) = kentos_contracts::bases_problem(&source_bases, &sources) {
        return Err(relation("sourceBases", &problem, r));
    }
    // A view follows a template the project keeps (docs/adr/0783 §2).
    if let Some(problem) = kentos_contracts::templates_problem(&view_templates, &named_views) {
        return Err(relation("namedViews", &problem, r));
    }
    // A work is a CAD project's (docs/adr/0801).
    if cad_work.is_some() && workspace != Some(Workspace::Cad) {
        return Err(relation(
            "cadWork",
            "iş yalnız CAD projesinin olur (workspace cad); başka türde ya da türü seçilmemiş projede yazılmaz",
            r,
        ));
    }
    // A road's settings are a road project's (plan/road.md Y2.2); since schema 195 a map project's terrain surfaces
    // are written there too, and nothing else of a road (docs/adr/1520).
    if let Some(v) = &road {
        let map = cad_work == Some(CadWork::Map) && has.map_surfaces;
        // Since schema 197 a map project's graded pads too (docs/adr/1580); since 198 its drawings (docs/adr/1720).
        let fits = if has.map_drawings {
            v.map_drawn_only()
        } else if has.map_platforms {
            v.map_part_only()
        } else {
            v.surfaces_only()
        };
        // A zero line's drawing (docs/adr/1720) is schema 198's, in any project.
        if !has.map_drawings
            && v.drawings
                .iter()
                .any(|d| d.command == "road.terrains.zeroline")
        {
            return Err(relation(
                "road",
                "sıfır hattı çizimi şema 198'den önce yazılmaz (road.terrains.zeroline)",
                r,
            ));
        }
        // Cut and fill zones' drawing (docs/adr/1840) is schema 205's, in any project.
        if !has.cutfill_drawings
            && v.drawings
                .iter()
                .any(|d| d.command == "road.terrains.cutfill")
        {
            return Err(relation(
                "road",
                "kazı ve dolgu bölgeleri çizimi şema 205'ten önce yazılmaz (road.terrains.cutfill)",
                r,
            ));
        }
        // A pipe run profile's drawing and a network as a drawing's source (docs/adr/3560) are schema 212's, in any
        // project.
        if !has.pipe_profile_drawings
            && v.drawings.iter().any(|d| {
                d.command == "cad.pipes.profile"
                    || d.sources
                        .iter()
                        .any(|s| s.kind == kentos_contracts::RoadSourceKind::Network)
            })
        {
            return Err(relation(
                "road",
                "hat profili çizimi ve ağ kaynağı şema 212'den önce yazılmaz (cad.pipes.profile)",
                r,
            ));
        }
        // A sheet's contour lines kept as a drawing, a layer as a drawing's source and drawing again whole
        // (docs/adr/4740) are schema 246's, in any project.
        if !has.sheet_contour_drawings && road_has_sheet_contour_drawings(v) {
            return Err(relation(
                "road",
                "pafta eğrileri çizimi, katman kaynağı ve bütün yeniden üretim şema 246'dan önce yazılmaz (road.terrains.sheetcontours)",
                r,
            ));
        }
        // A drawing record's version and revision (docs/adr/2840) are schema 209's.
        if !has.drawing_provenance
            && v.drawings
                .iter()
                .any(|d| d.version.is_some() || d.revision.is_some())
        {
            return Err(relation(
                "road",
                "çizim kaydının işlem sürümü ve çıktı revizyonu şema 209'dan önce yazılmaz",
                r,
            ));
        }
        if cad_work != Some(CadWork::Road) && !(map && fits) {
            return Err(relation(
                "road",
                if map {
                    "harita projesinde yol ayarlarından yalnız arazi yüzeyleri, platformlar ve onlardan yapılan çizimler yazılır (cadWork map)"
                } else {
                    "yol ayarları yalnız yol projesinin olur (cadWork road); arazi yüzeyleri harita projesinin de olur (şema 195)"
                },
                r,
            ));
        }
    }
    // A map's work structure is a map project's (docs/adr/1200 §2).
    if map_survey.is_some() && cad_work != Some(CadWork::Map) {
        return Err(relation(
            "mapSurvey",
            "GNSS arşivi yalnız harita projesinin olur (cadWork map)",
            r,
        ));
    }
    if map_work.is_some() && cad_work != Some(CadWork::Map) {
        return Err(relation(
            "mapWork",
            "harita işi yalnız harita projesinin olur (cadWork map)",
            r,
        ));
    }
    Ok(ProjectSettings {
        road,
        map_work,
        map_survey,
        parcel_register,
        zoning_plan,
        survey_adjustments,
        monitoring_reviews,
        tool_layers,
        pens,
        source_bases,
        heights,
        coordinate_epoch,
        working_elevation,
        line_type_scale,
        line_types,
        hatch_patterns,
        srid,
        length_decimals: required(r, length_decimals, "lengthDecimals")?,
        area_decimals: required(r, area_decimals, "areaDecimals")?,
        area_unit: required(r, area_unit, "areaUnit")?,
        angle_unit: required(r, angle_unit, "angleUnit")?,
        plot_scale: required(r, plot_scale, "plotScale")?,
        workspace,
        cad_work,
        drawing_font,
        drawing_unit,
        second_srid,
        custom_crs,
        second_custom_crs,
        datum_transforms,
        survey,
        layer_states,
        text_styles,
        dimension_styles,
        leader_styles,
        wall_styles,
        arch,
        topology,
        annotation,
        connections,
        networks,
        variables,
        address_locators,
        ucs,
        named_ucs,
        named_views,
        view_templates,
        forms,
        relations,
        join_views,
        linear_events,
        profile_files,
        standard_docs,
        approved_sheet_templates,
        table_styles,
        standard_exceptions,
        review_notes,
        lineage,
        map_srid,
        auto_select,
        edit_grouping,
        sources,
        length_style,
        domains,
        xref_paths,
    })
}
