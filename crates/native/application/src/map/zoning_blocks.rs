//! `cad.zoning.blocks.define` v1 (Ada, docs/adr/9255 §29): a block of the zoning plan defined by hand, the region
//! around a point as `cad.entities.boundary` finds it, written on the plan's decision layer with its number. The plan's
//! layers are opened first when the drawing lacks them (as the first road opens them), in the same step. The shared
//! cases are `fixtures/commands/v1/cad.zoning.blocks.define.json` (`scripts/fixtures/zoning_blocks_cases.py`).

use std::collections::BTreeMap;

use kentos_commands::{
    BLOCK_NUMBER_FIELD, CommandResult, EntitiesBoundary, MAX_BLOCK_NUMBER, NewLook,
    ZoningBlockDefinePlan, ZoningBlockDefined, ZoningBlocksDefine,
};
use kentos_domain::Document;
use kentos_domain::plan_sources::areas_of;
use kentos_geometry_core::geom::region::inside_area;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, entities_boundary, zoning_roads, zoning_uses};

/// The undo step's name.
pub const STEP: &str = "Ada tanımla";

/// The number the next block takes: one more than the largest whole number the decision areas have, else 1.
pub fn next_number(doc: &Document) -> String {
    let most = zoning_uses::decision_slots(doc)
        .into_iter()
        .filter_map(|s| doc.get(s))
        .filter_map(|e| {
            e.base()
                .attrs
                .get(BLOCK_NUMBER_FIELD)?
                .trim()
                .parse::<u64>()
                .ok()
        })
        .max();
    most.map_or(1, |n| n.saturating_add(1)).to_string()
}

/// The decision area `at` lies in, by its number (empty without one).
fn block_at(doc: &Document, at: kentos_commands::Vec2) -> Option<String> {
    let p = kentos_geometry_core::Vec2::new(at.x, at.y);
    zoning_uses::decision_slots(doc)
        .into_iter()
        .filter_map(|s| doc.get(s))
        .find(|e| areas_of(e).iter().any(|a| inside_area(a, p)))
        .map(|e| {
            e.base()
                .attrs
                .get(BLOCK_NUMBER_FIELD)
                .map(|n| n.trim().to_owned())
                .unwrap_or_default()
        })
}

/// The boundary command's input for the block numbered `number` on `layer`.
fn boundary_input(input: &ZoningBlocksDefine, layer: String, number: &str) -> EntitiesBoundary {
    EntitiesBoundary {
        at: input.at,
        layer_id: layer,
        boundaries: input.boundaries.clone(),
        boundary_layer: input.boundary_layer.clone(),
        islands: Some(true),
        look: NewLook {
            color: None,
            line_weight: None,
            attrs: Some(BTreeMap::from([(
                BLOCK_NUMBER_FIELD.to_owned(),
                number.to_owned(),
            )])),
            label: None,
            symbol: None,
        },
        expected_revision: input.expected_revision.clone(),
    }
}

/// The number checked and chosen; the point checked against the blocks there are.
fn check(doc: &Document, input: &ZoningBlocksDefine) -> Result<String, Stop> {
    let number = match &input.number {
        Some(n) => {
            let n = n.trim();
            if n.is_empty() || n.chars().count() > MAX_BLOCK_NUMBER {
                return Err(Stop::failed(error(
                    codes::INVALID_INPUT,
                    format!(
                        "Ada numarası 1–{MAX_BLOCK_NUMBER} karakterdir; boş bırakılırsa sıradaki numara verilir."
                    ),
                    Some("number".into()),
                )));
            }
            n.to_owned()
        }
        None => next_number(doc),
    };
    checks::point(input.at, "Adanın noktasının", "at")?;
    if let Some(n) = block_at(doc, input.at) {
        let which = if n.is_empty() {
            String::new()
        } else {
            format!(" (Ada {n})")
        };
        return Err(Stop::failed(error(
            codes::ALREADY_A_BLOCK,
            format!(
                "Tıklanan yer zaten bir ada{which}; yeni ada tanımlanmadı. Kullanımını Kullanım, koşullarını Yapılaşma verir."
            ),
            Some("at".into()),
        )));
    }
    Ok(number)
}

/// The decision layer, or the active one while the drawing has none (the region is the same; the layer opens on
/// execute).
fn layer_of(doc: &Document) -> String {
    zoning_roads::class_layer(doc, "karar-alani")
        .unwrap_or_else(|| doc.layers().active().to_owned())
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningBlocksDefine) -> CommandResult<()> {
    match plan(cx, input) {
        CommandResult::Completed { warnings, .. } => CommandResult::Completed {
            output: (),
            warnings,
        },
        other => crate::trim::relay(other),
    }
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningBlocksDefine,
) -> CommandResult<ZoningBlockDefinePlan> {
    let number = match check(cx.doc, input) {
        Ok(n) => n,
        Err(stop) => return stop.into(),
    };
    let boundary = boundary_input(input, layer_of(cx.doc), &number);
    match entities_boundary::plan_in(cx.doc, cx.store, &boundary) {
        CommandResult::Completed { output, warnings } => match output.entities.into_iter().next() {
            Some(entity) => CommandResult::Completed {
                output: ZoningBlockDefinePlan {
                    entity,
                    number,
                    revision: output.revision,
                },
                warnings,
            },
            None => Stop::failed(error(
                codes::NOT_ENCLOSED,
                "Bölge bulunamadı.".into(),
                Some("at".into()),
            ))
            .into(),
        },
        other => crate::trim::relay(other),
    }
}

/// Checks `input` again, opens the plan's layers when the drawing lacks them and writes the block, one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningBlocksDefine,
) -> CommandResult<ZoningBlockDefined> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_BLOCKS_DEFINE,
        kentos_commands::CAD_ZONING_BLOCKS_DEFINE_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningBlocksDefine,
) -> CommandResult<ZoningBlockDefined> {
    let number = match check(cx.doc, &input) {
        Ok(n) => n,
        Err(stop) => return stop.into(),
    };
    // Every refusal the boundary has, before anything is written (the layers opened are not taken back otherwise).
    let probe = boundary_input(&input, layer_of(cx.doc), &number);
    if let Err(result) = match entities_boundary::plan_in(cx.doc, cx.store, &probe) {
        CommandResult::Completed { .. } => Ok(()),
        other => Err(crate::trim::relay(other)),
    } {
        return result;
    }
    cx.doc.name_step(STEP);
    let mut warnings = match zoning_roads::open_plan(cx.doc, STEP) {
        Ok(w) => w,
        Err(stop) => return stop.into(),
    };
    let boundary = boundary_input(&input, layer_of(cx.doc), &number);
    let made = match cx.store {
        Some(store) => {
            entities_boundary::execute(&mut ExecutionContext::with_store(cx.doc, store), boundary)
        }
        None => entities_boundary::execute(&mut ExecutionContext::new(cx.doc), boundary),
    };
    match made {
        CommandResult::Completed {
            output,
            warnings: w,
        } => {
            warnings.extend(w);
            CommandResult::Completed {
                output: ZoningBlockDefined {
                    uid: output.created.first().cloned().unwrap_or_default(),
                    id: output.ids.first().copied().unwrap_or_default(),
                    number,
                    revision: cx.doc.revision().to_string(),
                },
                warnings,
            }
        }
        other => crate::trim::relay(other),
    }
}
