//! Kesit çıkar (docs/adr/8042; M42, ADV-19): a building section drawn from a section mark, from what the model holds.
//!
//! - **The model's solids** (§3): each wall's layers as they are joined in plan (the walls' join solver, the columns
//!   cutting them; docs/adr/8041 §2) between its foot and its top (docs/adr/8040 §1), its openings taken out between
//!   their sills and heads over their storey's floor, their outlines laid on its faces; each slab's layers from its top
//!   down (finish, screed, insulation, waterproofing, its structure, plaster under it; docs/adr/8040 §2); each column
//!   between the structure under and over it; each beam between its underside and its top (docs/adr/8041 §1); each
//!   straight leg of a stair as a flight (its treads over a slope as thick as the slab it arrives at) and each landing
//!   as a slab of that thickness.
//! - **The drawing** (§4), in the section's plane (`x` along the line as the viewer sees it, `y` up, metres over
//!   ±0.00): what is cut joined material by material into one section (ISO 128-3 7.2: a wall's plaster with its
//!   core, the slabs, beams, columns, stairs and concrete walls as one), outlined heavy and hatched as the plan draws
//!   them at 1:50; a floor's finish layers outlined light; what is seen past it light, on its material's layer with its
//!   depth (EK-4 4.14.3: `-1` nearest … `-4` farthest); the storeys' levels at its left (EK-4 Şekil 4.3), the grids the
//!   line crosses (Şekil 4.5), the rooms' numbers and names where the line passes through them (Mimarlar Odası), the
//!   graded ground at ±0.00, its title and scale under it.
//! - **Roofs** (docs/adr/8044 §5): each face a sloped slab (its ring, the roof's plane over it, the roof's thickness
//!   under it, upright), hatched as wood (TS 5319 SN23) on its covering's layer (MM-CATI-KIREMIT); a flat roof a slab
//!   of its thickness under its eaves. Their eaves' and ridges' levels join the storeys' at the left ("+7.69 Mahya",
//!   Mimarlar Odası 14.3.4 g, 14.5.4 q: "Dere mahya, saçak … kotlandırılır"), and a face cut down its fall line is
//!   given its slope ("%33").
//! - **What the model does not hold** is listed, not drawn (§3; ADR 0347 §3): the roof when it has none, the natural
//!   ground, a curved stair or wall, a block's height.
//! - **Ramps** (docs/adr/8070 §1): each run a sloped slab (the ramp's plane over its band, as thick as the slab it
//!   arrives at), each landing a flat slab at its height.

use kentos_geometry_core::coords::Coords;
use std::collections::{BTreeMap, BTreeSet};

use kentos_commands::{BeamRole, Entity, OpeningForm, SlabLayerKind, Vec2, ViewMarkForm};
use kentos_domain::{Document, Uuid};
use kentos_geometry_core::geom::section::{self as sec, Frame, Height, Solid, Void};
use kentos_geometry_core::vec2::Vec2 as P;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[path = "sections/frame.rs"]
mod frame;
#[path = "sections/ground.rs"]
mod ground;
#[path = "sections/mass.rs"]
mod mass;
pub use frame::{MEMBER_ELEMENT, model, unjoined_model};
use frame::{SlabAt, beam, column};

/// The scale a section is drawn for (docs/adr/8042 §4, §6): the drawing's own (Çizim ölçeği), as its plans' words
/// are; Mimarlar Odası's uygulama projesi 1/50 when the drawing has none. A section printed at another scale prints
/// its words smaller or larger, so the set prints it at this one (as its calculation tables, docs/adr/8037).
pub fn scale_of(doc: &Document) -> f64 {
    let s = doc.settings().plot_scale.round();
    if s.is_finite() && s >= 1.0 { s } else { 50.0 }
}

/// Words 2.5 mm high on paper at `scale`; the title 5 mm.
fn text_at(scale: f64) -> f64 {
    2.5 / 1000.0 * scale
}
/// Pens, paper millimetres: the 1:50 line group (docs/adr/8013: 0.5 and 0.25), a fainter one for what is far and the
/// hatches.
const HEAVY: f64 = 0.5;
const LIGHT: f64 = 0.25;
const FAINT: f64 = 0.18;
const HATCH: f64 = 0.13;
/// Reinforced concrete cut at 1:50: the plan's Betonarme perde (docs/adr/8014): solid grey.
const CONCRETE: &str = "betonarme";
const CONCRETE_GREY: &str = "#A6A6A6";

fn p(v: Vec2) -> P {
    P::new(v.x, v.y)
}

/// A hatch as a wall's layer or a material gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Fill {
    pub pattern: String,
    pub scale: f64,
    pub angle: f64,
    pub color: Option<String>,
}

/// How a solid is drawn when cut and when seen.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    /// What its cut joins with into one section: one material's parts (ISO 128-3 7.2); a wall's plaster with its core.
    pub key: String,
    /// The EK-4 layer its cut and its seen lines go on (4.14.3): `MM-<element>-<material>`.
    pub layer: String,
    /// Its cut's outline heavy (the structure, the masonry) or light (a floor's finish layers).
    pub heavy: bool,
    pub fill: Option<Fill>,
}

