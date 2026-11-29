//! A building written as IFC 4.3 (docs/adr/8047; Dijital Proje Yönetmeliği EK-5 §5.4: the classes are IFC 4.3's): an
//! ISO 10303-21 file of the `IFC4X3_ADD2` schema. The spatial structure is a project, its site, its building and the
//! building's storeys (`IfcRelAggregates`); each element stands on its storey (`IfcRelContainedInSpatialStructure`), its
//! body extruded prisms (`IfcExtrudedAreaSolid` of an `IfcArbitraryClosedProfileDef`, or `…WithVoids`) or faces
//! (`IfcPolygonalFaceSet`), placed on its storey. A door or a window fills an opening (`IfcOpeningElement`,
//! `IfcRelFillsElement`) that voids its wall (`IfcRelVoidsElement`). Each object's properties are property sets and its
//! quantities element quantities (`IfcRelDefinesByProperties`), its material an `IfcMaterial`
//! (`IfcRelAssociatesMaterial`). An object's GlobalId is its KentOS id's 128 bits when it has one, so the same object
//! keeps its GlobalId from one export to the next. Lengths in metres, areas in square metres, angles in radians.
//!
//! Nothing here knows KentOS's drawing: the application gives the building as [`Building`].

use kentos_geometry_core::Vec2;
use kentos_geometry_core::geom::arc::DEFAULT_STEP;
use kentos_geometry_core::geom::bulge::{bulge_arc, bulge_path_outline, has_bulges, segment_mid};

use crate::step::{Step, guid, real, text};

/// A property's or a quantity's value.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    /// A short name (`IfcLabel`).
    Label(String),
    /// A longer text (`IfcText`).
    Text(String),
    /// An identifier (`IfcIdentifier`).
    Id(String),
    Length(f64),
    /// A length above 0 (`IfcPositiveLengthMeasure`: a covering's thickness).
    PositiveLength(f64),
    Area(f64),
    Volume(f64),
    Ratio(f64),
    /// A ratio above 0 (`IfcPositiveRatioMeasure`: the site's floor area ratio and coverage, IFC 4.3's
    /// Pset_SiteCommon).
    PositiveRatio(f64),
    Count(i64),
    Real(f64),
    /// A mass, kilograms (`IfcMassMeasure`: a lift's rated load).
    Mass(f64),
    /// An angle, radians (`IfcPlaneAngleMeasure`: a sloped slab's pitch, docs/adr/8071 §6).
    PlaneAngle(f64),
    /// Several short names (`IfcPropertyListValue` of `IfcLabel`s: Pset_Address's AddressLines).
    Labels(Vec<String>),
}

impl Value {
    /// The IFC type it is written with (`IfcLabel`; a list of labels its items'), as IFC 4.3's templates name a
    /// property's measure.
    pub fn ifc_type(&self) -> &'static str {
        match self {
            Value::Bool(_) => "IfcBoolean",
            Value::Label(_) | Value::Labels(_) => "IfcLabel",
            Value::Text(_) => "IfcText",
            Value::Id(_) => "IfcIdentifier",
            Value::Length(_) => "IfcLengthMeasure",
            Value::PositiveLength(_) => "IfcPositiveLengthMeasure",
            Value::Area(_) => "IfcAreaMeasure",
            Value::Volume(_) => "IfcVolumeMeasure",
            Value::Ratio(_) => "IfcRatioMeasure",
            Value::PositiveRatio(_) => "IfcPositiveRatioMeasure",
            Value::Count(_) => "IfcCountMeasure",
            Value::Real(_) => "IfcReal",
            Value::Mass(_) => "IfcMassMeasure",
            Value::PlaneAngle(_) => "IfcPlaneAngleMeasure",
        }
    }

    fn step(&self) -> String {
        match self {
            Value::Bool(b) => format!("IFCBOOLEAN(.{}.)", if *b { "T" } else { "F" }),
            Value::Label(s) => format!("IFCLABEL({})", text(s)),
            Value::Text(s) => format!("IFCTEXT({})", text(s)),
            Value::Id(s) => format!("IFCIDENTIFIER({})", text(s)),
            Value::Length(v) => format!("IFCLENGTHMEASURE({})", real(*v)),
            Value::PositiveLength(v) => format!("IFCPOSITIVELENGTHMEASURE({})", real(*v)),
            Value::Area(v) => format!("IFCAREAMEASURE({})", real(*v)),
            Value::Volume(v) => format!("IFCVOLUMEMEASURE({})", real(*v)),
            Value::Ratio(v) => format!("IFCRATIOMEASURE({})", real(*v)),
            Value::PositiveRatio(v) => format!("IFCPOSITIVERATIOMEASURE({})", real(*v)),
            Value::Count(v) => format!("IFCCOUNTMEASURE({v})"),
            Value::Real(v) => format!("IFCREAL({})", real(*v)),
            Value::Mass(v) => format!("IFCMASSMEASURE({})", real(*v)),
            Value::PlaneAngle(v) => format!("IFCPLANEANGLEMEASURE({})", real(*v)),
            Value::Labels(list) => format!(
                "({})",
                list.iter()
                    .map(|l| format!("IFCLABEL({})", text(l)))
                    .collect::<Vec<_>>()
                    .join(",")
            ),
        }
    }
}

/// A property set (`Pset_…`): its name and its properties in order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pset {
    pub name: String,
    pub props: Vec<(String, Value)>,
}

/// An element quantity set (`Qto_…`): areas, lengths, volumes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Qto {
    pub name: String,
    pub quantities: Vec<(String, Value)>,
}

/// A body: an extruded prism (its footprint's rings, outer rings and holes alike by the even-odd rule, between two
/// heights over its storey's floor) or a closed set of plane faces (its vertices, each face a ring of their indices).
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    Prism {
        rings: Vec<Vec<[f64; 2]>>,
        /// Each ring's edges' bulges, each to its next point (docs/adr/8071 §1): an arc where it is not 0, positive
        /// bowing right of travel; a ring with none, or all 0, is straight. The file writes the arcs as arcs; what
        /// reads a polygon (a mesh, an outline test) takes [`flat_rings`].
        bulges: Vec<Vec<f64>>,
        bottom: f64,
        top: f64,
    },
    Faces {
        vertices: Vec<[f64; 3]>,
        faces: Vec<Vec<usize>>,
    },
}

/// Rings with their arcs flattened at the drawing's step (docs/adr/8071 §1; at most 5° a chord): for what reads a
/// polygon. The measures are the arcs' own, never these.
pub fn flat_rings(rings: &[Vec<[f64; 2]>], bulges: &[Vec<f64>]) -> Vec<Vec<[f64; 2]>> {
    rings
        .iter()
        .enumerate()
        .map(
            |(i, r)| match bulges.get(i).filter(|b| has_bulges(Some(b))) {
                Some(b) => {
                    let pts: Vec<Vec2> = r.iter().map(|p| Vec2::new(p[0], p[1])).collect();
                    bulge_path_outline(&pts, Some(b), true, DEFAULT_STEP)
                        .into_iter()
                        .map(|p| [p.x, p.y])
                        .collect()
                }
                None => r.clone(),
            },
        )
        .collect()
}

/// The element classes the building has (EK-5 Tablo 5.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Wall,
    Slab,
    Column,
    Beam,
    Roof,
    Railing,
    Stair,
    Covering,
    Door,
    Window,
    TransportElement,
    Furniture,
    SanitaryTerminal,
    ElectricAppliance,
    Member,
    Chimney,
    Ramp,
    CurtainWall,
    /// A footing (temel; docs/adr/8172): a pad or a strip footing.
    Footing,
}

impl Class {
    /// Its IFC entity, as STEP spells it.
    pub fn entity(self) -> &'static str {
        match self {
            Class::Wall => "IFCWALL",
            Class::Slab => "IFCSLAB",
            Class::Column => "IFCCOLUMN",
            Class::Beam => "IFCBEAM",
            Class::Roof => "IFCROOF",
            Class::Railing => "IFCRAILING",
            Class::Stair => "IFCSTAIR",
            Class::Covering => "IFCCOVERING",
            Class::Door => "IFCDOOR",
            Class::Window => "IFCWINDOW",
            Class::TransportElement => "IFCTRANSPORTELEMENT",
            Class::Furniture => "IFCFURNITURE",
            Class::SanitaryTerminal => "IFCSANITARYTERMINAL",
            Class::ElectricAppliance => "IFCELECTRICAPPLIANCE",
            Class::Member => "IFCMEMBER",
            Class::Chimney => "IFCCHIMNEY",
            Class::Ramp => "IFCRAMP",
            Class::CurtainWall => "IFCCURTAINWALL",
            Class::Footing => "IFCFOOTING",
        }
    }

    /// Its category code (EK-5 Tablo 5.1), the second field of its name.
    pub fn code(self) -> &'static str {
        match self {
            Class::Wall => "DVR",
            Class::Slab => "DSM",
            Class::Column => "KLN",
            Class::Beam => "KRS",
            Class::Roof => "CAT",
            Class::Railing => "KRK",
            Class::Stair => "MRD",
            Class::Covering => "KPL",
            Class::Door => "KAP",
            Class::Window => "PNC",
            Class::TransportElement => "TSM",
            Class::Furniture => "MBL",
            Class::SanitaryTerminal => "STT",
            Class::ElectricAppliance => "ECZ",
            Class::Member => "ELM",
            Class::Chimney => "BAC",
            Class::Ramp => "RMP",
            Class::CurtainWall => "GDC",
            Class::Footing => "TML",
        }
    }
}

