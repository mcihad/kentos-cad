//! `cad.zoning.marks.write` v1 (Analizi çizime işaretle, docs/adr/9255 §43): the dwellings' areas the plan's analysis
//! leaves outside, marked to stay — each one's outline and, inside it, what it lacks. The analysis is
//! `cad.zoning.analysis`'s ([`zoning_analysis::analyse`]); the old marks go by the drawing's rules (docs/adr/9401 §10),
//! in the same step. The headless server, Python and MCP run it from the catalog; the shared cases are
//! `fixtures/commands/v1/cad.zoning.marks.write.json` (`scripts/fixtures/zoning_marks_cases.py`).

use kentos_commands::{
    CommandResult, CommandWarning, EntitiesCreate, EntitiesDelete, EntityGeometry, NewObject,
    TextAlign, Vec2, ZONING_MARK_ATTR, ZoningAnalysis, ZoningAnalysisMark, ZoningAnalysisMarkPlan,
    ZoningAnalysisMarked, ZoningMarkRow,
};
use kentos_domain::{Document, Uuid};
use kentos_geometry_core::geom::arrangement::Ring;
use kentos_geometry_core::geom::centroid::shape_centroid;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete, zoning_analysis, zoning_roads, zoning_uses};

/// The undo step's name.
pub const STEP: &str = "Plan analizi işareti";
/// The marks' text height on paper when none is given, and the most, millimetres.
pub const HEIGHT: f64 = 2.5;
pub const MAX_HEIGHT: f64 = 50.0;
/// The line of an area without KAKS.
pub const NO_FAR: &str = "KAKS yok";
/// How far apart the lines stand, in the text's height.
const LINE_STEP: f64 = 1.5;

