//! The drawing a new project starts as: an architectural drawing (docs/adr/9500) with the technical drawing layers, the
//! chosen coordinate system, plot scale, unit and typeface, and the default units. Its anchor is the zone's work-area
//! centre, since no object exists yet to anchor it. It opens on its start view, which stays its home view
//! ([`start_view`], docs/adr/0165 §3).
//!
//! fixtures/project/v1/new-project.json records the drawings built for a few choices by an earlier, separate
//! implementation; the test below builds the same drawings here and compares them field by field, with the later
//! decisions written down where they differ.

use std::f64::consts::PI;

use kentos_contracts::{
    AngleUnit, ArchSettings, AreaUnit, Bounds, CadWork, DOCUMENT_FORMAT, DOCUMENT_VERSION,
    DocumentSnapshotV1, DrawingFont, DrawingUnit, LabelPlacement, LabelStyle, LayerNode,
    LayerNodeType, LayerStyle, LineType, PointStyle, PointSymbol, ProjectSettings, ProjectStyles,
    Vec2, Workspace, ground_floor,
};
use kentos_domain::default_style;

use crate::crs::{System, system};

/// The name a new project is offered with.
pub const NEW_PROJECT_NAME: &str = "Yeni proje";
/// The layer a new project's objects go to at first.
pub const CAD_ACTIVE_LAYER: &str = "cizim";
/// Where the work area of a zone lies: the middle of
/// Türkiye's longitudes and latitudes, a northing near its centre.
const WORK_LON: f64 = 35.0;
const WORK_LAT: f64 = 39.0;
const WORK_NORTHING: f64 = 4_320_000.0;

/// What a new project is made with.
#[derive(Debug, Clone, PartialEq)]
pub struct NewProject {
    pub name: String,
    pub srid: u32,
    pub plot_scale: f64,
    pub drawing_font: DrawingFont,
    /// A local project's drawing unit (docs/adr/0165 §2); none: metres.
    pub drawing_unit: Option<DrawingUnit>,
    /// Whether it starts as a building's: its ground floor, plan cut, line groups and room names. An opened drawing
    /// does not: what it holds is the file's.
    pub building: bool,
}

/// The default units of a project.
pub fn default_settings(srid: u32) -> ProjectSettings {
    ProjectSettings {
        map_srid: None,
        auto_select: None,
        edit_grouping: None,
        leader_styles: Vec::new(),
        wall_styles: Vec::new(),
        arch: None,
        line_type_scale: None,
        line_types: Vec::new(),
        length_style: None,
        xref_paths: Vec::new(),
        profile_files: Vec::new(),
        standard_docs: Vec::new(),
        approved_sheet_templates: Vec::new(),
        table_styles: Vec::new(),
        standard_exceptions: Vec::new(),
        review_notes: Vec::new(),
        heights: None,
        coordinate_epoch: None,
        working_elevation: None,
        road: None,
        map_work: None,
        map_survey: None,
        parcel_register: None,
        zoning_plan: None,
        survey_adjustments: Vec::new(),
        monitoring_reviews: Vec::new(),
        tool_layers: Vec::new(),
        pens: Vec::new(),
        named_ucs: Vec::new(),
        named_views: Vec::new(),
        forms: Vec::new(),
        relations: Vec::new(),
        join_views: Vec::new(),
        linear_events: Vec::new(),
        lineage: Vec::new(),
        source_bases: Vec::new(),
        ucs: None,
        srid,
        length_decimals: 3,
        area_decimals: 2,
        area_unit: AreaUnit::M2,
        angle_unit: AngleUnit::Deg,
        plot_scale: 1000.0,
        workspace: Some(Workspace::Cad),
        cad_work: Some(CadWork::Architecture),
        drawing_font: Some(DrawingFont::Barlow),
        drawing_unit: None,
        second_srid: None,
        custom_crs: None,
        second_custom_crs: None,
        datum_transforms: Vec::new(),
        layer_states: Vec::new(),
        view_templates: Vec::new(),
        survey: None,
        dimension_styles: Vec::new(),
        topology: None,
        annotation: None,
        text_styles: Vec::new(),
        connections: Vec::new(),
        networks: Vec::new(),
        variables: Vec::new(),
        address_locators: Vec::new(),
        domains: Vec::new(),
        hatch_patterns: Vec::new(),
        sources: Vec::new(),
    }
}