/// An element of the building.
#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub class: Class,
    /// Its KentOS id (a UUID's 128 bits): its GlobalId. None: one made of the file's seed.
    pub id: Option<u128>,
    /// The KentOS object it shows when that is not its id's (a roof's chimney stack: the roof): what a click on it in
    /// the 3D view selects. Not written to the file.
    pub object: Option<u128>,
    /// Its name (EK-5 §5.5: discipline, category code, description).
    pub name: String,
    pub description: Option<String>,
    /// Its tag (EK-6: an instance's mark: K1, P3, its KentOS id).
    pub tag: Option<String>,
    /// Its predefined type, as STEP spells the enumeration's item (`STANDARD`, `FLOOR`, `DOOR` …).
    pub predefined: &'static str,
    /// Its object type: what a `USERDEFINED` one is (IFC's rule: a user-defined type is said in words).
    pub object_type: Option<String>,
    /// The element it is a part of, by index into [`Building::elements`] (a curtain wall's mullion): written in that
    /// one's `IfcRelAggregates`, not on a storey of its own.
    pub part_of: Option<usize>,
    /// Its storey, by index into [`Building::storeys`].
    pub storey: usize,
    pub shapes: Vec<Shape>,
    /// A door's or a window's overall height and width.
    pub overall: Option<(f64, f64)>,
    /// Its material's name (EK-6: "Malzeme_Dayanım": Beton_C25, Tugla).
    pub material: Option<String>,
    pub psets: Vec<Pset>,
    pub qtos: Vec<Qto>,
    /// Whether its body is a box standing for a form the drawing does not draw (a library block's footprint raised to
    /// its height, docs/adr/8070, 8133): its place and size are the drawing's, its detail the author's to judge (EK-8,
    /// EK-9/7). Not written to the file.
    pub stand_in: bool,
}

/// An opening through a wall: the wall's index into [`Building::elements`], its footprint through the wall between two
/// heights over its storey's floor, and the door or window that fills it, by index.
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    pub id: Option<u128>,
    pub name: String,
    pub host: usize,
    pub ring: Vec<[f64; 2]>,
    /// Its ring's edges' bulges (docs/adr/8071 §1): an opening through a curved wall runs along its faces' arcs.
    pub bulges: Vec<f64>,
    pub bottom: f64,
    pub top: f64,
    pub filler: Option<usize>,
    /// RECESS for a niche, OPENING through.
    pub predefined: &'static str,
}

/// A space (mahal): its footprint's rings between two heights over its storey's floor.
#[derive(Clone, Debug, PartialEq)]
pub struct Space {
    pub id: Option<u128>,
    /// Its name (EK-5 §5.5.4: its number and its name in the description).
    pub name: String,
    /// Its long name: its name as the drawing writes it.
    pub long_name: Option<String>,
    pub storey: usize,
    pub rings: Vec<Vec<[f64; 2]>>,
    /// Each ring's edges' bulges, as a prism's (docs/adr/8071 §1).
    pub bulges: Vec<Vec<f64>>,
    pub bottom: f64,
    pub top: f64,
    /// INTERNAL, EXTERNAL, PARKING …
    pub predefined: &'static str,
    pub psets: Vec<Pset>,
    pub qtos: Vec<Qto>,
    /// Its body under a roof (docs/adr/8071 §11): its pieces up to the roof's underside, each a closed face set; empty:
    /// its prism from its bottom to its top.
    pub body: Vec<Shape>,
}

impl Space {
    /// Its body as written: its pieces under a roof, else its prism.
    pub fn shapes(&self) -> Vec<Shape> {
        if self.body.is_empty() {
            vec![Shape::Prism {
                rings: self.rings.clone(),
                bulges: self.bulges.clone(),
                bottom: self.bottom,
                top: self.top,
            }]
        } else {
            self.body.clone()
        }
    }
}

/// A storey: its name, its floor's elevation over ±0.00, its own properties and quantities.
#[derive(Clone, Debug, PartialEq)]
pub struct Storey {
    pub id: Option<u128>,
    pub name: String,
    pub long_name: Option<String>,
    pub elevation: f64,
    pub psets: Vec<Pset>,
    pub qtos: Vec<Qto>,
    /// The rows it may leave out and why (docs/adr/8124; EK-6 Tablo 6.8): `ElevationOfSSLRelative` where its structural
    /// slab level varies with none prominent; `GrossHeight` and `NetHeight` where its rooms rise to a roof's underside
    /// (its height is not constant). Not written to the file.
    pub unentered: Vec<(&'static str, &'static str)>,
}

/// A survey point (docs/adr/8124; EK-7 Tablo 7.9, IFC 4.3 `IfcAnnotationTypeEnum.SURVEY`: "survey points, survey
/// lines or survey areas"): its id, its name (its mark), its source in words (the measurement it was accepted from) and
/// its place in the site's axes, over ±0.00.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SurveyPoint {
    pub id: u128,
    pub name: String,
    pub description: String,
    pub at: [f64; 3],
}

/// A postal address (`IfcPostalAddress`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    pub lines: Vec<String>,
    /// Its mail drop (EK-6 Tablo 6.7 `PostalBox`, docs/adr/8076 §5).
    pub postal_box: Option<String>,
    pub town: Option<String>,
    pub region: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

/// An organisation (EK-7 Tablo 7.4): its tax number (`Identification`), its name and its address.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Organization {
    pub identification: Option<String>,
    pub name: String,
    pub address: Option<Address>,
}

/// One who acts on the project (EK-7 Tablo 7.2–7.5): a person (their chamber's registration number as
/// `Identification`, their family and given names), the organisation they act for, and their role (an `IfcRoleEnum`
/// value, ARCHITECT; its description their title, Mimar). Written as an `IfcActor` assigned to the project
/// (`IfcRelAssignsToActor`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Actor {
    pub identification: Option<String>,
    pub family: Option<String>,
    pub given: Option<String>,
    pub organization: Option<Organization>,
    pub role: &'static str,
    pub role_description: Option<String>,
}

/// A spatial object's words and data: the project, the site or the building.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub id: Option<u128>,
    pub name: String,
    pub long_name: Option<String>,
    pub description: Option<String>,
    pub object_type: Option<String>,
    pub address: Option<Address>,
    pub psets: Vec<Pset>,
    pub qtos: Vec<Qto>,
}

pub use crate::crs::Crs;
pub(crate) use crate::plane::{circle, nest};

/// How far an element's top must rise over a higher storey's floor to span it, metres (docs/adr/8168): the project's
/// spatial tolerance (docs/specs/numeric-policy.md §5). A body built up to the next floor, or a stair's last riser
/// landing on it, stands at the floor and does not span the storey.
const SPAN: f64 = 0.001;

/// Whether an element of `class` is one that may span storeys (docs/adr/8168): a vertical one, not a floor, a beam or a
/// roof, which lie between storeys or over the top one.
fn spans_storeys(class: Class) -> bool {
    matches!(
        class,
        Class::Wall
            | Class::Column
            | Class::CurtainWall
            | Class::Member
            | Class::Stair
            | Class::Ramp
            | Class::Railing
            | Class::TransportElement
            | Class::Chimney
    )
}