/// Why something is not drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Left {
    /// The roof: the model has none (ADV-20).
    Roof,
    /// The natural ground: the site has none (Arazi zemini makes it) or no ±0.00 elevation (docs/adr/8174; EK-4 4.30).
    NaturalGround,
    /// A curved wall, slab or stair: the section draws its chords, not its curve (the IFC writes a wall's and a slab's
    /// arcs as arcs from [`Model::exact`], docs/adr/8071 §1).
    Curved,
    /// A wall with no height.
    NoHeight,
    /// An opening without a head: its gap reaches its wall's top.
    HeadUnknown,
    /// A stair with no slab to take its waist from: drawn solid to its floor.
    StairWaist,
}

impl Left {
    /// What the drawing's note says of it.
    pub fn words(self) -> &'static str {
        match self {
            Left::Roof => "çatı (modelde yok)",
            Left::NaturalGround => "tabii zemin (modelde yok)",
            Left::Curved => "eğri duvar ya da merdiven (düz parçalarla)",
            Left::NoHeight => "yüksekliği olmayan duvar",
            Left::HeadUnknown => "lentosu olmayan açıklık (duvarın tepesine kadar)",
            Left::StairWaist => "merdiven plağı (döşemesi yok: dolu)",
        }
    }
}

/// An opening through a wall, for what the section draws in its gap.
#[derive(Clone, Debug)]
pub struct Gap {
    /// Its outline through the wall: its start jamb's left and right face points, its end jamb's right and left.
    pub ring: Vec<P>,
    /// Its ring's edges' bulges (docs/adr/8071 §1): through a curved wall its edges along the faces are their arcs
    /// (the jambs' points are on them); empty where every edge is straight.
    pub bulges: Vec<f64>,
    pub sill: f64,
    pub head: f64,
    pub form: OpeningForm,
    /// The middle of its frame across its wall: two points on the wall's faces' line through it (its frame's middle
    /// line in plan), and the frame's depth across the wall when its type says.
    pub frame: (P, P),
    pub depth: Option<f64>,
    /// The opening's persistent id (IFC's opening and its door or window, docs/adr/8047).
    pub owner: Option<String>,
}

/// The model as the section reads it.
#[derive(Clone, Debug, Default)]
pub struct Model {
    pub solids: Vec<Solid>,
    pub looks: Vec<Look>,
    /// The persistent id of each solid's object.
    pub owners: Vec<Option<String>>,
    /// Which part of its object each solid is (docs/adr/8070 §3, §7): a roof's chimney or vent stack, a curtain wall's
    /// frame or panel; none: the object itself.
    pub parts: Vec<Option<Part>>,
    /// Each solid's footprint with its arcs (docs/adr/8071 §1): its rings' points and each edge's bulge, the source's
    /// own; none where its rings are exact as they are (no arc). `solids`' rings are these flattened for the section,
    /// which is the view's work; a writer that draws arcs (the IFC profile) and a measure take these.
    pub exact: Vec<Option<Vec<ExactRing>>>,
    /// The voids' parts over their storeys' floor slabs (docs/adr/8071 §5), taken out of those slabs' rings.
    pub slab_cuts: Vec<SlabCut>,
    pub gaps: Vec<Gap>,
    pub left: BTreeSet<(Left, Option<String>)>,
    /// The storeys: id, name, floor, height.
    pub levels: Vec<(String, String, f64, Option<f64>)>,
    /// The roofs (docs/adr/8044 §5): their eaves' and ridges' levels and their solids.
    pub roofs: Vec<RoofAt>,
    /// The roofs whose gutters and downpipes are built once every wall and column is in (docs/adr/8044 §8).
    rain: Vec<Rain>,
    /// The slabs' structure plates, by solid: what the frame's columns and beams stop under (docs/adr/8171 §2.1).
    pub structure: Vec<usize>,
}

/// A ring with its arcs (docs/adr/8071 §1): its points and each edge's bulge (to the next point), its first point not
/// repeated at its end.
pub type ExactRing = (Vec<P>, Vec<f64>);

/// A void's part over a floor slab (docs/adr/8071 §5): the slab's id, the void's (a space, docs/adr/0708) and the
/// outline taken out of the slab, with its arcs.
#[derive(Clone, Debug, PartialEq)]
pub struct SlabCut {
    pub owner: Option<String>,
    pub source: String,
    pub ring: Vec<P>,
    pub bulges: Vec<f64>,
}

/// What part of its object a solid is (docs/adr/8070 §3, §7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A roof's chimney or vent stack, by its index in the roof's `parts`.
    Roof(usize),
    /// A curtain wall's mullion (dikme), by its number on the wall.
    Mullion(usize),
    /// A curtain wall's transom (kayıt), by its number on the wall.
    Transom(usize),
    /// A curtain wall's panel.
    Panel,
    /// A stair's or a ramp's railing (docs/adr/8128), its side's (0 left, 1 right as one walks up): its top rail and
    /// its balusters, drawn, not the stair's or the ramp's body.
    Rail(usize),
}

/// A roof's gutter and downpipes waiting for the walls they run down (docs/adr/8044 §8).
#[derive(Clone, Debug)]
struct Rain {
    /// The roof's index in [`Model::roofs`].
    roof: usize,
    pts: Vec<P>,
    spec: kentos_geometry_core::geom::roof::RoofSpec,
    owner: Option<String>,
}

