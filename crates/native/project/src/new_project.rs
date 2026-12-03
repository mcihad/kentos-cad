//! The drawing a new project starts as: an empty drawing with a CAD project's
//! technical drawing layers or a CBS project's Açıklama alone (docs/adr/9302),
//! the chosen coordinate system, plot scale, type and typeface, and the
//! default units. Its anchor is the zone's work-area
//! centre, since no object exists yet to anchor
//! it. It opens on its start view, which stays its home view (`start_view`,
//! docs/adr/0165 §3).
//!
//! fixtures/project/v1/new-project.json records the drawings built for a few
//! choices by an earlier, separate implementation; the test below builds the
//! same drawings here and compares them field by field, with the later
//! decisions written down where they differ.

pub use kentos_num::text::shortest;
use std::f64::consts::PI;

use kentos_contracts::{
    AngleUnit, ArchSettings, AreaUnit, Bounds, CadWork, DOCUMENT_FORMAT, DOCUMENT_VERSION,
    DocumentSnapshotV1, DrawingFont, DrawingUnit, LabelInk, LabelPlacement, LabelStyle,
    LayerGeometry, LayerNode, LayerNodeType, LayerStyle, LineType, PointStyle, PointSymbol,
    ProjectSettings, ProjectStyles, Vec2, Workspace, ground_floor,
};
use kentos_domain::default_style;

use crate::crs::{System, project_lat_lon, system};
use crate::provinces::{Province, province};

/// The name a new project is offered with.
pub const NEW_PROJECT_NAME: &str = "Yeni proje";
/// The layer new objects go to at first.
pub const STANDARD_ACTIVE_LAYER: &str = "taslak";
/// The layer a CAD project's new objects go to at first.
pub const CAD_ACTIVE_LAYER: &str = "cizim";
/// The one layer a new CBS project of the wizard starts with (docs/adr/9302): its texts and notes, which the project
/// file keeps (CLAUDE.md §25 rule 5); a project's tree holds at least one layer (`.kcad`).
pub const CBS_START_LAYER: &str = "aciklama";
/// Plot scales offered.
pub const PLOT_SCALES: [f64; 5] = [500.0, 1000.0, 2000.0, 5000.0, 25_000.0];

/// Where the work area of a zone lies: the middle of
/// Türkiye's longitudes and latitudes, a northing near its centre.
const WORK_LON: f64 = 35.0;
const WORK_LAT: f64 = 39.0;
const WORK_NORTHING: f64 = 4_320_000.0;

/// What the Yeni proje window asks.
#[derive(Debug, Clone, PartialEq)]
pub struct NewProject {
    pub name: String,
    pub srid: u32,
    pub plot_scale: f64,
    pub workspace: Workspace,
    pub drawing_font: DrawingFont,
    /// The province (plate code) whose centre it opens on (docs/adr/0165 §3); none: the zone's work area.
    pub province: Option<u32>,
    /// A local project's drawing unit (docs/adr/0165 §2); none: metres.
    pub drawing_unit: Option<DrawingUnit>,
    /// The annotation heights on paper the wizard was given (docs/adr/0205 §1,
    /// 0622 §2); none: every kind's own.
    pub annotation: Option<kentos_contracts::AnnotationHeights>,
    /// What a CAD project is drawn for (docs/adr/0801): its KentOS program and ribbon; a CBS project has none.
    pub cad_work: Option<kentos_contracts::CadWork>,
    /// What the project's elevations rest on (docs/adr/0519); none: not said. A road's are TUDKA-99's orthometric
    /// heights by default ([`road_heights`], plan/road.md ROAD-NUM-02/03).
    pub heights: Option<kentos_contracts::HeightReference>,
}

