//! `cad.settings.set` v1 (docs/adr/0248 §5): a few of the project's own
//! settings changed by key, as Proje ayarları and the ribbon's Ölçek change
//! them: the drawing's name, type and CAD work (docs/adr/0801), its coordinate systems (assigned,
//! never a transformation of the coordinates, CLAUDE.md §5), a local
//! project's unit, the shown decimals and units, the plot scale (the
//! annotations at the old general height follow in one undo step,
//! docs/adr/0205 §3) and the drawing's typeface. The settings are an edit of
//! the project, no undo step (`Document::set_settings`, which keeps them as
//! a project may: `ProjectSettings::sanitized`), save the plot scale when
//! annotations follow it: then the scale and they are one step “Çizim
//! ölçeği”, so one undo gives both back. The shared cases are in
//! `fixtures/commands/v1/cad.settings.set.json`.

use std::sync::OnceLock;

use kentos_commands::{
    CommandResult, DrawingUnit, Entity, HeightKind, LengthStyle, LevelView, MAX_PLOT_SCALE,
    MAX_SHOWN_DECIMALS, ProjectSettings, ScaleChange, SettingsChanged, SettingsSet, Workspace,
};
use kentos_domain::Document;

use crate::ExecutionContext;
use crate::annotation_follow::follow_annotation_change;
use crate::checks::{self, Stop, error, fail};
use crate::codes;

/// What names a level by its own level, in the order a refusal says them (docs/adr/0720 §3).
const LEVELLED: [&str; 12] = [
    "duvar",
    "mahal",
    "mahal ayırıcı",
    "kolon",
    "aks",
    "merdiven",
    "rampa",
    "kot işareti",
    "döşeme",
    "kiriş",
    "çatı",
    "korkuluk",
];

/// The place of an object that names a level by its own (`Entity::own_level`) in [`LEVELLED`].
fn levelled_kind(e: &Entity) -> Option<usize> {
    match e {
        Entity::Wall(_) => Some(0),
        Entity::Space(_) => Some(1),
        Entity::Polyline(p) if p.space_separator.is_some() => Some(2),
        Entity::Column(_) => Some(3),
        Entity::Grid(_) => Some(4),
        Entity::Stair(_) => Some(5),
        Entity::Ramp(_) => Some(6),
        // A slab names its level as its own (docs/adr/0722 §1); said last so the older refusals read the same.
        Entity::Slab(_) => Some(8),
        // A beam likewise (docs/adr/8041 §1).
        Entity::Beam(_) => Some(9),
        // A roof likewise (docs/adr/8044 §1).
        Entity::Roof(_) => Some(10),
        // A railing likewise (docs/adr/8045 §3).
        Entity::Railing(_) => Some(11),
        _ => None,
    }
}

/// `a`, `a ve b`, `a, b ve c`.
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} ve {last}", rest.join(", ")),
    }
}

