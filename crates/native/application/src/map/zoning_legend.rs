//! `cad.zoning.legend` v1 (İmar planı lejandı, docs/adr/9255 §21): the legend of the uses a zoning plan's decision
//! areas carry, drawn as plain objects that carry the attribute “İmar lejandı”: a title, each MPYY legend group's name
//! and under it its uses, each a swatch in the use's area symbol and its name. Only what the plan has is written. The
//! old legend goes by the drawing's rules (docs/adr/9401 §10), in the same step. The headless server, Python and MCP
//! run it from the catalog; the shared cases are `fixtures/commands/v1/cad.zoning.legend.json`
//! (`scripts/fixtures/zoning_legend_cases.py`).

use std::collections::BTreeMap;

use kentos_commands::{
    CommandResult, CommandWarning, EntitiesCreate, EntitiesDelete, EntityGeometry, NewObject,
    TextAlign, Vec2, ZONING_LEGEND_ATTR, ZONING_USE_FIELD, ZoningLegend, ZoningLegendMade,
    ZoningLegendPlan, ZoningLegendRow,
};
use kentos_domain::Document;
use kentos_geometry_core::geom::region::net_area;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete, zoning_uses};

/// The undo step's name.
pub const STEP: &str = "İmar planı lejandı";
/// A legend's text height on paper when none is given, and the most, millimetres.
pub const HEIGHT: f64 = 2.5;
pub const MAX_HEIGHT: f64 = 50.0;
/// The group of the uses without an area symbol and of the codes the profile does not know.
pub const OTHER_GROUP: &str = "Diğer";
/// The legend's title.
pub const TITLE: &str = "LEJANT";

