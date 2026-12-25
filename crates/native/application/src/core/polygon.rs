//! `cad.polygon.create` v1 (docs/adr/0022): one closed area on a named layer, as one undo step. The desktop's handler
//! over the native document. It passes the shared cases in `fixtures/commands/v1/cad.polygon.create.json`, which fix
//! the checks, their order, the codes, paths and messages.
//!
//! The checks, in order (the first that fails answers):
//! 1. the outer ring, then each hole: at least 3 corners, every coordinate
//!    finite (x, y, then z), every corner with a `z` or none, one bulge per edge when bulges are given, every bulge
//!    finite; the holes of the outer ring's dimension (docs/adr/9407 decision 35, `new_zs.rs`); then the line weight
//!    from 0 to 100 mm when given (docs/adr/0139);
//! 2. the expected revision: decimal text, then the document's own
//!    (`conflict` when not);
//! 3. the layer: known, a layer and not a group, not locked (by itself or a
//!    group above it). A hidden one is written with a warning.
//!
//! Why this order: an input broken by itself is refused before the document
//! is looked at; and once the document has changed since the input was
//! prepared, the layer's state now says nothing about what the caller saw,
//! so the conflict comes first. Steps 2 and 3 are every create command's
//! (`checks.rs`).
//!
//! Nothing here is geometry: the checks are counts, finite numbers and the
//! layer tree's state. Geometric validity (a ring crossing itself, zero area,
//! a hole outside the ring) is not checked, as the drawing tools and the file
//! reader do not check it either.

use kentos_commands::{
    CommandResult, CommandWarning, Coord, Entity, EntityBase, PathEntity, PolygonCreate,
    PolygonCreated, PolygonPlan,
};
use kentos_domain::Document;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
/// The stable codes of the answers (`CommandError.code`, `CommandWarning.code`).
pub use crate::codes;
use crate::new_zs;