/// The lowest and the highest point of a body over its storey's floor, metres; none for no body.
fn height_range(shapes: &[Shape]) -> Option<(f64, f64)> {
    let mut range: Option<(f64, f64)> = None;
    let mut take = |lo: f64, hi: f64| {
        range = Some(range.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
    };
    for s in shapes {
        match s {
            Shape::Prism { bottom, top, .. } => take(*bottom, *top),
            Shape::Faces { vertices, .. } => {
                for v in vertices {
                    take(v[2], v[2]);
                }
            }
        }
    }
    range
}

/// A building to write.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Building {
    /// The file's name, without its extension.
    pub file: String,
    /// What its bodies are: whole with openings the reader takes out, or already cut (docs/adr/8071 §4).
    pub view: View,
    /// `YYYY-MM-DDThh:mm:ss`.
    pub stamp: String,
    pub application: String,
    /// The project's phase (`IfcProject.Phase`: Ön proje, Uygulama projesi).
    pub phase: Option<String>,
    pub project: Place,
    /// Those who act on the project (EK-7): the architect.
    pub actors: Vec<Actor>,
    pub site: Place,
    /// The site's height over sea level (`RefElevation`).
    pub site_elevation: Option<f64>,
    pub building: Place,
    pub storeys: Vec<Storey>,
    pub elements: Vec<Element>,
    /// Plan extent and installation offset of a fixture whose card supplies no solid height, by persistent ID.
    pub fixture_plans: std::collections::BTreeMap<u128, (Vec<[f64; 2]>, f64)>,
    pub openings: Vec<Opening>,
    pub spaces: Vec<Space>,
    /// The spatial zones (EK-6 Tablo 6.60): each storey's emsal areas (docs/adr/8069).
    pub zones: Vec<Zone>,
    /// The groups of spaces (EK-6 Tablo 6.68): an independent unit, an annex, a common area (docs/adr/8069).
    pub groups: Vec<Group>,
    /// The grids (EK-6 Tablo 6.36's axes, docs/adr/8070 §4).
    pub grids: Vec<Grid>,
    /// The survey points the project measured (docs/adr/8124; EK-7 Tablo 7.9 `IfcAnnotation` SURVEY), in the site.
    pub surveys: Vec<SurveyPoint>,
    /// Each room's coverings (docs/adr/8127; IFC 4.3 `IfcRelCoversSpaces`): a room by its index into
    /// [`Building::spaces`], its coverings by theirs into [`Building::elements`].
    pub covers: Vec<(usize, Vec<usize>)>,
    /// The layered elements' material layer sets (docs/adr/8071 §8): an element (by its index), its set's name and its
    /// layers top down, in place of a single material.
    pub layer_sets: Vec<(usize, String, Vec<Layer>)>,
    /// The elements whose set is laid along their z axis from their top downwards (docs/adr/8166; a level slab's or a
    /// covering's `IfcMaterialLayerSetUsage`: AXIS3, NEGATIVE): an element (by its index) and its top over its storey,
    /// metres (the usage's `OffsetFromReferenceLine`). The element is associated with the usage, not the set.
    pub layer_usages: Vec<(usize, f64)>,
    /// The element types (docs/adr/8105; IFC 4.3 `IfcTypeObject`): each a wall style's `IfcWallType`, its layer set and
    /// the elements it types.
    pub types: Vec<TypeObject>,
    pub crs: Option<Crs>,
    /// Why the model has no system when it has none (docs/adr/8072 §3): the export says it, EK-9's sixth question
    /// answers with it.
    pub crs_why: Option<String>,
    /// True north in the model's plane (EK-7 Tablo 7.8 `TrueNorth`; docs/adr/8076 §6): a unit vector, x and y; none
    /// when neither the project's system nor the drawing's north arrows say it, and why (`north_why`).
    pub true_north: Option<[f64; 2]>,
    pub north_why: Option<String>,
    /// The building's ±0.00 over the site's (the project's ±0.00), metres (docs/adr/8072 §2): its placement there, its
    /// storeys' elevations over it.
    pub zero: f64,
}

/// An element type (docs/adr/8105; IFC 4.3 `IfcTypeObject`, `IfcRelDefinesByType`): its STEP entity (`IFCWALLTYPE`),
/// its KentOS id (its GlobalId's 128 bits), its name and predefined type, its material layer set (its name and layers;
/// a member whose own set is the same shares it) and its occurrences by index into [`Building::elements`]. It is
/// declared in the project (`IfcRelDeclares`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypeObject {
    pub entity: &'static str,
    pub id: u128,
    pub name: String,
    pub predefined: &'static str,
    pub layer_set: Option<(String, Vec<Layer>)>,
    /// A column type's or a beam type's section (docs/adr/8167; IFC 4.3 `IfcMaterialProfileSet`); none for another.
    pub profile_set: Option<ProfileSet>,
    pub members: Vec<usize>,
}

/// A type's material profile set (docs/adr/8167): one section, its material and its role.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileSet {
    /// The set's name: its type's.
    pub name: String,
    /// The section's name as the drawings write it ("40×40", "Ø50", "L 50×50"; its `ProfileName`).
    pub profile: String,
    pub section: Section,
    /// Its material's name; none: not given.
    pub material: Option<String>,
    /// Its role in IFC 4.3's words ('LoadBearing'); none: not said.
    pub category: Option<&'static str>,
}

/// A section in its own plane about its middle, metres: a rectangle (`IfcRectangleProfileDef`: its x and y), a circle
/// (`IfcCircleProfileDef`) or an outline (`IfcArbitraryClosedProfileDef`: an L's).
#[derive(Clone, Debug, PartialEq)]
pub enum Section {
    Rectangle { x: f64, y: f64 },
    Circle { radius: f64 },
    Outline(Vec<[f64; 2]>),
}

/// A layer of an element's material layer set (docs/adr/8071 §8; IFC 4.3 `IfcMaterialLayer`).
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// What it is (its `Name`).
    pub name: String,
    /// Its material's name; none: not given, which is no air gap, only not said (its `Material`).
    pub material: Option<String>,
    /// How thick it is, metres (its `LayerThickness`).
    pub thickness: f64,
    /// Its role in the set (its `Category`): IFC 4.3's own words, 'LoadBearing', 'Insulation', 'Inner finish' or
    /// 'Outer finish'; none, none of them.
    pub category: Option<&'static str>,
}

/// What the file's bodies are, its header's view definition (docs/adr/8071 §4; IFC 4.3, `IfcRelVoidsElement`): Design
/// Transfer writes each body whole and its openings' bodies as 'Body', which the reader takes out of their hosts; a
/// Reference View writes each body already cut (`quantities::cut`) and its openings as 'Reference', "not subtracted",
/// there "in addition to the hole in the Body shape representation of the voided element".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    DesignTransfer,
    Reference,
}

/// A grid (`IfcGrid`): its name, its storey (none: the building's, on every storey), its axes in two directions (U and
/// V: IFC 4.3 asks at least one of each) and its predefined type.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub id: Option<u128>,
    pub name: String,
    pub storey: Option<usize>,
    pub u: Vec<Axis>,
    pub v: Vec<Axis>,
    pub predefined: &'static str,
}

/// A grid's axis (`IfcGridAxis`, EK-6 Tablo 6.36): its tag (A, 1) and its line in plan, from `from` to `to`; an arc
/// through `through`, the point halfway along it.
#[derive(Clone, Debug, PartialEq)]
pub struct Axis {
    /// Its KentOS object's id (the grid's): not written, an axis has no GlobalId; what a missing tag names.
    pub id: Option<u128>,
    pub tag: String,
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub through: Option<[f64; 2]>,
}

/// A spatial zone (`IfcSpatialZone`): its footprint's rings between two heights over its storey's floor, its words, its
/// predefined type (`USERDEFINED` with its object type for an emsal zone) and its property sets.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub id: Option<u128>,
    pub name: String,
    pub long_name: Option<String>,
    pub description: Option<String>,
    pub object_type: Option<String>,
    pub predefined: &'static str,
    pub storey: usize,
    pub rings: Vec<Vec<[f64; 2]>>,
    pub bottom: f64,
    pub top: f64,
    pub psets: Vec<Pset>,
    /// Its body under a roof (docs/adr/8123), as its rooms' (docs/adr/8071 §11): its pieces up to the roof's underside;
    /// empty: its prism from its bottom to its top.
    pub body: Vec<Shape>,
    /// The emsal table's area for its storey and state (docs/adr/8125): what EK-9/10 compares the file's zones with.
    /// Not written to the file.
    pub table: Option<f64>,
}

impl Zone {
    /// Its body as written: its pieces under a roof, else its prism.
    pub fn shapes(&self) -> Vec<Shape> {
        if self.body.is_empty() {
            vec![Shape::Prism {
                rings: self.rings.clone(),
                bulges: Vec::new(),
                bottom: self.bottom,
                top: self.top,
            }]
        } else {
            self.body.clone()
        }
    }
}

/// A group of spaces (`IfcZone`): its words and its spaces, by index into [`Building::spaces`].
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub id: Option<u128>,
    pub name: String,
    pub long_name: Option<String>,
    pub object_type: Option<String>,
    pub spaces: Vec<usize>,
    pub psets: Vec<Pset>,
}

struct Writer {
    st: Step,
    body: usize,
    axis_up: usize,
    axis_x: usize,
    origin: usize,
}

impl Writer {
    fn id(&mut self, id: Option<u128>) -> String {
        match id {
            Some(n) => text(&guid(n)),
            None => self.st.gid(),
        }
    }

    fn opt(s: &Option<String>) -> String {
        s.as_deref().map_or("$".into(), text)
    }

    fn point3(&mut self, p: [f64; 3]) -> usize {
        self.st.add(format!(
            "IFCCARTESIANPOINT(({},{},{}))",
            real(p[0]),
            real(p[1]),
            real(p[2])
        ))
    }

    /// A placement at `z` over its parent's, unturned.
    fn placement(&mut self, parent: Option<usize>, z: f64) -> usize {
        let at = if z == 0.0 {
            self.origin
        } else {
            self.point3([0.0, 0.0, z])
        };
        let axes = self.st.add(format!(
            "IFCAXIS2PLACEMENT3D(#{at},#{},#{})",
            self.axis_up, self.axis_x
        ));
        let parent = parent.map_or("$".into(), |p| format!("#{p}"));
        self.st.add(format!("IFCLOCALPLACEMENT({parent},#{axes})"))
    }