/// A level `arch` takes away that an object names by its own level or a sheet's map shows (docs/adr/0339 §3, 0720
/// §3): the refusal, said by the level's name with how many of each kind name it, their ids given. The first such
/// level of the project's order; a level the project lacked before is not looked at (Denetim says those). Proje
/// ayarları asks it before Kaydet.
pub fn levels_in_use(
    doc: &Document,
    arch: &kentos_commands::ArchSettings,
) -> Option<kentos_commands::CommandError> {
    let before = doc
        .settings()
        .arch
        .as_ref()
        .map_or(&[][..], |a| a.levels.as_slice());
    let mut removed = before
        .iter()
        .filter(|l| !arch.levels.iter().any(|k| k.id == l.id))
        .peekable();
    removed.peek()?;
    // The levels the sheets' maps show (docs/adr/0716), one per map; an unreadable book names none.
    let maps: Vec<String> = doc
        .sheets()
        .and_then(|s| kentos_sheet::project::read_project_sheets(s).ok())
        .map(|(book, _)| {
            let items = book
                .sheets
                .iter()
                .flat_map(|s| &s.items)
                .chain(book.masters.iter().flat_map(|m| &m.items));
            items
                .filter_map(|it| match &it.kind {
                    kentos_sheet::kinds::ItemKind::Map(m) => m.level.as_ref().map(|l| l.id.clone()),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    for level in removed {
        let mut counts = [0_usize; LEVELLED.len()];
        let mut uids = Vec::new();
        for e in doc.entities() {
            // A Kot names its level for its value (docs/adr/0721 §2), not as its own.
            let kind = match e {
                Entity::Dimension(d) => d
                    .level
                    .as_ref()
                    .is_some_and(|l| l.id == level.id)
                    .then_some(7),
                _ => levelled_kind(e).filter(|_| e.own_level() == Some(level.id.as_str())),
            };
            let Some(kind) = kind else {
                continue;
            };
            counts[kind] += 1;
            if let Some(uid) = doc.uid(kentos_domain::Slot(e.base().id)) {
                uids.push(uid.to_string());
            }
        }
        let shown = maps.iter().filter(|m| **m == level.id).count();
        let objects: Vec<String> = counts
            .iter()
            .zip(LEVELLED)
            .filter(|(n, _)| **n > 0)
            .map(|(n, kind)| format!("{n} {kind}"))
            .collect();
        let (what, fix) = match (objects.is_empty(), shown) {
            (true, 0) => continue,
            (false, 0) => (
                format!("{} anıyor", listed(&objects)),
                "Önce bu nesnelere başka kat verin (seçip Öznitelikler › Kat) ya da katı bırakın.",
            ),
            (true, n) => (
                format!("{n} pafta haritası gösteriyor"),
                "Önce haritanın katını değiştirin (paftada Harita › Kat) ya da katı bırakın.",
            ),
            (false, n) => (
                format!("{} anıyor, {n} pafta haritası gösteriyor", listed(&objects)),
                "Önce nesnelere ve haritalara başka kat verin ya da katı bırakın.",
            ),
        };
        let mut e = error(
            codes::LEVEL_IN_USE,
            format!("“{}” katını {what}; kaldırılmadı. {fix}", level.name),
            Some("arch.levels".into()),
        );
        e.uids = uids;
        return Some(e);
    }
    None
}

/// Whether the registry has the system (0: a local project, no system). The
/// registry is the one data file every reader takes it from
/// (`fixtures/crs/v1/registry.json`; the project model's `kentos_project::crs`
/// reads its systems from it too); here only its codes are read, so the
/// commands' crate stays clear of the project model (`scripts/arch/deps.mjs`).
fn registered(srid: u32) -> bool {
    static CODES: OnceLock<Vec<u32>> = OnceLock::new();
    let codes = CODES.get_or_init(|| {
        serde_json::from_str::<serde_json::Value>(include_str!(
            "../../../../../fixtures/crs/v1/registry.json"
        ))
        .ok()
        .and_then(|r| {
            r["systems"].as_array().map(|systems| {
                systems
                    .iter()
                    .filter_map(|s| s["srid"].as_u64())
                    .filter_map(|s| u32::try_from(s).ok())
                    .collect()
            })
        })
        .unwrap_or_default()
    });
    srid == 0 || codes.contains(&srid)
}

fn check_input(doc: &Document, input: &SettingsSet) -> Result<(), Stop> {
    let given = input.name.is_some()
        || input.project_type.is_some()
        || input.cad_work.is_some()
        || input.srid.is_some()
        || input.second_srid.is_some()
        || input.map_srid.is_some()
        || input.auto_select.is_some()
        || input.edit_grouping.is_some()
        || input.drawing_unit.is_some()
        || input.length_style.is_some()
        || input.length_decimals.is_some()
        || input.area_decimals.is_some()
        || input.area_unit.is_some()
        || input.angle_unit.is_some()
        || input.plot_scale.is_some()
        || input.drawing_font.is_some()
        || input.arch.is_some()
        || input.heights.is_some()
        || input.standard_docs.is_some()
        || input.coordinate_epoch.is_some()
        || input.refraction.is_some()
        || input.tool_layers.is_some()
        || input.pens.is_some()
        || input.working_elevation.is_some();
    if !given {
        return Err(Stop::failed(error(
            codes::NOTHING_TO_SET,
            "Değişecek bir ayar yok: en az bir anahtar verin.".into(),
            None,
        )));
    }
    if input.name.as_deref().is_some_and(checks::is_blank) {
        return Err(fail(
            codes::EMPTY_NAME,
            "Çizimin adı boş olamaz; bir ad yazın.".into(),
            "name",
        ));
    }
    if input
        .project_type
        .is_some_and(|t| !matches!(t, Workspace::Cad | Workspace::Gis))
    {
        return Err(fail(
            codes::INVALID_PROJECT_TYPE,
            "Proje türü cad ya da gis olabilir; öbürleri henüz seçilemez.".into(),
            "projectType",
        ));
    }
    for (value, path) in [
        (input.length_decimals, "lengthDecimals"),
        (input.area_decimals, "areaDecimals"),
    ] {
        if value.is_some_and(|d| d > MAX_SHOWN_DECIMALS) {
            return Err(fail(
                codes::INVALID_DECIMALS,
                format!(
                    "Gösterilen basamak 0 ile {MAX_SHOWN_DECIMALS} arasında bir tam sayı olmalı."
                ),
                path,
            ));
        }
    }
    if let Some(scale) = input.plot_scale
        && !(scale.is_finite() && scale.fract() == 0.0 && (1.0..=MAX_PLOT_SCALE).contains(&scale))
    {
        return Err(fail(
            codes::INVALID_SCALE,
            "Çizim ölçeği 1 ile 1 000 000 arasında bir tam sayı payda olmalı (1:1000 için 1000)."
                .into(),
            "plotScale",
        ));
    }
    for (value, path) in [
        (input.srid, "srid"),
        (input.second_srid, "secondSrid"),
        (input.map_srid, "mapSrid"),
    ] {
        if let Some(srid) = value.filter(|s| !registered(*s)) {
            return Err(fail(
                codes::UNKNOWN_SRID,
                format!(
                    "EPSG:{srid} koordinat sistemleri kaydında yok. Kayıttaki bir sistemin kodunu verin ya da Proje ayarları'nda sistemi tanımlayın."
                ),
                path,
            ));
        }
    }
    if let Some((path, why)) = input.arch.as_ref().and_then(|a| a.problem()) {
        return Err(fail(codes::INVALID_ARCH, why, &format!("arch.{path}")));
    }
    if let Some((path, why)) = input.heights.as_ref().and_then(|h| h.problem()) {
        return Err(fail(
            codes::INVALID_HEIGHTS,
            format!("Yükseklik tanımı: {why}."),
            &format!("heights.{path}"),
        ));
    }
    if let Some(documents) = &input.standard_docs {
        if let Some(why) = kentos_commands::project_standards_problem(documents) {
            return Err(fail(codes::INVALID_STANDARD, why, "standardDocs"));
        }
        // An ordered subset preserves existing bytes; it only removes documents.
        // This permits recovery from multiple unsupported packages without
        // accepting any new or modified rule.
        let existing = &doc.settings().standard_docs;
        let mut remaining = documents.iter();
        let mut next = remaining.next();
        for original in existing {
            if next.is_some_and(|document| document.text == original.text) {
                next = remaining.next();
            }
        }
        let removal_only = documents.len() < existing.len() && next.is_none();
        for (index, document) in documents.iter().enumerate() {
            if removal_only {
                continue;
            }
            match kentos_commands::parse_standard_document(document.text.as_bytes()) {
                Ok((_, Some(_))) => {}
                Ok((_, None)) => {
                    return Err(fail(
                        codes::INVALID_STANDARD,
                        "Projeye yalnız sürümlü standart belgesi bağlanabilir.".into(),
                        &format!("standardDocs[{index}]"),
                    ));
                }
                Err(why) => {
                    return Err(fail(
                        codes::INVALID_STANDARD,
                        why,
                        &format!("standardDocs[{index}]"),
                    ));
                }
            }
        }
    }
    if let Some(why) = input
        .coordinate_epoch
        .filter(|e| *e != 0.0)
        .and_then(kentos_commands::epoch_problem)
    {
        return Err(fail(
            codes::INVALID_EPOCH,
            format!("Epok: {why}; 0 epoku kaldırır."),
            "coordinateEpoch",
        ));
    }
    // docs/adr/4900: k within [−1, 1].
    if let Some(k) = input
        .refraction
        .filter(|k| !kentos_commands::SurveySettings::refraction_holds(*k))
    {
        return Err(fail(
            codes::INVALID_REFRACTION,
            format!("Kırılma katsayısı k −1 ile 1 arasında olmalı; {k} verildi."),
            "refraction",
        ));
    }
    // UR-003: each tool once, each layer one the drawing has.
    if let Some(list) = &input.tool_layers {
        if let Some(why) = kentos_commands::tool_layers_problem(list) {
            return Err(fail(
                codes::INVALID_TOOL_LAYERS,
                format!("Araç katmanları: {why}."),
                "toolLayers",
            ));
        }
        for (i, t) in list.iter().enumerate() {
            let is_layer = doc
                .layers()
                .get(&t.layer)
                .is_some_and(|n| n.kind == kentos_commands::LayerNodeType::Layer);
            if !is_layer {
                return Err(fail(
                    codes::INVALID_TOOL_LAYERS,
                    format!(
                        "{} için verilen “{}” çizimde bir katman değil; var olan bir katmanın kimliğini verin.",
                        t.tool.word(),
                        t.layer
                    ),
                    &format!("toolLayers[{i}].layer"),
                ));
            }
        }
    }
    // docs/adr/9369: each pen named once, its weight a weight and no other pen's.
    if let Some(why) = input
        .pens
        .as_deref()
        .and_then(kentos_commands::pens_problem)
    {
        return Err(fail(
            codes::INVALID_PENS,
            format!("Kalem kalınlıkları: {why}."),
            "pens",
        ));
    }
    // docs/adr/9407 §4: any finite number.
    if let Some(z) = input.working_elevation {
        checks::finite(
            z,
            "Çalışma kotu",
            "Sonlu bir kot verin; 0 ayarı kaldırır.",
            "workingElevation",
        )?;
    }
    Ok(())
}

/// The settings the input leaves, or why not; the drawing's name apart.
fn next_settings(doc: &Document, input: &SettingsSet) -> Result<ProjectSettings, Stop> {
    let mut s = doc.settings().clone();
    if let Some(documents) = &input.standard_docs {
        s.standard_docs = documents.clone();
    }
    if let Some(t) = input.project_type {
        if s.project_type().is_some_and(|kept| kept != t) {
            return Err(fail(
                codes::PROJECT_TYPE_LOCKED,
                "Proje türü projeyle başlar ve değişmez; CAD ile CBS arasında geçiş ileride projeyi dönüştürerek olacak.".into(),
                "projectType",
            ));
        }
        s.workspace = Some(t);
    }
    // What a CAD project is drawn for (docs/adr/0801): a CAD project's, chosen once.
    if let Some(w) = input.cad_work {
        if s.project_type() != Some(Workspace::Cad) {
            return Err(fail(
                codes::CAD_WORK_NEEDS_CAD,
                "İş (cadWork) yalnız CAD projesinin ayarıdır; bu proje CAD projesi değil. Türü seçilmemiş eski projede projectType: cad ile birlikte verin.".into(),
                "cadWork",
            ));
        }
        if s.cad_work().is_some_and(|kept| kept != w) {
            return Err(fail(
                codes::CAD_WORK_LOCKED,
                "Projenin işi projeyle başlar ve değişmez; Mimari ile Harita arasında geçiş ileride projeyi dönüştürerek olacak.".into(),
                "cadWork",
            ));
        }
        s.cad_work = Some(w);
    }
    if let Some(srid) = input.srid {
        // An assignment takes the place of a defined system (docs/adr/0168 §1).
        s.srid = srid;
        s.custom_crs = None;
        // The map's system is never the project's own nor a local project's (docs/adr/0583 §3).
        if s.map_srid == Some(srid) || srid == 0 {
            s.map_srid = None;
        }
    }
    // Otomatik seçim (docs/adr/0622 §5): the project's choice, written even when it is the type's own.
    if let Some(on) = input.auto_select {
        s.auto_select = Some(on);
    }
    // The data layers' edit grouping (docs/adr/9104 §2): the project's choice, written even when it is the default.
    if let Some(g) = input.edit_grouping {
        s.edit_grouping = Some(g);
    }
    if let Some(map) = input.map_srid {
        // The map's system is a view of the project's (docs/adr/0583 §3): none of the project's own, none for a
        // project without a registry system.
        s.map_srid = (map != 0 && map != s.srid).then_some(map);
        if s.map_srid.is_some() && (s.srid == 0 || !s.has_system()) {
            return Err(fail(
                codes::SECOND_NEEDS_SYSTEM,
                "Koordinat sistemi kayıttan olmayan projenin harita sistemi olmaz; önce projeye kayıttaki bir sistemi atayın."
                    .into(),
                "mapSrid",
            ));
        }
    }
    if let Some(second) = input.second_srid {
        s.second_srid = (second != 0).then_some(second);
        s.second_custom_crs = None;
        if second != 0 && !s.has_system() {
            return Err(fail(
                codes::SECOND_NEEDS_SYSTEM,
                "Koordinat sistemi olmayan yerel projenin ikinci sistemi olmaz; önce projeye bir sistem atayın."
                    .into(),
                "secondSrid",
            ));
        }
        if second != 0 && second == s.srid {
            return Err(fail(
                codes::SECOND_IS_OWN,
                format!(
                    "EPSG:{second} projenin kendi sistemi; ikinci sistem başka bir sistem olmalı."
                ),
                "secondSrid",
            ));
        }
    }
    if let Some(unit) = input.drawing_unit {
        if unit != DrawingUnit::M && s.has_system() {
            return Err(fail(
                codes::UNIT_NEEDS_LOCAL,
                "Koordinat sistemi olan projenin birimi metredir; mm, cm, inç ya da ayak yalnız sistemsiz yerel projede seçilir."
                    .into(),
                "drawingUnit",
            ));
        }
        s.drawing_unit = (unit != DrawingUnit::M).then_some(unit);
    }
    // A drawing unit is a local project's (docs/adr/0165 §2): one given a system is in metres.
    if s.has_system() {
        s.drawing_unit = None;
    }
    // A feet-and-inches style is an inch or foot drawing's (docs/adr/0262 §2): one given
    // for a metric unit is refused, one the unit leaves goes back to decimal.
    if let Some(style) = input.length_style {
        if style != LengthStyle::Decimal && !s.unit().imperial() {
            return Err(fail(
                codes::STYLE_NEEDS_IMPERIAL,
                "Ayak ve inç biçimleri (mimari, mühendislik, kesirli) yalnız inç ya da ayak biriminde seçilir; önce birimi inç ya da ayak yapın."
                    .into(),
                "lengthStyle",
            ));
        }
        s.length_style = (style != LengthStyle::Decimal).then_some(style);
    }
    if !s.unit().imperial() {
        s.length_style = None;
    }
    if let Some(d) = input.length_decimals {
        s.length_decimals = d;
    }
    if let Some(d) = input.area_decimals {
        s.area_decimals = d;
    }
    if let Some(u) = input.area_unit {
        s.area_unit = u;
    }
    if let Some(u) = input.angle_unit {
        s.angle_unit = u;
    }
    if let Some(p) = input.plot_scale {
        s.plot_scale = p;
    }
    if let Some(f) = input.drawing_font {
        s.drawing_font = Some(f);
    }
    if let Some(arch) = &input.arch {
        // A level an object or a sheet's map names stays (docs/adr/0339 §3, 0720 §3).
        if let Some(e) = levels_in_use(doc, arch) {
            return Err(Stop::failed(e));
        }
        let mut arch = arch.clone();
        // Bütün katlar is no setting: a drawing without it opens with all levels (docs/adr/0720 §1).
        arch.level_view = arch.level_view.filter(|v| *v != LevelView::All);
        s.arch = (!arch.is_empty()).then_some(arch);
    }
    // What the elevations are and the epoch (docs/adr/0519 §1): assigned, no coordinate moves.
    if let Some(h) = &input.heights {
        s.heights = (h.kind != HeightKind::Unknown).then(|| h.clone());
    }
    if let Some(e) = input.coordinate_epoch {
        s.coordinate_epoch = (e != 0.0).then_some(e);
    }
    // docs/adr/4900: the project's k (the default 0.13 is not written: the settings' own rule).
    if let Some(k) = input.refraction {
        let mut survey = s.survey.clone().unwrap_or_default();
        survey.refraction = Some(k);
        s.survey = Some(survey);
    }
    // UR-003: the tools' layers, whole.
    if let Some(list) = &input.tool_layers {
        s.tool_layers = list.clone();
    }
    // docs/adr/9369: the pens, whole; the drawing follows them in `write`.
    if let Some(list) = &input.pens {
        s.pens = list.clone();
    }
    // docs/adr/9407 §4: the working elevation; 0 is the default and is not written.
    if let Some(z) = input.working_elevation {
        s.working_elevation = (z != 0.0).then_some(z);
    }
    if !s.has_system() {
        let ellipsoidal = s
            .heights
            .as_ref()
            .is_some_and(|h| h.kind == HeightKind::Ellipsoidal);
        let (given, path) = if input.coordinate_epoch.is_some_and(|e| e != 0.0) {
            (true, "coordinateEpoch")
        } else {
            (ellipsoidal && input.heights.is_some(), "heights.kind")
        };
        if given {
            return Err(fail(
                codes::HEIGHTS_NEED_SYSTEM,
                "Koordinat sistemi olmayan yerel projede elipsoit yüksekliği ve koordinat epoku olmaz: ikisi de bir datumun elipsoidine ve zamanına bağlıdır. Önce projeye bir sistem atayın ya da ortometrik yüksekliği seçin."
                    .into(),
                path,
            ));
        }
        // A system taken away takes what rests on it.
        if ellipsoidal {
            s.heights = None;
        }
        s.coordinate_epoch = None;
    }
    Ok(s)
}

fn check(doc: &Document, input: &SettingsSet) -> Result<ProjectSettings, Stop> {
    check_input(doc, input)?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    next_settings(doc, input)
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &SettingsSet) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would do, on a reading copy; the drawing is left as it is.
pub fn plan(cx: &ExecutionContext<'_>, input: &SettingsSet) -> CommandResult<SettingsChanged> {
    let next = match check(cx.doc, input) {
        Ok(next) => next,
        Err(stop) => return stop.into(),
    };
    let mut copy = cx.doc.reading_copy();
    let mut output = write(&mut copy, input, next);
    output.revision = cx.doc.revision().to_string();
    CommandResult::Completed {
        output,
        warnings: Vec::new(),
    }
}

/// Writes the settings, then the annotations that follow the plot scale.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: SettingsSet,
) -> CommandResult<SettingsChanged> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SETTINGS_SET,
        kentos_commands::CAD_SETTINGS_SET_VERSION,
        input,
        write_execute,
    )
}

/// [`execute`]'s write; `call::recorded` runs it as one step of the
/// document, all or nothing, and journals it (docs/adr/0253 §1, §3).
fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: SettingsSet,
) -> CommandResult<SettingsChanged> {
    let next = match check(cx.doc, &input) {
        Ok(next) => next,
        Err(stop) => return stop.into(),
    };
    CommandResult::Completed {
        output: write(cx.doc, &input, next),
        warnings: Vec::new(),
    }
}

