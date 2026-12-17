//! `cad.zoning.roads.areas` v1 (Yol alanları, docs/adr/9255 §47): the closed areas e-Plan asks of a plan's roads, drawn
//! from their cross-section — every block's sidewalk round it and every road's median, worked out by the core's
//! `ops::plan_road_areas` (the document's follower redraws them with it when the roads change, §50). The old areas go
//! by the drawing's rules (docs/adr/9401 §10), in the same step. The headless server, Python and MCP run it from the
//! catalog; the shared cases are `fixtures/commands/v1/cad.zoning.roads.areas.json`
//! (`scripts/fixtures/zoning_road_areas_cases.py`).

use kentos_commands::{
    CommandResult, CommandWarning, EntitiesCreate, EntitiesDelete, EntityGeometry, NewObject,
    PlanPart, ZONING_ROAD_AREA_ATTR, ZoningRoadAreas, ZoningRoadAreasMade, ZoningRoadAreasPlan,
};
use kentos_domain::Document;
use kentos_domain::plan_sources::{area_geometry, areas_of};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::ops::plan_road_areas::road_areas;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete};

/// The undo step's name.
pub const STEP: &str = "Yol alanları";
/// What the areas are, as their attribute says.
pub const SIDEWALK: &str = kentos_commands::ROAD_AREA_SIDEWALK;
pub const MEDIAN: &str = kentos_commands::ROAD_AREA_MEDIAN;

fn object(a: &Area, what: &str) -> NewObject {
    let (pts, bulges, holes) = area_geometry(a);
    NewObject {
        geometry: EntityGeometry::Polygon {
            pts,
            bulges,
            holes,
            zs: None,
            parts: None,
        },
        color: None,
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(std::iter::once((ZONING_ROAD_AREA_ATTR.to_owned(), what.to_owned())).collect()),
        label: None,
        label_of: None,
        label_scale: None,
        symbol: None,
        order: None,
        transparency: None,
        background: None,
    }
}

/// What may be written.
struct Checked {
    sidewalks: u32,
    medians: u32,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn check(doc: &Document, input: &ZoningRoadAreas) -> Result<Checked, Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    if !doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .any(|e| e.base().look.plan_part == Some(PlanPart::Road))
    {
        return Err(Stop::failed(error(
            codes::NO_ZONING_PLAN,
            "Planın yolu yok: yol alanları yolların kaldırımından ve refüjünden çizilir. Önce Yol ile planın yollarını çizin.".into(),
            None,
        )));
    }
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = crate::marks::marked(doc, ZONING_ROAD_AREA_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski yol alanları", &name),
            None,
        ))
    })?;
    let blocks: Vec<Area> = doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Block))
        .flat_map(areas_of)
        .collect();
    let areas = road_areas(&blocks, &kentos_domain::road_areas_follow::area_roads(doc));
    let sidewalks = u32::try_from(areas.sidewalks.len()).unwrap_or(u32::MAX);
    let medians = u32::try_from(areas.medians.len()).unwrap_or(u32::MAX);
    let objects: Vec<NewObject> = areas
        .sidewalks
        .iter()
        .map(|a| object(a, SIDEWALK))
        .chain(areas.medians.iter().map(|a| object(a, MEDIAN)))
        .collect();
    Ok(Checked {
        sidewalks,
        medians,
        objects,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningRoadAreas) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|c| c.warnings))
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasPlan> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningRoadAreasPlan {
                sidewalks: c.sidewalks,
                medians: c.medians,
                objects: c.objects,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old areas away and draws the new ones as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasMade> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_ROADS_AREAS,
        kentos_commands::CAD_ZONING_ROADS_AREAS_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadAreas,
) -> CommandResult<ZoningRoadAreasMade> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    if !c.removed.is_empty() {
        let gone = delete::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesDelete {
                uids: c.removed.clone(),
                expected_revision: None,
            },
        );
        if !matches!(gone, CommandResult::Completed { .. }) {
            return crate::trim::relay(gone);
        }
    }
    let created = if c.objects.is_empty() {
        Vec::new()
    } else {
        let made = create::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesCreate {
                layer_id: input.layer_id,
                objects: c.objects,
                operation: None,
                expected_revision: None,
            },
        );
        match made {
            CommandResult::Completed { output, .. } => output.created,
            other => return crate::trim::relay(other),
        }
    };
    CommandResult::Completed {
        output: ZoningRoadAreasMade {
            sidewalks: c.sidewalks,
            medians: c.medians,
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
