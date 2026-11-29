//! `cad.sheets.permit` v1 (Ruhsat takımı, docs/adr/8037): a phase's architectural set made of the project in one undo
//! step: the künye written into the drawing's variables, the calculation tables found or made (`calc_tables::ensure`),
//! then the sheets (`permit_set::write`). Ruhsat takımı's window writes through it; the headless host, Python and MCP
//! run it from the catalog. The shared cases are `fixtures/commands/v1/cad.sheets.permit.json`
//! (`scripts/fixtures/sheets_permit_cases.py`).
//!
//! Everything that can refuse the set is asked before anything is written: the set's sheets are planned without its
//! tables first (no storey, an unknown building, no drawing, plans larger than A0). The tables only add sheets. The
//! model quality control form's answers are the standards package's (`form_host`): a program that runs none refuses a
//! set whose drawing has the form.
//!
//! The write is a group inside the command's step (`Document::begin_group`): the book's change then belongs to the
//! drawing's undo step with the tables and the künye, as a group's always does (docs/adr/0590); outside a group the
//! sheet designer keeps the book's history. A refusal takes everything back.

use std::collections::BTreeSet;

use kentos_commands::{
    CommandResult, PermitPhase, PermitSheet, PermitTable, SheetsPermit, SheetsPermitDone,
    SheetsPermitPlan,
};
use kentos_domain::Document;
use kentos_sheet::permit::{self, Phase};

use crate::calc_tables::{self, CalcTable};
use crate::checks::{self, Stop, error};
use crate::permit_set::{self, ListSheet, PermitSet};
use crate::{ExecutionContext, codes, form_host};

/// The undo step's name.
pub const STEP: &str = "Ruhsat takımı";

/// The sheet model's phase.
pub fn phase_of(phase: PermitPhase) -> Phase {
    match phase {
        PermitPhase::Preliminary => Phase::Preliminary,
        PermitPhase::Permit => Phase::Permit,
        PermitPhase::Application => Phase::Application,
    }
}

/// The command's phase of the sheet model's.
pub fn phase_from(phase: Phase) -> PermitPhase {
    match phase {
        Phase::Preliminary => PermitPhase::Preliminary,
        Phase::Permit => PermitPhase::Permit,
        Phase::Application => PermitPhase::Application,
    }
}

fn values_of(input: &SheetsPermit) -> Vec<(String, String)> {
    input
        .values
        .iter()
        .map(|v| (v.name.clone(), v.text.clone()))
        .collect()
}

/// Whether `name` is the künye's: one of its particulars, the dated scope decision's, the notes, or one of the
/// drawing's own variables.
fn known(doc: &Document, name: &str) -> bool {
    let fold = |s: &str| kentos_sheet::expr::fold(s);
    let name = fold(name);
    permit::PARTICULARS.iter().any(|(n, _, _)| fold(n) == name)
        || kentos_digital_project::scope::inputs()
            .iter()
            .any(|i| fold(&i.name) == name)
        || fold("notlar") == name
        || doc
            .settings()
            .variables
            .iter()
            .any(|v| fold(&v.name) == name)
}

fn check(doc: &Document, input: &SheetsPermit) -> Result<(), Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    for (i, v) in input.values.iter().enumerate() {
        if !known(doc, &v.name) {
            return Err(checks::fail(
                codes::INVALID_INPUT,
                format!(
                    "“{}” künyenin bir bilgisi ya da çizimin bir değişkeni değil; künyenin bilgilerinden birinin adını \
                     verin (proje_adi, ada, parsel …).",
                    v.name
                ),
                &format!("values[{i}].name"),
            ));
        }
    }
    if input.renovation && !permit_set::renovates(doc) {
        return Err(checks::fail(
            codes::INVALID_INPUT,
            "Çizimde tadilat yok: duran bir duvar ve kaldırılan ya da eklenen bir duvar, kapı ya da pencere gerekir. \
             Takımı tadilatsız kurun."
                .into(),
            "renovation",
        ));
    }
    // The sheets without the tables: what refuses the set refuses it here; the tables only add sheets.
    permit_set::pages(
        doc,
        phase_of(input.phase),
        &[],
        &[],
        input.renovation,
        input.building.as_deref(),
    )?;
    Ok(())
}

/// The calculation tables as the set takes them: the lists that are sheets of their own (the room list, the joinery
/// list, the quality form; docs/adr/8038), the rest the calculation sheet's.
fn set_of(doc: &Document, input: &SheetsPermit, tables: &[CalcTable]) -> PermitSet {
    let plot = doc.settings().plot_scale.round().max(1.0) as u32;
    PermitSet {
        phase: phase_of(input.phase),
        values: values_of(input),
        tables: tables
            .iter()
            .filter(|c| c.list.is_none())
            .map(|c| (c.label.to_owned(), c.bounds))
            .collect(),
        lists: tables
            .iter()
            .filter_map(|c| {
                c.list.map(|kind| ListSheet {
                    title: c.label.to_owned(),
                    kind,
                    bounds: c.bounds,
                    scale: c.scale.unwrap_or(plot),
                    // The joinery list's elevations are drawn to scale (docs/adr/8038).
                    scaled: c.scale.is_some(),
                })
            })
            .collect(),
        renovation: input.renovation,
        building: input.building.clone(),
    }
}

