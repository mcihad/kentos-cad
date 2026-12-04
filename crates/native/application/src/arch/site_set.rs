//! `cad.site.set` v1 (Parsel, docs/adr/8032): a closed line or an area made the site plan's parcel with its edges'
//! kinds, the setback line drawn (or kept where it still stands) and, with `marks`, the site plan's marks and the
//! projections' outlines, in one undo step. Parsel writes through it; the headless host, Python and MCP run it from the
//! catalog. The shared cases are `fixtures/commands/v1/cad.site.set.json` (`scripts/fixtures/site_set_cases.py`).
//!
//! The project's settings (the site plan, and a zoning's parcel area when it has none) are written in the step but are
//! no undo step: a project setting never is (`Document::set_settings`).

use kentos_commands::{
    AnnotationKind, CommandResult, CommandWarning, DimensionMeasure, DimensionsCreate,
    EntitiesCreate, EntitiesDelete, EntityGeometry, LineType, MAX_SITE_EDGES, MeasuredPoint,
    NewLook, NewObject, SITE_MARK_ATTR, SiteEdge, SiteEdgeMeasure, SitePlan, SiteSet, SiteSetDone,
    SiteSetPlan, TextAlign, Vec2,
};
use kentos_domain::Document;
use kentos_domain::site::SiteReport;

use crate::checks::{self, Stop, error};
use crate::{ExecutionContext, codes, create, delete};

/// The attribute the site plan's marks carry.
pub const MARK_ATTR: &str = SITE_MARK_ATTR;
/// The undo step's name.
pub const STEP: &str = "Parsel";
/// The setback line's colour: the plan's own red for an approach line.
pub const ENVELOPE_COLOR: &str = "#d32f2f";
/// The setback line's label.
pub const ENVELOPE_LABEL: &str = "Yapı yaklaşma sınırı";

/// What may be written.
struct Checked {
    site: SitePlan,
    report: SiteReport,
    /// The setback line to draw (none: the one the site plan keeps still stands).
    envelope: Option<Vec<Vec2>>,
    envelope_area: f64,
    removed: Vec<String>,
    warnings: Vec<CommandWarning>,
}

/// The site plan `input` makes of the project's: the parcel and its edges, the rest kept; trailing side gardens, the
/// default, not kept.
fn site_of(doc: &Document, input: &SiteSet) -> SitePlan {
    let mut site = doc
        .settings()
        .arch
        .as_ref()
        .and_then(|a| a.site.clone())
        .unwrap_or_default();
    if site.parcel.as_deref() != Some(input.parcel.as_str()) {
        site.envelope = None;
    }
    site.parcel = Some(input.parcel.clone());
    site.edges.clone_from(&input.edges);
    while site.edges.last().is_some_and(|e| *e == SiteEdge::default()) {
        site.edges.pop();
    }
    site
}

fn ring_area(pts: &[Vec2]) -> f64 {
    let n = pts.len();
    (0..n)
        .map(|i| pts[i].x * pts[(i + 1) % n].y - pts[(i + 1) % n].x * pts[i].y)
        .sum::<f64>()
        .abs()
        / 2.0
}