    /// A ring's closed curve: an indexed curve of line and arc segments where an edge is an arc (docs/adr/8071 §1;
    /// `IfcArcIndex`: its start, its middle, its end), else a polyline, its first point again at its end.
    fn curve(&mut self, ring: &[[f64; 2]], bulges: Option<&[f64]>) -> usize {
        let n = ring.len();
        let at = |i: usize| Vec2::new(ring[i % n][0], ring[i % n][1]);
        let arc = |i: usize| {
            bulges
                .and_then(|b| b.get(i).copied())
                .filter(|&b| bulge_arc(at(i), at(i + 1), b).is_some())
        };
        if (0..n).any(|i| arc(i).is_some()) {
            let mut pts: Vec<[f64; 2]> = Vec::new();
            let mut segments: Vec<String> = Vec::new();
            let mut straight: Vec<usize> = Vec::new(); // the run of line indices not yet written
            for (i, &corner) in ring.iter().enumerate().take(n) {
                let start = pts.len() + 1;
                pts.push(corner);
                let bulge = arc(i);
                let end = if i + 1 == n {
                    1
                } else {
                    start + 1 + usize::from(bulge.is_some())
                };
                match bulge {
                    Some(b) => {
                        if straight.len() >= 2 {
                            segments.push(Self::line_index(&straight));
                        }
                        straight.clear();
                        let m = segment_mid(at(i), at(i + 1), b);
                        pts.push([m.x, m.y]);
                        segments.push(format!("IFCARCINDEX(({start},{},{end}))", start + 1));
                    }
                    None => {
                        if straight.is_empty() {
                            straight.push(start);
                        }
                        straight.push(end);
                    }
                }
            }
            if straight.len() >= 2 {
                segments.push(Self::line_index(&straight));
            }
            let coords: Vec<String> = pts
                .iter()
                .map(|p| format!("({},{})", real(p[0]), real(p[1])))
                .collect();
            let list = self
                .st
                .add(format!("IFCCARTESIANPOINTLIST2D(({}),$)", coords.join(",")));
            return self.st.add(format!(
                "IFCINDEXEDPOLYCURVE(#{list},({}),.F.)",
                segments.join(",")
            ));
        }
        let mut pts: Vec<usize> = ring
            .iter()
            .map(|p| {
                self.st.add(format!(
                    "IFCCARTESIANPOINT(({},{}))",
                    real(p[0]),
                    real(p[1])
                ))
            })
            .collect();
        pts.push(pts[0]);
        self.st.add(format!("IFCPOLYLINE(({}))", Step::refs(&pts)))
    }

    /// A run of straight edges as one segment of an indexed curve.
    fn line_index(run: &[usize]) -> String {
        let list: Vec<String> = run.iter().map(|i| i.to_string()).collect();
        format!("IFCLINEINDEX(({}))", list.join(","))
    }

    /// A shape's items: one extrusion an outer ring (with its holes), or a face set.
    fn items(&mut self, shape: &Shape) -> Vec<usize> {
        match shape {
            Shape::Prism {
                rings,
                bulges,
                bottom,
                top,
            } => {
                // Which ring is in which by the arcs' own outline, not their chords; a ring of two points and two
                // arcs (a circle) is a ring.
                let all = flat_rings(rings, bulges);
                let kept: Vec<usize> = (0..rings.len()).filter(|&i| all[i].len() >= 3).collect();
                let owned: Vec<Vec<[f64; 2]>> = kept.iter().map(|&i| rings[i].clone()).collect();
                let arcs: Vec<Vec<f64>> = kept
                    .iter()
                    .map(|&i| bulges.get(i).cloned().unwrap_or_default())
                    .collect();
                let flat: Vec<Vec<[f64; 2]>> = kept.iter().map(|&i| all[i].clone()).collect();
                let mut out = Vec::new();
                for (outer, holes) in nest(&flat) {
                    let o = self.curve(&owned[outer], Some(&arcs[outer]));
                    let profile = if holes.is_empty() {
                        self.st
                            .add(format!("IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,$,#{o})"))
                    } else {
                        let inner: Vec<usize> = holes
                            .iter()
                            .map(|&h| self.curve(&owned[h], Some(&arcs[h])))
                            .collect();
                        self.st.add(format!(
                            "IFCARBITRARYPROFILEDEFWITHVOIDS(.AREA.,$,#{o},({}))",
                            Step::refs(&inner)
                        ))
                    };
                    let at = self.point3([0.0, 0.0, *bottom]);
                    let position = self.st.add(format!("IFCAXIS2PLACEMENT3D(#{at},$,$)"));
                    let depth = (top - bottom).max(1e-6);
                    out.push(self.st.add(format!(
                        "IFCEXTRUDEDAREASOLID(#{profile},#{position},#{},{})",
                        self.axis_up,
                        real(depth)
                    )));
                }
                out
            }
            Shape::Faces { vertices, faces } => {
                let coords: Vec<String> = vertices
                    .iter()
                    .map(|p| format!("({},{},{})", real(p[0]), real(p[1]), real(p[2])))
                    .collect();
                let list = self
                    .st
                    .add(format!("IFCCARTESIANPOINTLIST3D(({}),$)", coords.join(",")));
                let faces: Vec<usize> = faces
                    .iter()
                    .filter(|f| f.len() >= 3)
                    .map(|f| {
                        let idx: Vec<String> = f.iter().map(|i| (i + 1).to_string()).collect();
                        self.st
                            .add(format!("IFCINDEXEDPOLYGONALFACE(({}))", idx.join(",")))
                    })
                    .collect();
                vec![self.st.add(format!(
                    "IFCPOLYGONALFACESET(#{list},.T.,({}),$)",
                    Step::refs(&faces)
                ))]
            }
        }
    }