/// What may be written: the rows, the objects and the old legend's objects.
struct Checked {
    rows: Vec<ZoningLegendRow>,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

/// The uses the plan's decision areas carry, in the legend's order: how many areas and how much area each.
pub fn rows(doc: &Document) -> Vec<ZoningLegendRow> {
    let mut carried: BTreeMap<String, (u32, f64)> = BTreeMap::new();
    for slot in zoning_uses::decision_slots(doc) {
        let Some(e) = doc.get(slot) else { continue };
        let usage = e
            .base()
            .attrs
            .get(ZONING_USE_FIELD)
            .map(|v| v.trim().to_owned())
            .unwrap_or_default();
        if usage.is_empty() {
            continue;
        }
        let area: f64 = kentos_domain::plan_sources::areas_of(e)
            .iter()
            .map(net_area)
            .sum();
        let row = carried.entry(usage).or_insert((0, 0.0));
        row.0 = row.0.saturating_add(1);
        row.1 += area;
    }
    let level = zoning_uses::plan_level(doc);
    let mut out = Vec::new();
    let mut take = |code: &str, label: String, group: String, symbol: Option<String>| {
        if let Some((areas, area)) = carried.remove(code) {
            out.push(ZoningLegendRow {
                code: code.to_owned(),
                label,
                group,
                symbol,
                areas,
                area,
            });
        }
    };
    for u in zoning_uses::palette(doc, &level) {
        let symbol = zoning_uses::symbol_for(doc, &level, &u.code);
        take(&u.code, u.label, u.group, symbol);
    }
    for u in zoning_uses::uses() {
        take(&u.code, u.label, OTHER_GROUP.to_owned(), None);
    }
    // A code the profile does not know, as it is written, after the known ones (in its text's order).
    for (code, (areas, area)) in std::mem::take(&mut carried) {
        out.push(ZoningLegendRow {
            label: code.clone(),
            code,
            group: OTHER_GROUP.to_owned(),
            symbol: None,
            areas,
            area,
        });
    }
    out
}

fn object(geometry: EntityGeometry, symbol: Option<String>, what: &str) -> NewObject {
    NewObject {
        geometry,
        color: None,
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(std::iter::once((ZONING_LEGEND_ATTR.to_owned(), what.to_owned())).collect()),
        label: None,
        label_of: None,
        label_scale: None,
        symbol,
        order: None,
        transparency: None,
        background: None,
    }
}

fn text(at: Vec2, words: String, height: f64, align: TextAlign) -> EntityGeometry {
    EntityGeometry::Text {
        layout: None,
        annotative: None,
        p: at,
        text: words,
        height,
        rotation: 0.0,
        align: Some(align),
        width_factor: None,
        mask: false,
        box_width: None,
        line_spacing: None,
        runs: Vec::new(),
        face: Default::default(),
        path: None,
        z: None,
    }
}

fn check(doc: &Document, input: &ZoningLegend) -> Result<Checked, Stop> {
    checks::point(input.at, "Lejandın yerinin", "at")?;
    let height = input.height.unwrap_or(HEIGHT);
    checks::finite(
        height,
        "Lejandın yazı yüksekliği",
        "Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
        "height",
    )?;
    if !(height > 0.0 && height <= MAX_HEIGHT) {
        return Err(Stop::failed(error(
            codes::INVALID_HEIGHT,
            format!(
                "Lejandın yazı yüksekliği sıfırdan büyük, en çok {MAX_HEIGHT} mm olmalı; {height} verildi."
            ),
            Some("height".into()),
        )));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let rows = rows(doc);
    if rows.is_empty() {
        return Err(Stop::failed(error(
            codes::NO_PLAN_AREAS,
            "Planda kullanımı yazılı karar alanı yok: lejant plandaki kullanımlardan yapılır. Önce Kullanım'la adalara kullanım verin.".into(),
            None,
        )));
    }
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = crate::marks::marked(doc, ZONING_LEGEND_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski lejant", &name),
            None,
        ))
    })?;
    let h = height / 1000.0 * doc.settings().plot_scale;
    let at = input.at;
    let p = |x: f64, y: f64| Vec2 {
        x: at.x + x,
        y: at.y + y,
    };
    let mut objects = vec![object(
        text(p(0.0, 0.0), TITLE.to_owned(), 1.2 * h, TextAlign::TopLeft),
        None,
        "başlık",
    )];
    // The top of the next line: a group's name takes 3H, a use 9H (its swatch 7H high, an MPYY area symbol's mark
    // inside it).
    let mut top = -2.4 * h;
    let mut group: Option<&str> = None;
    for r in &rows {
        if group != Some(r.group.as_str()) {
            objects.push(object(
                text(p(0.0, top - h), r.group.clone(), h, TextAlign::MiddleLeft),
                None,
                &r.group,
            ));
            group = Some(r.group.as_str());
            top -= 3.0 * h;
        }
        let pts = vec![
            p(0.0, top - 7.0 * h),
            p(8.0 * h, top - 7.0 * h),
            p(8.0 * h, top),
            p(0.0, top),
        ];
        let swatch = match &r.symbol {
            Some(_) => EntityGeometry::Polygon {
                pts,
                bulges: None,
                holes: None,
                zs: None,
                parts: None,
            },
            None => EntityGeometry::Polyline {
                pts,
                bulges: None,
                zs: None,
                ms: None,
                parts: None,
                closed: true,
                widths: None,
            },
        };
        objects.push(object(swatch, r.symbol.clone(), &r.code));
        objects.push(object(
            text(
                p(9.0 * h, top - 3.5 * h),
                r.label.clone(),
                h,
                TextAlign::MiddleLeft,
            ),
            None,
            &r.code,
        ));
        top -= 9.0 * h;
    }
    Ok(Checked {
        rows,
        objects,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningLegend) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &ZoningLegend) -> CommandResult<ZoningLegendPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (İmar planı lejandı's preview).
pub fn plan_in(doc: &Document, input: &ZoningLegend) -> CommandResult<ZoningLegendPlan> {
    match check(doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningLegendPlan {
                rows: c.rows,
                objects: c.objects,
                removed: c.removed,
                revision: doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old legend away and draws the new one as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningLegend,
) -> CommandResult<ZoningLegendMade> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_LEGEND,
        kentos_commands::CAD_ZONING_LEGEND_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningLegend,
) -> CommandResult<ZoningLegendMade> {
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
        CommandResult::Completed { output, .. } => CommandResult::Completed {
            output: ZoningLegendMade {
                rows: c.rows,
                created: output.created,
                removed: c.removed,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        other => crate::trim::relay(other),
    }
}