fn check(doc: &Document, input: &SiteSet) -> Result<Checked, Stop> {
    if !checks::is_uid_text(&input.parcel) {
        return Err(checks::fail(
            codes::INVALID_UID,
            format!("“{}” geçerli bir nesne kimliği değil.", input.parcel),
            "parcel",
        ));
    }
    let found = kentos_domain::Uuid::parse_str(&input.parcel)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .is_some();
    if !found {
        return Err(checks::fail(
            codes::ENTITY_NOT_FOUND,
            format!("“{}” kimlikli nesne çizimde yok.", input.parcel),
            "parcel",
        ));
    }
    let site = site_of(doc, input);
    let Some(report) = doc.site_report_for(&site) else {
        return Err(checks::fail(
            codes::NOT_A_PARCEL,
            "Parsel kapalı bir çizgi ya da alan değil; parsel olacak kapalı çizgiyi ya da alanı verin.".into(),
            "parcel",
        ));
    };
    for (i, e) in input.edges.iter().enumerate() {
        if let Some(s) = e.setback {
            let path = format!("edges[{i}].setback");
            checks::finite(
                s,
                "Bahçe mesafesi",
                "Mesafeyi metre olarak sonlu bir sayıyla verin.",
                &path,
            )?;
            if s < 0.0 {
                return Err(checks::fail(
                    codes::INVALID_INPUT,
                    format!("Bahçe mesafesi sıfırdan küçük olamaz; {s} verildi."),
                    &path,
                ));
            }
        }
    }
    if input.edges.len() > MAX_SITE_EDGES {
        return Err(checks::fail(
            codes::INVALID_INPUT,
            format!(
                "En çok {MAX_SITE_EDGES} kenar verilir; {} verildi.",
                input.edges.len()
            ),
            "edges",
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let warnings = checks::layer(doc, &input.layer_id)?;
    let removed = if input.marks.unwrap_or(true) {
        crate::marks::marked(doc, MARK_ATTR).map_err(|name| {
            Stop::failed(error(
                codes::LAYER_LOCKED,
                crate::marks::locked_words("Eski vaziyet ölçüleri", &name),
                None,
            ))
        })?
    } else {
        Vec::new()
    };
    let standing = site
        .envelope
        .as_deref()
        .and_then(|u| kentos_domain::Uuid::parse_str(u).ok())
        .and_then(|u| doc.slot_of(u))
        .is_some();
    let ring = doc.site_envelope_ring(&site);
    if !standing && ring.is_none() {
        return Err(Stop::failed(error(
            codes::NO_ENVELOPE,
            "Bahçe mesafeleri parselde yapılacak yer bırakmıyor: yaklaşma sınırı çizilemez. Mesafeleri ya da \
             kenarların türlerini değiştirin."
                .into(),
            None,
        )));
    }
    let envelope_area = ring.as_deref().map_or(0.0, ring_area);
    Ok(Checked {
        site,
        report,
        envelope: if standing { None } else { ring },
        envelope_area,
        removed,
        warnings,
    })
}

fn edges_of(report: &SiteReport) -> Vec<SiteEdgeMeasure> {
    report
        .edges
        .iter()
        .map(|e| SiteEdgeMeasure {
            kind: e.kind,
            required: e.required,
            distance: e.drawn,
            short: e.short(),
        })
        .collect()
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &SiteSet) -> CommandResult<()> {
    checks::passed(check(cx.doc, input))
}

/// What execute would write now; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &SiteSet) -> CommandResult<SiteSetPlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Parsel's card).
pub fn plan_in(doc: &Document, input: &SiteSet) -> CommandResult<SiteSetPlan> {
    match check(doc, input) {
        Ok(c) => CommandResult::Completed {
            output: SiteSetPlan {
                area: c.report.area,
                floors: c.report.floors,
                footprint: c.report.footprint,
                trees: c.report.trees,
                edges: edges_of(&c.report),
                envelope_area: c.envelope_area,
                removed: c.removed,
                revision: doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the site plan, its setback line and its marks as one undo step.
pub fn execute(cx: &mut ExecutionContext<'_>, input: SiteSet) -> CommandResult<SiteSetDone> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_SITE_SET,
        kentos_commands::CAD_SITE_SET_VERSION,
        input,
        write_execute,
    )
}

/// An object's look: the marks' attribute with what it is.
fn mark(what: &str) -> Option<std::collections::BTreeMap<String, String>> {
    Some(std::iter::once((MARK_ATTR.to_owned(), what.to_owned())).collect())
}

/// What a refused write of the step's objects answers, boxed: the step stops at most once, and the `Result`s of the
/// writes it makes stay small.
type Refused = Box<CommandResult<SiteSetDone>>;

fn created_of(
    result: CommandResult<kentos_commands::EntitiesCreated>,
) -> Result<Vec<String>, Refused> {
    match result {
        CommandResult::Completed { output, .. } => Ok(output.created),
        other => Err(Box::new(crate::trim::relay(other))),
    }
}

fn write_execute(cx: &mut ExecutionContext<'_>, input: SiteSet) -> CommandResult<SiteSetDone> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    let mut site = c.site;
    let mut created = Vec::new();
    // The setback line: the one the site plan keeps where it still stands, else a new dashed closed line.
    if let Some(pts) = c.envelope {
        let line = NewObject {
            geometry: EntityGeometry::Polyline {
                pts,
                bulges: None,
                zs: None,
                ms: None,
                parts: None,
                closed: true,
                widths: None,
            },
            color: Some(ENVELOPE_COLOR.to_owned()),
            line_weight: None,
            line_type: Some(LineType::Dashed),
            line_pattern: None,
            attrs: None,
            label: Some(ENVELOPE_LABEL.to_owned()),
            label_of: None,
            label_scale: None,
            symbol: None,
            order: None,
            transparency: None,
            background: None,
        };
        let made = create::execute(
            &mut ExecutionContext::new(cx.doc),
            EntitiesCreate {
                layer_id: input.layer_id.clone(),
                objects: vec![line],
                operation: None,
                expected_revision: None,
            },
        );
        match created_of(made) {
            Ok(uids) => {
                site.envelope = uids.first().cloned();
                created.extend(uids);
            }
            Err(refused) => return *refused,
        }
    }
    if input.marks.unwrap_or(true) {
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
        match marks(cx.doc, &c.report, &site, &input.layer_id) {
            Ok(uids) => created.extend(uids),
            Err(refused) => return *refused,
        }
    }
    let mut settings = cx.doc.settings().clone();
    let arch = settings.arch.get_or_insert_with(Default::default);
    // A project without a zoning takes the parcel's drawn area as its own (docs/adr/8030).
    if arch.zoning.is_none() {
        arch.zoning = Some(kentos_commands::Zoning {
            parcel_area: c.report.area,
            ..Default::default()
        });
    }
    let envelope = site.envelope.clone().unwrap_or_default();
    arch.site = Some(site);
    cx.doc.set_settings(settings);
    CommandResult::Completed {
        output: SiteSetDone {
            area: c.report.area,
            floors: c.report.floors,
            footprint: c.report.footprint,
            trees: c.report.trees,
            edges: edges_of(&c.report),
            envelope,
            created,
            removed: c.removed,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}

/// The site plan's marks (docs/adr/8032 §2): a distance dimension for each edge the footprint stands apart from, ±0.00
/// in the footprint's upper middle and its elevation under it, each projection's outline (docs/adr/8155); their ids.
fn marks(
    doc: &mut Document,
    report: &SiteReport,
    site: &SitePlan,
    layer: &str,
) -> Result<Vec<String>, Refused> {
    let mut out = Vec::new();
    let look = |what: &str| NewLook {
        color: None,
        line_weight: None,
        attrs: mark(what),
        label: None,
        symbol: None,
    };
    for e in &report.edges {
        let Some((p, q)) = e.near.filter(|_| e.drawn.is_some_and(|d| d > 1e-6)) else {
            continue;
        };
        let input = DimensionsCreate {
            measure: DimensionMeasure::Aligned {
                a: MeasuredPoint::At {
                    at: Vec2 { x: p.x, y: p.y },
                },
                b: MeasuredPoint::At {
                    at: Vec2 { x: q.x, y: q.y },
                },
            },
            at: Vec2 {
                x: (p.x + q.x) / 2.0,
                y: (p.y + q.y) / 2.0,
            },
            offset: None,
            layer_id: layer.to_owned(),
            dimension_style: None,
            height: None,
            mask: Some(true),
            look: look("Bahçe mesafesi"),
            expected_revision: None,
        };
        out.extend(created_of(
            crate::dimension_create::dimensions_create::execute(
                &mut ExecutionContext::new(doc),
                input,
            ),
        )?);
    }
    // ±0.00 in the footprint's upper part: its middle is where a room's own tag stands.
    let (_, shape) = doc.footprint();
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for p in shape.iter().flat_map(|a| a.outer.pts.iter()) {
        b = [b[0].min(p.x), b[1].min(p.y), b[2].max(p.x), b[3].max(p.y)];
    }
    if b[0].is_finite() {
        let mid = Vec2 {
            x: (b[0] + b[2]) / 2.0,
            y: b[1] + 0.8 * (b[3] - b[1]),
        };
        let input = DimensionsCreate {
            measure: DimensionMeasure::Elevation {
                a: MeasuredPoint::At { at: mid },
                z: Some(0.0),
                level: None,
            },
            at: mid,
            offset: None,
            layer_id: layer.to_owned(),
            dimension_style: None,
            height: None,
            mask: Some(true),
            look: look("±0,00"),
            expected_revision: None,
        };
        out.extend(created_of(
            crate::dimension_create::dimensions_create::execute(
                &mut ExecutionContext::new(doc),
                input,
            ),
        )?);
        if let Some(z) = report.datum {
            let height = doc.settings().annotation_height(AnnotationKind::Text);
            let words = NewObject {
                geometry: EntityGeometry::Text {
                    layout: None,
                    annotative: None,
                    p: Vec2 {
                        x: mid.x,
                        y: mid.y - 3.0 * height,
                    },
                    text: format!(
                        "±0.00 = {}{}",
                        if z >= 0.0 { "+" } else { "" },
                        kentos_geometry_core::display::fixed(z, 2)
                    ),
                    height,
                    rotation: 0.0,
                    align: Some(TextAlign::MiddleCenter),
                    width_factor: None,
                    mask: true,
                    box_width: None,
                    line_spacing: None,
                    runs: Vec::new(),
                    face: Default::default(),
                    path: None,
                    z: None,
                },
                color: None,
                line_weight: None,
                line_type: None,
                line_pattern: None,
                attrs: mark("±0,00"),
                label: None,
                label_of: None,
                label_scale: None,
                symbol: None,
                order: None,
                transparency: None,
                background: None,
            };
            out.extend(created_of(create::execute(
                &mut ExecutionContext::new(doc),
                EntitiesCreate {
                    layer_id: layer.to_owned(),
                    objects: vec![words],
                    operation: None,
                    expected_revision: None,
                },
            ))?);
        }
    }
    // Each projection's outline (çıkma izdüşümü, PAİY 57/3, docs/adr/8155): a dashed closed line for each part.
    let objects: Vec<NewObject> = doc
        .projections_for(site)
        .iter()
        .flat_map(|p| {
            p.shape
                .iter()
                .map(|a| a.outer.pts.clone())
                .collect::<Vec<_>>()
        })
        .filter(|pts| pts.len() >= 3)
        .map(|pts| NewObject {
            geometry: EntityGeometry::Polyline {
                pts: pts.iter().map(|p| Vec2 { x: p.x, y: p.y }).collect(),
                bulges: None,
                zs: None,
                ms: None,
                parts: None,
                closed: true,
                widths: None,
            },
            color: None,
            line_weight: None,
            line_type: Some(LineType::Dashed),
            line_pattern: None,
            attrs: mark("Çıkma izdüşümü"),
            label: Some("Çıkma izdüşümü".to_owned()),
            label_of: None,
            label_scale: None,
            symbol: None,
            order: None,
            transparency: None,
            background: None,
        })
        .collect();
    if !objects.is_empty() {
        out.extend(created_of(create::execute(
            &mut ExecutionContext::new(doc),
            EntitiesCreate {
                layer_id: layer.to_owned(),
                objects,
                operation: None,
                expected_revision: None,
            },
        ))?);
    }
    Ok(out)
}
