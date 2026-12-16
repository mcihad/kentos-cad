//! Document schemas 2 to 6 read from a payload (docs/specs/kcad-v2.md §6),
//! straight into the contract (`DocumentSnapshotV2`): item by item, no
//! intermediate tree, so memory follows the drawing, not what a file claims.
//! Every map is checked for its keys (unknown ones are refused, required ones
//! must be there) and every value for its type; the objects get the slots
//! 1, 2, 3 … in file order. The objects themselves are read in `objects.rs`,
//! the block definitions in `blocks.rs`.

mod addresses;
mod arrays;
mod blocks;
mod compose;
mod crs;
mod filter;
mod info;
mod labels;
mod networks;
mod objects;
mod requests;
mod services;
mod sheets;
mod styles;
mod temporal;
mod ucs;
mod variables;
mod views;

// Each discipline's settings in its own file (docs/adr/8054 §10).
mod arch;
mod gis;
mod map;
mod modules;
mod road;
use gis::topology_settings;
use map::{height_reference, survey_settings};
pub(crate) use road::{
    road_has_approval_sources, road_has_cloud_conversions, road_has_cloud_heights,
    road_has_corridor_sampling, road_has_cut_benches, road_has_haul_approval,
    road_has_haul_network, road_has_haul_sorting, road_has_ove, road_has_pavement, road_has_pivot,
    road_has_places, road_has_profile_crossings, road_has_section_breaks,
    road_has_sheet_contour_drawings, road_has_slope_transitions, road_has_speed,
    road_has_volume_curve, road_has_volume_grid, road_has_volume_history, road_has_volume_states,
};

use kentos_contracts::{
    AngleUnit, AnnotationHeights, AnnotationKind, AreaUnit, Bounds, CadWork, ColumnRefers,
    DOCUMENT_FORMAT, DOCUMENT_VERSION, DOCUMENT_VERSION_2, DocumentSnapshotV2, DrawingFont,
    DrawingUnit, FieldChoice, FieldColumn, GeoidModel, HeightKind, HeightReference, LayerField,
    LayerFieldKind, LayerNode, LayerNodeType, LayerSnap, LayerState, LayerStateNode, LayerStyle,
    LengthStyle, LineType, MAX_ANNOTATION_MM, MigrationSource, PointStyle, PointSymbol, ProjectId,
    ProjectSettings, ProjectStyles, SurveySettings, TopologyDecision, TopologyException,
    TopologyProfile, TopologyRule, TopologyRuleKind, TopologyScope, TopologySettings, Vec2,
    Workspace, annotation_mm_holds, layer_fields_problem, layer_states_problem,
};

use crate::SCHEMAS;
use crate::cbor::{Any, Reader, Seg};
use crate::error::{Code, KcadError};
use crate::watch::Watch;
use objects::{Features, objects};

/// The most items a list reserves before they are read.
const PREALLOCATE: usize = 4096;

/// The drawing in a payload whose container was checked; `watch` hears the
/// project before its objects, then the objects as they are read, and may
/// stop the reading (docs/adr/0030).
pub(crate) fn payload(
    data: &[u8],
    extensions: &[String],
    watch: &mut dyn Watch,
) -> Result<DocumentSnapshotV2, KcadError> {
    let mut r = Reader::watched(data, watch);
    r.extensions = extensions.to_vec();
    read_whole(&mut r)
}

/// What a verifying read does with each object instead of keeping it (docs/adr/0654).
pub(crate) trait Check {
    /// `None` when object `i` as read is the one written, otherwise where it differs.
    fn object(
        &mut self,
        i: usize,
        entity: &kentos_contracts::Entity,
        uid: &kentos_contracts::EntityId,
    ) -> Option<String>;
}

/// `payload` checking each object with `check` as it is read: the drawing returned has no objects (their ids are
/// kept), so a large drawing is not in memory a second time. Every rule of the reading holds but the one that needs
/// the objects together, a service layer's objects, which the writer checked before writing.
pub(crate) fn payload_checked(
    data: &[u8],
    extensions: &[String],
    watch: &mut dyn Watch,
    check: &mut dyn Check,
) -> Result<DocumentSnapshotV2, KcadError> {
    let mut r = Reader::checking(data, watch, check);
    r.extensions = extensions.to_vec();
    read_whole(&mut r)
}

fn read_whole(r: &mut Reader<'_>) -> Result<DocumentSnapshotV2, KcadError> {
    let doc = root(r)?;
    if !r.at_end() {
        return Err(r.fail(Code::CborTrailing, "yükte belgeden sonra fazladan bayt var"));
    }
    Ok(doc)
}

/// A value that must be there, or the missing field's error.
fn required<T>(r: &mut Reader<'_>, value: Option<T>, key: &'static str) -> Result<T, KcadError> {
    value.ok_or_else(|| {
        r.push(Seg::Name(key));
        let e = r.fail(Code::MissingField, "zorunlu alan yok");
        r.pop();
        e
    })
}

