//! `cad.symbols.place` v1 (Sembol yerleştir, docs/adr/9377): a library point symbol placed at points, each at its own
//! size and turn, as one undo step “Sembol yerleştir”:
//!
//! - **as the library's symbol:** a point with the symbol's id and its size and turn (`look.symbolPlace`), the given
//!   values as its attributes (the symbol's variable texts read them); it stays the library's;
//! - **as a drawing:** the symbol's lines, filled areas and texts (`kentos_style_library::drawing`) scaled, turned and
//!   moved to each point, written as `cad.entities.create` writes objects;
//! - **as a block:** those objects, at the size and unturned, as one block named after the symbol and its size (the
//!   drawing's own of the name, else a new one added in the step), inserted at each point turned.
//!
//! The symbol is found in the host's library when it gives one (a user's symbol), else in the project's, else in
//! KentOS's. The shared cases are `fixtures/commands/v1/cad.symbols.place.json` (`scripts/fixtures/symbol_place_cases.py`).
//!
//! The checks, in order (the first that fails answers): the places (1 to 10 000), each finite; the size and the angle
//! finite; the size in its range; the expected revision; the layer, as every create command's; then the symbol: as a
//! drawing or a block it must be found (`unknown_symbol`) and be a point symbol of a size of its own
//! (`not_a_point_symbol`, as the library's symbol too when it is found).

use std::collections::BTreeMap;

use kentos_commands::{
    BlockDefinition, BlockId, CommandResult, CommandWarning, EntitiesCreate, Entity, EntityBase,
    EntityGeometry, HatchPattern, HatchPatternType, InsertEntity, MAX_SYMBOL_PAPER_MM,
    MAX_SYMBOL_PLACES, MAX_SYMBOL_WORLD_M, NewObject, ObjectLook, PointEntity, SymbolPlace,
    SymbolPlaceAs, SymbolSizeUnit, SymbolsPlace, SymbolsPlacePlan, SymbolsPlaced, TextAlign, Vec2,
};
use kentos_domain::{Document, Uuid};
use kentos_style_library::drawing::{PieceShape, SymbolDrawing, symbol_drawing};
use serde_json::Value;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;

/// The undo step's name.
pub const STEP: &str = "Sembol yerleştir";

/// What may be written.
struct Checked {
    entities: Vec<Entity>,
    /// As a block: the definition to add first.
    block: Option<BlockDefinition>,
    /// As a block: the block inserted.
    inserted: Option<BlockId>,
    left_out: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn fail(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.to_owned())))
}

/// A library symbol's JSON and an asset's SVG, found in the host's library, the project's, then KentOS's.
struct Found<'a> {
    host: Option<&'a kentos_style_library::library::StyleLibrary>,
    project: &'a [Value],
}

impl Found<'_> {
    fn item(&self, id: &str) -> Option<Value> {
        let own = self
            .project
            .iter()
            .find(|i| i.get("id").and_then(Value::as_str) == Some(id));
        if let Some(i) = own {
            return Some(i.clone());
        }
        if let Some(lib) = self.host
            && let Some(i) = lib.items(None).into_iter().find(|(i, _)| i.id() == id)
        {
            return Some(i.0.value().clone());
        }
        kentos_style_library::system::item(id).map(|i| i.value().clone())
    }

    fn symbol(&self, id: &str) -> Option<Value> {
        self.item(id)?.get("symbol").cloned()
    }

    fn svg(&self, id: &str) -> Option<String> {
        self.item(id)?
            .get("data")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }
}

/// The symbol's own millimetres in the drawing's metres: paper millimetres at the drawing scale, or ground metres.
fn metres_per_mm(doc: &Document, input: &SymbolsPlace, natural: f64) -> f64 {
    match input.unit {
        SymbolSizeUnit::Paper => input.size / natural * doc.settings().plot_scale / 1000.0,
        SymbolSizeUnit::World => input.size / natural,
    }
}

/// A line width of the symbol (its millimetres) as paper millimetres: the size's share on paper.
fn paper_weight(doc: &Document, input: &SymbolsPlace, natural: f64, w: f64) -> f64 {
    let mm = match input.unit {
        SymbolSizeUnit::Paper => w * input.size / natural,
        SymbolSizeUnit::World => w * input.size / natural * 1000.0 / doc.settings().plot_scale,
    };
    mm.clamp(0.0, kentos_commands::MAX_LINE_WEIGHT)
}

