//! Reading a drawing without writing it: its objects by page (the web's
//! and the server's wire form, each with its persistent id) and an object's
//! measures from the shared geometry core.

use crate::geometry::shape;
use kentos_commands::{AngleUnit, Bounds, DrawingUnit, Entity, ProjectSettings};
use kentos_domain::{Document, Slot, Uuid};
use kentos_geometry_core::entity::{entity_area, entity_bounds, entity_length};
use serde::Serialize;

/// The most objects one page gives; a program reads on with the cursor.
pub const PAGE_MAX: usize = 10_000;

/// Which objects a page reads.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    /// Only on this layer (a layer's id).
    pub layer: Option<String>,
    /// Only of these kinds (`line`, `polygon`, `text`…).
    pub kinds: Option<Vec<String>>,
    /// Only those whose box meets this one.
    pub bbox: Option<Bounds>,
    /// After this object (its persistent id), in the drawing's order.
    pub after: Option<String>,
    /// At most this many, at most [`PAGE_MAX`].
    pub limit: Option<usize>,
}

/// One object as a page gives it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Item<'a> {
    /// Its persistent id (lowercase UUID text with hyphens).
    pub uid: String,
    /// Its state stamp (docs/adr/0253 §2): what a call expects of it.
    pub stamp: String,
    pub entity: &'a Entity,
}

/// A page of objects in the drawing's order; `next` continues it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Page<'a> {
    pub items: Vec<Item<'a>>,
    /// The cursor of the next page (the last object's id); none at the end.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// The units of the values a drawing gives and takes (docs/adr/0245):
/// coordinates, lengths and areas are metres in the project's plane whatever
/// the drawing unit, which is only how the windows read and write them
/// (docs/adr/0165 §2).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Units {
    /// Coordinates and lengths: `m`.
    pub length: &'static str,
    /// Areas: `m2`.
    pub area: &'static str,
    /// The project's drawing unit (`mm`, `cm`, `m`): a local project's own, else metres.
    pub drawing: DrawingUnit,
}

/// The units of a project with these settings.
pub fn units(settings: &ProjectSettings) -> Units {
    Units {
        length: "m",
        area: "m2",
        drawing: settings.drawing_unit.unwrap_or(DrawingUnit::M),
    }
}

/// What a measure was taken in (docs/adr/0256 §4): the project's plane, arcs, circles and ellipses from their source
/// (CLAUDE.md §23.3).
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Basis {
    /// The project's system: its EPSG code; 0 for none (a local project) or
    /// for a definition of the project's own.
    pub srid: u32,
    /// Its name: “TUREF / TM33”, a definition's, “Yerel (koordinat sistemi yok)”.
    pub system: String,
    /// `local` or `projected`.
    pub kind: &'static str,
    /// The frame the coordinates and the box are in: `world`, the drawing's
    /// own (the wire's; docs/adr/0256 §5).
    pub frame: &'static str,
}

/// The basis of a measure taken in a project with these settings.
pub fn basis(settings: &ProjectSettings) -> Basis {
    let named = kentos_project::systems::own(settings);
    let (system, kind) = match &named {
        None => ("Yerel (koordinat sistemi yok)".to_owned(), "local"),
        Some(n) => (n.name.clone(), "projected"),
    };
    Basis {
        srid: settings.srid,
        system,
        kind,
        frame: "world",
    }
}

/// An object's measures from its source geometry (not a drawn
/// approximation; CLAUDE.md §23.3), in the units `units` names: metres in the
/// project's plane (`basis`), never the drawing unit.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measure {
    pub uid: String,
    pub kind: String,
    /// Area of a closed shape (`units.area`); none for an open one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
    /// Length of a line or path, perimeter of a closed shape (`units.length`); none for a point or text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    pub bounds: Bounds,
    pub units: Units,
    pub basis: Basis,
}

/// One object of a batch: its measures without the batch's units and basis.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasureItem {
    pub uid: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub area: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    pub bounds: Bounds,
}

/// A batch's sums: of the objects that have an area, of those that have a length.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub count: usize,
    pub area: f64,
    pub length: f64,
}