fn unknown(r: &mut Reader<'_>) -> KcadError {
    r.fail(Code::UnknownField, "bilinmeyen alan")
}

/// Reads a map's pairs: `each(r, key)` reads the value of one key (the key is on the path).
fn map<'a>(
    r: &mut Reader<'a>,
    mut each: impl FnMut(&mut Reader<'a>, &'a str) -> Result<(), KcadError>,
) -> Result<(), KcadError> {
    let (n, _) = r.map()?;
    let mut previous = None;
    for _ in 0..n {
        let key = r.key(&mut previous)?;
        r.push(Seg::Key(key));
        each(r, key)?;
        r.pop();
    }
    r.leave();
    Ok(())
}

fn list<'a, T>(
    r: &mut Reader<'a>,
    mut item: impl FnMut(&mut Reader<'a>, usize) -> Result<T, KcadError>,
) -> Result<Vec<T>, KcadError> {
    let n = r.array()?;
    // `array` checked that n items can fit the bytes left, but an item in memory
    // may be larger than its smallest encoding (an object, a JSON value): only a
    // little is reserved ahead, the rest grows with the items actually read.
    let mut out = Vec::with_capacity(n.min(PREALLOCATE));
    for i in 0..n {
        r.push(Seg::Index(i));
        out.push(item(r, i)?);
        r.pop();
    }
    r.leave();
    Ok(out)
}

fn text(r: &mut Reader<'_>) -> Result<String, KcadError> {
    r.text().map(str::to_owned)
}

/// A value of an enumerated text: `values` pairs the written text with the value.
fn named<T: Copy>(r: &mut Reader<'_>, values: &[(&str, T)]) -> Result<T, KcadError> {
    let at = r.position();
    let t = r.text()?;
    values
        .iter()
        .find(|(name, _)| *name == t)
        .map(|&(_, v)| v)
        .ok_or_else(|| {
            let known: Vec<&str> = values.iter().map(|(n, _)| *n).collect();
            r.fail_at(
                Code::BadValue,
                at,
                &format!("“{t}” bilinmiyor ({})", known.join(", ")),
            )
        })
}

/// A typeface (docs/adr/9313): one of KentOS's own by its id (`courier-prime`), else a fonts folder's family by its
/// name as written (`Roboto`: trimmed, 1–64 letters, not an own face's name).
fn font(r: &mut Reader<'_>) -> Result<DrawingFont, KcadError> {
    let at = r.position();
    let t = r.text()?;
    DrawingFont::from_id(t)
        .or_else(|| {
            kentos_contracts::FontFamily::new(t)
                .filter(|f| f.name() == t)
                .map(DrawingFont::Installed)
        })
        .ok_or_else(|| {
            let own: Vec<&str> = DrawingFont::ALL.iter().map(|f| f.id()).collect();
            r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "“{t}” bir yazı tipi değil: KentOS'un yüzlerinden biri ({}) ya da yazı tipi klasöründeki bir ailenin 1–64 harflik adı olmalı",
                    own.join(", ")
                ),
            )
        })
}

/// `[x, y]` (§6.3).
fn point(r: &mut Reader<'_>) -> Result<Vec2, KcadError> {
    let at = r.position();
    let n = r.array()?;
    if n != 2 {
        return Err(r.fail_at(Code::BadValue, at, &format!("nokta 2 sayı olmalı, {n} var")));
    }
    let x = r.float()?;
    let y = r.float()?;
    r.leave();
    Ok(Vec2 { x, y })
}

fn points(r: &mut Reader<'_>) -> Result<Vec<Vec2>, KcadError> {
    list(r, |r, _| point(r))
}

fn floats(r: &mut Reader<'_>) -> Result<Vec<f64>, KcadError> {
    list(r, |r, _| r.float())
}

/// `[minX, minY, maxX, maxY]` (§6.3).
fn bounds(r: &mut Reader<'_>) -> Result<Bounds, KcadError> {
    let at = r.position();
    let n = r.array()?;
    if n != 4 {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!("sınırlar 4 sayı olmalı, {n} var"),
        ));
    }
    let b = Bounds {
        min_x: r.float()?,
        min_y: r.float()?,
        max_x: r.float()?,
        max_y: r.float()?,
    };
    r.leave();
    Ok(b)
}

/// 16 bytes, not all zero (§6.3).
fn id16(r: &mut Reader<'_>) -> Result<[u8; 16], KcadError> {
    let (raw, at) = r.bytes()?;
    let Ok(id) = <[u8; 16]>::try_from(raw) else {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!("{} bayt; kimlik 16 bayt olmalı", raw.len()),
        ));
    };
    if id == [0; 16] {
        return Err(r.fail_at(Code::BadValue, at, "kimlik boş (sıfır) olamaz"));
    }
    Ok(id)
}

// ── The root and the document ───────────────────────────────────────────

