//! `cad.annotations.write` v1 (docs/adr/0622 §9): Eğri boyunca yazı and Hızlı ölçü laid out with the shared core and
//! written as `cad.entities.create` writes them, one undo step named after the tool. The shared cases are
//! `fixtures/commands/v1/cad.annotations.write.json` (`scripts/fixtures/annotations_write_cases.py`).

use std::collections::BTreeMap;

use kentos_commands::{
    AnnotationKind, AnnotationWork, AnnotationsWrite, AnnotationsWritten, CommandResult,
    CreateOperation, EntitiesCreate, EntitiesCreatePlan, Entity, EntityGeometry, NewObject,
    TextAlign, Vec2 as Wire,
};
use kentos_domain::{Document, Uuid};
use kentos_geometry_core::vec2::Vec2;

use crate::checks::{self, Stop, error, is_uid_text};
use crate::geometry::{drawing_font, shape};
use crate::{ExecutionContext, codes, create};

fn refuse(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.into())))
}

fn w(p: Vec2) -> Wire {
    Wire { x: p.x, y: p.y }
}

fn object_at<'d>(doc: &'d Document, uid: &str, path: &str) -> Result<&'d Entity, Stop> {
    if !is_uid_text(uid) {
        return Err(refuse(
            codes::INVALID_UID,
            format!(
                "“{uid}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi)."
            ),
            path,
        ));
    }
    Uuid::parse_str(uid)
        .ok()
        .and_then(|u| doc.slot_of(u))
        .and_then(|s| doc.get(s))
        .ok_or_else(|| {
            refuse(
                codes::ENTITY_NOT_FOUND,
                format!(
                    "“{uid}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
                ),
                path,
            )
        })
}

/// The height in the drawing of a text of `kind`: the paper mm given or the project's, times the scale.
fn height_of(doc: &Document, input: &AnnotationsWrite, kind: AnnotationKind) -> Result<f64, Stop> {
    let settings = doc.settings();
    let mm = match input.height {
        Some(h) => {
            checks::finite(h, "Yükseklik", "Sonlu bir sayı verin.", "height")?;
            if h <= 0.0 {
                return Err(refuse(
                    codes::INVALID_HEIGHT,
                    "Yazı yüksekliği sıfırdan büyük olmalı.",
                    "height",
                ));
            }
            h
        }
        None => settings.annotation_mm(kind),
    };
    Ok(mm / 1000.0 * settings.plot_scale)
}

fn width_factor(input: &AnnotationsWrite) -> Result<Option<f64>, Stop> {
    match input.width_factor {
        Some(f) => {
            checks::finite(
                f,
                "Genişlik çarpanı",
                "Sonlu bir sayı verin.",
                "widthFactor",
            )?;
            if f <= 0.0 {
                return Err(refuse(
                    codes::INVALID_WIDTH_FACTOR,
                    "Genişlik çarpanı sıfırdan büyük olmalı.",
                    "widthFactor",
                ));
            }
            Ok((f != 1.0).then_some(f))
        }
        None => Ok(None),
    }
}

/// What is written and how it is said.
struct Laid {
    objects: Vec<(EntityGeometry, Option<BTreeMap<String, String>>)>,
    operation: CreateOperation,
    count: usize,
    skipped: usize,
}