/// Many objects' measures (docs/adr/0256 §4): each object,
/// the sums, and the units and basis once.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Measures {
    pub items: Vec<MeasureItem>,
    pub totals: Totals,
    pub units: Units,
    pub basis: Basis,
}

/// The most objects a batch measures.
pub const MEASURE_MAX: usize = 1000;

/// The axes and angles a project's values and windows speak (docs/adr/0165
/// §4, docs/adr/0256 §5): on the wire x is east and y north, always; the
/// windows name them X, Y; polar input and readings go from east counter-clockwise.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Conventions {
    /// `cad`: every drawing is read as a CAD one.
    pub workspace: &'static str,
    /// What the wire's x and y are: `east`, `north`.
    pub axes: Axes,
    /// What the windows call the wire's x and y.
    pub labels: Axes,
    /// Where polar angles start and which way they turn.
    pub polar: Polar,
    /// The angle unit the windows show and take: `deg` or `grad`.
    pub angle_unit: AngleUnit,
    /// The drawing's user coordinate system (docs/adr/0261 §5): how its
    /// windows take and show points; absent, the world's. The wire stays
    /// the world: a caller working in the UCS turns its points itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ucs: Option<kentos_commands::UcsNow>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Axes {
    pub x: &'static str,
    pub y: &'static str,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Polar {
    /// `east` or `north`.
    pub zero: &'static str,
    /// `ccw` (counter-clockwise) or `cw`.
    pub turn: &'static str,
}

/// The conventions of a project with these settings.
pub fn conventions(settings: &ProjectSettings) -> Conventions {
    Conventions {
        workspace: "cad",
        axes: Axes {
            x: "east",
            y: "north",
        },
        labels: Axes { x: "X", y: "Y" },
        polar: Polar {
            zero: "east",
            turn: "ccw",
        },
        angle_unit: settings.angle_unit,
        ucs: settings.ucs.map(|u| kentos_commands::UcsNow {
            origin: u.origin,
            angle: u.angle,
            name: settings
                .named_ucs
                .iter()
                .find(|n| n.origin == u.origin && n.angle == u.angle)
                .map(|n| n.name.clone()),
        }),
    }
}

pub fn slot_of(doc: &Document, uid: &str) -> Result<Slot, QueryError> {
    let id = Uuid::parse_str(uid).map_err(|_| {
        QueryError::new(
            "invalid_input",
            format!("“{uid}” bir nesne kimliği değil: küçük harfli, tireli UUID olmalı."),
        )
    })?;
    doc.slot_of(id).ok_or_else(|| {
        QueryError::new(
            "unknown_object",
            format!("{uid} kimlikli nesne bu çizimde yok (silinmiş ya da başka bir çizimin)."),
        )
    })
}

fn uid_text(doc: &Document, slot: Slot) -> String {
    doc.uid(slot).map(|u| u.to_string()).unwrap_or_default()
}

fn meets(a: &Bounds, b: &Bounds) -> bool {
    a.min_x <= b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y && b.min_y <= a.max_y
}

pub fn page<'a>(doc: &'a Document, filter: &Filter) -> Result<Page<'a>, QueryError> {
    let limit = filter.limit.unwrap_or(1000).clamp(1, PAGE_MAX);
    let start = match &filter.after {
        Some(uid) => Some(slot_of(doc, uid)?),
        None => None,
    };
    let objects: Box<dyn Iterator<Item = &Entity>> = match &filter.layer {
        Some(layer) => Box::new(doc.by_layer(layer)),
        None => Box::new(doc.entities()),
    };
    let blocks = std::cell::OnceCell::new();
    let mut past = start.is_none();
    let mut items = Vec::new();
    let mut more = false;
    for e in objects {
        let slot = Slot(e.base().id);
        if !past {
            past = Some(slot) == start;
            continue;
        }
        if let Some(kinds) = &filter.kinds
            && !kinds.iter().any(|k| k == e.kind())
        {
            continue;
        }
        if let Some(bbox) = &filter.bbox {
            let b = measured_bounds(doc, e, &shape(e), &blocks);
            if !meets(&b, bbox) {
                continue;
            }
        }
        if items.len() == limit {
            more = true;
            break;
        }
        items.push(Item {
            uid: uid_text(doc, slot),
            stamp: doc.stamp(slot).unwrap_or_default(),
            entity: e,
        });
    }
    let next = if more {
        items.last().map(|i| i.uid.clone())
    } else {
        None
    };
    Ok(Page { items, next })
}

