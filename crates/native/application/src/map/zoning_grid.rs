//! `cad.zoning.roads.grid` v1 (Yol ızgarası, docs/adr/9255 §17): a grid of the plan's roads over a rectangle, written as
//! `cad.zoning.roads.create` writes roads (`zoning_roads.rs`), one undo step “Yol ızgarası”; the blocks follow in the same
//! step. The shared cases are `fixtures/commands/v1/cad.zoning.roads.grid.json`.
//!
//! The rectangle's first side runs from `corner` to `along` (u, its length L); the other side is `depth` to the left
//! (v, the left normal; to the right for a negative depth; its extent D). Roads along u stand at offsets across of
//! `start + k (blockDepth + width)`, roads across at offsets along of `start + k (blockLength + crossWidth)`: so a whole
//! block is blockLength × blockDepth between the roads' edges. Without `edges` the first road is a block and half a
//! road in from the side (start = block + width / 2) and a road is drawn while it lies wholly inside (offset + width / 2
//! ≤ extent); with `edges` the first is on the side (start 0), the next ones while they are inside (offset ≤ extent),
//! and a road on the far side when the last is not on it. Each road runs the rectangle's whole length.

use kentos_commands::{
    CommandResult, MAX_GRID_BLOCK, MAX_ZONING_ROADS, Vec2, ZoningRoad, ZoningRoadsCreate,
    ZoningRoadsCreatePlan, ZoningRoadsCreated, ZoningRoadsGrid,
};
use kentos_domain::Document;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::zoning_roads;

/// The undo step's name.
pub const STEP: &str = "Yol ızgarası";
/// The shortest a grid's side may be, m.
const LEAST_SIDE: f64 = 1.0;
/// How near the last offset may come to the far side and stand on it, m.
const ON_SIDE: f64 = 1e-9;

fn fail(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.to_owned())))
}

/// The offsets of the roads across an extent: from `start` every `step`, while `inside` holds.
fn offsets(start: f64, step: f64, extent: f64, width: f64, edges: bool) -> Vec<f64> {
    let mut out = Vec::new();
    let mut k = 0.0;
    loop {
        let at = start + k * step;
        let inside = if edges {
            at <= extent + ON_SIDE
        } else {
            at + width / 2.0 <= extent + ON_SIDE
        };
        if !inside || out.len() > MAX_ZONING_ROADS {
            break;
        }
        out.push(at);
        k += 1.0;
    }
    if edges && out.last().is_none_or(|last| extent - last > ON_SIDE) {
        out.push(extent);
    }
    out
}