fn root(r: &mut Reader<'_>) -> Result<DocumentSnapshotV2, KcadError> {
    let not_ours = |r: &Reader<'_>| {
        r.fail(
            Code::SchemaFormat,
            &format!("yük bir KentOS çizimi değil (format ≠ {DOCUMENT_FORMAT})"),
        )
    };
    // A newer file is not a broken one: the words say which program wrote it, not "bozuk" (a reader that did not know
    // a road template's pavement called the sample road project broken, docs/adr/0975 §2).
    let version_error = |_: &Reader<'_>, v: &str| {
        let newest = SCHEMAS.last().copied().unwrap_or_default();
        let newer = v.parse::<u32>().is_ok_and(|n| n > newest);
        KcadError::new(
            Code::SchemaVersion,
            if newer {
                format!(
                    "Bu dosya KentOS'un daha yeni bir sürümüyle yazılmış (belge şeması {v}; bu sürüm en çok {newest}'ü okur). \
                     KentOS'u güncelleyip yeniden açın."
                )
            } else {
                format!(
                    "Belge şeması sürümü {v} bu uygulamada okunamıyor: bu bir KentOS sürümünün yazdığı şema değil."
                )
            },
        )
    };
    let mut format_ok = false;
    let mut schema: Option<u32> = None;
    let mut document = None;
    // `modules` comes before `version` (§6.1): checked once the schema is known, before the document.
    let mut modules: Option<modules::Read> = None;
    map(r, |r, key| {
        match key {
            "format" => {
                if !matches!(r.any()?, Any::Text(DOCUMENT_FORMAT)) {
                    return Err(not_ours(r));
                }
                format_ok = true;
            }
            "modules" => modules = Some(modules::read(r)?),
            "version" => match r.any()? {
                Any::Uint(v) => match SCHEMAS.iter().find(|&&s| u64::from(s) == v) {
                    Some(&known) => {
                        schema = Some(known);
                        if let Some(read) = &modules {
                            modules::check(r, known, read)?;
                        }
                    }
                    None => return Err(version_error(r, &v.to_string())),
                },
                _ => return Err(version_error(r, "(sayı değil)")),
            },
            "document" => {
                if !format_ok {
                    return Err(not_ours(r));
                }
                let Some(schema) = schema else {
                    return Err(version_error(r, "(yok)"));
                };
                // The GIS data's version (docs/adr/8057 §15): what its layers' derivations may name.
                let gis = modules.as_ref().map_or(0, |m| m.versions.module("gis"));
                let arch = modules.as_ref().map_or(0, |m| m.versions.module("arch"));
                document = Some(body(r, schema, gis, arch)?);
            }
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    if !format_ok {
        return Err(not_ours(r));
    }
    if schema.is_none() {
        return Err(version_error(r, "(yok)"));
    }
    required(r, document, "document")
}

/// The document; `schema` is its payload's (2, 3 with objects' line weights,
/// 4 with vertex elevations too, 5 with areas' parts, 6 with blocks).
fn body(
    r: &mut Reader<'_>,
    schema: u32,
    gis: u16,
    arch: u16,
) -> Result<DocumentSnapshotV2, KcadError> {
    let mut has = Features::of(schema);
    // The required extensions the file names (spec §3.6.1): their fields are read only then.
    has.pens = r.extensions.iter().any(|n| n == crate::header::PENS);
    has.symbol_places = r
        .extensions
        .iter()
        .any(|n| n == crate::header::SYMBOL_PLACES);
    has.symbol_of = r.extensions.iter().any(|n| n == crate::header::SYMBOL_OF);
    has.annotative_inserts = r
        .extensions
        .iter()
        .any(|n| n == crate::header::ANNOTATIVE_INSERTS);
    has.hatch_tiles = r.extensions.iter().any(|n| n == crate::header::HATCH_TILES);
    has.pattern_categories = r
        .extensions
        .iter()
        .any(|n| n == crate::header::PATTERN_CATEGORIES);
    has.hatch_backgrounds = r
        .extensions
        .iter()
        .any(|n| n == crate::header::HATCH_BACKGROUNDS);
    has.working_elevation = r
        .extensions
        .iter()
        .any(|n| n == crate::header::WORKING_ELEVATION);
    has.xyz = r.extensions.iter().any(|n| n == crate::header::XYZ);
    has.plan_parts = r.extensions.iter().any(|n| n == crate::header::PLAN_PARTS);
    has.gis = gis;
    let body_at = r.position();
    let mut name = None;
    let mut blocks: Option<blocks::Definitions> = None;
    let mut layers = None;
    let mut origin = None;
    let mut styles = None;
    let mut entities = None;
    let mut home_view = None;
    let mut settings_ = None;
    let mut project_id = None;
    let mut active_layer = None;
    let mut migrated_from = None;
    let mut sheets_ = None;
    let mut requests_ = None;
    let mut arrays_ = None;
    let mut constraints_ = None;
    let mut dimension_sets_ = None;
    let mut casework_ = None;
    map(r, |r, key| {
        match key {
            "name" => name = Some(text(r)?),
            "arrays" if has.arrays => arrays_ = Some(arrays::arrays(r, schema)?),
            "blocks" if has.blocks => blocks = Some(blocks::definitions(r, has)?),
            "layers" => layers = Some(list(r, |r, _| layer(r, has))?),
            "origin" => origin = Some(point(r)?),
            "sheets" if has.sheets => sheets_ = Some(sheets::sheets(r)?),
            "styles" => styles = Some(project_styles(r)?),
            // Name, blocks and layers come first in the encoded order: the project and its
            // blocks are known before its objects.
            "entities" => {
                let none = Default::default();
                let (list, index) = blocks
                    .as_ref()
                    .map_or((&[][..], &none), |(l, i)| (&l[..], i));
                entities = Some(objects(
                    r,
                    name.as_deref(),
                    layers.as_ref().map_or(0, Vec::len),
                    has,
                    list,
                    index,
                )?)
            }
            "casework" if has.casework => casework_ = Some(casework(r)?),
            "homeView" => home_view = Some(bounds(r)?),
            "requests" if has.requests => requests_ = Some(requests::requests(r)?),
            "settings" => settings_ = Some(settings(r, has)?),
            "projectId" => project_id = Some(ProjectId(id16(r)?)),
            "activeLayer" => active_layer = Some(text(r)?),
            "constraints" if has.constraints => {
                constraints_ = Some(constraints(
                    r,
                    has.arch_bonds,
                    has.arc_edge_bonds,
                    has.boundary_bonds,
                    has.grid_bonds,
                    has.column_side_bonds,
                )?)
            }
            "dimensionSets" if has.dimension_sets => {
                dimension_sets_ = Some(dimension_sets(r, has)?)
            }
            "migratedFrom" => migrated_from = Some(source(r)?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let name = required(r, name, "name")?;
    let layers = required(r, layers, "layers")?;
    let origin = required(r, origin, "origin")?;
    let styles = required(r, styles, "styles")?;
    if schema < crate::SCHEMA_WITH_SHAPE_RESOURCES
        && styles
            .items
            .iter()
            .any(kentos_contracts::shape_resource::is_resource)
    {
        return Err(r.fail(
            Code::UnknownField,
            "SHX kaynakları belge şeması 164 gerektirir",
        ));
    }
    if let Err(error) = kentos_contracts::shape_resource::check_items(&styles.items) {
        return Err(r.fail(Code::BadValue, &error));
    }
    if schema < crate::SCHEMA_WITH_SHX_FONTS
        && styles
            .items
            .iter()
            .any(kentos_contracts::shape_resource::is_font_form)
    {
        return Err(r.fail(
            Code::BadValue,
            "SHX unifont ve Big Font kaynakları belge şeması 184 gerektirir",
        ));
    }
    let (entities, uids) = required(r, entities, "entities")?;
    let settings = required(r, settings_, "settings")?;
    let active_layer = required(r, active_layer, "activeLayer")?;
    service_links(r, &layers, &settings, &entities)?;
    scenario_tree(r, &layers)?;
    filter_tree(r, &layers)?;
    label_tree(r, &layers)?;
    info_tree(r, &layers)?;
    compose_tree(r, &layers)?;
    let blocks = blocks.map(|(list, _)| list).unwrap_or_default();
    let arrays = arrays_.unwrap_or_default();
    if !arrays.is_empty() {
        let ids: Vec<_> = blocks.iter().map(|b| b.id).collect();
        arrays::check(r, &arrays, &ids, &uids)?;
    }
    let constraints = match constraints_ {
        Some((at, set)) => {
            let known: std::collections::HashSet<kentos_contracts::EntityId> =
                uids.iter().copied().collect();
            if let Some((place, problem)) =
                kentos_contracts::constraints_problem(&set, Some(&known))
            {
                return Err(r.fail_at(Code::BadValue, at, &format!("{place}: {problem}")));
            }
            set
        }
        None => Default::default(),
    };
    let doc = DocumentSnapshotV2 {
        dimension_sets: dimension_sets_.unwrap_or_default(),
        casework: casework_.unwrap_or_default(),
        constraints,
        format: DOCUMENT_FORMAT.to_owned(),
        version: DOCUMENT_VERSION_2,
        name,
        settings,
        origin,
        home_view,
        layers,
        active_layer,
        entities,
        uids,
        styles,
        blocks,
        project_id,
        migrated_from,
        sheets: sheets_,
        requests: requests_.unwrap_or_default(),
        arrays,
    };
    // Architecture data 1 (docs/adr/8068) and 2 (docs/adr/8070 §5): a file that does not name them holds none of them.
    if arch < crate::ARCH_WITH_PERFORMANCE && crate::uses_performance(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "yangın dayanım sınıfı, acil çıkış, malzeme dayanımı ve binanın yangın koruma sınıfı mimari verisi sürüm 1'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_FOOTINGS && crate::uses_footings(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "temel (tekil ve sürekli) mimari veri sürümü 40 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_RAFTS && crate::uses_rafts(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "radye mimari veri sürümü 41 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_MASSES && crate::uses_masses(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "kütle mimari veri sürümü 45 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_COLOR_PLAN && crate::uses_color_plan(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "mahal renk planı mimari veri sürümü 44 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_GROUND && crate::uses_ground(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "vaziyetin tabii ve tesviye zemini mimari veri sürümü 43 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_PROFILES && crate::uses_profiles(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "duvar profili (silme, harpuşta) mimari veri sürümü 42 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_CASEWORK_PLACEMENT && crate::uses_casework_placement(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "mutfak dizisinin kat ve dolgu yerleşimi mimari veri sürümü 39 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_ELECTRIC_APPLIANCES && crate::uses_electric_appliances(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "elektrikli cihaz kartı mimari veri sürümü 38 gerektirir",
        ));
    }
    if arch < crate::ARCH_WITH_CEILING_RECIPE && crate::uses_ceiling_recipe(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "yansıtılmış tavan planı mimari veri sürümü 37'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_SLAB_EDGE_BINDINGS && crate::uses_slab_edge_bindings(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "tekil döşeme kenar bağları mimari veri sürümü 36'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_BUILDING_PLAN_NOTES && crate::uses_building_plan_notes(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "binanın kendi plan notları mimari verisi sürüm 35'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PLAN_MASS && crate::uses_plan_mass(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "planın çıkma ve bodrum notları mimari verisi sürüm 34'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PLAN_ROOF && crate::uses_plan_roof(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "planın çatı notları (mahya, eğim, saçak) mimari verisi sürüm 33'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PLAN_PLINTH && crate::uses_plan_plinth(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "planın subasman kotu notları mimari verisi sürüm 32'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_BUILDING_STRUCTURES && crate::uses_building_structures(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "binanın kendi taşıyıcı sistemi mimari verisi sürüm 31'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_BUILDING_ZONES && crate::uses_building_zones(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "binanın kendi bölgesi mimari verisi sürüm 30'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PARTY_EDGES && crate::uses_party_edges(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "vaziyet planının bitişik kenarı mimari verisi sürüm 29'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_LAYOUT && crate::uses_layout(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "binanın yapı nizamı mimari verisi sürüm 28'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ZONING_SOURCES && crate::uses_zoning_sources(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "imar durumunda emsalin ve TAKS'ın kaynağı mimari verisi sürüm 27'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_STYLE_BEARING && crate::uses_style_bearing(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "duvar stilinin taşıyıcılık beyanı mimari verisi sürüm 26'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_FIRE_STOPS && crate::uses_fire_stops(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "korunumlu şaft ve yangın kesici beyanı mimari verisi sürüm 25'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_SHAFT_VENTS && crate::uses_shaft_vents(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "asansör kuyusunun havalandırma beyanı mimari verisi sürüm 24'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ROOF_CLASSES && crate::uses_roof_classes(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "malzemenin dış yangın sınıfı (çatı kaplaması) mimari verisi sürüm 23'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_SLOPED_MEMBERS && crate::uses_sloped_members(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "eğimli eleman (kirişin yükselmesi) mimari verisi sürüm 22'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ROOM_EMSAL && crate::uses_room_emsal(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "mahalin kendi emsal durumu mimari verisi sürüm 21'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_DECLARED_READINGS && crate::uses_declared_readings(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "duvarın ve döşemenin dışarıda beyanı ile kolonun taşıyıcılık beyanı mimari verisi sürüm 20'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ELEMENT_TYPES && crate::uses_element_types(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "eleman tipleri mimari verisi sürüm 19'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_UNDERLAYS && crate::uses_underlays(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "altlık modeller mimari verisi sürüm 18'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_DELIVERIES && crate::uses_deliveries(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "teslim kaydı mimari verisi sürüm 17'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PLAN_LIMITS && crate::uses_plan_limits(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "planın bina yüksekliği ve kat adedi notları mimari verisi sürüm 16'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_STRUCTURE && crate::uses_structure(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "binanın taşıyıcı sistemi mimari verisi sürüm 15'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ZONE && crate::uses_zone(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "parselin bölgesi (planın kullanımı) mimari verisi sürüm 12'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_PLAN_NOTES && crate::uses_plan_notes(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "parselin plan notları mimari verisi sürüm 11'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_FORM_ANSWERS && crate::uses_form_answers(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "model kalite kontrol formunun müellif cevapları mimari verisi sürüm 10'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_BUILDING_PLACES && crate::uses_building_places(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "bina programındaki binanın kodu, kullanım türü ya da ±0.00'ı ve ortak katın sayıldığı bina mimari verisi sürüm 9'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ROOF_LAYERS && crate::uses_roof_layers(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "çatının katmanları (çatının layers alanı) mimari verisi sürüm 8'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_SLAB_SLOPES && crate::uses_slab_slopes(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "eğimli döşeme (döşemenin slope alanı) mimari verisi sürüm 7'den önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ELEMENT_SCHEDULES && crate::uses_element_schedules(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "kiriş ve kaplama çizelgesi mimari verisi sürüm 6'dan önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_COVERINGS && crate::uses_coverings(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "kaplama (döşemenin covering alanı) mimari verisi sürüm 5'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_MEMBERS && crate::uses_members(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "dikme, kayıt ve kolonun kendi yüksekliği mimari verisi sürüm 4'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_CURTAIN_WALLS && crate::uses_curtain_walls(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "giydirme cephenin ızgarası mimari verisi sürüm 3'ten önce yok",
        ));
    }
    if arch < crate::ARCH_WITH_ELEMENTS && crate::uses_elements(&doc) {
        return Err(r.fail_at(
            Code::UnknownField,
            body_at,
            "blok kartının yapı elemanı (sınıfı, tipi, gövdesi) mimari verisi sürüm 2'den önce yok",
        ));
    }
    Ok(doc)
}

/// The kitchen runs (schema 127, docs/adr/0727 §5): the contract's JSON in the writer's canonical form, held to its
/// rules.
fn casework(r: &mut Reader<'_>) -> Result<Vec<kentos_contracts::CaseworkRecord>, KcadError> {
    let at = r.position();
    let value = r.opaque()?;
    let runs: Vec<kentos_contracts::CaseworkRecord> = serde_json::from_value(value.clone())
        .map_err(|e| {
            r.fail_at(
                Code::BadValue,
                at,
                &format!("mutfak dizileri okunamadı: {e}"),
            )
        })?;
    if runs.is_empty() || serde_json::to_value(&runs).ok().as_ref() != Some(&value) {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "mutfak dizisi listesi boş ya da yazıcının kanonik biçiminde değil",
        ));
    }
    if let Some((index, why)) = kentos_contracts::casework_problem(&runs) {
        return Err(r.fail_at(Code::BadValue, at, &format!("casework[{index}]: {why}")));
    }
    Ok(runs)
}

fn dimension_sets(
    r: &mut Reader<'_>,
    has: Features,
) -> Result<Vec<kentos_contracts::DimensionSet>, KcadError> {
    let at = r.position();
    let value = r.opaque()?;
    let sets: Vec<kentos_contracts::DimensionSet> =
        serde_json::from_value(value.clone()).map_err(|e| {
            r.fail_at(
                Code::BadValue,
                at,
                &format!("mimari ölçü dizileri okunamadı: {e}"),
            )
        })?;
    if sets.is_empty() || serde_json::to_value(&sets).ok().as_ref() != Some(&value) {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "ölçü dizisi listesi boş veya yazıcının kanonik biçiminde değil",
        ));
    }
    if let Some((index, why)) = kentos_contracts::dimension_sets_problem(&sets) {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!("dimensionSets[{index}]: {why}"),
        ));
    }
    if !has.dimension_set_edges
        && let Some(index) = sets.iter().position(|s| s.edge.is_some())
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!("dimensionSets[{index}]: kenar (edge) şema 114 ister"),
        ));
    }
    if !has.dimension_set_spans
        && let Some(index) = sets.iter().position(|s| s.span.is_some())
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!("dimensionSets[{index}]: cephe ya da mahal ölçüsü (span) şema 128 ister"),
        ));
    }
    if !has.dimension_set_scales
        && let Some(index) = sets.iter().position(|s| {
            !s.scales.is_empty()
                || !s.tight.is_keep()
                || s.members.iter().any(|m| m.shift.is_some())
        })
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            &format!(
                "dimensionSets[{index}]: pafta ölçekleri, sığmayan yazının yeri ya da üyenin yazı yeri şema 129 ister"
            ),
        ));
    }
    Ok(sets)
}

/// Schema 73's constraints (docs/adr/0334): the contract value read whole, exactly as the writer writes it (no
/// field at its default, not empty), and its rules that need no objects; the objects' ids are checked once known.
fn constraints(
    r: &mut Reader<'_>,
    arch: bool,
    arcs: bool,
    boundaries: bool,
    grids: bool,
    column_sides: bool,
) -> Result<(usize, kentos_contracts::ConstraintSet), KcadError> {
    let at = r.position();
    let value = r.opaque()?;
    let set: kentos_contracts::ConstraintSet =
        serde_json::from_value(value.clone()).map_err(|e| {
            let words = e.to_string();
            let code = if words.contains("unknown field") || words.contains("unknown variant") {
                Code::UnknownField
            } else {
                Code::BadValue
            };
            r.fail_at(code, at, &format!("kısıtlar okunamadı: {words}"))
        })?;
    if serde_json::to_value(&set).ok().as_ref() != Some(&value) {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "kısıtlar yazıcının biçiminde değil (varsayılan değerinde bir alan yazılmış)",
        ));
    }
    if set.is_empty() {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "boş kısıt kümesi yazılmaz; kısıt yoksa alan hiç yazılmaz",
        ));
    }
    if !arcs
        && set.constraints.iter().any(|c| {
            c.rule
                .elements()
                .iter()
                .any(|r| matches!(r.element, kentos_contracts::CadElement::ArcEdge { .. }))
        })
    {
        return Err(r.fail_at(Code::BadValue, at, "yaylı kenar kısıtları şema 157 ister"));
    }
    // Schema 244 (docs/adr/8049 §3): a column's side only from it on.
    if !column_sides
        && set
            .constraints
            .iter()
            .any(|c| kentos_contracts::rule_names_column_side(&c.rule))
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "kolon yanı kısıtları şema 244'ten önce yazılmaz",
        ));
    }
    // Schema 243 (docs/adr/8049 §2): a grid's line only from it on.
    if !grids
        && set
            .constraints
            .iter()
            .any(|c| kentos_contracts::rule_names_grid(&c.rule))
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "aks kısıtları şema 243'ten önce yazılmaz",
        ));
    }
    // Schema 208 (docs/adr/2580): a boundary edge, a map bond's, only from it on.
    if !boundaries
        && set
            .constraints
            .iter()
            .any(|c| kentos_contracts::rule_is_map_bond(&c.rule))
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "sınır kenarı kısıtları (harita bağları) şema 208'den önce yazılmaz",
        ));
    }
    // Schema 137 (docs/adr/0770): a wall's line or an opening's jamb only from it on.
    if !arch
        && set
            .constraints
            .iter()
            .any(|c| kentos_contracts::rule_is_architectural(&c.rule))
    {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "duvar çizgisi ve pervaz kısıtları şema 137'den önce yazılmaz",
        ));
    }
    if let Some((place, problem)) = kentos_contracts::constraints_problem(&set, None) {
        return Err(r.fail_at(Code::BadValue, at, &format!("{place}: {problem}")));
    }
    Ok((at, set))
}