/// Eğri boyunca yazı: the text on the curve's piece where the click puts it (docs/adr/0196 §4).
fn along_of(
    doc: &Document,
    id: &str,
    at: Wire,
    words: &str,
    align: Option<TextAlign>,
    input: &AnnotationsWrite,
) -> Result<Laid, Stop> {
    let e = object_at(doc, id, "work.id")?;
    checks::point(at, "Tıklanan yerin", "work.at")?;
    if !crate::text_curves::CURVE_KINDS.contains(&e.kind()) {
        return Err(refuse(
            codes::NOT_A_PATH,
            "Yazının izleyeceği nesne çizgi, yay, daire, alan ya da eğri olmalı.",
            "work.id",
        ));
    }
    let words = words.trim();
    if words.is_empty() {
        return Err(refuse(
            codes::EMPTY_TEXT,
            "Eğri boyunca yazılacak yazıyı verin; yazı boş olamaz.",
            "work.text",
        ));
    }
    let height = height_of(doc, input, AnnotationKind::Text)?;
    let factor = width_factor(input)?;
    let align = align.unwrap_or(TextAlign::BottomCenter);
    let font = drawing_font(doc.settings().drawing_font);
    let face = input.face.clone().unwrap_or_default();
    let (p, rotation, path) = crate::text_curves::placed(
        words,
        height,
        factor.unwrap_or(1.0),
        &face,
        &shape(e),
        Vec2::new(at.x, at.y),
        align.along(),
        font,
    )
    .ok_or_else(|| {
        refuse(
            codes::NOT_A_PATH,
            "Yazının izleyeceği nesnenin yolu yok.",
            "work.id",
        )
    })?;
    let geometry = EntityGeometry::Text {
        layout: None,
        annotative: None,
        p,
        text: words.to_owned(),
        height,
        rotation,
        align: Some(align),
        width_factor: factor,
        mask: false,
        box_width: None,
        line_spacing: None,
        runs: Vec::new(),
        face,
        path: Some(path),
        z: None,
    };
    Ok(Laid {
        objects: vec![(geometry, None)],
        operation: CreateOperation::TextAlong,
        count: 1,
        skipped: 0,
    })
}

/// The lasting place of a selected object `p` is a vertex of (UR-020): a line's start or end, a polyline's vertex,
/// an area's vertex on its outer ring or a hole, in its own part or a further one; the first object that has it.
fn vertex_ref(
    ids: &[String],
    shapes: &[kentos_geometry_core::entity::Shape],
    p: Vec2,
) -> Option<kentos_commands::SubRef> {
    use kentos_commands::SubPlace;
    use kentos_geometry_core::entity::Shape;
    let vertex = |part: usize, ring: usize, pts: &[Vec2]| {
        let index = pts.iter().position(|q| *q == p)?;
        Some(SubPlace::Vertex {
            part: u32::try_from(part).ok()?,
            ring: u32::try_from(ring).ok()?,
            index: u32::try_from(index).ok()?,
        })
    };
    for (id, shape) in ids.iter().zip(shapes) {
        let place = match shape {
            Shape::Line { a, .. } if *a == p => Some(SubPlace::Start),
            Shape::Line { b, .. } if *b == p => Some(SubPlace::End),
            Shape::Polyline { pts, .. } => vertex(0, 0, pts),
            Shape::Polygon {
                pts, holes, parts, ..
            } => {
                let rings =
                    |part: usize,
                     pts: &[Vec2],
                     holes: &[kentos_geometry_core::geom::arrangement::Ring]| {
                        vertex(part, 0, pts).or_else(|| {
                            holes
                                .iter()
                                .enumerate()
                                .find_map(|(h, ring)| vertex(part, h + 1, &ring.pts))
                        })
                    };
                rings(0, pts, holes.as_deref().unwrap_or_default()).or_else(|| {
                    parts
                        .as_deref()
                        .unwrap_or_default()
                        .iter()
                        .enumerate()
                        .find_map(|(k, part)| {
                            rings(k + 1, &part.pts, part.holes.as_deref().unwrap_or_default())
                        })
                })
            }
            _ => None,
        };
        if let Some(place) = place {
            let u = Uuid::parse_str(id).ok()?;
            return Some(kentos_commands::SubRef {
                uid: kentos_commands::EntityId(*u.as_bytes()),
                place,
                path: Vec::new(),
                broken: None,
            });
        }
    }
    None
}