/// A new road's elevations (plan/road.md ROAD-NUM-03): Türkiye's levelling heights, orthometric above the Antalya
/// datum (TUDKA-99, EPSG:5775), with HGM's geoid model TG-20 between them and a GNSS receiver's ellipsoidal heights.
/// The grid is not named by its bytes here: the project says the model, the device's grid library holds the file.
pub fn road_heights() -> kentos_contracts::HeightReference {
    kentos_contracts::HeightReference {
        kind: kentos_contracts::HeightKind::Orthometric,
        vertical_srid: Some(5775),
        geoid: Some(kentos_contracts::GeoidModel {
            name: "TG-20".to_owned(),
            sha256: None,
        }),
    }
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
        angle_unit: AngleUnit::Grad,
        plot_scale: 1000.0,
        workspace: Some(Workspace::Gis),
        cad_work: None,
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
    let cad = o.workspace == Workspace::Cad;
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
            workspace: Some(o.workspace),
            // A work is a CAD project's (docs/adr/0801).
            cad_work: o.cad_work.filter(|_| cad),
            // The surveyor's axes read grads, a CBS project's and a Harita one's; Mimari's and Yol's degrees (docs/adr/0165
            // §4, 9397).
            angle_unit: if !cad || o.cad_work.is_some_and(CadWork::survey_axes) {
                AngleUnit::Grad
            } else {
                AngleUnit::Deg
            },
            drawing_font: Some(o.drawing_font),
            // Only a local project has a unit of its own; metres are not written.
            drawing_unit: o
                .drawing_unit
                .filter(|u| crs.is_local() && *u != DrawingUnit::M),
            annotation: o.annotation.clone(),
            // UR-003: a CAD project's dimensions, texts and hatches go to their own layers (Ölçü, Yazı, Tarama).
            tool_layers: if cad { cad_tool_layers() } else { Vec::new() },
            pens: Vec::new(),
            // A local drawing has no heights' system: they rest on nothing but itself.
            heights: o.heights.clone().filter(|_| !crs.is_local()),
            // A building's project starts on its ground floor (docs/adr/8007): the first wall has a level.
            arch: (cad && o.cad_work == Some(CadWork::Architecture)).then(|| ArchSettings {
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
        home_view: Some(start_view(crs, o.plot_scale, o.province.and_then(province))),
        // A CAD project starts with technical drawing layers, Harita's with its Nokta layer too (docs/adr/9315); a CBS
        // project empty, its Açıklama alone, in every client (docs/adr/9302): its layers come from sources.
        layers: if cad {
            cad_layers_for(o.cad_work)
        } else {
            cbs_start_layers()
        },
        active_layer: if cad {
            CAD_ACTIVE_LAYER
        } else {
            CBS_START_LAYER
        }
        .to_owned(),
        entities: Vec::new(),
        styles: ProjectStyles::default(),
        blocks: Vec::new(),
    })
}

/// A layer of a new project's tree by its id (`parsel`), for a drawing that
/// lacks it: a tool that writes to a standard layer opens it as a new
/// project has it. A CAD project looks in its own tree first (its `yazi` is
/// “Yazı”, docs/adr/0175 §3), then in the CBS one (`parsel`, `kot`). None
/// for an id the trees do not have, or a group.
pub fn standard_layer(id: &str, plot_scale: f64, cad: bool) -> Option<LayerNode> {
    fn find(nodes: Vec<LayerNode>, id: &str) -> Option<LayerNode> {
        nodes.into_iter().find_map(|n| {
            if n.id == id && n.kind == LayerNodeType::Layer {
                Some(n)
            } else {
                find(n.children, id)
            }
        })
    }
    cad.then(|| find(cad_layers(), id))
        .flatten()
        .or_else(|| find(standard_layers(plot_scale), id))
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

/// Where a new project opens and comes back to, its home view (docs/adr/0165
/// §3): a local project on an A3 landscape sheet at its scale with 0,0 at the
/// bottom left, as a new drawing usually is; any other on one sheet at its scale
/// around its province's centre, or around its zone's work area without one.
pub fn start_view(crs: &System, plot_scale: f64, province: Option<&Province>) -> Bounds {
    if crs.is_local() {
        return Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: A3.0 * plot_scale,
            max_y: A3.1 * plot_scale,
        };
    }
    let centre = province
        .and_then(|p| project_lat_lon(crs, p.lat, p.lon))
        .unwrap_or_else(|| work_area_centre(crs));
    sheet_around(centre, plot_scale, crs.unit == "degree")
}