/// What may be written: the areas, the objects and the old marks.
struct Checked {
    marks: Vec<ZoningMarkRow>,
    objects: Vec<NewObject>,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

fn object(geometry: EntityGeometry, what: &str) -> NewObject {
    NewObject {
        geometry,
        color: None,
        line_weight: None,
        line_type: None,
        line_pattern: None,
        attrs: Some(std::iter::once((ZONING_MARK_ATTR.to_owned(), what.to_owned())).collect()),
        label: None,
        label_of: None,
        label_scale: None,
        symbol: None,
        order: None,
        transparency: None,
        background: None,
    }
}

fn text(at: Vec2, words: String, height: f64) -> EntityGeometry {
    EntityGeometry::Text {
        layout: None,
        annotative: None,
        p: at,
        text: words,
        height,
        rotation: 0.0,
        align: Some(TextAlign::MiddleCenter),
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

/// A block's ring drawn `by` inside it, so the mark's line does not lie on the block's edge (docs/adr/9255 §48); the
/// ring itself when the block is too narrow for it (a moved edge would turn back).
fn inside(r: &Ring, by: f64) -> Ring {
    let ring = kentos_geometry_core::geom::region::orient_ring(r, true);
    let n = ring.pts.len();
    let moved = kentos_geometry_core::geom::space::moved_ring(&ring, &vec![-by; n]);
    let (a, b) = (ring.pts.as_slice(), moved.pts.as_slice());
    let kept = b.len() == n
        && (0..n).all(|i| {
            let j = (i + 1) % n;
            (b[j].x - b[i].x) * (a[j].x - a[i].x) + (b[j].y - b[i].y) * (a[j].y - a[i].y) > 0.0
        });
    if kept { moved } else { ring }
}

fn outline(r: &Ring) -> EntityGeometry {
    let bulges = r
        .bulges
        .as_ref()
        .filter(|b| b.iter().any(|v| *v != 0.0))
        .cloned();
    EntityGeometry::Polyline {
        pts: r.pts.iter().map(|q| Vec2 { x: q.x, y: q.y }).collect(),
        bulges,
        zs: None,
        ms: None,
        parts: None,
        closed: true,
        widths: None,
    }
}

/// The lines of every area the analysis leaves outside, in the plan's order of decision areas.
fn rows(doc: &Document, analysed: &kentos_commands::ZoningAnalyzed) -> Vec<ZoningMarkRow> {
    let mut out = Vec::new();
    for slot in zoning_uses::decision_slots(doc) {
        let Some(uid) = doc.uid(slot).map(|u| u.to_string()) else {
            continue;
        };
        let mut lines: Vec<String> = analysed
            .walking
            .iter()
            .filter(|w| w.unserved.contains(&uid))
            .map(|w| {
                format!(
                    "{} {} m dışında",
                    w.label,
                    zoning_roads::number_text(w.distance)
                )
            })
            .collect();
        if analysed.population.without_far.contains(&uid) {
            lines.push(NO_FAR.to_owned());
        }
        if !lines.is_empty() {
            out.push(ZoningMarkRow { uid, lines });
        }
    }
    out
}

/// Where an area's lines are centred: its centroid, else (outside it) its farthest point from its edges.
fn middle(e: &kentos_commands::Entity) -> Option<Vec2> {
    let areas = kentos_domain::plan_sources::areas_of(e);
    let rings: Vec<Vec<kentos_geometry_core::Vec2>> = areas
        .iter()
        .flat_map(|a| std::iter::once(&a.outer).chain(a.holes.iter()))
        .map(|r| r.pts.iter().copied().collect())
        .collect();
    if let Some(c) = shape_centroid(&crate::geometry::shape(e))
        && kentos_geometry_core::geometry::point_in_rings(
            kentos_geometry_core::Vec2::new(c.x, c.y),
            &rings,
        )
    {
        return Some(Vec2 { x: c.x, y: c.y });
    }
    let first = areas.first()?;
    let own: Vec<Vec<kentos_geometry_core::Vec2>> = std::iter::once(&first.outer)
        .chain(first.holes.iter())
        .map(|r| r.pts.iter().copied().collect())
        .collect();
    kentos_geometry_core::labels::geom::pole(&own, 0.01).map(|(p, _)| Vec2 { x: p.x, y: p.y })
}

fn check(doc: &Document, input: &ZoningAnalysisMark) -> Result<Checked, Stop> {
    let height = input.height.unwrap_or(HEIGHT);
    checks::finite(
        height,
        "İşaretlerin yazı yüksekliği",
        "Yüksekliği kâğıt milimetresi olarak sonlu bir sayıyla verin.",
        "height",
    )?;
    if !(height > 0.0 && height <= MAX_HEIGHT) {
        return Err(Stop::failed(error(
            codes::INVALID_HEIGHT,
            format!(
                "İşaretlerin yazı yüksekliği sıfırdan büyük, en çok {MAX_HEIGHT} mm olmalı; {height} verildi."
            ),
            Some("height".into()),
        )));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let (analysed, said) = zoning_analysis::analyse(
        doc,
        &ZoningAnalysis {
            walking: input.walking,
            ..Default::default()
        },
    )?;
    let mut warnings: Vec<CommandWarning> = said
        .into_iter()
        .filter(|w| w.code == codes::WALKING_NO_ROADS)
        .collect();
    warnings.extend(checks::layer(doc, &input.layer_id)?);
    let removed = crate::marks::marked(doc, ZONING_MARK_ATTR).map_err(|name| {
        Stop::failed(error(
            codes::LAYER_LOCKED,
            crate::marks::locked_words("Eski analiz işaretleri", &name),
            None,
        ))
    })?;
    let h = height / 1000.0 * doc.settings().plot_scale;
    let marks = rows(doc, &analysed);
    let mut objects = Vec::new();
    for m in &marks {
        let Some(e) = Uuid::parse_str(&m.uid)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|s| doc.get(s))
        else {
            continue;
        };
        for a in kentos_domain::plan_sources::areas_of(e) {
            objects.push(object(outline(&inside(&a.outer, 0.5 * h)), "sınır"));
        }
        let Some(at) = middle(e) else { continue };
        let n = m.lines.len() as f64;
        for (i, line) in m.lines.iter().enumerate() {
            let y = at.y + (n - 1.0) / 2.0 * LINE_STEP * h - i as f64 * LINE_STEP * h;
            objects.push(object(text(Vec2 { x: at.x, y }, line.clone(), h), "yazı"));
        }
    }
    Ok(Checked {
        marks,
        objects,
        removed,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningAnalysisMark) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|c| c.warnings))
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningAnalysisMark,
) -> CommandResult<ZoningAnalysisMarkPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document.
pub fn plan_in(
    doc: &Document,
    input: &ZoningAnalysisMark,
) -> CommandResult<ZoningAnalysisMarkPlan> {
    match check(doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningAnalysisMarkPlan {
                marks: c.marks,
                objects: c.objects,
                removed: c.removed,
                revision: doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again, takes the old marks away and draws the new ones as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningAnalysisMark,
) -> CommandResult<ZoningAnalysisMarked> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_MARKS_WRITE,
        kentos_commands::CAD_ZONING_MARKS_WRITE_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningAnalysisMark,
) -> CommandResult<ZoningAnalysisMarked> {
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
        output: ZoningAnalysisMarked {
            marks: c.marks,
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
