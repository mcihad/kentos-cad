//! `cad.zoning.blocks.number` v1 (Adaları numarala, docs/adr/9255 §32): the plan's blocks numbered from the north-west
//! of the area clockwise, continuing from the neighbourhood's last number (AADHY m.21), one undo step. The order is a
//! fixed rule over the blocks' centroids: round their area-weighted centroid, clockwise from the block farthest
//! north-west, equal directions the nearer first, then the drawing's order. The shared cases are
//! `fixtures/commands/v1/cad.zoning.blocks.number.json` (`scripts/fixtures/zoning_block_numbers_cases.py`).

use kentos_commands::{
    BLOCK_NUMBER_FIELD, BlockNumberRow, CommandResult, Entity, ZoningBlocksNumber,
    ZoningBlocksNumbered,
};
use kentos_domain::plan_sources::areas_of;
use kentos_domain::{Document, Slot};
use kentos_geometry_core::geom::centroid::shape_centroid;
use kentos_geometry_core::geom::region::net_area;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, zoning_uses};

/// The undo step's name.
pub const STEP: &str = "Adaları numarala";

/// The blocks to number: the ones given, else every decision area.
fn chosen(doc: &Document, input: &ZoningBlocksNumber) -> Result<Vec<Slot>, Stop> {
    match &input.uids {
        Some(uids) => {
            checks::uids(uids, "Numaralanacak ada yok.")?;
            let found = checks::named(doc, uids)?;
            let mut out = Vec::with_capacity(found.len());
            for (at, slot, e, _) in found {
                if !zoning_uses::is_decision(doc, e) {
                    return Err(Stop::failed(error(
                        codes::NOT_A_DECISION,
                        "Nesne imar planının adası değil; numara adaya verilir. Adayı Ada ile tanımlayın.".into(),
                        Some(format!("uids[{at}]")),
                    )));
                }
                out.push(slot);
            }
            Ok(out)
        }
        None => Ok(zoning_uses::decision_slots(doc)),
    }
}

/// The blocks in their numbering order.
pub fn order(doc: &Document, slots: &[Slot]) -> Vec<Slot> {
    let mut items: Vec<(Slot, kentos_geometry_core::Vec2, f64)> = slots
        .iter()
        .filter_map(|s| {
            let e: &Entity = doc.get(*s)?;
            let c = shape_centroid(&crate::geometry::shape(e))?;
            let area: f64 = areas_of(e).iter().map(net_area).sum();
            Some((*s, kentos_geometry_core::Vec2::new(c.x, c.y), area))
        })
        .collect();
    if items.is_empty() {
        return Vec::new();
    }
    let total: f64 = items.iter().map(|i| i.2).sum();
    let (cx, cy) = if total > 0.0 {
        (
            items.iter().map(|i| i.1.x * i.2).sum::<f64>() / total,
            items.iter().map(|i| i.1.y * i.2).sum::<f64>() / total,
        )
    } else {
        let n = items.len() as f64;
        (
            items.iter().map(|i| i.1.x).sum::<f64>() / n,
            items.iter().map(|i| i.1.y).sum::<f64>() / n,
        )
    };
    // The start: the block farthest north-west, the first of equals.
    let start = items.iter().enumerate().fold(0, |best, (k, i)| {
        let (b, n) = (&items[best].1, &i.1);
        if (n.y - n.x) > (b.y - b.x) { k } else { best }
    });
    let angle = |p: kentos_geometry_core::Vec2| kentos_num::atan2(p.y - cy, p.x - cx);
    let from = angle(items[start].1);
    let turn = |p: kentos_geometry_core::Vec2| {
        let d = (from - angle(p)).rem_euclid(kentos_num::TAU);
        if d >= kentos_num::TAU { 0.0 } else { d }
    };
    let dist = |p: kentos_geometry_core::Vec2| kentos_num::hypot(p.x - cx, p.y - cy);
    let start_slot = items[start].0;
    items.sort_by(|a, b| {
        (b.0 == start_slot)
            .cmp(&(a.0 == start_slot))
            .then(turn(a.1).total_cmp(&turn(b.1)))
            .then(dist(a.1).total_cmp(&dist(b.1)))
            .then(a.0.0.cmp(&b.0.0))
    });
    items.into_iter().map(|i| i.0).collect()
}

fn check(doc: &Document, input: &ZoningBlocksNumber) -> Result<Vec<(Slot, String, String)>, Stop> {
    let slots = chosen(doc, input)?;
    if slots.is_empty() {
        return Err(Stop::failed(error(
            codes::NO_PLAN_AREAS,
            "Numaralanacak ada yok: önce Ada ile adaları tanımlayın ya da yolları çizin.".into(),
            None,
        )));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let layers = doc.layers();
    if let Some(e) = slots
        .iter()
        .filter_map(|s| doc.get(*s))
        .find(|e| layers.is_locked(&e.base().layer_id))
    {
        let name = layers
            .get(&e.base().layer_id)
            .map_or(e.base().layer_id.as_str(), |n| n.name.as_str())
            .to_owned();
        return Err(Stop::failed(error(
            codes::LAYER_LOCKED,
            format!(
                "Bir ada kilitli “{name}” katmanında; hiçbir ada numaralanmadı. Kilidi Katmanlar panelinden açın."
            ),
            None,
        )));
    }
    Ok(order(doc, &slots)
        .into_iter()
        .enumerate()
        .filter_map(|(k, s)| {
            let uid = doc.uid(s)?.to_string();
            let number = input.after.saturating_add(1 + k as u64).to_string();
            Some((s, uid, number))
        })
        .collect())
}

fn rows(list: &[(Slot, String, String)]) -> Vec<BlockNumberRow> {
    list.iter()
        .map(|(_, uid, number)| BlockNumberRow {
            uid: uid.clone(),
            number: number.clone(),
        })
        .collect()
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningBlocksNumber) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningBlocksNumber,
) -> CommandResult<ZoningBlocksNumbered> {
    match check(cx.doc, input) {
        Ok(list) => CommandResult::Completed {
            output: ZoningBlocksNumbered {
                blocks: rows(&list),
                revision: cx.doc.revision().to_string(),
            },
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the numbers as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningBlocksNumber,
) -> CommandResult<ZoningBlocksNumbered> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_BLOCKS_NUMBER,
        kentos_commands::CAD_ZONING_BLOCKS_NUMBER_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningBlocksNumber,
) -> CommandResult<ZoningBlocksNumbered> {
    let list = match check(cx.doc, &input) {
        Ok(l) => l,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    for (slot, _, number) in &list {
        let Some(e) = cx.doc.get(*slot) else { continue };
        if e.base().attrs.get(BLOCK_NUMBER_FIELD) == Some(number) {
            continue;
        }
        let mut next = e.clone();
        next.base_mut()
            .attrs
            .insert(BLOCK_NUMBER_FIELD.to_owned(), number.clone());
        cx.doc.update(*slot, next);
    }
    CommandResult::Completed {
        output: ZoningBlocksNumbered {
            blocks: rows(&list),
            revision: cx.doc.revision().to_string(),
        },
        warnings: Vec::new(),
    }
}