/// A new project's start at a point the app's settings name (`newProjects.startEast`, `startNorth`, `startScale`): Y
/// (east) and X (north) in the system `given` (the settings' system for new projects), one sheet at `scale` around
/// the point in the project's system `srid`, the point moved between the two when they differ. None at a scale of 0
/// (the setting off), in a local system, or where the point has no place in the project's system.
pub fn start_view_at(srid: u32, given: u32, east: f64, north: f64, scale: f64) -> Option<Bounds> {
    if !(scale > 0.0 && east.is_finite() && north.is_finite()) {
        return None;
    }
    let to = system(srid)?;
    if to.is_local() {
        return None;
    }
    let at = if given == srid {
        Vec2 { x: east, y: north }
    } else {
        let from = system(given)?;
        if from.is_local() {
            return None;
        }
        let moved = kentos_geometry_core::crs::transform(
            &from.transform_system()?,
            &to.transform_system()?,
            kentos_geometry_core::Vec2::new(east, north),
        )?
        .point;
        Vec2 {
            x: moved.x,
            y: moved.y,
        }
    };
    Some(sheet_around(at, scale, to.unit == "degree"))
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

fn label(placement: LabelPlacement, size: f64) -> LabelStyle {
    LabelStyle {
        placement,
        size,
        grow: None,
        max_size: None,
        weight: None,
        template: None,
        min_feature_px: None,
        min_scale: None,
        max_scale: None,
        ink: None,
        ..LabelStyle::default()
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

fn group(id: &str, name: &str, children: Vec<LayerNode>) -> LayerNode {
    LayerNode {
        kind: LayerNodeType::Group,
        children,
        ..node(id, name, default_style())
    }
}

/// The layers a new CAD project's annotation tools draw on (usage review UR-003): its Ölçü, Yazı and Tarama layers.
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

/// The technical drawing layers a CAD project starts with (docs/adr/0165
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

/// The point symbol Harita's Nokta layer draws its points with: the general library's balastro (docs/adr/9315).
pub const BALASTRO: &str = "genel.nokta.olcme.balastro";

/// A CAD project's first layers for its work: the technical drawing set ([`cad_layers`]); Harita's starts with Nokta
/// on top of them too (docs/adr/9315), so the lines that meet at a point do not show inside its balastro.
pub fn cad_layers_for(work: Option<CadWork>) -> Vec<LayerNode> {
    let mut layers = cad_layers();
    if work == Some(CadWork::Map) {
        layers.insert(0, point_layer());
    }
    layers
}

/// Harita's Nokta layer (docs/adr/9315): its points drawn as balastros, the general library's symbol, by a single
/// renderer; its labels off as every new layer's (docs/adr/9311), the names written as texts (docs/adr/9314).
pub fn point_layer() -> LayerNode {
    let renderer =
        serde_json::json!({ "type": "single", "symbols": { "marker": { "ref": BALASTRO } } });
    node(
        "nokta",
        "Nokta",
        LayerStyle {
            renderer: Some(renderer),
            ..style("ink", None)
        },
    )
}

/// A new CBS project's tree (docs/adr/9302, the owner's word of 24 November 2026: a new project comes empty, its layers
/// added from sources): one annotation layer, Açıklama, for texts and notes; no drawing or data layer. Its features go to
/// the data layers Veri ekle and Yeni katman add. (It replaced the wizard's purposes, an empty city map among them.)
pub fn cbs_start_layers() -> Vec<LayerNode> {
    let mut layer = node(CBS_START_LAYER, "Açıklama", style("ink", None));
    layer.geometry = Some(LayerGeometry::Annotation);
    vec![layer]
}

/// The standard layer tree of a cadastral sheet: what a new project starts
/// with. The map tools write to layers of this tree by id (`parsel`, `kot`),
/// so a new project carries them. `plot_scale` is written into the sheet
/// frame's label (“Pafta P-12   1:1000”). Their labels start off, their label
/// styles kept for the day the layer turns them on (docs/adr/9311): names and
/// numbers are written as text objects.
pub fn standard_layers(plot_scale: f64) -> Vec<LayerNode> {
    let points = |symbol, size| PointStyle { symbol, size };
    vec![
        node("taslak", "Taslak", style("ink", None)),
        group(
            "g-kadastro",
            "Kadastro",
            vec![
                node(
                    "ada",
                    "Ada sınırı",
                    LayerStyle {
                        label: Some(LabelStyle {
                            grow: Some(3.0),
                            max_size: Some(22.0),
                            weight: Some(600),
                            template: Some("{label} ada".to_owned()),
                            min_feature_px: Some(90.0),
                            max_scale: Some(5.0),
                            ink: Some(LabelInk::Fg),
                            ..label(LabelPlacement::Center, 12.0)
                        }),
                        ..style("fg", Some(0.35))
                    }
                    .labels_off(),
                ),
                node(
                    "parsel",
                    "Parsel sınırı",
                    LayerStyle {
                        label: Some(LabelStyle {
                            grow: Some(1.2),
                            max_size: Some(14.0),
                            min_feature_px: Some(26.0),
                            ..label(LabelPlacement::Center, 9.0)
                        }),
                        ..style("fg-dim", Some(0.18))
                    }
                    .labels_off(),
                ),
                node(
                    "yapi",
                    "Yapı",
                    LayerStyle {
                        fill: Some("#7FB2E52E".to_owned()),
                        ..style("#7FB2E5", Some(0.25))
                    },
                ),
            ],
        ),
        group(
            "g-ulasim",
            "Ulaşım",
            vec![
                node(
                    "yol-ekseni",
                    "Yol ekseni",
                    LayerStyle {
                        line_type: LineType::Dashdot,
                        ..style("#E06C75", Some(0.13))
                    },
                ),
                node("kaldirim", "Kaldırım", style("#8C9AAA", Some(0.18))),
            ],
        ),
        group(
            "g-topo",
            "Topografya",
            vec![
                node("esyukselti", "Eşyükselti", style("#A87C54", Some(0.13))),
                node(
                    "ana-esyukselti",
                    "Ana eşyükselti",
                    LayerStyle {
                        label: Some(LabelStyle {
                            min_scale: Some(1.6),
                            ..label(LabelPlacement::Along, 10.0)
                        }),
                        ..style("#C9955F", Some(0.25))
                    }
                    .labels_off(),
                ),
                node(
                    "kot",
                    "Kot noktaları",
                    LayerStyle {
                        point: Some(points(PointSymbol::Cross, 7.0)),
                        label: Some(LabelStyle {
                            min_scale: Some(2.2),
                            ..label(LabelPlacement::Beside, 10.5)
                        }),
                        ..style("#9CCB7E", None)
                    }
                    .labels_off(),
                ),
            ],
        ),
        group(
            "g-jeodezi",
            "Jeodezi",
            vec![node(
                "poligon",
                "Poligon noktaları",
                LayerStyle {
                    point: Some(points(PointSymbol::Triangle, 11.0)),
                    label: Some(LabelStyle {
                        min_scale: Some(0.9),
                        ..label(LabelPlacement::Beside, 10.5)
                    }),
                    ..style("#56B6C2", None)
                }
                .labels_off(),
            )],
        ),
        LayerNode {
            expanded: false,
            ..group(
                "g-pafta",
                "Pafta",
                vec![
                    node(
                        "pafta",
                        "Pafta çerçevesi",
                        LayerStyle {
                            pick_interior: Some(false),
                            label: Some(LabelStyle {
                                template: Some(format!(
                                    "Pafta {{label}}   1:{}",
                                    shortest(plot_scale)
                                )),
                                min_feature_px: Some(200.0),
                                ink: Some(LabelInk::FgDim),
                                ..label(LabelPlacement::Corner, 12.0)
                            }),
                            ..style("#6B7785", Some(0.5))
                        }
                        .labels_off(),
                    ),
                    node("karelaj", "Karelaj", style("#6B7785", Some(0.13))),
                    node("yazi", "Yazılar", style("fg-dim", None)),
                ],
            )
        },
    ]
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    const FIXTURE: &str = include_str!("../../../../fixtures/project/v1/new-project.json");

    /// Harita starts with Nokta on top of its drawing layers, its points drawn as balastros, its labels off; Mimari
    /// and Yol do not (docs/adr/9315).
    #[test]
    fn a_map_project_starts_with_a_point_layer_of_balastros() {
        let options = |work| NewProject {
            name: "Nokta".to_owned(),
            srid: 5256,
            plot_scale: 1000.0,
            workspace: Workspace::Cad,
            drawing_font: DrawingFont::Arial,
            province: None,
            drawing_unit: None,
            annotation: None,
            cad_work: Some(work),
            heights: None,
        };
        let map = new_project(&options(CadWork::Map)).expect("builds");
        let point = &map.layers[0];
        assert_eq!((point.id.as_str(), point.name.as_str()), ("nokta", "Nokta"));
        let symbol = point
            .style
            .renderer
            .as_ref()
            .and_then(|r| r.pointer("/symbols/marker/ref"));
        assert_eq!(symbol.and_then(Value::as_str), Some(BALASTRO));
        assert!(
            !point.style.labels_on(),
            "labels off, names written as texts"
        );
        assert_eq!(map.active_layer, CAD_ACTIVE_LAYER);
        assert_eq!(map.layers.len(), cad_layers().len() + 1);
        for work in [CadWork::Architecture, CadWork::Road] {
            let other = new_project(&options(work)).expect("builds");
            assert!(other.layers.iter().all(|l| l.id != "nokta"), "{work:?}");
        }
    }

    #[test]
    fn a_new_project_is_the_recorded_drawing() {
        let file: Value = serde_json::from_str(FIXTURE).expect("the fixture reads");
        assert_eq!(file["format"], "kentos.new-project");
        let cases = file["cases"].as_array().expect("cases");
        assert!(cases.len() >= 5);
        for case in cases {
            let o = &case["options"];
            let workspace: Workspace = o
                .get("workspace")
                .map_or(Ok(Workspace::Gis), |w| serde_json::from_value(w.clone()))
                .expect("a mode");
            let drawing_font: DrawingFont = o
                .get("drawingFont")
                .map_or(Ok(DrawingFont::Barlow), |f| {
                    serde_json::from_value(f.clone())
                })
                .expect("a typeface");
            let options = NewProject {
                name: o["name"].as_str().expect("a name").to_owned(),
                srid: o["srid"].as_u64().expect("a system") as u32,
                plot_scale: o["plotScale"].as_f64().expect("a scale"),
                workspace,
                drawing_font,
                province: o.get("province").and_then(Value::as_u64).map(|c| c as u32),
                drawing_unit: o
                    .get("drawingUnit")
                    .map(|u| serde_json::from_value(u.clone()).expect("a unit")),
                annotation: None,
                cad_work: None,
                heights: None,
            };
            let mut want: DocumentSnapshotV1 = serde_json::from_value(case["snapshot"].clone())
                .expect("the recorded drawing reads");
            // The one thing the desktop adds to the shared record (usage review UR-003): a CAD project's
            // dimensions, texts and hatches go to its named layers.
            if workspace == Workspace::Cad {
                want.settings.tool_layers = cad_tool_layers();
            }
            // docs/adr/9311: the standard tree's labels start off, their styles kept; the record labels them.
            fn labels_off(nodes: &mut [kentos_contracts::LayerNode]) {
                for n in nodes {
                    if n.style.label.is_some() && n.style.labels.is_none() {
                        n.style = n.style.clone().labels_off();
                    }
                    labels_off(&mut n.children);
                }
            }
            labels_off(&mut want.layers);
            // docs/adr/9302: a CBS project starts empty, its Açıklama alone; the record has a cadastral sheet's tree.
            if workspace == Workspace::Gis {
                want.layers = cbs_start_layers();
                want.active_layer = CBS_START_LAYER.to_owned();
            }
            let got = new_project(&options).expect("builds");
            assert_eq!(got, want, "{options:?}");
        }
    }

    #[test]
    fn an_unknown_system_is_refused_and_a_sheet_is_half_a_metre_wide_on_paper() {
        let refused = new_project(&NewProject {
            name: "x".into(),
            srid: 1234,
            plot_scale: 1000.0,
            workspace: Workspace::Gis,
            drawing_font: DrawingFont::Barlow,
            province: None,
            drawing_unit: None,
            annotation: None,
            cad_work: None,
            heights: None,
        });
        assert!(refused.expect_err("unknown").contains("EPSG:1234"));
        let b = sheet_around(Vec2 { x: 0.0, y: 0.0 }, 1000.0, false);
        assert_eq!((b.max_x - b.min_x, b.max_y - b.min_y), (500.0, 375.0));
    }

    /// A project reads its angles in its axes' unit to begin with (docs/adr/0165 §4, 9397): a CBS and a Harita project
    /// in grads, Mimari and Yol in degrees.
    #[test]
    fn a_new_project_s_angles_follow_its_axes() {
        let unit = |workspace: Workspace, cad_work: Option<CadWork>| {
            new_project(&NewProject {
                name: "Ölçü".into(),
                srid: 5256,
                plot_scale: 1000.0,
                workspace,
                drawing_font: DrawingFont::Barlow,
                province: None,
                drawing_unit: None,
                annotation: None,
                cad_work,
                heights: None,
            })
            .expect("a project")
            .settings
            .angle_unit
        };
        assert_eq!(unit(Workspace::Gis, None), AngleUnit::Grad);
        assert_eq!(unit(Workspace::Cad, Some(CadWork::Map)), AngleUnit::Grad);
        assert_eq!(
            unit(Workspace::Cad, Some(CadWork::Architecture)),
            AngleUnit::Deg
        );
        assert_eq!(unit(Workspace::Cad, Some(CadWork::Road)), AngleUnit::Deg);
    }

    #[test]
    fn a_mimari_project_starts_on_its_ground_floor_and_no_other_work_has_levels() {
        // docs/adr/8007: the first wall of a new building had no level.
        let made = |cad_work: Option<CadWork>| {
            new_project(&NewProject {
                name: "Konut".into(),
                srid: 0,
                plot_scale: 100.0,
                workspace: Workspace::Cad,
                drawing_font: DrawingFont::Barlow,
                province: None,
                drawing_unit: Some(DrawingUnit::M),
                annotation: None,
                cad_work,
                heights: None,
            })
            .expect("a project")
            .settings
            .arch
        };
        let arch = made(Some(CadWork::Architecture)).expect("a building's settings");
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
        for other in [None, Some(CadWork::Map), Some(CadWork::Road)] {
            assert_eq!(made(other), None, "{other:?}");
        }
    }
}