/// A filled area's rings as hatches: each ring at an even depth an outer ring, those inside it at the next depth its
/// holes (even-odd, as the symbol fills them).
fn hatches(rings: &[Vec<Vec2>]) -> Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    let inside = |p: Vec2, ring: &[Vec2]| {
        kentos_geometry_core::geometry::point_in_ring(
            [p.x, p.y],
            &ring.iter().map(|q| [q.x, q.y]).collect::<Vec<_>>(),
        )
    };
    let depth: Vec<usize> = rings
        .iter()
        .enumerate()
        .map(|(i, r)| {
            rings
                .iter()
                .enumerate()
                .filter(|(j, o)| *j != i && r.first().is_some_and(|p| inside(*p, o)))
                .count()
        })
        .collect();
    let mut out = Vec::new();
    for (i, r) in rings.iter().enumerate() {
        if !depth[i].is_multiple_of(2) {
            continue;
        }
        let holes = rings
            .iter()
            .enumerate()
            .filter(|(j, h)| depth[*j] == depth[i] + 1 && h.first().is_some_and(|p| inside(*p, r)))
            .map(|(_, h)| h.clone())
            .collect();
        out.push((r.clone(), holes));
    }
    out
}

/// The symbol's drawing as new objects, `m` metres per symbol millimetre, turned `angle` degrees and moved to `at`.
fn objects(
    doc: &Document,
    input: &SymbolsPlace,
    drawing: &SymbolDrawing,
    at: Vec2,
    angle: f64,
) -> Vec<NewObject> {
    let m = metres_per_mm(doc, input, drawing.size);
    let (s, c) = kentos_num::sin_cos(angle.to_radians());
    let place = |p: [f64; 2]| -> Vec2 {
        let (x, y) = (p[0] * m, p[1] * m);
        Vec2 {
            x: at.x + c * x - s * y,
            y: at.y + s * x + c * y,
        }
    };
    let new = |geometry: EntityGeometry, color: &Option<String>, weight: Option<f64>| NewObject {
        geometry,
        color: input.color.clone().or_else(|| color.clone()),
        line_weight: weight.map(|w| paper_weight(doc, input, drawing.size, w)),
        line_type: None,
        line_pattern: None,
        attrs: None,
        label: None,
        symbol: None,
        label_of: None,
        label_scale: None,
        transparency: None,
        order: None,
        background: None,
    };
    let mut out = Vec::new();
    for piece in &drawing.pieces {
        match &piece.shape {
            PieceShape::Line { pts, closed } => {
                let pts: Vec<Vec2> = pts.iter().map(|p| place(*p)).collect();
                if pts.len() < 2 {
                    continue;
                }
                let geometry = if pts.len() == 2 && !closed {
                    EntityGeometry::Line {
                        a: pts[0],
                        b: pts[1],
                        zs: None,
                        ms: None,
                    }
                } else {
                    EntityGeometry::Polyline {
                        pts,
                        bulges: None,
                        zs: None,
                        ms: None,
                        parts: None,
                        closed: *closed,
                        widths: None,
                    }
                };
                out.push(new(geometry, &piece.color, piece.weight));
            }
            PieceShape::Fill { rings } => {
                let rings: Vec<Vec<Vec2>> = rings
                    .iter()
                    .map(|r| r.iter().map(|p| place(*p)).collect())
                    .collect();
                for (ring, holes) in hatches(&rings) {
                    let geometry = EntityGeometry::Hatch {
                        ring,
                        holes: (!holes.is_empty()).then_some(holes),
                        pattern: HatchPattern {
                            kind: HatchPatternType::Solid,
                            angle: 0.0,
                            spacing: 1.0,
                            name: None,
                            scale: None,
                            lines: None,
                            gradient: None,
                            origin: None,
                            tile: None,
                        },
                        assoc: None,
                        boundary: None,
                        annotative: None,
                        z: None,
                    };
                    out.push(new(geometry, &piece.color, None));
                }
            }
            PieceShape::Text {
                at: p,
                text,
                height,
                rotation,
                align,
            } => {
                let geometry = EntityGeometry::Text {
                    p: place(*p),
                    text: text.clone(),
                    height: height * m,
                    rotation: rotation + angle,
                    align: TextAlign::ALL.into_iter().find(|a| a.name() == *align),
                    width_factor: None,
                    mask: false,
                    box_width: None,
                    line_spacing: None,
                    runs: Vec::new(),
                    face: Default::default(),
                    path: None,
                    layout: None,
                    annotative: None,
                    z: None,
                };
                out.push(new(geometry, &piece.color, None));
            }
        }
    }
    out
}

/// The base every object written as the library's symbol or as a block's insert has.
fn base(input: &SymbolsPlace, symbol: Option<String>, look: ObjectLook) -> EntityBase {
    EntityBase {
        look,
        id: 0,
        layer_id: input.layer_id.clone(),
        color: input.color.clone(),
        attrs: input.attrs.clone().unwrap_or_default(),
        label: None,
        symbol,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    }
}