/// A roof as a section reads it: its eaves' level, its ridge's, its solids (its faces, or its flat slab).
#[derive(Clone, Debug, Default)]
pub struct RoofAt {
    pub eaves: f64,
    pub ridge: f64,
    /// The top of the storey it stands on: PAİY 4's saçak seviyesi ("son kat tavan döşemesinin üst kotu").
    pub seat: f64,
    pub solids: Vec<usize>,
    /// Its chimneys' and vents' tops (docs/adr/8044 §6), each with its solid and its word in the levels ("Baca").
    pub tops: Vec<(f64, usize, &'static str)>,
}

fn fold(s: &str) -> String {
    kentos_geometry_core::geom::column_join::material_key(s)
}

fn concrete_look() -> Look {
    Look {
        key: CONCRETE.into(),
        layer: "MM-TASI-BETONARME".into(),
        heavy: true,
        fill: Some(Fill {
            pattern: "SOLID".into(),
            scale: 1.0,
            angle: 0.0,
            color: Some(CONCRETE_GREY.into()),
        }),
    }
}

/// A material's look: concrete for Betonarme (or none said), else the wall's element with the material.
fn material_look(element: &str, material: Option<&str>, fill: Option<Fill>) -> Look {
    let m = material
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("Betonarme");
    if fold(m) == CONCRETE {
        return concrete_look();
    }
    Look {
        key: format!("{element}:{}", fold(m)),
        layer: kentos_commands::ek4_layer(element, m),
        heavy: true,
        fill,
    }
}

/// A covering's look (docs/adr/8070 §10): on its type's EK-2 element by its material (MM-ASTV-ALCIPAN; none: GENEL),
/// light and unhatched: a thin plate, no mass to hatch.
fn covering_look(c: &kentos_commands::Covering, material: Option<&str>) -> Look {
    let element = kentos_commands::Covering::element(&c.predefined);
    let m = material
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or_default();
    Look {
        key: format!("{element}:{}", fold(m)),
        layer: kentos_commands::ek4_layer(element, m),
        heavy: false,
        fill: None,
    }
}

/// A slab layer's look: its element (EK-2 Tablo 2.3) and material; insulation TS 5319's SN55, drawn cut as one zigzag
/// fitted between its sides (`geom::zigzag`, docs/adr/8071 §8).
fn slab_layer_look(kind: SlabLayerKind, material: Option<&str>) -> Look {
    let (element, fill) = match kind {
        SlabLayerKind::Finish => ("ZMNK", None),
        SlabLayerKind::Screed => ("SAPP", None),
        SlabLayerKind::Insulation => (
            "ISYA",
            Some(Fill {
                pattern: "SN55".into(),
                scale: 1.0,
                angle: 0.0,
                color: None,
            }),
        ),
        SlabLayerKind::Waterproofing => ("SUYA", None),
        SlabLayerKind::Plaster => ("SIVA", None),
    };
    let detail = material
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or("Genel");
    Look {
        key: format!("{element}:{}", fold(detail)),
        layer: kentos_commands::ek4_layer(element, detail),
        // Plaster under a slab is the ceiling's skin: it joins nothing heavy and draws as the walls' plaster does.
        heavy: false,
        fill,
    }
}

/// The storeys as the project gives them: id, name, floor (its elevation), height.
fn levels(doc: &Document) -> Vec<(String, String, f64, Option<f64>)> {
    doc.settings()
        .arch
        .as_ref()
        .map(|a| {
            a.levels
                .iter()
                .map(|l| (l.id.clone(), l.name.clone(), l.elevation, l.height))
                .collect()
        })
        .unwrap_or_default()
}

fn floor_of(
    levels: &[(String, String, f64, Option<f64>)],
    level: Option<&str>,
) -> (f64, Option<f64>) {
    level
        .and_then(|id| levels.iter().find(|l| l.0 == id))
        .map_or((0.0, None), |l| (l.2, l.3))
}

/// The model's solids for a section (docs/adr/8042 §3), its frame joined (`frame::joins`) when `joined`.
fn build(doc: &Document, joined: bool) -> Model {
    let mut m = Model {
        levels: levels(doc),
        ..Model::default()
    };
    // The roof the model has is drawn (docs/adr/8044 §5); without one it is said to be missing.
    if !doc.entities().any(|e| matches!(e, Entity::Roof(_))) {
        m.left.insert((Left::Roof, None));
    }
    if !ground::natural_known(doc) {
        m.left.insert((Left::NaturalGround, None));
    }
    let entities: Vec<(Uuid, &Entity)> = doc.entities_with_uids().collect();
    // The building's floors: a covering is none (docs/adr/8070 §10).
    let slabs: Vec<SlabAt> = entities
        .iter()
        .filter_map(|(_, e)| match e {
            Entity::Slab(s) if s.slab.covering.is_none() => Some(&s.slab),
            _ => None,
        })
        .map(|s| {
            let (floor, _) = floor_of(&m.levels, s.arch.level.as_deref());
            SlabAt {
                rings: s
                    .parts
                    .iter()
                    .flat_map(|part| std::iter::once(&part.outer).chain(&part.holes))
                    .map(|r| r.pts.iter().map(|q| p(*q)).collect())
                    .collect(),
                top: floor + s.offset,
                over: s.layers.over_thickness(),
                thickness: s.thickness,
            }
        })
        .collect();
    let seats = frame::seats(doc, &entities);
    walls(doc, &entities, &mut m);
    // The voids (docs/adr/0708: shafts, a stair's or a gallery's opening; no floor in them), each with its id.
    let voids: Vec<(String, &kentos_commands::SpaceFields)> = entities
        .iter()
        .filter_map(|(u, e)| match e {
            Entity::Space(sp) if sp.space.void => Some((u.to_string(), &*sp.space)),
            _ => None,
        })
        .collect();
    for (uid, e) in &entities {
        let owner = Some(uid.to_string());
        match e {
            Entity::Slab(s) => slab(&s.slab, &m.levels.clone(), owner, &voids, &mut m),
            Entity::Mass(x) => mass::solid(&x.mass, &m.levels.clone(), owner, &mut m),
            Entity::Column(c) => column(&c.column, &slabs, &seats, owner, &mut m),
            Entity::Beam(b) => beam(doc, &b.beam, owner, &mut m),
            Entity::Roof(r) => roof(doc, r, owner, &mut m),
            Entity::Railing(r) => railing(&r.railing, owner, &mut m),
            Entity::Stair(s) => stair(doc, &s.stair, owner, &mut m),
            Entity::Ramp(r) => ramp(&r.ramp, &slabs, owner, &mut m),
            Entity::Insert(i) => fixture(doc, i, owner, &mut m),
            _ => {}
        }
    }
    for rain in std::mem::take(&mut m.rain) {
        rain_water(&rain, &mut m);
    }
    if joined {
        frame::joins(doc, &mut m);
    }
    m
}

fn push(m: &mut Model, solid: Solid, look: Look, owner: Option<String>) {
    push_part(m, solid, look, owner, None);
}

/// [`push`] of a part's solid: a roof's stack, a curtain wall's frame or panel (docs/adr/8070 §3, §7).
fn push_part(m: &mut Model, solid: Solid, look: Look, owner: Option<String>, part: Option<Part>) {
    m.solids.push(solid);
    m.looks.push(look);
    m.owners.push(owner);
    m.parts.push(part);
    m.exact.push(None);
}

/// [`push`] of a solid whose footprint has arcs (docs/adr/8071 §1): `exact` its rings with them, `solid`'s rings the
/// same flattened.
fn push_exact(
    m: &mut Model,
    solid: Solid,
    look: Look,
    owner: Option<String>,
    exact: Vec<ExactRing>,
) {
    push(m, solid, look, owner);
    if let Some(last) = m.exact.last_mut() {
        *last = Some(exact);
    }
}

/// The circles a wall's lines run on where they are arcs (docs/adr/8071 §1).
fn circles_of(s: &kentos_geometry_core::entity::Shape) -> Vec<(P, f64)> {
    use kentos_geometry_core::entity::Shape;
    use kentos_geometry_core::geom::bulge::bulge_arc;
    let mut out: Vec<(P, f64)> = Vec::new();
    let Shape::Wall { pts, bulges, wall } = s else {
        return out;
    };
    if !bulges.as_ref().is_some_and(|b| b.iter().any(|x| *x != 0.0)) {
        return out;
    }
    let Ok(lines) = kentos_geometry_core::geom::wall::lines(pts, bulges.as_deref(), wall) else {
        return out;
    };
    for l in &lines {
        let n = l.pts.len();
        let segs = if wall.closed { n } else { n.saturating_sub(1) };
        for i in 0..segs {
            if let Some(arc) = bulge_arc(
                l.pts[i],
                l.pts[(i + 1) % n],
                l.bulges.get(i).copied().unwrap_or(0.0),
            ) {
                add_circle(&mut out, (arc.c, arc.r));
            }
        }
    }
    out
}

fn add_circle(list: &mut Vec<(P, f64)>, c: (P, f64)) {
    let same = |d: &(P, f64)| {
        (d.0.x - c.0.x).abs() < 1e-9 && (d.0.y - c.0.y).abs() < 1e-9 && (d.1 - c.1).abs() < 1e-9
    };
    if !list.iter().any(same) {
        list.push(c);
    }
}

/// The circles every wall's lines run on where they are arcs (docs/adr/8071 §1): what a wall's flattened rings are taken
/// back to, a wall's end cut along another's curved face too.
fn wall_circles(
    walls: &[(
        Uuid,
        &kentos_commands::WallFields,
        kentos_geometry_core::entity::Shape,
    )],
) -> Vec<(P, f64)> {
    let mut out: Vec<(P, f64)> = Vec::new();
    for (_, _, s) in walls {
        for c in circles_of(s) {
            add_circle(&mut out, c);
        }
    }
    out
}

impl Out {
    fn put(&mut self, layer: &str, mut v: Value) {
        v["id"] = json!(self.entities.len() + 1);
        v["layerId"] = json!(layer);
        v["attrs"] = json!({});
        self.layers.insert(layer.to_owned());
        self.entities.push(v);
    }