/// An object's measures.
pub fn measure(doc: &Document, uid: &str) -> Result<Measure, QueryError> {
    let item = item(doc, uid, &std::cell::OnceCell::new())?;
    Ok(Measure {
        uid: item.uid,
        kind: item.kind,
        area: item.area,
        length: item.length,
        bounds: item.bounds,
        units: units(doc.settings()),
        basis: basis(doc.settings()),
    })
}

/// Many objects' measures, at most [`MEASURE_MAX`].
pub fn measure_many(doc: &Document, uids: &[String]) -> Result<Measures, QueryError> {
    if uids.len() > MEASURE_MAX {
        return Err(QueryError::new(
            "invalid_input",
            format!(
                "Bir seferde en çok {MEASURE_MAX} nesne ölçülür ({} verildi); listeyi bölün.",
                uids.len()
            ),
        ));
    }
    let blocks = std::cell::OnceCell::new();
    let items = uids
        .iter()
        .map(|uid| item(doc, uid, &blocks))
        .collect::<Result<Vec<_>, _>>()?;
    let totals = Totals {
        count: items.len(),
        area: items.iter().filter_map(|i| i.area).sum(),
        length: items.iter().filter_map(|i| i.length).sum(),
    };
    Ok(Measures {
        items,
        totals,
        units: units(doc.settings()),
        basis: basis(doc.settings()),
    })
}

fn measured_bounds(
    doc: &Document,
    e: &Entity,
    s: &kentos_geometry_core::entity::Shape,
    blocks: &std::cell::OnceCell<kentos_geometry_core::block::Blocks>,
) -> Bounds {
    if matches!(e, Entity::Insert(_)) {
        let blocks = blocks.get_or_init(|| crate::blocks::core_blocks(doc.blocks()));
        if let Some([min_x, min_y, max_x, max_y]) = crate::blocks::placed_box_in(doc, blocks, e) {
            return Bounds {
                min_x,
                min_y,
                max_x,
                max_y,
            };
        }
    }
    let b = entity_bounds(s);
    Bounds {
        min_x: b.min_x,
        min_y: b.min_y,
        max_x: b.max_x,
        max_y: b.max_y,
    }
}

fn item(
    doc: &Document,
    uid: &str,
    blocks: &std::cell::OnceCell<kentos_geometry_core::block::Blocks>,
) -> Result<MeasureItem, QueryError> {
    let slot = slot_of(doc, uid)?;
    let Some(e) = doc.get(slot) else {
        return Err(QueryError::new(
            "unknown_object",
            format!("{uid} kimlikli nesne bu çizimde yok."),
        ));
    };
    let s = shape(e);
    let b = measured_bounds(doc, e, &s, blocks);
    let (area, length) = match &s {
        // A space's or a slab's rings as one area object: its area net of its holes and its rings' length, what
        // Metraj reads (docs/adr/0776 §2: the API gave none, an agent had to ask cad.spaces.quantities).
        kentos_geometry_core::entity::Shape::Space { parts, .. } => {
            let p = kentos_geometry_core::geom::space::as_polygon(parts);
            (entity_area(&p), entity_length(&p))
        }
        _ => (entity_area(&s), entity_length(&s)),
    };
    Ok(MeasureItem {
        uid: uid.to_owned(),
        kind: e.kind().to_owned(),
        area,
        length,
        bounds: Bounds {
            min_x: b.min_x,
            min_y: b.min_y,
            max_x: b.max_x,
            max_y: b.max_y,
        },
    })
}

/// Why a query or a measure was refused: a stable code and, for people, the cause and how to fix it (the headless
/// host's `HeadlessError` takes it as it is).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryError {
    /// `unknown_method`, `unknown_object`, `invalid_input` … (`kentos_commands::codes`).
    pub code: &'static str,
    pub message: String,
}

impl QueryError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for QueryError {}