/// The grid's roads, as `cad.zoning.roads.create` takes them, or why there are none.
pub(crate) fn roads_of(input: &ZoningRoadsGrid) -> Result<ZoningRoadsCreate, Stop> {
    checks::point(input.corner, "Izgaranın köşesi", "corner")?;
    checks::point(input.along, "Izgaranın ilk kenarının ucu", "along")?;
    for (v, what, path) in [
        (input.depth, "Izgaranın derinliği", "depth"),
        (input.block_length, "Ada boyu", "blockLength"),
        (input.block_depth, "Ada derinliği", "blockDepth"),
    ] {
        checks::finite(v, what, "Metre olarak sonlu bir sayı verin.", path)?;
    }
    let (dx, dy) = (
        input.along.x - input.corner.x,
        input.along.y - input.corner.y,
    );
    let length = kentos_num::hypot(dx, dy);
    if length < LEAST_SIDE {
        return Err(fail(
            codes::INVALID_INPUT,
            "Izgaranın ilk kenarı 1 m'den kısa; köşeden uzakta ikinci bir nokta verin.",
            "along",
        ));
    }
    let extent = input.depth.abs();
    if extent < LEAST_SIDE {
        return Err(fail(
            codes::INVALID_INPUT,
            "Izgaranın derinliği 1 m'den az; ilk kenardan uzakta bir derinlik verin.",
            "depth",
        ));
    }
    for (v, what, path) in [
        (input.block_length, "Ada boyu", "blockLength"),
        (input.block_depth, "Ada derinliği", "blockDepth"),
    ] {
        if v <= 0.0 || v > MAX_GRID_BLOCK {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "{what} 0'dan büyük, en çok {} m olmalı; verilen {}.",
                    zoning_roads::number_text(MAX_GRID_BLOCK),
                    zoning_roads::number_text(v)
                ),
                path,
            ));
        }
    }
    let width = input.width;
    let cross = input.cross_width.unwrap_or(width);
    // The widths are checked with the roads (`plan_road_width`); a step needs them finite and above 0 first.
    for (v, path) in [(width, "width"), (cross, "crossWidth")] {
        checks::finite(
            v,
            "Yolun genişliği",
            "Metre olarak sonlu bir sayı verin.",
            path,
        )?;
        if v <= 0.0 || v > kentos_commands::MAX_PLAN_ROAD_WIDTH {
            return Err(fail(
                codes::PLAN_ROAD_WIDTH,
                format!(
                    "Yolun genişliği {} m; 0'dan büyük, en çok {} m olmalı.",
                    zoning_roads::number_text(v),
                    zoning_roads::number_text(kentos_commands::MAX_PLAN_ROAD_WIDTH)
                ),
                path,
            ));
        }
    }
    let (ux, uy) = (dx / length, dy / length);
    let side = if input.depth < 0.0 { -1.0 } else { 1.0 };
    let (vx, vy) = (-uy * side, ux * side);
    let start = |block: f64, w: f64| if input.edges { 0.0 } else { block + w / 2.0 };
    let across = offsets(
        start(input.block_depth, width),
        input.block_depth + width,
        extent,
        width,
        input.edges,
    );
    let along = offsets(
        start(input.block_length, cross),
        input.block_length + cross,
        length,
        cross,
        input.edges,
    );
    let count = across.len() + along.len();
    if count == 0 {
        return Err(fail(
            codes::INVALID_INPUT,
            "Izgaraya bir yol bile sığmıyor: dikdörtgen bir adadan küçük. Daha büyük bir dikdörtgen ya da daha küçük ada verin.",
            "depth",
        ));
    }
    if count > MAX_ZONING_ROADS {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "Izgara {count} yol çıkarıyor; bir komutta en çok {MAX_ZONING_ROADS}. Daha büyük ada ya da daha küçük dikdörtgen verin."
            ),
            "blockLength",
        ));
    }
    let point = |a: f64, b: f64| Vec2 {
        x: input.corner.x + ux * a + vx * b,
        y: input.corner.y + uy * a + vy * b,
    };
    let road = |from: Vec2, to: Vec2, w: f64| ZoningRoad {
        pts: vec![from, to],
        bulges: None,
        closed: false,
        width: w,
        kind: input.kind,
        turn: None,
    };
    let mut roads: Vec<ZoningRoad> = across
        .iter()
        .map(|&b| road(point(0.0, b), point(length, b), width))
        .collect();
    roads.extend(
        along
            .iter()
            .map(|&a| road(point(a, 0.0), point(a, extent), cross)),
    );
    Ok(ZoningRoadsCreate {
        layer_id: input.layer_id.clone(),
        roads,
        sign_layer_id: input.sign_layer_id.clone(),
        expected_revision: input.expected_revision.clone(),
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningRoadsGrid) -> CommandResult<()> {
    match roads_of(input) {
        Ok(roads) => zoning_roads::validate(cx, &roads),
        Err(stop) => stop.into(),
    }
}

/// The roads and the blocks they would leave; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningRoadsGrid,
) -> CommandResult<ZoningRoadsCreatePlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Yol ızgarası's preview).
pub fn plan_in(doc: &Document, input: &ZoningRoadsGrid) -> CommandResult<ZoningRoadsCreatePlan> {
    match roads_of(input) {
        Ok(roads) => zoning_roads::plan_in(doc, &roads),
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the grid's roads as one undo step; the blocks follow at its end.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsGrid,
) -> CommandResult<ZoningRoadsCreated> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_ROADS_GRID,
        kentos_commands::CAD_ZONING_ROADS_GRID_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsGrid,
) -> CommandResult<ZoningRoadsCreated> {
    match roads_of(&input) {
        Ok(roads) => zoning_roads::write_roads_as(cx, roads, STEP),
        Err(stop) => stop.into(),
    }
}