/// Schema 34's tree rules (docs/adr/0210 §2), as `scenarios_problem` says
/// them: a time on a layer that holds objects, scenarios not nested, a
/// scenario layer standing for one base layer.
fn scenario_tree(r: &mut Reader<'_>, layers: &[LayerNode]) -> Result<(), KcadError> {
    let Some(problem) = kentos_contracts::scenarios_problem(layers) else {
        return Ok(());
    };
    r.push(Seg::Name("layers"));
    let e = r.fail(Code::BadValue, &problem);
    r.pop();
    Err(e)
}

/// Schema 35's tree rule (docs/adr/0211 §2), as `filters_problem` says it:
/// a filter on a layer that holds objects.
fn filter_tree(r: &mut Reader<'_>, layers: &[LayerNode]) -> Result<(), KcadError> {
    let Some(problem) = kentos_contracts::filters_problem(layers) else {
        return Ok(());
    };
    r.push(Seg::Name("layers"));
    let e = r.fail(Code::BadValue, &problem);
    r.pop();
    Err(e)
}

/// Schema 40's tree rule (docs/adr/0225 §4, §5), as `infos_problem` says
/// it: actions and a card on a layer that holds objects.
fn info_tree(r: &mut Reader<'_>, layers: &[LayerNode]) -> Result<(), KcadError> {
    let Some(problem) = kentos_contracts::infos_problem(layers) else {
        return Ok(());
    };
    r.push(Seg::Name("layers"));
    let e = r.fail(Code::BadValue, &problem);
    r.pop();
    Err(e)
}