/// The block's name: the symbol's id and the size it is drawn at.
fn block_name(input: &SymbolsPlace) -> String {
    let size = kentos_commands::table_formula::shortest(input.size);
    match input.unit {
        SymbolSizeUnit::Paper => format!("Sembol {} {size} mm", input.symbol),
        SymbolSizeUnit::World => format!("Sembol {} {size} m", input.symbol),
    }
}

fn check(
    doc: &Document,
    library: Option<&kentos_style_library::library::StyleLibrary>,
    input: &SymbolsPlace,
    fresh: impl FnOnce() -> BlockId,
) -> Result<Checked, Stop> {
    if input.at.is_empty() || input.at.len() > MAX_SYMBOL_PLACES {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "Sembolün konacağı 1 ile {MAX_SYMBOL_PLACES} arası yer verin; {} verildi.",
                input.at.len()
            ),
            "at",
        ));
    }
    for (i, p) in input.at.iter().enumerate() {
        checks::point(*p, "Sembolün yerinin", &format!("at[{i}]"))?;
    }
    checks::finite(
        input.size,
        "Sembolün boyu",
        "Boyu sonlu bir sayıyla verin.",
        "size",
    )?;
    checks::finite(
        input.angle,
        "Sembolün dönüşü",
        "Dönüşü derece olarak sonlu bir sayıyla verin.",
        "angle",
    )?;
    let (most, unit) = match input.unit {
        SymbolSizeUnit::Paper => (MAX_SYMBOL_PAPER_MM, "mm (kâğıtta)"),
        SymbolSizeUnit::World => (MAX_SYMBOL_WORLD_M, "m"),
    };
    if !(input.size > 0.0 && input.size <= most) {
        return Err(fail(
            codes::INVALID_SYMBOL_SIZE,
            format!(
                "Sembolün boyu 0'dan büyük ve en çok {most} {unit} olmalı; {} verildi.",
                input.size
            ),
            "size",
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let mut warnings = checks::layer(doc, &input.layer_id)?;
    let found = Found {
        host: library,
        project: &doc.styles().items,
    };
    let symbol = found.symbol(&input.symbol);
    let none = BTreeMap::new();
    let attrs = input.attrs.as_ref().unwrap_or(&none);
    let drawing = match &symbol {
        Some(s) => Some(
            symbol_drawing(s, &|id| found.svg(id), attrs)
                .map_err(|why| fail(codes::NOT_A_POINT_SYMBOL, why, "symbol"))?,
        ),
        None if input.place_as == SymbolPlaceAs::Symbol => {
            warnings.push(CommandWarning {
                code: codes::SYMBOL_NOT_FOUND.into(),
                message: format!(
                    "“{}” sembolü projenin ve KentOS'un kitaplığında bulunamadı; kimliğiyle yazıldı.",
                    input.symbol
                ),
                path: Some("symbol".into()),
            });
            None
        }
        None => {
            return Err(fail(
                codes::UNKNOWN_SYMBOL,
                format!(
                    "“{}” sembolü projenin kitaplığında da KentOS'un kitaplığında da yok; kitaplıktan bir sembol seçin.",
                    input.symbol
                ),
                "symbol",
            ));
        }
    };
    let mut left_out = Vec::new();
    let mut checked = Checked {
        entities: Vec::new(),
        block: None,
        inserted: None,
        left_out: Vec::new(),
        warnings: Vec::new(),
    };
    match (input.place_as, drawing) {
        (SymbolPlaceAs::Symbol, _) => {
            let look = ObjectLook {
                symbol_place: Some(SymbolPlace {
                    size: input.size,
                    unit: input.unit,
                    angle: input.angle,
                }),
                ..ObjectLook::default()
            };
            checked.entities = input
                .at
                .iter()
                .map(|p| {
                    Entity::Point(PointEntity {
                        base: base(input, Some(input.symbol.clone()), look.clone()),
                        p: *p,
                        z: None,
                        parts: None,
                    })
                })
                .collect();
        }
        (SymbolPlaceAs::Drawing, Some(d)) => {
            left_out.clone_from(&d.left_out);
            let objects: Vec<NewObject> = input
                .at
                .iter()
                .flat_map(|p| objects(doc, input, &d, *p, input.angle))
                .collect();
            checked.entities = created(doc, input, objects)?;
        }
        (SymbolPlaceAs::Block, Some(d)) => {
            left_out.clone_from(&d.left_out);
            let name = block_name(input);
            let (def, added) = match doc.block_named(&name) {
                Some(b) => (b.clone(), false),
                None => {
                    let objects = objects(doc, input, &d, Vec2 { x: 0.0, y: 0.0 }, 0.0);
                    // A definition's objects are numbered 1, 2, 3 … as a file reads them.
                    let mut entities = created(doc, input, objects)?;
                    for (i, e) in entities.iter_mut().enumerate() {
                        e.base_mut().id = u32::try_from(i + 1).unwrap_or(u32::MAX);
                    }
                    let def = BlockDefinition {
                        id: fresh(),
                        name,
                        base: Vec2 { x: 0.0, y: 0.0 },
                        entities,
                        attributes: Vec::new(),
                        description: Some(format!("Sembol yerleştir: “{}”", input.symbol)),
                        units: None,
                        card: None,
                        dynamic: None,
                        xref: None,
                    };
                    (def, true)
                }
            };
            checked.inserted = Some(def.id);
            checked.entities = input
                .at
                .iter()
                .map(|p| {
                    Entity::Insert(InsertEntity {
                        arch: Default::default(),
                        clipping: None,
                        parameters: Default::default(),
                        attribute_places: Default::default(),
                        base: EntityBase {
                            attrs: Default::default(),
                            ..base(input, None, ObjectLook::default())
                        },
                        block: def.id,
                        p: *p,
                        scale: 1.0,
                        y_scale: None,
                        rotation: input.angle.to_radians(),
                        mirror: false,
                        annotative: None,
                        z: None,
                    })
                })
                .collect();
            checked.block = added.then_some(def);
        }
        (_, None) => unreachable!("as a drawing or a block the symbol was found"),
    }
    if !left_out.is_empty() {
        warnings.push(CommandWarning {
            code: codes::SYMBOL_PART_LEFT_OUT.into(),
            message: format!(
                "Sembolün çizim nesnesi olmayan parçaları çizilmedi: {}.",
                left_out.join(", ")
            ),
            path: Some("symbol".into()),
        });
    }
    checked.left_out = left_out;
    checked.warnings = warnings;
    Ok(checked)
}

/// The objects as `cad.entities.create` would write them (its checks too), on the input's layer.
fn created(
    doc: &Document,
    input: &SymbolsPlace,
    objects: Vec<NewObject>,
) -> Result<Vec<Entity>, Stop> {
    let create = EntitiesCreate {
        layer_id: input.layer_id.clone(),
        objects,
        operation: None,
        expected_revision: None,
    };
    match crate::create::plan_in(doc, &create) {
        CommandResult::Completed { output, .. } => Ok(output.entities),
        CommandResult::Failed { error, .. } => Err(Stop::failed(error)),
        other => Err(Stop::failed(error(
            codes::INVALID_INPUT,
            format!("Sembolün çizimi yazılamadı ({other:?})."),
            Some("symbol".into()),
        ))),
    }
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &SymbolsPlace) -> CommandResult<()> {
    match check(cx.doc, cx.library(), input, || BlockId([0; 16])) {
        Ok(c) => CommandResult::Completed {
            output: (),
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would write now; writes nothing (a new block keeps a zero id here; execute gives it its own).
pub fn plan(cx: &ExecutionContext<'_>, input: &SymbolsPlace) -> CommandResult<SymbolsPlacePlan> {
    plan_on(cx.doc, cx.library(), input)
}

/// [`plan`] over a document and the host's library (Sembol yerleştir's ghost).
pub fn plan_on(
    doc: &Document,
    library: Option<&kentos_style_library::library::StyleLibrary>,
    input: &SymbolsPlace,
) -> CommandResult<SymbolsPlacePlan> {
    let cx_doc = doc;
    match check(cx_doc, library, input, || BlockId([0; 16])) {
        Ok(c) => CommandResult::Completed {
            output: SymbolsPlacePlan {
                entities: c.entities,
                block: c.block,
                left_out: c.left_out,
                revision: cx_doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the objects, and a new block first, as one undo step.
pub fn execute(cx: &mut ExecutionContext<'_>, input: SymbolsPlace) -> CommandResult<SymbolsPlaced> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SYMBOLS_PLACE,
        kentos_commands::CAD_SYMBOLS_PLACE_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: SymbolsPlace,
) -> CommandResult<SymbolsPlaced> {
    let library = cx.library();
    let c = match check(cx.doc, library, &input, || {
        BlockId(*Uuid::now_v7().as_bytes())
    }) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    let added = c.block.is_some();
    if let Some(def) = c.block
        && let Err(refused) = cx.doc.add_block(def)
    {
        return Stop::failed(error(codes::BLOCK_REFUSED, refused.to_string(), None)).into();
    }
    let slots = match cx.doc.add_many(c.entities, STEP) {
        Ok(s) => s,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    let uids = slots
        .iter()
        .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
        .collect();
    CommandResult::Completed {
        output: SymbolsPlaced {
            uids,
            ids: slots.iter().map(|s| s.0).collect(),
            block: c.inserted,
            added,
            left_out: c.left_out,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