/// The drawing a new project starts as.
pub fn new_project(o: &NewProject) -> Result<DocumentSnapshotV1, String> {
    let crs = system(o.srid).ok_or_else(|| {
        format!(
            "EPSG:{} bu sürümde tanımlı değil. Listedeki sistemlerden birini seçin.",
            o.srid
        )
    })?;
    let name = o.name.trim();
    Ok(DocumentSnapshotV1 {
        format: DOCUMENT_FORMAT.to_owned(),
        version: DOCUMENT_VERSION,
        name: if name.is_empty() {
            NEW_PROJECT_NAME
        } else {
            name
        }
        .to_owned(),
        settings: ProjectSettings {
            plot_scale: o.plot_scale,
            drawing_font: Some(o.drawing_font),
            // Only a local project has a unit of its own; metres are not written.
            drawing_unit: o
                .drawing_unit
                .filter(|u| crs.is_local() && *u != DrawingUnit::M),
            // UR-003: the project's dimensions, texts and hatches go to their own layers (Ölçü, Yazı, Tarama).
            tool_layers: cad_tool_layers(),
            // A building's project starts on its ground floor (docs/adr/8007): the first wall has a level.
            arch: o.building.then(|| ArchSettings {
                levels: vec![ground_floor()],
                // Plan cut 1.20 m over the floor (docs/adr/8012; İTÜ, Teknik Çizim İlkeleri: 1.20–1.50).
                cut_height: Some(kentos_contracts::NEW_PROJECT_CUT_HEIGHT),
                // Its lines by the scale's line group (docs/adr/8013; TS 88-23 / ISO 128-23 Tablo 2).
                line_groups: Some(kentos_contracts::LineGroups::ByScale),
                // The room names Oda and Mahal offer (docs/adr/8052 §2).
                space_names: kentos_contracts::NEW_PROJECT_SPACE_NAMES
                    .map(str::to_owned)
                    .to_vec(),
                ..ArchSettings::default()
            }),
            ..default_settings(crs.srid)
        },
        origin: work_area_centre(crs),
        home_view: Some(start_view(crs, o.plot_scale)),
        layers: cad_layers(),
        active_layer: CAD_ACTIVE_LAYER.to_owned(),
        entities: Vec::new(),
        styles: ProjectStyles::default(),
        blocks: Vec::new(),
    })
}

/// A standard layer by its id, for a drawing that lacks it: a tool or a command that writes to one opens it as a new
/// project has it (`yazi`, docs/adr/0175 §3), and Kot noktası its own `kot`. None for any other id.
pub fn standard_layer(id: &str) -> Option<LayerNode> {
    cad_layers()
        .into_iter()
        .chain([elevation_layer()])
        .find(|n| n.id == id)
}

/// The middle of the zone at Türkiye's centre latitude.
pub fn work_area_centre(crs: &System) -> Vec2 {
    // A drawing in no coordinate system starts at 0,0, as a new drawing usually does.
    if crs.is_local() {
        return Vec2 { x: 0.0, y: 0.0 };
    }
    if crs.kind == "geographic" {
        return Vec2 {
            x: WORK_LON,
            y: WORK_LAT,
        };
    }
    if crs.projection.as_deref() == Some("Pseudo-Mercator") {
        let r = 6_378_137.0;
        let x = r * (WORK_LON * PI / 180.0);
        let y = r * kentos_num::ln(kentos_num::tan(PI / 4.0 + WORK_LAT * PI / 360.0));
        return Vec2 {
            x: (x / 1000.0).round() * 1000.0,
            y: (y / 1000.0).round() * 1000.0,
        };
    }
    Vec2 {
        x: crs.false_easting.unwrap_or(500_000.0),
        y: crs.false_northing.unwrap_or(0.0) + WORK_NORTHING,
    }
}

/// An A3 sheet across (landscape), metres on paper.
const A3: (f64, f64) = (0.42, 0.297);

/// Where a new project opens and comes back to, its home view (docs/adr/0165 §3): a local project on an A3 landscape
/// sheet at its scale with 0,0 at the bottom left, as a new drawing usually is; any other on one sheet at its scale
/// around its zone's work area.
pub fn start_view(crs: &System, plot_scale: f64) -> Bounds {
    if crs.is_local() {
        return Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: A3.0 * plot_scale,
            max_y: A3.1 * plot_scale,
        };
    }
    sheet_around(work_area_centre(crs), plot_scale, crs.unit == "degree")
}