/// Schema 41's tree rule (docs/adr/0226 §3, §4), as `composes_problem` says
/// it: a composition on a layer, its mask cutting into other layers of the tree.
fn compose_tree(r: &mut Reader<'_>, layers: &[LayerNode]) -> Result<(), KcadError> {
    let Some(problem) = kentos_contracts::composes_problem(layers) else {
        return Ok(());
    };
    r.push(Seg::Name("layers"));
    let e = r.fail(Code::BadValue, &problem);
    r.pop();
    Err(e)
}

/// Schema 36's tree rule (docs/adr/0212 §2), as `labels_problem` says it:
/// no group labels.
fn label_tree(r: &mut Reader<'_>, layers: &[LayerNode]) -> Result<(), KcadError> {
    let Some(problem) = kentos_contracts::labels_problem(layers) else {
        return Ok(());
    };
    r.push(Seg::Name("layers"));
    let e = r.fail(Code::BadValue, &problem);
    r.pop();
    Err(e)
}

/// Schema 32's links (docs/adr/0208 §2), as `service_links` says them: a
/// service's and a feed's connection is one of the project's; a layer drawn
/// from a service holds no objects.
fn service_links(
    r: &mut Reader<'_>,
    layers: &[LayerNode],
    settings: &ProjectSettings,
    entities: &[kentos_contracts::Entity],
) -> Result<(), KcadError> {
    let Some(fault) = kentos_contracts::service_links(layers, &settings.connections, entities)
    else {
        return Ok(());
    };
    let segs = match fault {
        kentos_contracts::ServiceLinkFault::Object { index } => {
            vec![Seg::Name("entities"), Seg::Index(index)]
        }
        _ => vec![Seg::Name("layers")],
    };
    for s in &segs {
        r.push(*s);
    }
    let e = r.fail(Code::BadValue, &fault.words());
    for _ in &segs {
        r.pop();
    }
    Err(e)
}