    /// A prism as closed sets of indexed faces (docs/adr/8133), for a body that has faces too. Each outer ring with the
    /// holes it holds (nested as [`Self::items`] nests them, arcs as their polygons, [`flat_rings`]): the top with the
    /// holes as its voids, the bottom the other way round, the sides outward (an outer ring counterclockwise from above,
    /// a hole clockwise).
    fn prism_faces(
        &mut self,
        rings: &[Vec<[f64; 2]>],
        bulges: &[Vec<f64>],
        bottom: f64,
        top: f64,
    ) -> Vec<usize> {
        let flat: Vec<Vec<[f64; 2]>> = flat_rings(rings, bulges)
            .into_iter()
            .filter(|r| r.len() >= 3)
            .collect();
        let turned = |r: &[[f64; 2]], ccw: bool| -> Vec<[f64; 2]> {
            let twice: f64 = 2.0 * kentos_geometry_core::geometry::ring_area(r);
            if (twice > 0.0) == ccw {
                r.to_vec()
            } else {
                r.iter().rev().copied().collect()
            }
        };
        let mut out = Vec::new();
        for (outer, holes) in nest(&flat) {
            let loops: Vec<Vec<[f64; 2]>> = std::iter::once(turned(&flat[outer], true))
                .chain(holes.iter().map(|&h| turned(&flat[h], false)))
                .collect();
            // Each loop's corners at the top, then at the bottom.
            let mut coords: Vec<String> = Vec::new();
            let mut starts = Vec::new();
            for l in &loops {
                starts.push(coords.len());
                for z in [top, bottom] {
                    coords.extend(
                        l.iter()
                            .map(|p| format!("({},{},{})", real(p[0]), real(p[1]), real(z))),
                    );
                }
            }
            let list = self
                .st
                .add(format!("IFCCARTESIANPOINTLIST3D(({}),$)", coords.join(",")));
            let at = |k: usize, i: usize, low: bool| {
                starts[k] + if low { loops[k].len() } else { 0 } + i + 1
            };
            let words = |idx: &[usize]| {
                idx.iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let mut faces = Vec::new();
            for low in [false, true] {
                let ring = |k: usize| -> Vec<usize> {
                    let idx: Vec<usize> = (0..loops[k].len()).map(|i| at(k, i, low)).collect();
                    if low {
                        idx.into_iter().rev().collect()
                    } else {
                        idx
                    }
                };
                let face = if loops.len() == 1 {
                    format!("IFCINDEXEDPOLYGONALFACE(({}))", words(&ring(0)))
                } else {
                    let inner: Vec<String> = (1..loops.len())
                        .map(|k| format!("({})", words(&ring(k))))
                        .collect();
                    format!(
                        "IFCINDEXEDPOLYGONALFACEWITHVOIDS(({}),({}))",
                        words(&ring(0)),
                        inner.join(",")
                    )
                };
                faces.push(self.st.add(face));
            }
            for (k, l) in loops.iter().enumerate() {
                for i in 0..l.len() {
                    let j = (i + 1) % l.len();
                    let side = [
                        at(k, i, false),
                        at(k, i, true),
                        at(k, j, true),
                        at(k, j, false),
                    ];
                    faces.push(
                        self.st
                            .add(format!("IFCINDEXEDPOLYGONALFACE(({}))", words(&side))),
                    );
                }
            }
            out.push(self.st.add(format!(
                "IFCPOLYGONALFACESET(#{list},.T.,({}),$)",
                Step::refs(&faces)
            )));
        }
        out
    }

    /// A product's body: its shapes' items in one representation.
    fn body(&mut self, shapes: &[Shape]) -> Option<usize> {
        self.shape("Body", shapes)
    }

    /// A product's shape: its shapes' items in one representation named `identifier` ('Body', or an opening's
    /// 'Reference' in a Reference View).
    fn shape(&mut self, identifier: &str, shapes: &[Shape]) -> Option<usize> {
        let mut items = Vec::new();
        let faces = shapes.iter().any(|s| matches!(s, Shape::Faces { .. }));
        for s in shapes {
            match s {
                // A body with faces is a tessellation throughout: its prisms closed face sets too, IFC's
                // representation types not mixing (a ramp's landings beside its sloped runs, docs/adr/8133).
                Shape::Prism {
                    rings,
                    bulges,
                    bottom,
                    top,
                } if faces => {
                    items.extend(self.prism_faces(rings, bulges, *bottom, *top));
                }
                _ => items.extend(self.items(s)),
            }
        }
        if items.is_empty() {
            return None;
        }
        let kind = if faces { "Tessellation" } else { "SweptSolid" };
        let rep = self.st.add(format!(
            "IFCSHAPEREPRESENTATION(#{},'{identifier}','{kind}',({}))",
            self.body,
            Step::refs(&items)
        ));
        Some(
            self.st
                .add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))")),
        )
    }

    fn psets(&mut self, object: usize, psets: &[Pset], qtos: &[Qto]) {
        for p in psets.iter().filter(|p| !p.props.is_empty()) {
            let props: Vec<usize> = p
                .props
                .iter()
                .map(|(n, v)| match v {
                    Value::Labels(_) => self.st.add(format!(
                        "IFCPROPERTYLISTVALUE({},$,{},$)",
                        text(n),
                        v.step()
                    )),
                    _ => self.st.add(format!(
                        "IFCPROPERTYSINGLEVALUE({},$,{},$)",
                        text(n),
                        v.step()
                    )),
                })
                .collect();
            let g = self.st.derived("pset", &[object], &p.name);
            let set = self.st.add(format!(
                "IFCPROPERTYSET({g},$,{},$,({}))",
                text(&p.name),
                Step::refs(&props)
            ));
            let g = self.st.derived("pset-of", &[object], &p.name);
            self.st.add(format!(
                "IFCRELDEFINESBYPROPERTIES({g},$,$,$,(#{object}),#{set})"
            ));
        }
        for q in qtos.iter().filter(|q| !q.quantities.is_empty()) {
            let items: Vec<usize> = q
                .quantities
                .iter()
                .map(|(n, v)| {
                    let body = match v {
                        Value::Area(a) => {
                            format!("IFCQUANTITYAREA({},$,$,{},$)", text(n), real(*a))
                        }
                        Value::Volume(a) => {
                            format!("IFCQUANTITYVOLUME({},$,$,{},$)", text(n), real(*a))
                        }
                        Value::Count(c) => format!("IFCQUANTITYCOUNT({},$,$,{}.,$)", text(n), c),
                        other => {
                            let v = match other {
                                Value::Length(l) | Value::Real(l) | Value::Ratio(l) => *l,
                                _ => 0.0,
                            };
                            format!("IFCQUANTITYLENGTH({},$,$,{},$)", text(n), real(v))
                        }
                    };
                    self.st.add(body)
                })
                .collect();
            let g = self.st.derived("qto", &[object], &q.name);
            let set = self.st.add(format!(
                "IFCELEMENTQUANTITY({g},$,{},$,$,({}))",
                text(&q.name),
                Step::refs(&items)
            ));
            let g = self.st.derived("qto-of", &[object], &q.name);
            self.st.add(format!(
                "IFCRELDEFINESBYPROPERTIES({g},$,$,$,(#{object}),#{set})"
            ));
        }
    }

    fn address(&mut self, a: &Option<Address>) -> String {
        let Some(a) = a else {
            return "$".into();
        };
        let lines = if a.lines.is_empty() {
            "$".into()
        } else {
            format!(
                "({})",
                a.lines
                    .iter()
                    .map(|l| text(l))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        let n = self.st.add(format!(
            "IFCPOSTALADDRESS($,$,$,$,{lines},{},{},{},{},{})",
            Self::opt(&a.postal_box),
            Self::opt(&a.town),
            Self::opt(&a.region),
            Self::opt(&a.postal_code),
            Self::opt(&a.country)
        ));
        format!("#{n}")
    }
}

/// The file: KentOS's building as IFC 4.3.
pub fn write(b: &Building) -> String {
    let mut st = Step::new(format!("{}|{}", b.file, b.stamp));
    // The derived parts' keys within this building (docs/adr/8117): its own file shares only the project and the site.
    st.scope = b.building.id.map(crate::step::guid).unwrap_or_default();
    let length = st.add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)");
    let area = st.add("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)");
    let volume = st.add("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)");
    let angle = st.add("IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.)");
    // The kilogram only where a mass is written (a lift's rated load): a file without one stays as it was.
    let massive = b.elements.iter().any(|e| {
        e.psets
            .iter()
            .any(|p| p.props.iter().any(|(_, v)| matches!(v, Value::Mass(_))))
    });
    let units = if massive {
        let mass = st.add("IFCSIUNIT(*,.MASSUNIT.,.KILO.,.GRAM.)");
        st.add(format!(
            "IFCUNITASSIGNMENT((#{length},#{area},#{volume},#{angle},#{mass}))"
        ))
    } else {
        st.add(format!(
            "IFCUNITASSIGNMENT((#{length},#{area},#{volume},#{angle}))"
        ))
    };
    let origin = st.add("IFCCARTESIANPOINT((0.,0.,0.))");
    let axis_up = st.add("IFCDIRECTION((0.,0.,1.))");
    let axis_x = st.add("IFCDIRECTION((1.,0.,0.))");
    let world = st.add(format!(
        "IFCAXIS2PLACEMENT3D(#{origin},#{axis_up},#{axis_x})"
    ));
    // True north as a direction in the model's plane (EK-7 Tablo 7.8); `$`, IFC's default up the y axis, never
    // written in its place when it is not known.
    let north = match b.true_north {
        Some([x, y]) => format!(
            "#{}",
            st.add(format!(
                "IFCDIRECTION(({},{}))",
                crate::step::real(x),
                crate::step::real(y)
            ))
        ),
        None => "$".to_owned(),
    };
    let model = st.add(format!(
        "IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#{world},{north})"
    ));
    let body = st.add(format!(
        "IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Body','Model',*,*,*,*,#{model},$,.MODEL_VIEW.,$)"
    ));
    let mut w = Writer {
        st,
        body,
        axis_up,
        axis_x,
        origin,
    };
    if let Some(crs) = &b.crs {
        crate::crs::write(&mut w.st, crs, model, length);
    }
    // The project.
    let g = w.id(b.project.id);
    let project = w.st.add(format!(
        "IFCPROJECT({g},$,{},{},{},{},{},(#{model}),#{units})",
        text(&b.project.name),
        Writer::opt(&b.project.description),
        Writer::opt(&b.project.object_type),
        Writer::opt(&b.project.long_name),
        Writer::opt(&b.phase)
    ));
    w.psets(project, &b.project.psets, &b.project.qtos);
    // Those who act on it (EK-7): person, organisation, role, assigned to the project. The role is the person's and
    // the organisation's too: EK-7 Tablo 7.2 and 7.4 make their `Roles` mandatory (docs/adr/8074 §3).
    for a in &b.actors {
        let role = w.st.add(format!(
            "IFCACTORROLE(.{}.,$,{})",
            a.role,
            Writer::opt(&a.role_description)
        ));
        let person = w.st.add(format!(
            "IFCPERSON({},{},{},$,$,$,(#{role}),$)",
            Writer::opt(&a.identification),
            Writer::opt(&a.family),
            Writer::opt(&a.given)
        ));
        let who = match &a.organization {
            Some(o) => {
                let address = w.address(&o.address);
                let addresses = if address == "$" {
                    "$".to_owned()
                } else {
                    format!("({address})")
                };
                let org = w.st.add(format!(
                    "IFCORGANIZATION({},{},$,(#{role}),{addresses})",
                    Writer::opt(&o.identification),
                    text(&o.name)
                ));
                w.st.add(format!(
                    "IFCPERSONANDORGANIZATION(#{person},#{org},(#{role}))"
                ))
            }
            None => person,
        };
        let named = |o: &Option<String>| o.clone().unwrap_or_default();
        let key = format!(
            "{}|{}|{}|{}|{}",
            a.role,
            named(&a.identification),
            named(&a.family),
            named(&a.given),
            a.organization.as_ref().map_or("", |o| o.name.as_str())
        );
        let g = w.st.derived("actor", &[project], &key);
        let actor = w.st.add(format!("IFCACTOR({g},$,$,$,$,#{who})"));
        let g = w.st.derived("actor-of", &[project], &key);
        w.st.add(format!(
            "IFCRELASSIGNSTOACTOR({g},$,$,$,(#{project}),$,#{actor},#{role})"
        ));
    }
    // The site, the building and the storeys.
    let site_place = w.placement(None, 0.0);
    let g = w.id(b.site.id);
    let site_address = w.address(&b.site.address);
    let site = w.st.add(format!(
        "IFCSITE({g},$,{},{},{},#{site_place},$,{},.ELEMENT.,$,$,{},$,{site_address})",
        text(&b.site.name),
        Writer::opt(&b.site.description),
        Writer::opt(&b.site.object_type),
        Writer::opt(&b.site.long_name),
        b.site_elevation.map_or("$".into(), real)
    ));
    w.psets(site, &b.site.psets, &b.site.qtos);
    let building_place = w.placement(Some(site_place), b.zero);
    let g = w.id(b.building.id);
    let building_address = w.address(&b.building.address);
    let building = w.st.add(format!(
        "IFCBUILDING({g},$,{},{},{},#{building_place},$,{},.ELEMENT.,$,$,{building_address})",
        text(&b.building.name),
        Writer::opt(&b.building.description),
        Writer::opt(&b.building.object_type),
        Writer::opt(&b.building.long_name)
    ));
    w.psets(building, &b.building.psets, &b.building.qtos);
    let mut storeys = Vec::new();
    let mut storey_places = Vec::new();
    for s in &b.storeys {
        let place = w.placement(Some(building_place), s.elevation);
        let g = w.id(s.id);
        let n = w.st.add(format!(
            "IFCBUILDINGSTOREY({g},$,{},$,$,#{place},$,{},.ELEMENT.,{})",
            text(&s.name),
            Writer::opt(&s.long_name),
            real(s.elevation)
        ));
        w.psets(n, &s.psets, &s.qtos);
        storeys.push(n);
        storey_places.push(place);
    }
    let g = w.st.derived("aggregates", &[project, site], "");
    w.st.add(format!("IFCRELAGGREGATES({g},$,$,$,#{project},(#{site}))"));
    let g = w.st.derived("aggregates", &[site, building], "");
    w.st.add(format!("IFCRELAGGREGATES({g},$,$,$,#{site},(#{building}))"));
    if !storeys.is_empty() {
        let g = w.st.derived("aggregates", &[building], "storeys");
        w.st.add(format!(
            "IFCRELAGGREGATES({g},$,$,$,#{building},({}))",
            Step::refs(&storeys)
        ));
    }
    // The elements on their storeys.
    let mut footprint_context = None;
    let mut footprint = |w: &mut Writer| {
        *footprint_context.get_or_insert_with(|| {
        w.st.add(format!(
            "IFCGEOMETRICREPRESENTATIONSUBCONTEXT('FootPrint','Model',*,*,*,*,#{model},$,.PLAN_VIEW.,$)"
        ))
    })
    };
    let mut contained: Vec<Vec<usize>> = vec![Vec::new(); b.storeys.len()];
    let mut products = Vec::new();
    let mut materials: Vec<(String, Vec<usize>)> = Vec::new();
    // An element's material layer set (docs/adr/8071 §8), by its index.
    let mut sets: Vec<(usize, usize)> = Vec::new();
    for (i, e) in b.elements.iter().enumerate() {
        let Some(&parent) = storey_places.get(e.storey) else {
            products.push(0);
            continue;
        };
        let plan = e.id.and_then(|id| b.fixture_plans.get(&id));
        let place = w.placement(Some(parent), plan.map_or(0.0, |(_, elevation)| *elevation));
        // A Reference View's body is already cut (docs/adr/8071 §4).
        let cut;
        let shapes: &[Shape] = match b.view {
            View::DesignTransfer => &e.shapes,
            View::Reference => {
                let hosted: Vec<&Opening> = b
                    .openings
                    .iter()
                    .filter(|o| o.host == i && o.ring.len() >= 2)
                    .collect();
                cut = crate::quantities::cut(&e.shapes, &hosted);
                &cut
            }
        };
        let shape = w
            .body(shapes)
            .or_else(|| {
                let (ring, _) = plan?;
                if ring.len() < 3 {
                    return None;
                }
                let context = footprint(&mut w);
                let curve = w.curve(ring, None);
                let rep = w.st.add(format!(
                    "IFCSHAPEREPRESENTATION(#{context},'FootPrint','Curve2D',(#{curve}))"
                ));
                Some(w.st.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))")))
            })
            .map_or("$".into(), |s| format!("#{s}"));
        let g = w.id(e.id);
        let head = format!(
            "{g},$,{},{},{},#{place},{shape},{}",
            text(&e.name),
            Writer::opt(&e.description),
            Writer::opt(&e.object_type),
            Writer::opt(&e.tag)
        );
        let n = match (e.class, e.overall) {
            (Class::Door, overall) => {
                let (h, wd) =
                    overall.map_or(("$".into(), "$".into()), |(h, wd)| (real(h), real(wd)));
                w.st.add(format!("IFCDOOR({head},{h},{wd},.{}.,$,$)", e.predefined))
            }
            (Class::Window, overall) => {
                let (h, wd) =
                    overall.map_or(("$".into(), "$".into()), |(h, wd)| (real(h), real(wd)));
                w.st.add(format!("IFCWINDOW({head},{h},{wd},.{}.,$,$)", e.predefined))
            }
            (c, _) => {
                w.st.add(format!("{}({head},.{}.)", c.entity(), e.predefined))
            }
        };
        w.psets(n, &e.psets, &e.qtos);
        if b.layer_sets.iter().any(|(k, ..)| *k == i) {
            sets.push((i, n));
        } else if let Some(m) = &e.material {
            match materials.iter_mut().find(|(name, _)| name == m) {
                Some((_, list)) => list.push(n),
                None => materials.push((m.clone(), vec![n])),
            }
        }
        // A part is in its whole's aggregation, not on a storey of its own (IFC 4.3: a decomposed element's parts).
        if e.part_of.is_none() {
            contained[e.storey].push(n);
        }
        products.push(n);
    }
    // The wholes and their parts (a curtain wall's mullions and transoms).
    let mut wholes: Vec<(usize, Vec<usize>)> = Vec::new();
    for (k, e) in b.elements.iter().enumerate() {
        let Some(whole) = e.part_of else { continue };
        let (Some(&part), Some(&parent)) = (products.get(k), products.get(whole)) else {
            continue;
        };
        if part == 0 || parent == 0 {
            continue;
        }
        match wholes.iter_mut().find(|(p, _)| *p == parent) {
            Some((_, list)) => list.push(part),
            None => wholes.push((parent, vec![part])),
        }
    }
    for (parent, parts) in &wholes {
        let g = w.st.derived("aggregates", &[*parent], "parts");
        w.st.add(format!(
            "IFCRELAGGREGATES({g},$,$,$,#{parent},({}))",
            Step::refs(parts)
        ));
    }
    // The openings: each voids its wall, a door or a window fills it.
    for o in &b.openings {
        let (Some(&host), Some(host_el)) = (products.get(o.host), b.elements.get(o.host)) else {
            continue;
        };
        if host == 0 {
            continue;
        }
        let Some(&parent) = storey_places.get(host_el.storey) else {
            continue;
        };
        let place = w.placement(Some(parent), 0.0);
        let identifier = match b.view {
            View::DesignTransfer => "Body",
            View::Reference => "Reference",
        };
        let shape = w
            .shape(
                identifier,
                &[Shape::Prism {
                    rings: vec![o.ring.clone()],
                    bulges: vec![o.bulges.clone()],
                    bottom: o.bottom,
                    top: o.top,
                }],
            )
            .map_or("$".into(), |s| format!("#{s}"));
        let g = w.id(o.id);
        let opening = w.st.add(format!(
            "IFCOPENINGELEMENT({g},$,{},$,$,#{place},{shape},$,.{}.)",
            text(&o.name),
            o.predefined
        ));
        let g = w.st.derived("voids", &[opening], "");
        w.st.add(format!("IFCRELVOIDSELEMENT({g},$,$,$,#{host},#{opening})"));
        if let Some(f) = o
            .filler
            .and_then(|f| products.get(f).copied())
            .filter(|f| *f != 0)
        {
            let g = w.st.derived("fills", &[opening], "");
            w.st.add(format!("IFCRELFILLSELEMENT({g},$,$,$,#{opening},#{f})"));
        }
    }
    // The spaces on their storeys.
    let mut space_ids: Vec<Option<usize>> = Vec::with_capacity(b.spaces.len());
    for s in &b.spaces {
        let Some(&parent) = storey_places.get(s.storey) else {
            space_ids.push(None);
            continue;
        };
        let place = w.placement(Some(parent), 0.0);
        let shape = w.body(&s.shapes()).map_or("$".into(), |x| format!("#{x}"));
        let g = w.id(s.id);
        let n = w.st.add(format!(
            "IFCSPACE({g},$,{},$,$,#{place},{shape},{},.ELEMENT.,.{}.,$)",
            text(&s.name),
            Writer::opt(&s.long_name),
            s.predefined
        ));
        w.psets(n, &s.psets, &s.qtos);
        space_ids.push(Some(n));
        // A space is part of its storey (IfcRelAggregates), not contained in it.
        let g = w.st.derived("aggregates", &[n], "space");
        w.st.add(format!(
            "IFCRELAGGREGATES({g},$,$,$,#{},(#{n}))",
            storeys[s.storey]
        ));
    }
    // The spatial zones, each referenced in its storey (IfcRelReferencedInSpatialStructure: a zone is no part of the
    // spatial decomposition; IFC 4.3).
    for z in &b.zones {
        let Some(&parent) = storey_places.get(z.storey) else {
            continue;
        };
        let place = w.placement(Some(parent), 0.0);
        let shape = w.body(&z.shapes()).map_or("$".into(), |x| format!("#{x}"));
        let g = w.id(z.id);
        let n = w.st.add(format!(
            "IFCSPATIALZONE({g},$,{},{},{},#{place},{shape},{},.{}.)",
            text(&z.name),
            Writer::opt(&z.description),
            Writer::opt(&z.object_type),
            Writer::opt(&z.long_name),
            z.predefined
        ));
        w.psets(n, &z.psets, &[]);
        let g = w.st.derived("referenced", &[n], "");
        w.st.add(format!(
            "IFCRELREFERENCEDINSPATIALSTRUCTURE({g},$,$,$,(#{n}),#{})",
            storeys[z.storey]
        ));
    }
    // The groups: each its spaces (IfcRelAssignsToGroup); a group with none of its spaces written is left out.
    for gr in &b.groups {
        let members: Vec<usize> = gr
            .spaces
            .iter()
            .filter_map(|i| space_ids.get(*i).copied().flatten())
            .collect();
        if members.is_empty() {
            continue;
        }
        let g = w.id(gr.id);
        let z = w.st.add(format!(
            "IFCZONE({g},$,{},$,{},{})",
            text(&gr.name),
            Writer::opt(&gr.object_type),
            Writer::opt(&gr.long_name)
        ));
        w.psets(z, &gr.psets, &[]);
        let g = w.st.derived("assigns", &[z], "");
        w.st.add(format!(
            "IFCRELASSIGNSTOGROUP({g},$,$,$,({}),$,#{z})",
            Step::refs(&members)
        ));
    }
    // The rooms' coverings (docs/adr/8127): each room with the coverings that face it, beside their storey's containment.
    for (s, covers) in &b.covers {
        let Some(space) = space_ids.get(*s).copied().flatten() else {
            continue;
        };
        let list: Vec<usize> = covers
            .iter()
            .filter_map(|k| products.get(*k).copied())
            .filter(|&n| n != 0)
            .collect();
        if list.is_empty() {
            continue;
        }
        let g = w.st.derived("covers", &[space], "");
        w.st.add(format!(
            "IFCRELCOVERSSPACES({g},$,$,$,#{space},({}))",
            Step::refs(&list)
        ));
    }
    // The grids (EK-6 Tablo 6.36; docs/adr/8070 §4, 8169): each axis its tag and its curve, the grid's footprint their
    // curves. A grid on a storey is its storey's, else the building's.
    let mut in_building = Vec::new();
    for grid in b
        .grids
        .iter()
        .filter(|g| !g.u.is_empty() && !g.v.is_empty())
    {
        let context = footprint(&mut w);
        let parent = grid
            .storey
            .and_then(|s| storey_places.get(s).copied())
            .unwrap_or(building_place);
        let place = w.placement(Some(parent), 0.0);
        let mut curves = Vec::new();
        // Each axis its tag and its curve as IFC 4.3's grid footprint applies them (docs/adr/8169): a straight one a
        // polyline; an arc its circle trimmed at its ends, by the points (the master) and by their angles round its
        // centre (radians, the file's plane angle unit), along the circle when it runs counter-clockwise.
        let mut axes = |w: &mut Writer, list: &[Axis]| -> Vec<usize> {
            list.iter()
                .map(|a| {
                    let point = |w: &mut Writer, p: [f64; 2]| {
                        w.st.add(format!("IFCCARTESIANPOINT(({},{}))", real(p[0]), real(p[1])))
                    };
                    let (from, to) = (point(w, a.from), point(w, a.to));
                    let curve = match a.through.and_then(|m| circle(a.from, m, a.to)) {
                        Some((c, r, ccw)) => {
                            let centre = point(w, c);
                            let place = w.st.add(format!("IFCAXIS2PLACEMENT2D(#{centre},$)"));
                            let base = w.st.add(format!("IFCCIRCLE(#{place},{})", real(r)));
                            let angle = |p: [f64; 2]| {
                                let t = crate::math::atan2(p[1] - c[1], p[0] - c[0]);
                                real(if t < 0.0 { t + std::f64::consts::TAU } else { t })
                            };
                            w.st.add(format!(
                                "IFCTRIMMEDCURVE(#{base},(#{from},IFCPARAMETERVALUE({})),(#{to},IFCPARAMETERVALUE({})),\
                                 {},.CARTESIAN.)",
                                angle(a.from),
                                angle(a.to),
                                if ccw { ".T." } else { ".F." }
                            ))
                        }
                        None => w.st.add(format!("IFCPOLYLINE((#{from},#{to}))")),
                    };
                    curves.push(curve);
                    w.st.add(format!("IFCGRIDAXIS({},#{curve},.T.)", text(&a.tag)))
                })
                .collect()
        };
        let u = axes(&mut w, &grid.u);
        let v = axes(&mut w, &grid.v);
        let set =
            w.st.add(format!("IFCGEOMETRICCURVESET(({}))", Step::refs(&curves)));
        let rep = w.st.add(format!(
            "IFCSHAPEREPRESENTATION(#{context},'FootPrint','GeometricCurveSet',(#{set}))"
        ));
        let shape = w.st.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"));
        let g = w.id(grid.id);
        let n = w.st.add(format!(
            "IFCGRID({g},$,{},$,$,#{place},#{shape},({}),({}),$,.{}.)",
            text(&grid.name),
            Step::refs(&u),
            Step::refs(&v),
            grid.predefined
        ));
        match grid.storey {
            Some(s) if s < contained.len() => contained[s].push(n),
            _ => in_building.push(n),
        }
    }
    for (i, list) in contained.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
        let g = w.st.derived("contained", &[storeys[i]], "");
        w.st.add(format!(
            "IFCRELCONTAINEDINSPATIALSTRUCTURE({g},$,$,$,({}),#{})",
            Step::refs(list),
            storeys[i]
        ));
    }
    if !in_building.is_empty() {
        let g = w.st.derived("contained", &[building], "");
        w.st.add(format!(
            "IFCRELCONTAINEDINSPATIALSTRUCTURE({g},$,$,$,({}),#{building})",
            Step::refs(&in_building)
        ));
    }
    // The storeys an element rises into over its own (docs/adr/8168; IFC 4.3: contained in one, referenced in the
    // others it spans): a wall, a column, a curtain wall, a post, a stair, a ramp, a railing, an elevator or a chimney
    // whose body's top stands more than 1 mm over a higher storey's floor. Only upwards: a storey's walls and columns
    // stand on the structure, under its finished floor by its build-up (docs/adr/8040 §2), and do not span the storey
    // under it.
    let mut spanned: Vec<Vec<usize>> = vec![Vec::new(); b.storeys.len()];
    for (i, e) in b.elements.iter().enumerate() {
        let n = products.get(i).copied().unwrap_or(0);
        if n == 0 || e.part_of.is_some() || e.storey >= b.storeys.len() || !spans_storeys(e.class) {
            continue;
        }
        let Some((_, hi)) = height_range(&e.shapes) else {
            continue;
        };
        let floor = b.storeys[e.storey].elevation;
        let top = floor + hi;
        for (j, s) in b.storeys.iter().enumerate() {
            if j != e.storey && s.elevation > floor + 1e-9 && top - s.elevation > SPAN {
                spanned[j].push(n);
            }
        }
    }
    for (j, list) in spanned.iter().enumerate().filter(|(_, l)| !l.is_empty()) {
        let g = w.st.derived("spans", &[storeys[j]], "");
        w.st.add(format!(
            "IFCRELREFERENCEDINSPATIALSTRUCTURE({g},$,$,$,({}),#{})",
            Step::refs(list),
            storeys[j]
        ));
    }
    // The survey points (docs/adr/8124; EK-7 Tablo 7.9): each an `IfcAnnotation` SURVEY in the site, a point; its name
    // its mark, its description its source.
    if !b.surveys.is_empty() {
        let context = w.st.add(format!(
            "IFCGEOMETRICREPRESENTATIONSUBCONTEXT('Annotation','Model',*,*,*,*,#{model},$,.MODEL_VIEW.,$)"
        ));
        let mut points = Vec::new();
        for s in &b.surveys {
            let place = w.placement(Some(site_place), 0.0);
            let p = w.point3(s.at);
            let rep = w.st.add(format!(
                "IFCSHAPEREPRESENTATION(#{context},'Annotation','Point',(#{p}))"
            ));
            let shape = w.st.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"));
            let g = w.id(Some(s.id));
            points.push(w.st.add(format!(
                "IFCANNOTATION({g},$,{},{},$,#{place},#{shape},.SURVEY.)",
                text(&s.name),
                text(&s.description)
            )));
        }
        let g = w.st.derived("contained", &[site], "survey");
        w.st.add(format!(
            "IFCRELCONTAINEDINSPATIALSTRUCTURE({g},$,$,$,({}),#{site})",
            Step::refs(&points)
        ));
    }
    let mut material_ids: Vec<(String, usize)> = Vec::new();
    for (name, list) in &materials {
        let m = w.st.add(format!("IFCMATERIAL({},$,$)", text(name)));
        material_ids.push((name.clone(), m));
        let g = w.st.derived("material", &[building], name);
        w.st.add(format!(
            "IFCRELASSOCIATESMATERIAL({g},$,$,$,({}),#{m})",
            Step::refs(list)
        ));
    }
    // The layered elements' sets (docs/adr/8071 §8): a material for each name once, a layer for each with its thickness,
    // its name and its role; a layer's material not given stays unsaid. A set the same as another (its name and layers)
    // is written once and shared (docs/adr/8105: a wall style's type and its walls).
    let mut written_sets: Vec<((String, Vec<Layer>), usize)> = Vec::new();
    let mut set_of = |w: &mut Writer,
                      name: &str,
                      layers: &[Layer],
                      material_ids: &mut Vec<(String, usize)>|
     -> usize {
        if let Some((_, id)) = written_sets
            .iter()
            .find(|((n, l), _)| n == name && l.as_slice() == layers)
        {
            return *id;
        }
        let refs: Vec<usize> = layers
            .iter()
            .map(|l| {
                let material = match &l.material {
                    Some(m) => match material_ids.iter().find(|(x, _)| x == m) {
                        Some((_, id)) => format!("#{id}"),
                        None => {
                            let id = w.st.add(format!("IFCMATERIAL({},$,$)", text(m)));
                            material_ids.push((m.clone(), id));
                            format!("#{id}")
                        }
                    },
                    None => "$".to_owned(),
                };
                let category = l.category.map_or_else(|| "$".to_owned(), text);
                w.st.add(format!(
                    "IFCMATERIALLAYER({material},{},$,{},$,{category},$)",
                    real(l.thickness),
                    text(&l.name)
                ))
            })
            .collect();
        let set = w.st.add(format!(
            "IFCMATERIALLAYERSET(({}),{},$)",
            Step::refs(&refs),
            text(name)
        ));
        written_sets.push(((name.to_owned(), layers.to_vec()), set));
        set
    };
    let mut by_set: Vec<(usize, String, Vec<usize>)> = Vec::new();
    // The elements laid from their top (docs/adr/8166): by their set and their top, one usage each.
    let mut by_usage: Vec<(usize, f64, String, Vec<usize>)> = Vec::new();
    for (i, n) in sets {
        let Some((_, name, layers)) = b.layer_sets.iter().find(|(k, ..)| *k == i) else {
            continue;
        };
        let set = set_of(&mut w, name, layers, &mut material_ids);
        let key = format!("{name}|{layers:?}");
        if let Some(&(_, top)) = b.layer_usages.iter().find(|(k, _)| *k == i) {
            match by_usage
                .iter_mut()
                .find(|(s, t, ..)| *s == set && t.to_bits() == top.to_bits())
            {
                Some((.., list)) => list.push(n),
                None => by_usage.push((set, top, key, vec![n])),
            }
            continue;
        }
        match by_set.iter_mut().find(|(s, ..)| *s == set) {
            Some((_, _, list)) => list.push(n),
            None => by_set.push((set, key, vec![n])),
        }
    }
    for (set, key, list) in &by_set {
        let g = w.st.derived("layer-set", &[building], key);
        w.st.add(format!(
            "IFCRELASSOCIATESMATERIAL({g},$,$,$,({}),#{set})",
            Step::refs(list)
        ));
    }
    for (set, top, key, list) in &by_usage {
        let usage = w.st.add(format!(
            "IFCMATERIALLAYERSETUSAGE(#{set},.AXIS3.,.NEGATIVE.,{},$)",
            real(*top)
        ));
        let g =
            w.st.derived("layer-usage", &[building], &format!("{key}|{top}"));
        w.st.add(format!(
            "IFCRELASSOCIATESMATERIAL({g},$,$,$,({}),#{usage})",
            Step::refs(list)
        ));
    }
    // The element types (docs/adr/8105): each its own GlobalId, its layer set associated, its occurrences typed by it
    // (`IfcRelDefinesByType`), all declared in the project (`IfcRelDeclares`).
    let mut declared: Vec<usize> = Vec::new();
    for t in &b.types {
        let g = crate::step::guid(t.id);
        let n = w.st.add(format!(
            "{}('{g}',$,{},$,$,$,$,$,$,.{}.)",
            t.entity,
            text(&t.name),
            t.predefined
        ));
        declared.push(n);
        if let Some((name, layers)) = &t.layer_set {
            let set = set_of(&mut w, name, layers, &mut material_ids);
            let g = w.st.derived("type-material", &[n], "");
            w.st.add(format!("IFCRELASSOCIATESMATERIAL({g},$,$,$,(#{n}),#{set})"));
        }
        // A column type's, a beam type's, a post type's or a rail type's section (docs/adr/8167, 8170): its profile,
        // its material and its role as one profile set, the type's; its occurrences keep their own material (EK-6
        // Tablo 6.3, 6.16, 6.40).
        if let Some(p) = &t.profile_set {
            let name = text(&p.profile);
            let section = match &p.section {
                Section::Rectangle { x, y } => w.st.add(format!(
                    "IFCRECTANGLEPROFILEDEF(.AREA.,{name},$,{},{})",
                    real(*x),
                    real(*y)
                )),
                Section::Circle { radius } => w.st.add(format!(
                    "IFCCIRCLEPROFILEDEF(.AREA.,{name},$,{})",
                    real(*radius)
                )),
                Section::Outline(pts) => {
                    let c = w.curve(pts, None);
                    w.st.add(format!("IFCARBITRARYCLOSEDPROFILEDEF(.AREA.,{name},#{c})"))
                }
            };
            let material = match &p.material {
                Some(m) => match material_ids.iter().find(|(x, _)| x == m) {
                    Some((_, id)) => format!("#{id}"),
                    None => {
                        let id = w.st.add(format!("IFCMATERIAL({},$,$)", text(m)));
                        material_ids.push((m.clone(), id));
                        format!("#{id}")
                    }
                },
                None => "$".to_owned(),
            };
            let category = p.category.map_or_else(|| "$".to_owned(), text);
            let profile = w.st.add(format!(
                "IFCMATERIALPROFILE($,$,{material},#{section},$,{category})"
            ));
            let set = w.st.add(format!(
                "IFCMATERIALPROFILESET({},$,(#{profile}),$)",
                text(&p.name)
            ));
            let g = w.st.derived("type-profile", &[n], "");
            w.st.add(format!("IFCRELASSOCIATESMATERIAL({g},$,$,$,(#{n}),#{set})"));
        }
        let members: Vec<usize> = t
            .members
            .iter()
            .filter_map(|&i| products.get(i).copied())
            .filter(|&n| n != 0)
            .collect();
        if !members.is_empty() {
            let g = w.st.derived("types", &[n], "");
            w.st.add(format!(
                "IFCRELDEFINESBYTYPE({g},$,$,$,({}),#{n})",
                Step::refs(&members)
            ));
        }
    }
    if !declared.is_empty() {
        let g = w.st.derived("declares", &[project, building], "");
        w.st.add(format!(
            "IFCRELDECLARES({g},$,$,$,#{project},({}))",
            Step::refs(&declared)
        ));
    }
    // The header says what the bodies are (docs/adr/8047, 8071 §4): Design Transfer, an opening's body subtracted from
    // its wall's by the reader (IFC 4.3, IfcRelVoidsElement: a 'Body' opening is a Boolean difference); a Reference View
    // holds the walls already cut and their openings as 'Reference' only.
    w.st.file(
        match b.view {
            View::DesignTransfer => "ViewDefinition [DesignTransferView]",
            View::Reference => "ViewDefinition [ReferenceView]",
        },
        &format!("{}.ifc", b.file),
        &b.stamp,
        &b.application,
    )
}

#[cfg(test)]
#[path = "building_tests.rs"]
mod tests;