/// One paper sheet (50 × 37.5 cm) at the plot scale around `p`: what a new,
/// empty project shows first. In a geographic system the sheet's metres are
/// turned into degrees roughly; a start view needs no precision.
pub fn sheet_around(p: Vec2, plot_scale: f64, degrees: bool) -> Bounds {
    let k = if degrees { 1.0 / 111_320.0 } else { 1.0 };
    let w = 0.25 * plot_scale * k;
    let h = 0.1875 * plot_scale * k;
    Bounds {
        min_x: p.x - w,
        min_y: p.y - h,
        max_x: p.x + w,
        max_y: p.y + h,
    }
}

/// A style over the default one.
fn style(color: &str, line_weight: Option<f64>) -> LayerStyle {
    LayerStyle {
        color: color.to_owned(),
        line_weight: line_weight.unwrap_or(default_style().line_weight),
        ..default_style()
    }
}

fn node(id: &str, name: &str, style: LayerStyle) -> LayerNode {
    LayerNode {
        mobile: None,
        source_crs: None,
        geometry: None,
        table_styles: Vec::new(),
        subtypes: None,
        contingents: Vec::new(),
        frozen: None,
        plot: None,
        id: id.to_owned(),
        name: name.to_owned(),
        kind: LayerNodeType::Layer,
        visible: true,
        locked: false,
        expanded: true,
        style,
        children: Vec::new(),
        snap: None,
        fields: Vec::new(),
        service: None,
        data: None,
        feed: None,
        time: None,
        scenario: None,
        replaces: None,
        actions: Vec::new(),
        card: None,
        compose: None,
        filter: None,
        rules: Vec::new(),
        indexes: Vec::new(),
        dataset: None,
        derivation: None,
        class_counts: None,
        origin: None,
    }
}

/// The layers a new project's annotation tools draw on (usage review UR-003): its Ölçü, Yazı and Tarama layers.
pub fn cad_tool_layers() -> Vec<kentos_contracts::ToolLayer> {
    use kentos_contracts::{AnnotationTool as T, ToolLayer};
    [
        (T::Dimension, "olcu"),
        (T::Text, "yazi"),
        (T::Hatch, "tarama"),
    ]
    .into_iter()
    .map(|(tool, layer)| ToolLayer {
        tool,
        layer: layer.to_owned(),
    })
    .collect()
}

/// The technical drawing layers a new project starts with (docs/adr/0165
/// §3): drawn edges in the drawing's ink, then dimensions, texts, hatches,
/// construction and centre lines, the usual drafting set.
pub fn cad_layers() -> Vec<LayerNode> {
    let lined = |line_type, color: &str, weight| LayerStyle {
        line_type,
        ..style(color, Some(weight))
    };
    vec![
        node("cizim", "Çizim", style("ink", Some(0.35))),
        node("olcu", "Ölçü", style("#56B6C2", Some(0.18))),
        node("yazi", "Yazı", style("fg", None)),
        node("tarama", "Tarama", style("#8C9AAA", Some(0.13))),
        node(
            "yardimci",
            "Yardımcı",
            lined(LineType::Dashed, "fg-dim", 0.13),
        ),
        node("eksen", "Eksen", lined(LineType::Dashdot, "#E06C75", 0.18)),
    ]
}