    fn line(&mut self, layer: &str, a: P, b: P, weight: f64) {
        self.put(
            layer,
            json!({"kind": "line", "a": {"x": a.x, "y": a.y}, "b": {"x": b.x, "y": b.y}, "lineWeight": weight}),
        );
    }

    fn ring(&mut self, layer: &str, ring: &[P], weight: f64) {
        let pts: Vec<Value> = ring.iter().map(|q| json!({"x": q.x, "y": q.y})).collect();
        self.put(
            layer,
            json!({"kind": "polyline", "pts": pts, "closed": true, "lineWeight": weight}),
        );
    }

    fn text(&mut self, layer: &str, at: P, words: &str, height: f64, align: &str) {
        if words.is_empty() {
            return;
        }
        self.put(
            layer,
            json!({"kind": "text", "p": {"x": at.x, "y": at.y}, "text": words, "height": height, "rotation": 0.0,
                   "align": align, "lineWeight": FAINT}),
        );
    }
}

/// What a view mark draws (docs/adr/8043 §1): a section through its line, or an elevation of what faces its bubble.
#[derive(Clone, Debug, PartialEq)]
pub enum View {
    /// A section by its mark's words ("B").
    Section(String),
    /// An elevation by the direction its facade faces.
    Elevation(Facing),
}

/// The direction a facade faces, as Türkiye names its elevation ("Kuzey görünüşü"), with its three letters in EK-2's
/// place field (2.9.3: for an elevation the author's three characters).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Facing {
    pub word: &'static str,
    pub upper: &'static str,
    pub code: &'static str,
}