/// Hızlı ölçü: the selection's edges measured at once by the core's `quick_dimensions` (docs/adr/0147 §7).
fn dimensions_of(
    doc: &Document,
    ids: &[String],
    at: Wire,
    distance: Option<f64>,
    style: Option<&str>,
    mask: bool,
    input: &AnnotationsWrite,
) -> Result<Laid, Stop> {
    let mut shapes = Vec::new();
    for (i, id) in ids.iter().enumerate() {
        shapes.push(shape(object_at(doc, id, &format!("work.ids[{i}]"))?));
    }
    checks::point(at, "Ölçülerin yerinin", "work.at")?;
    if let Some(d) = distance {
        checks::finite(d, "Uzaklık", "Sonlu bir sayı verin.", "work.distance")?;
    }
    let measured = |s: &kentos_geometry_core::entity::Shape| {
        matches!(
            s,
            kentos_geometry_core::entity::Shape::Line { .. }
                | kentos_geometry_core::entity::Shape::Polyline { .. }
                | kentos_geometry_core::entity::Shape::Polygon { .. }
        )
    };
    if !shapes.iter().any(measured) {
        return Err(refuse(
            codes::NOTHING_DERIVED,
            "Seçimde ölçülecek çizgi, çoklu çizgi ya da alan yok.",
            "work.ids",
        ));
    }
    let (look, style_height) =
        crate::dimension_create::style_of(doc, style).map_err(|stop| match stop {
            Stop::Failed(mut e) => {
                e.path = Some("work.style".into());
                Stop::Failed(e)
            }
            other => other,
        })?;
    let height = match input.height {
        Some(_) => height_of(doc, input, AnnotationKind::Dimension)?,
        None => style_height,
    };
    let q = kentos_geometry_core::geom::dimension::quick_dimensions(
        &shapes,
        Vec2::new(at.x, at.y),
        distance,
        height,
    );
    if q.dimensions.is_empty() {
        return Err(refuse(
            codes::NOTHING_DERIVED,
            "Seçimde ölçülecek çizgi, çoklu çizgi ya da alan yok.",
            "work.ids",
        ));
    }
    // UR-020: each end of a straight edge's dimension follows the vertex it is, so the dimension changes with its
    // object (a grip, a stretch, a move) as a dimension drawn on places does.
    let tie = |p: Vec2| vertex_ref(ids, &shapes, p);
    let objects = q
        .dimensions
        .iter()
        .map(|d| {
            let refs = match (d.style.as_deref(), tie(d.a), tie(d.b)) {
                (None, Some(a), Some(b)) => Some(Box::new(kentos_commands::DimensionRefs {
                    a: Some(a),
                    b: Some(b),
                    ..Default::default()
                })),
                _ => None,
            };
            (
                EntityGeometry::Dimension {
                    annotative: None,
                    text_shift: None,
                    breaks: Vec::new(),
                    a: w(d.a),
                    b: w(d.b),
                    offset: d.offset,
                    height: d.height,
                    text: None,
                    style: d
                        .style
                        .as_deref()
                        .and_then(kentos_commands::DimensionStyle::from_name),
                    angle: None,
                    c: d.c.map(w),
                    mask,
                    za: None,
                    zb: None,
                    refs,
                    look: look.clone(),
                    level: None,
                },
                None,
            )
        })
        .collect::<Vec<_>>();
    Ok(Laid {
        count: objects.len(),
        objects,
        operation: CreateOperation::QuickDimensions,
        skipped: q.skipped,
    })
}

fn lay(doc: &Document, input: &AnnotationsWrite) -> Result<Laid, Stop> {
    checks::revision(doc, input.expected_revision.as_deref())?;
    match &input.work {
        AnnotationWork::Along {
            id,
            at,
            text,
            align,
        } => along_of(doc, id, *at, text, *align, input),
        AnnotationWork::Dimensions {
            ids,
            at,
            distance,
            style,
            mask,
        } => dimensions_of(doc, ids, *at, *distance, style.as_deref(), *mask, input),
    }
}

fn create_input(laid: &Laid, input: &AnnotationsWrite) -> EntitiesCreate {
    EntitiesCreate {
        layer_id: input.layer_id.clone(),
        objects: laid
            .objects
            .iter()
            .map(|(geometry, attrs)| NewObject {
                line_type: None,
                line_pattern: None,
                line_weight: None,
                geometry: geometry.clone(),
                color: input.color.clone(),
                attrs: attrs.clone(),
                label: None,
                label_of: None,
                label_scale: None,
                symbol: None,
                order: None,
                transparency: None,
                background: None,
            })
            .collect(),
        operation: Some(laid.operation),
        expected_revision: input.expected_revision.clone(),
    }
}