/// Kot noktası's layer: its points drawn as crosses, its labels off (docs/adr/9311), their style kept for the day the
/// layer turns them on.
fn elevation_layer() -> LayerNode {
    node(
        "kot",
        "Kot noktaları",
        LayerStyle {
            point: Some(PointStyle {
                symbol: PointSymbol::Cross,
                size: 7.0,
            }),
            label: Some(LabelStyle {
                placement: LabelPlacement::Beside,
                size: 10.5,
                min_scale: Some(2.2),
                ..LabelStyle::default()
            }),
            ..style("#9CCB7E", None)
        }
        .labels_off(),
    )
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    const FIXTURE: &str = include_str!("../../../../fixtures/project/v1/new-project.json");

    fn choices(srid: u32, building: bool) -> NewProject {
        NewProject {
            name: "Konut".into(),
            srid,
            plot_scale: 100.0,
            drawing_font: DrawingFont::Barlow,
            drawing_unit: None,
            building,
        }
    }

    #[test]
    fn the_drawing_is_the_recorded_one() {
        let file: Value = serde_json::from_str(FIXTURE).expect("the fixture parses");
        let cases = file["cases"].as_array().expect("cases");
        assert!(!cases.is_empty());
        for case in cases {
            let o = &case["options"];
            let options = NewProject {
                name: o["name"].as_str().expect("a name").to_owned(),
                srid: o["srid"].as_u64().expect("an srid") as u32,
                plot_scale: o["plotScale"].as_f64().expect("a scale"),
                drawing_font: o.get("drawingFont").map_or(DrawingFont::Barlow, |f| {
                    serde_json::from_value(f.clone()).expect("a typeface")
                }),
                drawing_unit: o
                    .get("drawingUnit")
                    .map(|u| serde_json::from_value(u.clone()).expect("a unit")),
                building: false,
            };
            let mut want: DocumentSnapshotV1 = serde_json::from_value(case["snapshot"].clone())
                .expect("the recorded drawing reads");
            // Later than the record: dimensions, texts and hatches go to their named layers (usage review UR-003), and
            // every project is an architectural one (docs/adr/9500).
            want.settings.tool_layers = cad_tool_layers();
            want.settings.cad_work = Some(CadWork::Architecture);
            let got = new_project(&options).expect("builds");
            assert_eq!(got, want, "{options:?}");
        }
    }

    #[test]
    fn an_unknown_system_is_refused_and_a_sheet_is_half_a_metre_wide_on_paper() {
        let refused = new_project(&choices(1234, false));
        assert!(refused.expect_err("unknown").contains("EPSG:1234"));
        let b = sheet_around(Vec2 { x: 0.0, y: 0.0 }, 1000.0, false);
        assert_eq!((b.max_x - b.min_x, b.max_y - b.min_y), (500.0, 375.0));
    }

    /// Angles are read in degrees (docs/adr/0165 §4, 9397), on a coordinate system too.
    #[test]
    fn a_new_project_reads_its_angles_in_degrees() {
        for srid in [0, 5256] {
            let settings = new_project(&choices(srid, true))
                .expect("a project")
                .settings;
            assert_eq!(settings.angle_unit, AngleUnit::Deg, "{srid}");
        }
    }

    #[test]
    fn a_standard_layer_is_one_of_the_drawing_s_or_kot() {
        for id in [
            "cizim", "olcu", "yazi", "tarama", "yardimci", "eksen", "kot",
        ] {
            assert_eq!(standard_layer(id).expect(id).id, id);
        }
        assert_eq!(standard_layer("yazi").map(|n| n.name), Some("Yazı".into()));
        for id in ["parsel", "ada", "nokta", "taslak", ""] {
            assert_eq!(standard_layer(id), None, "{id}");
        }
    }

    #[test]
    fn a_building_starts_on_its_ground_floor_and_an_opened_drawing_has_no_levels() {
        // docs/adr/8007: the first wall of a new building had no level.
        let made = |building| {
            new_project(&choices(0, building))
                .expect("a project")
                .settings
                .arch
        };
        let arch = made(true).expect("a building's settings");
        assert_eq!(arch.levels, vec![ground_floor()]);
        // Its plan cut 1.20 m over the floor (docs/adr/8012).
        assert_eq!(
            arch.cut_height,
            Some(kentos_contracts::NEW_PROJECT_CUT_HEIGHT)
        );
        // And its lines by the scale (docs/adr/8013).
        assert_eq!(
            arch.line_groups,
            Some(kentos_contracts::LineGroups::ByScale)
        );
        assert_eq!(
            (
                arch.levels[0].name.as_str(),
                arch.levels[0].elevation,
                arch.levels[0].height
            ),
            ("Zemin kat", 0.0, Some(3.0))
        );
        assert_eq!(
            arch.active_level, None,
            "the level at ±0.00 is the active one by the rule"
        );
        // The room names Oda and Mahal offer (docs/adr/8052 §2), each one the audit reads as its kind where it has one.
        assert_eq!(arch.space_names.len(), 20);
        assert!(arch.problem().is_none(), "{:?}", arch.problem());
        for (name, kind) in [
            ("Salon", "Oturma odası"),
            ("Yatak odası", "Yatak odası"),
            ("Mutfak", "Mutfak"),
            ("Banyo", "Banyo"),
            ("WC", "Tuvalet"),
            ("Koridor", "Hol"),
        ] {
            assert!(arch.space_names.iter().any(|n| n == name), "{name}");
            assert_eq!(
                kentos_domain::room_names::kind_of(Some(name), None).map(|k| k.label()),
                Some(kind),
                "{name}"
            );
        }
        assert_eq!(made(false), None);
    }
}