/// Schema 30's annotation heights (docs/adr/0205 §1): each kind's paper
/// height, mm; a key the contract does not have is `unknown_field`, a height
/// that does not hold and an empty map (a writer leaves none out but the
/// field) are `bad_value`.
fn annotation_heights(r: &mut Reader<'_>) -> Result<AnnotationHeights, KcadError> {
    let at = r.position();
    let mut heights = AnnotationHeights::default();
    let mut any = false;
    map(r, |r, key| {
        let Some(kind) = AnnotationKind::from_key(key) else {
            return Err(unknown(r));
        };
        let at = r.position();
        let mm = r.float()?;
        if !annotation_mm_holds(mm) {
            return Err(r.fail_at(
                Code::BadValue,
                at,
                &format!(
                    "{} yüksekliği {mm} mm; sıfırdan büyük, en çok {MAX_ANNOTATION_MM} olmalı",
                    kind.label()
                ),
            ));
        }
        heights = std::mem::take(&mut heights).with(kind, Some(mm));
        any = true;
        Ok(())
    })?;
    if !any {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "yazı yükseklikleri boş; yüksekliği olmayan proje alanı yazmaz",
        ));
    }
    Ok(heights)
}

/// Schema 19's layer states (docs/adr/0177 §4): each its id, name and nodes,
/// a node its id, visibility and, when kept, its lock and a layer's style;
/// checked whole (`layer_states_problem`): no empty or repeated id or name,
/// no empty or repeated node in a state.
fn layer_states_list(
    r: &mut Reader<'_>,
    engine: bool,
    frozen: bool,
    patterns: bool,
) -> Result<Vec<LayerState>, KcadError> {
    let at = r.position();
    let all = list(r, |r, _| {
        let (mut id, mut name, mut nodes) = (None, None, None);
        map(r, |r, key| {
            match key {
                "id" => id = Some(text(r)?),
                "name" => name = Some(text(r)?),
                "nodes" => {
                    nodes = Some(list(r, |r, _| {
                        layer_state_node(r, engine, frozen, patterns)
                    })?)
                }
                _ => return Err(unknown(r)),
            }
            Ok(())
        })?;
        Ok(LayerState {
            id: required(r, id, "id")?,
            name: required(r, name, "name")?,
            nodes: required(r, nodes, "nodes")?,
        })
    })?;
    match layer_states_problem(&all) {
        Some(problem) => Err(r.fail_at(Code::BadValue, at, &problem)),
        None => Ok(all),
    }
}