/// Corners a ring needs.
const MIN_CORNERS: usize = 3;

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &PolygonCreate) -> CommandResult<()> {
    match checked(cx.doc, input) {
        Ok((warnings, _)) => CommandResult::Completed {
            output: (),
            warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would write now, and the revision to expect for exactly
/// that; writes nothing.
pub fn plan(cx: &ExecutionContext<'_>, input: &PolygonCreate) -> CommandResult<PolygonPlan> {
    match checked(cx.doc, input) {
        Ok((warnings, entity)) => CommandResult::Completed {
            output: PolygonPlan {
                entity,
                revision: cx.doc.revision().to_string(),
            },
            warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the polygon as one undo step (“Ekle”,
/// the document's own `add`): into the open transaction or group, if one is.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: PolygonCreate,
) -> CommandResult<PolygonCreated> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_POLYGON_CREATE,
        kentos_commands::CAD_POLYGON_CREATE_VERSION,
        input,
        write_execute,
    )
}

/// [`execute`]'s write; `call::recorded` runs it as one step of the
/// document, all or nothing, and journals it (docs/adr/0253 §1, §3). The
/// shape commands write their ring through it (`shapes.rs`).
pub(crate) fn write(
    cx: &mut ExecutionContext<'_>,
    input: PolygonCreate,
) -> CommandResult<PolygonCreated> {
    write_execute(cx, input)
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: PolygonCreate,
) -> CommandResult<PolygonCreated> {
    match checked(cx.doc, &input) {
        Ok(checked) => write_checked(cx, checked),
        Err(stop) => stop.into(),
    }
}

/// The warnings and the polygon to store (id 0).
pub(crate) type Checked = (Vec<CommandWarning>, Entity);

/// The checks: the warnings and the polygon as the document will store it (id 0).
pub(crate) fn checked(doc: &Document, input: &PolygonCreate) -> Result<Checked, Stop> {
    let warnings = check(doc, input)?;
    Ok((warnings, polygon(settled(doc, input.clone()), 0)))
}

/// Writes what [`checked`] made into the open step.
pub(crate) fn write_checked(
    cx: &mut ExecutionContext<'_>,
    (warnings, entity): Checked,
) -> CommandResult<PolygonCreated> {
    match checks::add(cx.doc, entity) {
        Ok((id, uid, _)) => CommandResult::Completed {
            output: PolygonCreated {
                uid,
                id,
                revision: cx.doc.revision().to_string(),
            },
            warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// The checks in the contract's order; the warnings when the polygon may be written.
fn check(doc: &Document, input: &PolygonCreate) -> Result<Vec<CommandWarning>, Stop> {
    check_ring(Ring::Outer, &input.pts, input.bulges.as_deref())?;
    for (h, hole) in input.holes.iter().flatten().enumerate() {
        new_zs::ring_count(hole, h)?;
        check_ring(
            Ring::Hole(h),
            &new_zs::ring_coords(hole),
            hole.bulges.as_deref(),
        )?;
    }
    new_zs::holes_alike(input.holes.as_deref().unwrap_or_default(), has_zs(input))?;
    checks::line_weight(input.line_weight, "lineWeight")?;
    checks::revision(doc, input.expected_revision.as_deref())?;
    let warnings = checks::layer(doc, &input.layer_id)?;
    checks::object_attrs(doc, &input.layer_id, input.attrs.as_ref(), "attrs")?;
    Ok(warnings)
}

/// Which ring of the input: the outer one or a hole (0-based).
#[derive(Clone, Copy)]
enum Ring {
    Outer,
    Hole(usize),
}

impl Ring {
    /// The input path of one of its fields: `pts`, `holes[0].bulges`.
    fn path(self, field: &str) -> String {
        match self {
            Ring::Outer => field.to_owned(),
            Ring::Hole(h) => format!("holes[{h}].{field}"),
        }
    }

    /// Its corner `i` (0-based) as a message names it: “2. köşenin”, “1. deliğin 2. köşesinin”.
    fn corner(self, i: usize) -> String {
        match self {
            Ring::Outer => format!("{}. köşenin", i + 1),
            Ring::Hole(h) => format!("{}. deliğin {}. köşesinin", h + 1, i + 1),
        }
    }

    /// Its edge `i` (0-based; the last closes the ring): “2. kenarın”, “1. deliğin 2. kenarının”.
    fn edge(self, i: usize) -> String {
        match self {
            Ring::Outer => format!("{}. kenarın", i + 1),
            Ring::Hole(h) => format!("{}. deliğin {}. kenarının", h + 1, i + 1),
        }
    }
}

/// Whether the area's corners have Zs (its first corner says, docs/adr/9407 decision 35).
fn has_zs(input: &PolygonCreate) -> bool {
    input.pts.first().is_some_and(|c| c.z.is_some())
}

fn check_ring(ring: Ring, pts: &[Coord], bulges: Option<&[f64]>) -> Result<(), Stop> {
    let n = pts.len();
    if n < MIN_CORNERS {
        let message = match ring {
            Ring::Outer => format!(
                "Kapalı alanın en az 3 köşesi olmalı; {n} köşe verildi. Eksik köşeleri ekleyin."
            ),
            Ring::Hole(h) => format!(
                "{}. deliğin en az 3 köşesi olmalı; {n} köşe verildi. Eksik köşeleri ekleyin ya da deliği çıkarın.",
                h + 1
            ),
        };
        return Err(Stop::failed(error(
            codes::TOO_FEW_CORNERS,
            message,
            Some(ring.path("pts")),
        )));
    }
    // A corner's Z is in its point on the wire: `pts[1].z`, `holes[0].pts[1].z`.
    let at = |i: usize| format!("{}[{i}]", ring.path("pts"));
    let z_at = |i: usize| format!("{}.z", at(i));
    new_zs::finite(pts, |i| ring.corner(i), at, z_at)?;
    new_zs::placed(pts, |i| ring.corner(i), z_at)?;
    let Some(bulges) = bulges else {
        return Ok(());
    };
    if bulges.len() != n {
        let whose = match ring {
            Ring::Outer => "Yay değerleri".to_owned(),
            Ring::Hole(h) => format!("{}. deliğin yay değerleri", h + 1),
        };
        return Err(Stop::failed(error(
            codes::BULGE_COUNT,
            format!(
                "{whose} köşe sayısı kadar olmalı, kapanış kenarı dahil her kenara bir değer: {n} köşe, {} yay değeri verildi. Eksik ya da fazla değerleri düzeltin.",
                bulges.len()
            ),
            Some(ring.path("bulges")),
        )));
    }
    for (i, b) in bulges.iter().enumerate() {
        if !b.is_finite() {
            return Err(Stop::failed(error(
                codes::NOT_FINITE,
                format!(
                    "{} yay değeri sonlu bir sayı değil (NaN ya da sonsuz). Düz kenar için 0, yay için tan(açı/4) verin.",
                    ring.edge(i)
                ),
                Some(format!("{}[{i}]", ring.path("bulges"))),
            )));
        }
    }
    Ok(())
}

/// The polygon `input` describes, as the document stores it; `id` is the
/// document's to give (0 in a plan).
fn polygon(input: PolygonCreate, id: u32) -> Entity {
    let (pts, zs) = new_zs::split(&input.pts);
    Entity::Polygon(PathEntity {
        space_separator: None,
        ms: None,
        base: EntityBase {
            look: kentos_commands::ObjectLook {
                line_type: input.line_type,
                wipeout: input.wipeout,
                ..Default::default()
            },
            id,
            layer_id: input.layer_id,
            color: input.color,
            attrs: input.attrs.unwrap_or_default(),
            label: input.label,
            symbol: input.symbol,
            line_weight: input.line_weight,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        },
        pts,
        bulges: input.bulges,
        holes: input.holes,
        zs,
        parts: None,
        closed: false,
        widths: None,
    })
}

/// `input` with the attributes the object is written with: canonical, the fields' defaults filled
/// (`checks::object_attrs`; the checks refused what it refuses).
fn settled(doc: &Document, mut input: PolygonCreate) -> PolygonCreate {
    input.attrs = checks::object_attrs(doc, &input.layer_id, input.attrs.as_ref(), "attrs")
        .ok()
        .flatten();
    input
}