fn paper_name(paper: kentos_sheet::Paper) -> String {
    serde_json::to_value(paper)
        .ok()
        .and_then(|v| v.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// The künye, the tables and the sheets written as one group: the set made, or why not, with nothing written.
fn make(cx: &mut ExecutionContext<'_>, input: &SheetsPermit) -> Result<SheetsPermitDone, Stop> {
    let group = cx.doc.begin_group(STEP);
    match make_in(cx, input) {
        Ok(mut done) => {
            cx.doc.end_group(group);
            // The revision moves when the group ends.
            done.revision = cx.doc.revision().to_string();
            Ok(done)
        }
        Err(stop) => {
            cx.doc.cancel_group(group);
            Err(stop)
        }
    }
}

fn make_in(cx: &mut ExecutionContext<'_>, input: &SheetsPermit) -> Result<SheetsPermitDone, Stop> {
    let before = cx.doc.settings().clone();
    // The künye first: the model quality control form's answers read it (EK-9, docs/adr/8047 §10).
    let mut settings = before.clone();
    settings.variables = permit_set::with_particulars_of(cx.doc, &values_of(input));
    cx.doc.set_settings(settings);
    let had: BTreeSet<String> = cx
        .doc
        .entities_with_uids()
        .map(|(u, _)| u.to_string())
        .collect();
    let tables = match calc_tables::ensure(cx.doc, &form_host::rows) {
        Ok(t) => t,
        Err(why) => {
            cx.doc.set_settings(before);
            return Err(Stop::failed(error(
                codes::PERMIT_TABLES_FAILED,
                format!("Ruhsat takımının hesap tabloları yazılamadı; hiçbir şey yazılmadı: {why}"),
                None,
            )));
        }
    };
    let set = set_of(cx.doc, input, &tables);
    let written = match permit_set::write(cx, &set) {
        Ok(w) => w,
        Err(stop) => {
            cx.doc.set_settings(before);
            return Err(stop);
        }
    };
    let created = cx
        .doc
        .entities_with_uids()
        .map(|(u, _)| u.to_string())
        .filter(|u| !had.contains(u))
        .collect();
    Ok(SheetsPermitDone {
        paper: paper_name(written.paper.paper),
        scale: set.phase.scale(),
        site_scale: written.site_scale,
        sheets: written
            .made
            .into_iter()
            .map(|m| PermitSheet {
                id: m.sheet,
                number: m.number,
                title: m.title,
            })
            .collect(),
        tables: tables
            .iter()
            .map(|t| PermitTable {
                name: t.label.to_owned(),
                made: t.made,
            })
            .collect(),
        created,
        notes: written.notes,
        missing: permit_set::missing_particulars(cx.doc)
            .into_iter()
            .map(|(_, label)| label.to_owned())
            .collect(),
        revision: cx.doc.revision().to_string(),
    })
}

/// Checks `input` without writing anything.
pub fn validate(cx: &ExecutionContext<'_>, input: &SheetsPermit) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// The set the write makes, made on a copy of the drawing; nothing is written.
pub fn plan(cx: &ExecutionContext<'_>, input: &SheetsPermit) -> CommandResult<SheetsPermitPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document.
pub fn plan_in(doc: &Document, input: &SheetsPermit) -> CommandResult<SheetsPermitPlan> {
    if let Err(stop) = check(doc, input) {
        return stop.into();
    }
    let mut copy = doc.clone();
    match make(&mut ExecutionContext::new(&mut copy), input) {
        Ok(done) => CommandResult::Completed {
            output: SheetsPermitPlan {
                paper: done.paper,
                scale: done.scale,
                site_scale: done.site_scale,
                sheets: done.sheets,
                tables: done.tables,
                notes: done.notes,
                missing: done.missing,
                revision: doc.revision().to_string(),
            },
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and makes the set as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: SheetsPermit,
) -> CommandResult<SheetsPermitDone> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SHEETS_PERMIT,
        kentos_commands::CAD_SHEETS_PERMIT_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: SheetsPermit,
) -> CommandResult<SheetsPermitDone> {
    if let Err(stop) = check(cx.doc, &input) {
        return stop.into();
    }
    cx.doc.name_step(STEP);
    match make(cx, &input) {
        Ok(output) => CommandResult::Completed {
            output,
            warnings: Vec::new(),
        },
        Err(stop) => stop.into(),
    }
}