/// The step a plot scale and the annotations that follow it make together: one undo gives both back.
pub const PLOT_SCALE_STEP: &str = "Çizim ölçeği";

/// The step the objects and layers taking their pens' new weights make (docs/adr/9369).
pub const PENS_STEP: &str = "Kalem kalınlıkları";

/// What the pens' new weights gave the drawing.
#[derive(Default)]
struct PensFollowed {
    objects: usize,
    layers: usize,
    locked: usize,
}

/// Writes the pens `after`. The objects holding a pen's old weight as their own and the layers drawn at it take its new
/// one (docs/adr/9369), with the pens in one step “Kalem kalınlıkları”, so one undo gives all back; a pen is matched by
/// its name whatever the case. The weights before the change decide, so two pens may swap. An object on a locked layer
/// keeps its weight and is counted. Nothing following, the pens alone are a project setting, outside the undo history.
fn follow_pens(
    doc: &mut Document,
    before: &[kentos_commands::Pen],
    after: Vec<kentos_commands::Pen>,
) -> PensFollowed {
    let moves: Vec<(f64, f64)> = before
        .iter()
        .filter_map(|b| {
            let a = after
                .iter()
                .find(|a| kentos_commands::line_weights::same_pen_name(&a.name, &b.name))?;
            (a.weight != b.weight).then_some((b.weight, a.weight))
        })
        .collect();
    let to = |w: f64| moves.iter().find(|(from, _)| *from == w).map(|(_, to)| *to);
    let mut out = PensFollowed::default();
    let plain = |doc: &mut Document, pens: Vec<kentos_commands::Pen>| {
        if doc.settings().pens != pens {
            let mut s = doc.settings().clone();
            s.pens = pens;
            doc.set_settings(s);
        }
    };
    if moves.is_empty() {
        plain(doc, after);
        return out;
    }
    // The objects by their new weight, read before anything is written.
    let mut objects: Vec<(f64, Vec<String>)> = Vec::new();
    for e in doc.entities() {
        let Some(new) = e.base().line_weight.and_then(to) else {
            continue;
        };
        if doc.layers().is_locked(&e.base().layer_id) {
            out.locked += 1;
            continue;
        }
        let Some(uid) = doc.uid(kentos_domain::Slot(e.base().id)) else {
            continue;
        };
        match objects.iter_mut().find(|(w, _)| *w == new) {
            Some((_, uids)) => uids.push(uid.to_string()),
            None => objects.push((new, vec![uid.to_string()])),
        }
    }
    let layers: Vec<(String, kentos_commands::LayerStyle)> = doc
        .layers()
        .nodes()
        .iter()
        .filter_map(|n| {
            let new = to(n.style.line_weight)?;
            let mut style = n.style.clone();
            style.line_weight = new;
            Some((n.id.clone(), style))
        })
        .collect();
    if objects.is_empty() && layers.is_empty() {
        plain(doc, after);
        return out;
    }
    let group = doc.begin_group(PENS_STEP);
    for (weight, uids) in objects {
        let n = uids.len();
        let mut input = kentos_commands::EntitiesSetProperties::new(
            uids,
            kentos_commands::PropertiesOperation::LineWeight,
        );
        input.line_weight = Some(Some(weight));
        if let CommandResult::Completed { .. } =
            crate::set::execute(&mut crate::ExecutionContext::new(doc), input)
        {
            out.objects += n;
        }
    }
    for (id, style) in layers {
        if doc.set_layer_style(&id, style, PENS_STEP) {
            out.layers += 1;
        }
    }
    doc.set_pens_in_step(after, PENS_STEP);
    doc.end_group(group);
    out
}