/// The eight directions clockwise from north.
pub const FACINGS: [Facing; 8] = [
    Facing {
        word: "Kuzey",
        upper: "KUZEY",
        code: "KUZ",
    },
    Facing {
        word: "Kuzeydoğu",
        upper: "KUZEYDOĞU",
        code: "KDG",
    },
    Facing {
        word: "Doğu",
        upper: "DOĞU",
        code: "DOG",
    },
    Facing {
        word: "Güneydoğu",
        upper: "GÜNEYDOĞU",
        code: "GDG",
    },
    Facing {
        word: "Güney",
        upper: "GÜNEY",
        code: "GUN",
    },
    Facing {
        word: "Güneybatı",
        upper: "GÜNEYBATI",
        code: "GBT",
    },
    Facing {
        word: "Batı",
        upper: "BATI",
        code: "BAT",
    },
    Facing {
        word: "Kuzeybatı",
        upper: "KUZEYBATI",
        code: "KBT",
    },
];

/// The plan's north (docs/adr/8043 §1): the drawing's north arrow's (its “Kuzey oku” turned), else the drawing's up.
pub fn plan_north(doc: &Document) -> P {
    let arrow = doc.block_named(kentos_commands::NORTH_BLOCK).map(|b| b.id);
    arrow
        .and_then(|id| {
            doc.entities().find_map(|e| match e {
                Entity::Insert(i) if i.block == id => Some(i.rotation),
                _ => None,
            })
        })
        .map_or(P::new(0.0, 1.0), |r| {
            P::new(-kentos_num::sin(r), kentos_num::cos(r))
        })
}

