//! The project's settings read (decode.rs re-exports it).

use super::*;

pub(super) fn settings(r: &mut Reader<'_>, has: Features) -> Result<ProjectSettings, KcadError> {
    let (mut srid, mut area_unit, mut angle_unit, mut plot_scale) = (None, None, None, None);
    let (mut drawing_unit, mut second_srid) = (None, None);
    let (mut custom_crs, mut second_custom_crs, mut datum_transforms) = (None, None, Vec::new());
    let mut layer_states = Vec::new();
    let (mut line_types, mut line_type_scale) = (Vec::new(), None);
    let mut hatch_patterns = Vec::new();
    let mut annotation = None;
    let mut variables = Vec::new();
    let (mut ucs, mut named_ucs) = (None, Vec::new());
    let mut named_views = Vec::new();
    let mut view_templates = Vec::new();
    let mut standard_docs = Vec::new();
    let mut review_notes = Vec::new();
    let mut approved_sheet_templates = Vec::new();
    let mut table_styles = Vec::new();
    let mut standard_exceptions = Vec::new();
    let mut map_srid: Option<u32> = None;
    let mut auto_select: Option<bool> = None;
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
            // Schema 102 (docs/adr/0622 §5): Otomatik seçim.
            "autoSelect" if has.layer_geometry => auto_select = Some(r.bool()?),
            // Schema 255 (usage review UR-003): the layer each annotation tool draws on, read whole and checked.
            "toolLayers" if has.tool_layers => tool_layers = styles::tool_layers(r)?,
            // The extension `kentos.pens` (docs/adr/9369): the project's named pens, read whole and checked.
            "pens" if has.pens => pens = styles::pens(r)?,
            // Schema 98: the map's system.
            "mapSrid" if has.map_srid => {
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
                // Schema 215: a note's decision.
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
            // Schema 135: what a CAD project is drawn for.
            "cadWork" if has.cad_work => {
                cad_work = Some(named(r, &[("architecture", CadWork::Architecture)])?);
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
            "layerStates" if has.layer_states => {
                layer_states = layer_states_list(r, has.frozen, has.patterns)?
            }
            "annotation" if has.annotation => annotation = Some(annotation_heights(r)?),
            "variables" if has.variables => variables = variables::variables(r)?,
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
    // A view follows a template the project keeps (docs/adr/0783 §2).
    if let Some(problem) = kentos_contracts::templates_problem(&view_templates, &named_views) {
        return Err(relation("namedViews", &problem, r));
    }
    // A work is a CAD project's.
    if cad_work.is_some() && workspace != Some(Workspace::Cad) {
        return Err(relation(
            "cadWork",
            "iş yalnız CAD projesinin olur (workspace cad); başka türde ya da türü seçilmemiş projede yazılmaz",
            r,
        ));
    }
    Ok(ProjectSettings {
        tool_layers,
        pens,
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
        layer_states,
        text_styles,
        dimension_styles,
        leader_styles,
        wall_styles,
        arch,
        annotation,
        variables,
        ucs,
        named_ucs,
        named_views,
        view_templates,
        standard_docs,
        approved_sheet_templates,
        table_styles,
        standard_exceptions,
        review_notes,
        map_srid,
        auto_select,
        length_style,
        xref_paths,
    })
}