fn write(doc: &mut Document, input: &SettingsSet, next: ProjectSettings) -> SettingsChanged {
    let before = doc.settings().clone();
    let name_before = doc.name().to_owned();
    if let Some(name) = input.name.as_deref() {
        doc.set_name(name.trim());
    }
    // The other settings first; the scale with the annotations that follow it (below).
    let to_scale = next.plot_scale;
    // The pens with the objects and layers that follow them (below).
    let to_pens = next.pens.clone();
    doc.set_settings(ProjectSettings {
        plot_scale: before.plot_scale,
        pens: before.pens.clone(),
        ..next
    });
    let heights = doc.settings().annotation.clone().unwrap_or_default();
    let followed = if to_scale == before.plot_scale {
        Default::default()
    } else {
        let group = doc.begin_group(PLOT_SCALE_STEP);
        let followed = follow_annotation_change(
            doc,
            &ScaleChange {
                from_scale: before.plot_scale,
                to_scale,
                from: heights.clone(),
                to: heights,
            },
        );
        if followed.written > 0 {
            // In the step with them (or the open one around it): one undo gives the scale and they back.
            doc.set_plot_scale_in_step(to_scale, PLOT_SCALE_STEP);
        } else {
            // Nothing followed: the scale alone is a project setting, outside the undo history, as before.
            let mut s = doc.settings().clone();
            s.plot_scale = to_scale;
            doc.set_settings(s);
        }
        doc.end_group(group);
        followed
    };
    let pens = follow_pens(doc, &before.pens, to_pens);
    let after = doc.settings().clone();
    let mut changed = Vec::new();
    let mut key = |differs: bool, name: &str| {
        if differs {
            changed.push(name.to_owned());
        }
    };
    key(doc.name() != name_before, "name");
    key(before.workspace != after.workspace, "projectType");
    key(before.cad_work != after.cad_work, "cadWork");
    key(
        (before.srid, &before.custom_crs) != (after.srid, &after.custom_crs),
        "srid",
    );
    key(
        (before.second_srid, &before.second_custom_crs)
            != (after.second_srid, &after.second_custom_crs),
        "secondSrid",
    );
    key(before.map_srid != after.map_srid, "mapSrid");
    key(before.auto_select != after.auto_select, "autoSelect");
    key(before.edit_grouping != after.edit_grouping, "editGrouping");
    key(before.drawing_unit != after.drawing_unit, "drawingUnit");
    key(before.length_style != after.length_style, "lengthStyle");
    key(
        before.length_decimals != after.length_decimals,
        "lengthDecimals",
    );
    key(before.area_decimals != after.area_decimals, "areaDecimals");
    key(before.area_unit != after.area_unit, "areaUnit");
    key(before.angle_unit != after.angle_unit, "angleUnit");
    key(before.plot_scale != after.plot_scale, "plotScale");
    key(before.drawing_font != after.drawing_font, "drawingFont");
    key(before.arch != after.arch, "arch");
    key(before.heights != after.heights, "heights");
    key(
        before.coordinate_epoch != after.coordinate_epoch,
        "coordinateEpoch",
    );
    key(before.standard_docs != after.standard_docs, "standardDocs");
    key(
        before.survey.clone().unwrap_or_default().refraction()
            != after.survey.clone().unwrap_or_default().refraction(),
        "refraction",
    );
    key(before.tool_layers != after.tool_layers, "toolLayers");
    key(before.pens != after.pens, "pens");
    key(
        before.working_elevation != after.working_elevation,
        "workingElevation",
    );
    SettingsChanged {
        changed,
        followed: count(followed.written),
        locked: count(followed.locked),
        pen_objects: count(pens.objects),
        pen_layers: count(pens.layers),
        pen_locked: count(pens.locked),
        revision: doc.revision().to_string(),
    }
}

fn count(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}