/// The direction an elevation mark's facade faces: back at the mark (its look, degrees from east, turned round),
/// named by the nearest of the eight directions from the plan's north.
pub fn facing(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> Facing {
    let a = mark.angle.unwrap_or(90.0).to_radians();
    FACINGS[rank_of(
        plan_north(doc),
        P::new(-kentos_num::cos(a), -kentos_num::sin(a)),
    )]
}

/// Which of the eight directions (an index into [`FACINGS`]) `face` points to, from the plan's north `n`.
fn rank_of(n: P, face: P) -> usize {
    let east = P::new(n.y, -n.x);
    let bearing = kentos_num::atan2(
        face.x * east.x + face.y * east.y,
        face.x * n.x + face.y * n.y,
    )
    .to_degrees();
    ((bearing.rem_euclid(360.0) + 22.5) / 45.0).floor() as usize % 8
}

/// The building's sides (docs/adr/8043 §9): its outline (the union of the model's footprints, holes left out) edge by
/// edge, each by the direction it faces among [`FACINGS`] from the plan's north, with their length; the ones at least
/// 2 m and a fifth of the longest direction's, north first. A corner cut 1.20 m across beside 12 m walls is part of
/// its neighbours' elevations, not a side of its own.
pub fn building_facings(doc: &Document) -> Vec<(usize, f64)> {
    let m = model(doc);
    let areas: Vec<kentos_geometry_core::geom::arrangement::Area> = m
        .solids
        .iter()
        .filter_map(|s| s.rings.first())
        .filter(|r| r.len() >= 3)
        .map(|r| area_of(r))
        .collect();
    let n = plan_north(doc);
    let mut length = [0.0_f64; 8];
    for a in kentos_geometry_core::geom::region::union_areas(&areas) {
        let ring = area_of(&a.outer.pts).outer.pts;
        for i in 0..ring.len() {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            let (dx, dy) = (q.x - p.x, q.y - p.y);
            let len = kentos_num::hypot(dx, dy);
            if len > 1e-9 {
                // Counter-clockwise: outside is on the right.
                length[rank_of(n, P::new(dy / len, -dx / len))] += len;
            }
        }
    }
    let longest = length.iter().copied().fold(0.0, f64::max);
    (0..8)
        .filter(|k| length[*k] >= 2.0 && length[*k] >= 0.2 * longest)
        .map(|k| (k, length[k]))
        .collect()
}

/// What the mark draws; none for a detail mark.
pub fn view_of(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> Option<View> {
    match mark.form {
        ViewMarkForm::Section => Some(View::Section(mark.mark.clone())),
        ViewMarkForm::Elevation => Some(View::Elevation(facing(doc, mark))),
        ViewMarkForm::Detail => None,
    }
}

/// How far past the building the four marks of [`facade_marks`] stand, metres: past the grids' bubbles (2–2.5 m off
/// the walls at 1/50).
pub const FACADE_MARK_OFF: f64 = 4.0;

/// Four elevation marks around the building (docs/adr/8043 §8), for a drawing that has none: past the middle of each
/// side of the model's extent as the plan's north turns it, [`FACADE_MARK_OFF`] off, each looking at the building: the
/// north facade's first, then the east, the south and the west, numbered 1–4. None for a model with nothing in it.
pub fn facade_marks(doc: &Document) -> Vec<kentos_commands::NewViewMark> {
    let m = model(doc);
    let n = plan_north(doc);
    let e = P::new(n.y, -n.x);
    let (mut e0, mut e1, mut n0, mut n1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for q in m.solids.iter().flat_map(|s| s.rings.iter().flatten()) {
        let (a, b) = (q.x * e.x + q.y * e.y, q.x * n.x + q.y * n.y);
        e0 = e0.min(a);
        e1 = e1.max(a);
        n0 = n0.min(b);
        n1 = n1.max(b);
    }
    if e0 > e1 || n0 > n1 {
        return Vec::new();
    }
    let (em, nm) = ((e0 + e1) / 2.0, (n0 + n1) / 2.0);
    let at = |a: f64, b: f64| P::new(e.x * a + n.x * b, e.y * a + n.y * b);
    let back = |v: P| P::new(-v.x, -v.y);
    [
        (at(em, n1 + FACADE_MARK_OFF), back(n)),
        (at(e1 + FACADE_MARK_OFF, nm), back(e)),
        (at(em, n0 - FACADE_MARK_OFF), n),
        (at(e0 - FACADE_MARK_OFF, nm), e),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (p, look))| kentos_commands::NewViewMark {
        form: ViewMarkForm::Elevation,
        points: vec![Vec2 { x: p.x, y: p.y }],
        radius: None,
        at: None,
        angle: Some(
            kentos_num::atan2(look.y, look.x)
                .to_degrees()
                .rem_euclid(360.0),
        ),
        flip: false,
        mark: (k + 1).to_string(),
        target: None,
        size: None,
    })
    .collect()
}

/// Where a facade stands among [`FACINGS`] (north first, clockwise): the order Tümü draws them in.
pub fn facing_rank(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> usize {
    let code = facing(doc, mark).code;
    FACINGS
        .iter()
        .position(|f| f.code == code)
        .unwrap_or(FACINGS.len())
}

/// How a mark's drawing is called: "B-B kesiti", "Kuzey görünüşü".
pub fn view_name(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> String {
    match view_of(doc, mark) {
        Some(View::Elevation(f)) => format!("{} görünüşü", f.word),
        _ => format!("{} kesiti", label(&mark.mark)),
    }
}

/// Its block's name by EK-4 Tablo 4.4: "MM-XXXX-KESITB", "MM-XXXX-GORUNUSKUZEY".
pub fn view_block_name(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> String {
    match view_of(doc, mark) {
        Some(View::Elevation(f)) => kentos_commands::ek4_layer(
            kentos_commands::EK4_GENERAL,
            &format!("GORUNUS{}", kentos_commands::ek4_word(f.word, 9)),
        ),
        _ => block_name(&mark.mark),
    }
}

/// Where a mark's drawing is drawn from (docs/adr/8043 §1): a section's line; an elevation's line through its bubble
/// across where it looks, as long as the model is wide there and 1 m on, the viewer at its left end looking where the
/// mark looks; none for a detail mark, or an elevation of a model with nothing in it.
pub fn frame_for(m: &Model, mark: &kentos_commands::ViewMarkFields) -> Option<Frame> {
    match mark.form {
        ViewMarkForm::Section => frame_of(mark),
        ViewMarkForm::Elevation => {
            let c = p(*mark.points.first()?);
            let a = mark.angle.unwrap_or(90.0).to_radians();
            let look = P::new(kentos_num::cos(a), kentos_num::sin(a));
            let t = P::new(look.y, -look.x);
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for q in m.solids.iter().flat_map(|s| s.rings.iter().flatten()) {
                let v = (q.x - c.x) * t.x + (q.y - c.y) * t.y;
                lo = lo.min(v);
                hi = hi.max(v);
            }
            if lo > hi {
                return None;
            }
            let (lo, hi) = (lo - 1.0, hi + 1.0);
            Frame::new(
                P::new(c.x + t.x * lo, c.y + t.y * lo),
                P::new(c.x + t.x * hi, c.y + t.y * hi),
                false,
                None,
            )
        }
        ViewMarkForm::Detail => None,
    }
}

/// The mark's drawing from the model as it is now; none for a detail mark or what [`frame_for`] cannot frame.
pub fn draw_mark(doc: &Document, mark: &kentos_commands::ViewMarkFields) -> Option<Drawn> {
    let m = model(doc);
    let frame = frame_for(&m, mark)?;
    let view = view_of(doc, mark)?;
    Some(draw_view(doc, &m, &frame, &view))
}

/// The section of the mark: the line from its first point to its second, looking as its arrows do.
pub fn frame_of(mark: &kentos_commands::ViewMarkFields) -> Option<Frame> {
    let (a, b) = (mark.points.first()?, mark.points.get(1)?);
    Frame::new(p(*a), p(*b), mark.flip, None)
}

/// The objects a mark's line cuts (docs/adr/8042 §7): the persistent ids of the model's solids its first two points'
/// line passes through within its length. Denetim › Mevzuat reads whether a section passes through the common stair
/// with it, the section's own geometry.
pub fn cut_owners(m: &Model, mark: &kentos_commands::ViewMarkFields) -> BTreeSet<String> {
    let Some(frame) = frame_of(mark) else {
        return BTreeSet::new();
    };
    m.solids
        .iter()
        .zip(&m.owners)
        .filter(|(s, _)| !sec::cut_stretches(&frame, &s.rings).is_empty())
        .filter_map(|(_, o)| o.clone())
        .collect()
}

/// The section drawn (docs/adr/8042 §4): what is cut, what is seen, the levels, grids, rooms, ground and title.
pub fn draw(doc: &Document, frame: &Frame, mark_words: &str) -> Drawn {
    draw_view(
        doc,
        &model(doc),
        frame,
        &View::Section(mark_words.to_owned()),
    )
}

impl Busy {
    fn of(out: &Out, cut: &[sec::Cut], text: f64) -> Self {
        let pt = |v: &Value| {
            P::new(
                v["x"].as_f64().unwrap_or(0.0),
                v["y"].as_f64().unwrap_or(0.0),
            )
        };
        let mut lines = Vec::new();
        for v in &out.entities {
            match v["kind"].as_str() {
                Some("line") => lines.push((pt(&v["a"]), pt(&v["b"]))),
                Some("polyline") => {
                    let pts: Vec<P> = v["pts"]
                        .as_array()
                        .map(|a| a.iter().map(pt).collect())
                        .unwrap_or_default();
                    lines.extend(pts.windows(2).map(|w| (w[0], w[1])));
                    if v["closed"].as_bool() == Some(true)
                        && let (Some(first), Some(last)) = (pts.first(), pts.last())
                    {
                        lines.push((*last, *first));
                    }
                }
                _ => {}
            }
        }
        Busy {
            lines,
            areas: cut.iter().map(|c| c.ring.clone()).collect(),
            text,
        }
    }

    /// Words `wide` long and their margin, centred on `at`.
    fn frame(&self, at: P, wide: f64) -> (P, P) {
        let (hw, hh) = (wide / 2.0 + self.text * 0.3, self.text * 0.8);
        (P::new(at.x - hw, at.y - hh), P::new(at.x + hw, at.y + hh))
    }

    /// Whether the box touches a line or lies in what is cut.
    fn touches(&self, (lo, hi): (P, P)) -> bool {
        let mid = P::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
        self.lines.iter().any(|(a, b)| meets_box(*a, *b, lo, hi))
            || self
                .areas
                .iter()
                .any(|r| kentos_geometry_core::geometry::point_in_polygon(mid, r))
    }

    /// Where a room's words `wide` long go in its stretch `(a, b)` between its floor and ceiling: the first place,
    /// middle and mid height first, whose box touches nothing; and whether none did (then the middle, to be masked).
    fn room_spot(&self, (a, b): (f64, f64), (floor, top): (f64, f64), wide: f64) -> (P, bool) {
        let mid = (a + b) / 2.0;
        let step = self.text * 2.0;
        let mut xs = vec![mid];
        let mut k = 1.0;
        while mid + k * step + wide / 2.0 <= b {
            xs.extend([mid - k * step, mid + k * step]);
            k += 1.0;
        }
        for f in [0.45, 0.6, 0.3, 0.75, 0.15] {
            let y = floor + (top - floor) * f;
            for x in &xs {
                let (lo, hi) = self.frame(P::new(*x, y), wide);
                if lo.x < a || hi.x > b || lo.y < floor || hi.y > top {
                    continue;
                }
                if !self.touches((lo, hi)) {
                    return (P::new(*x, y), false);
                }
            }
        }
        (P::new(mid, floor + (top - floor) * 0.45), true)
    }

    /// The words placed at `at` taken: the next room's keep off them.
    fn take(&mut self, at: P, wide: f64) {
        let (lo, hi) = self.frame(at, wide);
        let c = [lo, P::new(hi.x, lo.y), hi, P::new(lo.x, hi.y)];
        self.lines.extend((0..4).map(|i| (c[i], c[(i + 1) % 4])));
    }
}

/// Whether the segment `a`–`b` meets the box `lo`–`hi` (Liang–Barsky).
fn meets_box(a: P, b: P, lo: P, hi: P) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
    for (p, q) in [
        (-dx, a.x - lo.x),
        (dx, hi.x - a.x),
        (-dy, a.y - lo.y),
        (dy, hi.y - a.y),
    ] {
        if p.abs() < 1e-15 {
            if q < 0.0 {
                return false;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                if r > t1 {
                    return false;
                }
                t0 = t0.max(r);
            } else {
                if r < t0 {
                    return false;
                }
                t1 = t1.min(r);
            }
        }
    }
    true
}

/// An area of a cut ring, counter-clockwise.
fn area_of(ring: &[P]) -> kentos_geometry_core::geom::arrangement::Area {
    let mut pts = ring.to_vec();
    let n = pts.len();
    let twice: f64 = (0..n)
        .map(|i| pts[i].x * pts[(i + 1) % n].y - pts[(i + 1) % n].x * pts[i].y)
        .sum();
    if twice < 0.0 {
        pts.reverse();
    }
    kentos_geometry_core::geom::arrangement::Area {
        outer: kentos_geometry_core::geom::arrangement::Ring {
            pts: Coords::plane(pts),
            bulges: None,
        },
        holes: Vec::new(),
    }
}

/// Where the plan segment from `a` to `b` (as a line) crosses the section line: its `u`; none when parallel.
fn crossing(frame: &Frame, a: P, b: P) -> Option<f64> {
    let (da, db) = (frame.d(a), frame.d(b));
    if (da - db).abs() <= 1e-12 {
        return None;
    }
    let t = da / (da - db);
    let q = P::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t);
    Some(frame.u(q))
}

/// Seen pieces of one layer, those on one line and touching or overlapping joined.
fn merged(mut pieces: Vec<(P, P)>) -> Vec<(P, P)> {
    let key = |a: P, b: P| -> (i64, i64, i64) {
        // The line's direction (normalised, pointing right or up) and its offset, to a micrometre.
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = kentos_num::hypot(dx, dy);
        let (mut ux, mut uy) = (dx / l, dy / l);
        if ux < -1e-12 || (ux.abs() <= 1e-12 && uy < 0.0) {
            ux = -ux;
            uy = -uy;
        }
        let off = a.x * -uy + a.y * ux;
        (
            (ux * 1e6).round() as i64,
            (uy * 1e6).round() as i64,
            (off * 1e6).round() as i64,
        )
    };
    pieces.retain(|(a, b)| kentos_num::hypot(b.x - a.x, b.y - a.y) > 1e-6);
    // Each line (its direction and offset, to a micrometre) with its pieces: their spans along it and ends.
    type Pieces = Vec<(f64, f64, P, P)>;
    let mut lines: BTreeMap<(i64, i64, i64), Pieces> = BTreeMap::new();
    for (a, b) in pieces {
        let k = key(a, b);
        let (ux, uy) = (k.0 as f64 / 1e6, k.1 as f64 / 1e6);
        let (ta, tb) = (a.x * ux + a.y * uy, b.x * ux + b.y * uy);
        let (ta, tb, pa, pb) = if ta <= tb {
            (ta, tb, a, b)
        } else {
            (tb, ta, b, a)
        };
        lines.entry(k).or_default().push((ta, tb, pa, pb));
    }
    let mut out = Vec::new();
    for (_, mut segs) in lines {
        segs.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut cur = segs[0];
        for s in segs.into_iter().skip(1) {
            if s.0 <= cur.1 + 1e-6 {
                if s.1 > cur.1 {
                    cur.1 = s.1;
                    cur.3 = s.3;
                }
            } else {
                out.push((cur.2, cur.3));
                cur = s;
            }
        }
        out.push((cur.2, cur.3));
    }
    out
}

/// The parts of the horizontal line at `z` from `span.0` to `span.1` that no cut ring holds (inside or on it).
fn uncut(cuts: &[sec::Cut], span: (f64, f64), z: f64) -> Vec<(f64, f64)> {
    let mut covered: Vec<(f64, f64)> = Vec::new();
    for c in cuts {
        let r = &c.ring;
        let n = r.len();
        let mut xs: Vec<f64> = Vec::new();
        for i in 0..n {
            let (a, b) = (r[i], r[(i + 1) % n]);
            if (a.y - z).abs() <= 1e-9 && (b.y - z).abs() <= 1e-9 {
                covered.push((a.x.min(b.x), a.x.max(b.x)));
            } else if (a.y - z) * (b.y - z) < 0.0 {
                xs.push(a.x + (z - a.y) * (b.x - a.x) / (b.y - a.y));
            }
        }
        xs.sort_by(f64::total_cmp);
        for w in xs.chunks(2) {
            if let [x0, x1] = w {
                covered.push((*x0, *x1));
            }
        }
    }
    covered.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut at = span.0;
    for (a, b) in covered {
        if a > at + 1e-9 {
            out.push((at, a.min(span.1)));
        }
        at = at.max(b);
        if at >= span.1 {
            break;
        }
    }
    if at < span.1 - 1e-9 {
        out.push((at, span.1));
    }
    out.retain(|(a, b)| b - a > 1e-6);
    out
}

#[cfg(test)]
#[path = "sections/tests.rs"]
mod tests;

// Parts of this file in their own files (plan/bakim.md BK-40), at their old paths.
#[path = "sections/elements.rs"]
mod elements;
pub use elements::*;
#[path = "sections/roofs_and_stairs.rs"]
mod roofs_and_stairs;
pub use roofs_and_stairs::*;
#[path = "sections/views.rs"]
mod views;
pub use views::*;