/// The standard layer `input` writes to when the drawing lacks it (`yazi` …), as a new project has it; none when the
/// layer is there or is no standard one (then `cad.entities.create` refuses it).
fn standard_layer(doc: &Document, input: &AnnotationsWrite) -> Option<kentos_domain::NewLayer> {
    let id = input.layer_id.as_str();
    if doc.layers().get(id).is_some() {
        return None;
    }
    let node = kentos_project::new_project::standard_layer(id)?;
    Some(kentos_domain::NewLayer {
        id: Some(id.to_owned()),
        style: node.style,
        ..kentos_domain::NewLayer::layer(node.name)
    })
}

/// The drawing with the standard layer opened, for the checks and the plan.
fn with_layer(doc: &Document, layer: kentos_domain::NewLayer) -> Result<Document, Stop> {
    let mut scratch = doc.clone();
    scratch.add_layer(layer, None, false).map_err(|refusal| {
        Stop::failed(error(
            codes::LAYER_NOT_FOUND,
            refusal.to_string(),
            Some("layerId".into()),
        ))
    })?;
    Ok(scratch)
}

/// The work's checks and `cad.entities.create`'s.
pub fn validate(cx: &ExecutionContext<'_>, input: &AnnotationsWrite) -> CommandResult<()> {
    let laid = match lay(cx.doc, input) {
        Ok(laid) => laid,
        Err(stop) => return stop.into(),
    };
    match standard_layer(cx.doc, input) {
        None => create::validate(cx, &create_input(&laid, input)),
        Some(layer) => match with_layer(cx.doc, layer) {
            Ok(mut scratch) => create::validate(
                &ExecutionContext::new(&mut scratch),
                &create_input(&laid, input),
            ),
            Err(stop) => stop.into(),
        },
    }
}

/// The objects as they would be written.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &AnnotationsWrite,
) -> CommandResult<EntitiesCreatePlan> {
    let laid = match lay(cx.doc, input) {
        Ok(laid) => laid,
        Err(stop) => return stop.into(),
    };
    match standard_layer(cx.doc, input) {
        None => create::plan(cx, &create_input(&laid, input)),
        Some(layer) => match with_layer(cx.doc, layer) {
            Ok(scratch) => create::plan_in(&scratch, &create_input(&laid, input)),
            Err(stop) => stop.into(),
        },
    }
}

/// Writes the annotations, one undo step named after the tool.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: AnnotationsWrite,
) -> CommandResult<AnnotationsWritten> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ANNOTATIONS_WRITE,
        kentos_commands::CAD_ANNOTATIONS_WRITE_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: AnnotationsWrite,
) -> CommandResult<AnnotationsWritten> {
    let laid = match lay(cx.doc, &input) {
        Ok(laid) => laid,
        Err(stop) => return stop.into(),
    };
    // A standard layer the drawing lacks is opened in the objects' own undo step.
    let opened = standard_layer(cx.doc, &input);
    let mut group = None;
    if let Some(layer) = opened {
        let g = cx.doc.begin_group(create::label(Some(laid.operation)));
        if let Err(refusal) = cx.doc.add_layer(layer, None, false) {
            cx.doc.cancel_group(g);
            return Stop::failed(error(
                codes::LAYER_NOT_FOUND,
                refusal.to_string(),
                Some("layerId".into()),
            ))
            .into();
        }
        group = Some(g);
    }
    let written = create::write_in(cx, create_input(&laid, &input));
    if let Some(group) = group {
        if matches!(written, CommandResult::Completed { .. }) {
            cx.doc.end_group(group);
        } else {
            cx.doc.cancel_group(group);
        }
    }
    match written {
        CommandResult::Completed { output, warnings } => {
            let count = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
            CommandResult::Completed {
                output: AnnotationsWritten {
                    ids: output.ids,
                    uids: output.created,
                    count: count(laid.count),
                    skipped: count(laid.skipped),
                    // After the step with the opened layer closed.
                    revision: cx.doc.revision().to_string(),
                },
                warnings,
            }
        }
        other => crate::trim::relay(other),
    }
}