/// A state's node; schema 55's `frozen` and `plot` (docs/adr/0311 §3).
fn layer_state_node(
    r: &mut Reader<'_>,
    engine: bool,
    frozen_too: bool,
    patterns: bool,
) -> Result<LayerStateNode, KcadError> {
    let (mut node, mut visible, mut locked, mut style) = (None, None, None, None);
    let (mut frozen, mut plot) = (None, None);
    map(r, |r, key| {
        match key {
            "node" => node = Some(text(r)?),
            "plot" if frozen_too => plot = Some(r.bool()?),
            "style" => style = Some(layer_style(r, engine, patterns)?),
            "frozen" if frozen_too => frozen = Some(r.bool()?),
            "locked" => locked = Some(r.bool()?),
            "visible" => visible = Some(r.bool()?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    Ok(LayerStateNode {
        node: required(r, node, "node")?,
        visible: required(r, visible, "visible")?,
        locked,
        style,
        frozen,
        plot,
        path: None,
    })
}

fn source(r: &mut Reader<'_>) -> Result<MigrationSource, KcadError> {
    let at = r.position();
    let (mut format, mut version, mut sha) = (None, None, None);
    map(r, |r, key| {
        match key {
            "format" => format = Some(text(r)?),
            "version" => version = Some(r.uint(u64::from(u32::MAX))?),
            "sourceSha256" => {
                let (raw, at) = r.bytes()?;
                if raw.len() != 32 {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        &format!("{} bayt; SHA-256 32 bayt olmalı", raw.len()),
                    ));
                }
                sha = Some(hex(raw));
            }
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let format = required(r, format, "format")?;
    let version = required(r, version, "version")?;
    let sha = required(r, sha, "sourceSha256")?;
    if format != DOCUMENT_FORMAT || version != u64::from(DOCUMENT_VERSION) {
        return Err(r.fail_at(
            Code::BadValue,
            at,
            "göç kaynağı yalnız kentos.document sürüm 1 olabilir",
        ));
    }
    Ok(MigrationSource::v1(sha))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 0x0f)]));
    }
    out
}

fn project_styles(r: &mut Reader<'_>) -> Result<ProjectStyles, KcadError> {
    let (mut items, mut categories) = (None, None);
    map(r, |r, key| {
        match key {
            "items" => items = Some(list(r, |r, _| r.opaque())?),
            "categories" => categories = Some(list(r, |r, _| r.opaque())?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    Ok(ProjectStyles {
        items: required(r, items, "items")?,
        categories: required(r, categories, "categories")?,
    })
}

mod layers;
pub(crate) use layers::*;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "decode/project_settings.rs"]
mod project_settings;
use project_settings::*;
