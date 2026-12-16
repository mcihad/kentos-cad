//! `cad.zoning.design.set` v1 (Planın ayarları, docs/adr/9255 §25): the plan's corner rule, the floor area a person is
//! given and the district's population, changed as one undo step; a new corner rule works the blocks out again at the
//! step's end (the plan follows its settings, §8). The plan says how many blocks the new rule changes before it is
//! made.

use std::collections::HashSet;

use kentos_commands::{
    CommandResult, PlanCornerPreset, PlanDesign, ZoningDesignDone, ZoningDesignSet,
    plan_design_problem,
};
use kentos_domain::Document;
use kentos_geometry_core::geom::arrangement::Area;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes};

/// The undo step's name.
pub const STEP: &str = "Planın ayarları";

/// A block's outline as a key: its vertices' bits, sorted (as Yol düzenle counts the blocks a change leaves).
fn key(a: &Area) -> Vec<(u64, u64)> {
    let mut out: Vec<(u64, u64)> = std::iter::once(&a.outer)
        .chain(a.holes.iter())
        .flat_map(|r| r.pts.iter().map(|p| (p.x.to_bits(), p.y.to_bits())))
        .collect();
    out.sort_unstable();
    out
}

fn check(doc: &Document, input: &ZoningDesignSet) -> Result<(PlanDesign, ZoningDesignDone), Stop> {
    if input.preset.is_none()
        && input.corners.is_none()
        && input.person_area.is_none()
        && input.district_population.is_none()
    {
        return Err(Stop::failed(error(
            codes::INVALID_INPUT,
            "Planın değişecek ayarı verilmedi; köşe kuralı, kişi başına alan ya da ilçe nüfusundan en az birini verin."
                .into(),
            None,
        )));
    }
    if input.preset.is_some() && input.corners.is_some() {
        return Err(Stop::failed(error(
            codes::INVALID_INPUT,
            "Köşe kuralı ya hazır kuraldan (preset) ya da verilen kuraldan (corners) gelir; ikisi birden verilmez."
                .into(),
            Some("corners".into()),
        )));
    }
    if let Some(a) = input.person_area {
        checks::finite(
            a,
            "Kişi başına inşaat alanı",
            "Metrekare olarak sonlu bir sayı verin.",
            "personArea",
        )?;
    }
    let Some(now) = doc.zoning_plan().and_then(|z| z.design.as_ref()) else {
        return Err(Stop::failed(error(
            codes::NO_ZONING_PLAN,
            "Projede yollarından çizilen imar planı yok; önce Yol ile planın ilk yolunu çizin."
                .into(),
            None,
        )));
    };
    let mut next = now.clone();
    if let Some(p) = input.preset {
        next.corners = p.corners();
    }
    if let Some(c) = &input.corners {
        next.corners = c.clone();
    }
    if let Some(a) = input.person_area {
        next.person_area = a;
    }
    match input.district_population {
        Some(0) => next.district_population = None,
        Some(n) => next.district_population = Some(n),
        None => {}
    }
    if let Some(why) = plan_design_problem(&next) {
        let (path, words) = why.split_once(": ").unwrap_or(("", why.as_str()));
        let path = path.trim_start_matches("design.");
        return Err(Stop::failed(error(
            codes::INVALID_PLAN_DESIGN,
            format!("Planın ayarı geçerli değil: {words}."),
            (!path.is_empty()).then(|| path.to_owned()),
        )));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let before = doc
        .plan_faces_by(&now.corners)
        .map(|f| f.blocks)
        .unwrap_or_default();
    let after = doc
        .plan_faces_by(&next.corners)
        .map(|f| f.blocks)
        .unwrap_or_default();
    let kept: HashSet<Vec<(u64, u64)>> = before.iter().map(key).collect();
    let changed = after.iter().filter(|a| !kept.contains(&key(a))).count();
    let done = ZoningDesignDone {
        design: next.clone(),
        preset: PlanCornerPreset::of(&next.corners),
        blocks: u32::try_from(after.len()).unwrap_or(u32::MAX),
        changed_blocks: u32::try_from(changed).unwrap_or(u32::MAX),
        revision: doc.revision().to_string(),
    };
    Ok((next, done))
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningDesignSet) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &ZoningDesignSet) -> CommandResult<ZoningDesignDone> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (the settings' preview).
pub fn plan_in(doc: &Document, input: &ZoningDesignSet) -> CommandResult<ZoningDesignDone> {
    match check(doc, input) {
        Ok((_, done)) => CommandResult::Completed {
            output: done,
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the plan's settings as one undo step; the blocks follow at its end.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningDesignSet,
) -> CommandResult<ZoningDesignDone> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_DESIGN_SET,
        kentos_commands::CAD_ZONING_DESIGN_SET_VERSION,
        input,
        write,
    )
}

fn write(cx: &mut ExecutionContext<'_>, input: ZoningDesignSet) -> CommandResult<ZoningDesignDone> {
    let (next, mut done) = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    let Some(mut data) = cx.doc.zoning_plan().cloned() else {
        return Stop::failed(error(
            codes::NO_ZONING_PLAN,
            "Projede imar planı yok.".into(),
            None,
        ))
        .into();
    };
    data.design = Some(next);
    cx.doc.set_zoning_plan(Some(data), STEP);
    done.revision = cx.doc.revision().to_string();
    CommandResult::Completed {
        output: done,
        warnings: Vec::new(),
    }
}
