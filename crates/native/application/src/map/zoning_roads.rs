//! `cad.zoning.roads.create` v1 (Yol) and `cad.zoning.parts.set` v1 (Plandaki yeri), docs/adr/9255: a zoning plan
//! drawn from its roads. A road is written as its centre line, a polyline with the part `road` and the profile's values
//! (`Genislik`, `Tur`, `DonusYaricapi`); an object drawn before is given its part. Neither writes a block: the domain
//! works the blocks out at the step's end (plan_follow.rs), so one undo takes a road and its blocks back.
//!
//! A plan's first road or part opens what the plan needs and the drawing lacks, in the same step: the profile
//! `imar-plani`'s layers, fields and value lists (Profili uygula's own writing), and the plan's settings with the blocks
//! on the profile's decision layer and the roads' edges on its road layer. The shared cases are
//! `fixtures/commands/v1/cad.zoning.roads.create.json` and `cad.zoning.parts.set.json`.

use std::collections::{BTreeMap, HashSet};

use kentos_commands::{
    CommandResult, CommandWarning, Entity, EntityBase, ObjectLook, PLAN_ROAD_KIND, PLAN_ROAD_TURN,
    PLAN_ROAD_WIDTH, PathEntity, PlanDesign, PlanPart, Vec2, ZONING_PROFILE, ZoningPartsSet,
    ZoningPartsSetDone, ZoningPlanData, ZoningRoad, ZoningRoadKind, ZoningRoadsCreate,
    ZoningRoadsCreatePlan, ZoningRoadsCreated, builtin_profile, plan_part_problem,
};
use kentos_domain::plan_sources::{area_geometry, road_width};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::ops::plan_blocks::PlanFaces;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::profiles::{Place, find};

/// The undo steps' names.
pub const STEP_ROADS: &str = "Yol";
pub const STEP_PARTS: &str = "Plandaki yeri";

/// The widest road and the largest turning circle, m.
const MAX_WIDTH: f64 = kentos_commands::MAX_PLAN_ROAD_WIDTH;

fn fail(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.to_owned())))
}

/// A number as an attribute writes it: a decimal point, at most three decimals, no trailing zero.
pub fn number_text(v: f64) -> String {
    let text = format!("{v:.3}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".into()
    } else {
        text.into()
    }
}

// ── The plan's layers and settings ────────────────────────────────────────────────────────────────────────────

/// The layer of the profile's class `id` (`karar-alani`, `yol-aksi`), when the drawing has it.
pub fn class_layer(doc: &Document, id: &str) -> Option<String> {
    let p = builtin_profile(ZONING_PROFILE)?;
    let class = p.classes.iter().find(|c| c.id == id)?;
    match find(doc.layers().nodes(), &class.layer) {
        Place::Layer(id) => Some(id),
        _ => None,
    }
}

/// What a plan's first part needs and the drawing lacks: the profile's layers when the decision or road layer is
/// missing, and the plan's settings when it has none. Written in the step that is open.
pub(crate) fn open_plan(doc: &mut Document, label: &str) -> Result<Vec<CommandWarning>, Stop> {
    let mut warnings = Vec::new();
    if class_layer(doc, "karar-alani").is_none() || class_layer(doc, "yol-aksi").is_none() {
        let Some(p) = builtin_profile(ZONING_PROFILE) else {
            return Err(fail(
                codes::INVALID_INPUT,
                "İmar planı profili okunamadı.",
                "roads",
            ));
        };
        let (_, w) = crate::profiles::write(doc, &p)?;
        warnings.extend(w);
    }
    let design = doc.zoning_plan().and_then(|z| z.design.as_ref());
    if design.is_none()
        && let (Some(blocks), Some(roads)) = (
            class_layer(doc, "karar-alani"),
            class_layer(doc, "yol-aksi"),
        )
    {
        let mut data = doc.zoning_plan().cloned().unwrap_or_default();
        data.design = Some(PlanDesign::on(&blocks, &roads));
        doc.set_zoning_plan(Some(data), label);
    }
    Ok(warnings)
}

/// A road's warning when it is narrower than the regulation's least for its kind in a development area.
pub(crate) fn narrow(width: f64, kind: ZoningRoadKind, path: String) -> Option<CommandWarning> {
    let least = kind.least_width()?;
    (width < least).then(|| CommandWarning {
        code: codes::PLAN_ROAD_NARROW.into(),
        message: format!(
            "{} {} m: Mekânsal Planlar Yapım Yönetmeliği gelişme alanında en az {} m ister (m.26/6-c); yine çizildi.",
            kind.label(),
            number_text(width),
            number_text(least)
        ),
        path: Some(path),
    })
}

/// A width or a turning circle's radius, by the plan's range.
pub(crate) fn width_ok(v: f64, what: &str, path: &str) -> Result<(), Stop> {
    checks::finite(v, what, "Metre olarak sonlu bir sayı verin.", path)?;
    if !(v > 0.0 && v <= MAX_WIDTH) {
        return Err(fail(
            codes::PLAN_ROAD_WIDTH,
            format!(
                "{what} {} m; 0'dan büyük, en çok {} m olmalı.",
                number_text(v),
                number_text(MAX_WIDTH)
            ),
            path,
        ));
    }
    Ok(())
}

/// A road's values as its attributes, by the profile's names.
pub(crate) fn road_attrs(
    attrs: &mut BTreeMap<String, String>,
    width: f64,
    kind: ZoningRoadKind,
    turn: Option<f64>,
) {
    attrs.insert(PLAN_ROAD_WIDTH.into(), number_text(width));
    attrs.insert(PLAN_ROAD_KIND.into(), kind.code().into());
    match turn {
        Some(t) if t > 0.0 => {
            attrs.insert(PLAN_ROAD_TURN.into(), number_text(t));
        }
        Some(_) => {
            attrs.remove(PLAN_ROAD_TURN);
        }
        None => {}
    }
}

/// The plan's blocks and edges as polygons on their layers (a plan's preview).
pub(crate) fn faces_as_polygons(
    doc: &Document,
    faces: Option<PlanFaces>,
) -> (Vec<Entity>, Vec<Entity>) {
    let design = doc.zoning_plan().and_then(|z| z.design.as_ref());
    let block_layer = design.map_or_else(
        || class_layer(doc, "karar-alani").unwrap_or_else(|| doc.layers().active().to_owned()),
        |d| d.block_layer.clone(),
    );
    let edge_layer = design.map_or_else(
        || class_layer(doc, "yol-aksi").unwrap_or_else(|| doc.layers().active().to_owned()),
        |d| d.edge_layer.clone(),
    );
    let Some(f) = faces else {
        return (Vec::new(), Vec::new());
    };
    let polygon = |a: &Area, layer: &str, part: PlanPart| {
        let (pts, bulges, holes) = area_geometry(a);
        Entity::Polygon(PathEntity {
            space_separator: None,
            base: base(layer, BTreeMap::new(), part),
            pts,
            bulges,
            holes,
            zs: None,
            ms: None,
            parts: None,
            closed: false,
            widths: None,
        })
    };
    let blocks = f
        .blocks
        .iter()
        .map(|a| polygon(a, &block_layer, PlanPart::Block))
        .collect();
    let edges = f
        .outline
        .iter()
        .map(|r| {
            let a = Area {
                outer: r.clone(),
                holes: Vec::new(),
            };
            polygon(&a, &edge_layer, PlanPart::Edge)
        })
        .collect();
    (blocks, edges)
}

fn base(layer: &str, attrs: BTreeMap<String, String>, part: PlanPart) -> EntityBase {
    EntityBase {
        id: 0,
        layer_id: layer.to_owned(),
        color: None,
        attrs,
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
        look: ObjectLook {
            plan_part: Some(part),
            ..ObjectLook::default()
        },
    }
}

// ── cad.zoning.roads.create ───────────────────────────────────────────────────────────────────────────────────

/// What may be written.
struct Roads {
    entities: Vec<Entity>,
    warnings: Vec<CommandWarning>,
}

/// The road's centre line as a polyline of the plan on `layer`.
fn road_entity(r: &ZoningRoad, layer: &str) -> Entity {
    let mut attrs = BTreeMap::new();
    road_attrs(&mut attrs, r.width, r.kind, r.turn);
    Entity::Polyline(PathEntity {
        space_separator: None,
        base: base(layer, attrs, PlanPart::Road),
        pts: r.pts.clone(),
        bulges: r.bulges.clone(),
        holes: None,
        zs: None,
        ms: None,
        parts: None,
        closed: r.closed,
        widths: None,
    })
}

fn check_roads(doc: &Document, input: &ZoningRoadsCreate) -> Result<Roads, Stop> {
    if input.roads.is_empty() {
        return Err(fail(
            codes::INVALID_INPUT,
            "Çizilecek yol verilmedi; en az bir yol verin.",
            "roads",
        ));
    }
    if input.roads.len() > kentos_commands::MAX_ZONING_ROADS {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "Bir komutta en çok {} yol çizilir; {} verildi. Yolları parça parça verin.",
                kentos_commands::MAX_ZONING_ROADS,
                input.roads.len()
            ),
            "roads",
        ));
    }
    let mut warnings = Vec::new();
    for (i, r) in input.roads.iter().enumerate() {
        let at = format!("roads[{i}]");
        if r.pts.len() < 2 {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "{}. yolun ekseninde en az iki nokta olmalı; {} verildi.",
                    i + 1,
                    r.pts.len()
                ),
                &format!("{at}.pts"),
            ));
        }
        for (k, p) in r.pts.iter().enumerate() {
            checks::point(*p, "Yol ekseninin noktasının", &format!("{at}.pts[{k}]"))?;
        }
        if let Some(b) = &r.bulges {
            if b.len() != r.pts.len() {
                return Err(fail(
                    codes::INVALID_INPUT,
                    format!(
                        "{}. yolun her noktasına bir büküm verin: {} nokta, {} büküm.",
                        i + 1,
                        r.pts.len(),
                        b.len()
                    ),
                    &format!("{at}.bulges"),
                ));
            }
            for (k, v) in b.iter().enumerate() {
                checks::finite(
                    *v,
                    "Bükümün",
                    "Bükümü sonlu bir sayıyla verin.",
                    &format!("{at}.bulges[{k}]"),
                )?;
            }
        }
        width_ok(r.width, "Yolun genişliği", &format!("{at}.width"))?;
        // A turning circle of 0 is none, as Plandaki yeri takes it.
        if let Some(t) = r.turn.filter(|t| *t != 0.0) {
            width_ok(t, "Dönüş dairesinin yarıçapı", &format!("{at}.turn"))?;
        }
        warnings.extend(narrow(r.width, r.kind, format!("{at}.width")));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    if let Some(signs) = &input.sign_layer_id {
        warnings.extend(checks::layer_at(doc, signs, "signLayerId")?);
    }
    let layer = match &input.layer_id {
        Some(id) => {
            warnings.extend(checks::layer_at(doc, id, "layerId")?);
            id.clone()
        }
        // The plan's road layer; opened by execute when the drawing lacks it.
        None => class_layer(doc, "yol-aksi").unwrap_or_default(),
    };
    let entities = input.roads.iter().map(|r| road_entity(r, &layer)).collect();
    Ok(Roads { entities, warnings })
}

/// A road about to be written, as the dead-end check reads it: its axis, width, kind, turning circle and input path.
struct NewRoad {
    axis: Vec<Vec2>,
    width: f64,
    kind: ZoningRoadKind,
    turn: Option<f64>,
    path: String,
}

/// The dead ends of `input`'s vehicle roads (MPYY m.26/6-ç; docs/adr/9255 §38).
fn dead_ends(doc: &Document, input: &ZoningRoadsCreate) -> Vec<CommandWarning> {
    let new: Vec<NewRoad> = input
        .roads
        .iter()
        .enumerate()
        .map(|(i, r)| NewRoad {
            axis: r.pts.clone(),
            width: r.width,
            kind: r.kind,
            turn: r.turn,
            path: format!("roads[{i}]"),
        })
        .collect();
    dead_ends_among(doc, &[], &new)
}

/// Whether a road `width` wide ending at `p` meets the plan: within half its width (or half the other road's, the
/// wider) of a road's axis, or within half its width of the plan boundary. Yol's “Değince bitir” (docs/adr/9255 §41)
/// and the dead-end warning read the same reach.
pub fn meets_plan(doc: &Document, p: Vec2, width: f64) -> bool {
    use kentos_geometry_core::Vec2 as P;
    let at = P::new(p.x, p.y);
    let reach = width / 2.0 + 1e-9;
    let core = |q: &Vec2| P::new(q.x, q.y);
    let near = |line: &[P], closed: bool, reach: f64| {
        let n = line.len();
        let segs = if closed { n } else { n.saturating_sub(1) };
        (0..segs).any(|i| {
            kentos_geometry_core::geometry::dist_to_segment(at, line[i], line[(i + 1) % n]) <= reach
        })
    };
    let on_road = doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .any(|e| {
            let other = road_values(e).map_or(0.0, |(w, _, _)| w / 2.0 + 1e-9);
            let axis: Vec<P> = centre_line(e).iter().map(core).collect();
            near(&axis, false, reach.max(other))
        });
    on_road
        || crate::zoning_analysis::boundary(doc)
            .iter()
            .flat_map(|a| std::iter::once(&a.outer).chain(a.holes.iter()))
            .any(|r| near(r.pts.as_slice(), true, reach))
}

/// The dead ends among `new` roads, the plan's roads but `skip` standing: an end that comes within half the road's
/// width of no other road's axis (the plan's or another new one's) and not of the plan boundary, on a vehicle or service
/// road with no turning circle. A plan without a boundary has none said: its edge is where its roads end.
fn dead_ends_among(doc: &Document, skip: &[Slot], new: &[NewRoad]) -> Vec<CommandWarning> {
    use kentos_geometry_core::Vec2 as P;
    let boundary = crate::zoning_analysis::boundary(doc);
    if boundary.is_empty() {
        return Vec::new();
    }
    let core = |q: &Vec2| P::new(q.x, q.y);
    let rings: Vec<Vec<P>> = boundary
        .iter()
        .flat_map(|a| std::iter::once(&a.outer).chain(a.holes.iter()))
        .map(|r| r.pts.as_slice().to_vec())
        .collect();
    let mut axes: Vec<Vec<P>> = doc
        .plan_slots()
        .filter(|s| !skip.contains(s))
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Road))
        .map(|e| centre_line(e).iter().map(core).collect())
        .collect();
    let first_new = axes.len();
    axes.extend(new.iter().map(|r| r.axis.iter().map(core).collect()));
    let near = |p: P, line: &[P], closed: bool, reach: f64| {
        let n = line.len();
        let segs = if closed { n } else { n.saturating_sub(1) };
        (0..segs).any(|i| {
            kentos_geometry_core::geometry::dist_to_segment(p, line[i], line[(i + 1) % n]) <= reach
        })
    };
    let mut out = Vec::new();
    for (i, r) in new.iter().enumerate() {
        let vehicle = matches!(r.kind, ZoningRoadKind::Tasit | ZoningRoadKind::Servis);
        if !vehicle || r.turn.is_some_and(|t| t > 0.0) || r.axis.len() < 2 {
            continue;
        }
        let reach = r.width / 2.0 + 1e-9;
        let free = [&r.axis[0], &r.axis[r.axis.len() - 1]]
            .into_iter()
            .any(|end| {
                let p = core(end);
                let on_road = axes
                    .iter()
                    .enumerate()
                    .filter(|(k, _)| *k != first_new + i)
                    .any(|(_, axis)| near(p, axis, false, reach));
                let on_boundary = rings.iter().any(|ring| near(p, ring, true, reach));
                !on_road && !on_boundary
            });
        if free {
            out.push(CommandWarning {
                code: codes::PLAN_ROAD_DEAD_END.into(),
                message: format!(
                    "{} {} m'nin ucu bir yola ya da plan sınırına varmıyor ve dönüş dairesi yok: Mekânsal Planlar Yapım Yönetmeliği m.26/6-ç dönüş kurbu olmadan çıkmaz yol açılmasına izin vermez. Dönüş dairesini verin ya da yolu bir yola bağlayın; yine çizildi.",
                    r.kind.label(),
                    number_text(r.width)
                ),
                path: Some(r.path.clone()),
            });
        }
    }
    out
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningRoadsCreate) -> CommandResult<()> {
    checks::passed_with(check_roads(cx.doc, input).map(|mut r| {
        r.warnings.extend(dead_ends(cx.doc, input));
        r.warnings
    }))
}

/// What execute would write now and the plan's blocks with it; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningRoadsCreate,
) -> CommandResult<ZoningRoadsCreatePlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (Yol's preview).
pub fn plan_in(doc: &Document, input: &ZoningRoadsCreate) -> CommandResult<ZoningRoadsCreatePlan> {
    match check_roads(doc, input) {
        Ok(r) => {
            let (blocks, edges) = faces_as_polygons(doc, doc.plan_faces_with(&r.entities, &[]));
            CommandResult::Completed {
                output: ZoningRoadsCreatePlan {
                    entities: r.entities,
                    blocks,
                    edges,
                    revision: doc.revision().to_string(),
                },
                warnings: {
                    let mut w = r.warnings;
                    w.extend(dead_ends(doc, input));
                    w
                },
            }
        }
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the roads as one undo step; the blocks follow at its end.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsCreate,
) -> CommandResult<ZoningRoadsCreated> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_ROADS_CREATE,
        kentos_commands::CAD_ZONING_ROADS_CREATE_VERSION,
        input,
        write_roads,
    )
}

fn write_roads(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsCreate,
) -> CommandResult<ZoningRoadsCreated> {
    // The dead ends as the plan is before the roads go in (Yol ızgarası's roads end at its rectangle: none said).
    let dead = dead_ends(cx.doc, &input);
    match write_roads_as(cx, input, STEP_ROADS) {
        CommandResult::Completed {
            output,
            mut warnings,
        } => {
            warnings.extend(dead);
            CommandResult::Completed { output, warnings }
        }
        other => other,
    }
}

/// The roads written as one undo step named `step` (Yol, Yol ızgarası); the blocks follow at its end.
pub(crate) fn write_roads_as(
    cx: &mut ExecutionContext<'_>,
    input: ZoningRoadsCreate,
    step: &str,
) -> CommandResult<ZoningRoadsCreated> {
    let checked = match check_roads(cx.doc, &input) {
        Ok(r) => r,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(step);
    let mut warnings = checked.warnings;
    match open_plan(cx.doc, step) {
        Ok(w) => warnings.extend(w),
        Err(stop) => return stop.into(),
    }
    let mut entities = checked.entities;
    if input.layer_id.is_none() {
        let layer =
            class_layer(cx.doc, "yol-aksi").unwrap_or_else(|| cx.doc.layers().active().to_owned());
        for e in &mut entities {
            e.base_mut().layer_id = layer.clone();
        }
    }
    let blocks = cx
        .doc
        .plan_faces_with(&entities, &[])
        .map_or(0, |f| f.blocks.len());
    let slots = match cx.doc.add_many(entities, step) {
        Ok(s) => s,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    // Each road's width sign, bound to it now that it has its id, in the same step.
    let mut signs = Vec::new();
    if let Some(layer) = &input.sign_layer_id {
        let others: Vec<Vec<kentos_commands::Vec2>> = crate::zoning_layout::road_axes(cx.doc)
            .into_iter()
            .map(|(axis, _)| {
                axis.iter()
                    .map(|q| kentos_commands::Vec2 { x: q.x, y: q.y })
                    .collect()
            })
            .collect();
        // One sign a road: a road that runs straight on from a signed road of its width takes none (§36).
        let mut signed = std::collections::HashSet::new();
        let mut made: Vec<Entity> = Vec::new();
        for s in &slots {
            let Some(uid) = cx.doc.uid(*s) else { continue };
            if crate::zoning_signs::continues_a_signed_road(cx.doc, *s, &signed) {
                continue;
            }
            if let Some(sign) = cx
                .doc
                .get(*s)
                .and_then(|e| crate::zoning_signs::road_sign(e, &others, uid, layer))
            {
                made.push(sign);
                signed.insert(uid);
            }
        }
        match cx.doc.add_many(made, step) {
            Ok(placed) => {
                signs = placed
                    .iter()
                    .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
                    .collect();
            }
            Err(full) => {
                return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
            }
        }
    }
    CommandResult::Completed {
        output: ZoningRoadsCreated {
            uids: slots
                .iter()
                .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
                .collect(),
            ids: slots.iter().map(|s| s.0).collect(),
            blocks: u32::try_from(blocks).unwrap_or(u32::MAX),
            signs,
            revision: cx.doc.revision().to_string(),
        },
        warnings,
    }
}

// ── cad.zoning.parts.set ──────────────────────────────────────────────────────────────────────────────────────

/// What may be written: each object's slot and what it becomes.
struct Parts {
    changes: Vec<(Slot, Entity, String)>,
    warnings: Vec<CommandWarning>,
}

/// The contract's name of an object's kind.
fn kind_name(e: &Entity) -> &'static str {
    e.kind()
}

fn check_parts(doc: &Document, input: &ZoningPartsSet) -> Result<Parts, Stop> {
    checks::uids(&input.uids, "Plandaki yeri verilecek nesne yok.")?;
    let found = checks::named(doc, &input.uids)?;
    if let Some(part) = input.part
        && part.is_derived()
    {
        return Err(fail(
            codes::PLAN_PART_DERIVED,
            format!(
                "“{}” programın yollardan çıkardığı bir parçadır; bir nesneye verilemez. Adalar yolları çizince kendiliğinden doğar.",
                part.name()
            ),
            "part",
        ));
    }
    if let Some(w) = input.width {
        width_ok(w, "Yolun genişliği", "width")?;
    }
    if let Some(t) = input.turn {
        checks::finite(
            t,
            "Dönüş dairesinin yarıçapı",
            "Metre olarak sonlu bir sayı verin.",
            "turn",
        )?;
        if !(0.0..=MAX_WIDTH).contains(&t) {
            return Err(fail(
                codes::PLAN_ROAD_WIDTH,
                format!(
                    "Dönüş dairesinin yarıçapı {} m; 0 ile {} m arasında olmalı.",
                    number_text(t),
                    number_text(MAX_WIDTH)
                ),
                "turn",
            ));
        }
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let (open, locked) = checks::skip_locked(doc, found)?;
    let mut warnings: Vec<CommandWarning> = locked.into_iter().collect();
    let mut changes = Vec::with_capacity(open.len());
    let mut roads = Vec::new();
    let mut seen = HashSet::new();
    for (at, slot, e, uid) in open {
        if !seen.insert(slot) {
            continue;
        }
        let path = format!("uids[{at}]");
        let mut next = e.clone();
        next.base_mut().look.plan_part = input.part;
        if let Some(problem) = plan_part_problem(&next.base().look, kind_name(&next), false) {
            return Err(fail(codes::NOT_A_PLAN_PART, problem, &path));
        }
        // An area of the plan encloses; a dividing line does not.
        let closed_line = matches!(&next, Entity::Polyline(p) if p.closed);
        let open_line = matches!(&next, Entity::Polyline(p) if !p.closed);
        match input.part {
            Some(PlanPart::Boundary) if open_line => {
                return Err(fail(
                    codes::NOT_A_PLAN_PART,
                    "Plan sınırı kapalı olmalı: açık çizgi alan çevirmez. Çizgiyi kapatın ya da kapalı bir nesne seçin.",
                    &path,
                ));
            }
            Some(PlanPart::Divider) if closed_line => {
                return Err(fail(
                    codes::NOT_A_PLAN_PART,
                    "Bölme çizgisi açık bir çizgidir; kapalı çizgi adayı bölmez. Elle alan olarak verin.",
                    &path,
                ));
            }
            _ => {}
        }
        if input.part == Some(PlanPart::Road) {
            let width = match input.width.or_else(|| road_width(e)) {
                Some(w) => w,
                None => {
                    return Err(fail(
                        codes::PLAN_ROAD_WIDTH,
                        "Nesnenin yol genişliği (Genislik) yok; yolu genişliğiyle verin.",
                        "width",
                    ));
                }
            };
            let kind = input.kind.unwrap_or_else(|| {
                e.base()
                    .attrs
                    .get(PLAN_ROAD_KIND)
                    .and_then(|k| ZoningRoadKind::of_code(k))
                    .unwrap_or_default()
            });
            road_attrs(&mut next.base_mut().attrs, width, kind, input.turn);
            warnings.extend(narrow(width, kind, path.clone()));
        }
        if next != *e {
            if input.part == Some(PlanPart::Road)
                && let Some((width, kind, turn)) = road_values(&next)
            {
                roads.push(NewRoad {
                    axis: centre_line(&next),
                    width,
                    kind,
                    turn,
                    path: path.clone(),
                });
            }
            changes.push((slot, next, uid.clone()));
        }
    }
    let skip: Vec<Slot> = changes.iter().map(|(s, _, _)| *s).collect();
    warnings.extend(dead_ends_among(doc, &skip, &roads));
    Ok(Parts { changes, warnings })
}

/// `cad.zoning.parts.set` v1's handlers.
pub mod parts {
    use super::*;

    /// Checks `input` against the document, writing nothing.
    pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningPartsSet) -> CommandResult<()> {
        checks::passed_with(check_parts(cx.doc, input).map(|p| p.warnings))
    }

    /// What execute would write now: the objects changed and the plan's blocks after; writes nothing.
    pub fn plan(
        cx: &ExecutionContext<'_>,
        input: &ZoningPartsSet,
    ) -> CommandResult<ZoningPartsSetDone> {
        plan_parts(cx, input)
    }

    /// Checks `input` again and gives the objects their part as one undo step; the blocks follow at its end.
    pub fn execute(
        cx: &mut ExecutionContext<'_>,
        input: ZoningPartsSet,
    ) -> CommandResult<ZoningPartsSetDone> {
        crate::call::recorded(
            cx,
            kentos_commands::CAD_ZONING_PARTS_SET,
            kentos_commands::CAD_ZONING_PARTS_SET_VERSION,
            input,
            write_parts,
        )
    }
}

fn plan_parts(
    cx: &ExecutionContext<'_>,
    input: &ZoningPartsSet,
) -> CommandResult<ZoningPartsSetDone> {
    match check_parts(cx.doc, input) {
        Ok(p) => {
            let without: Vec<Slot> = p.changes.iter().map(|(s, _, _)| *s).collect();
            let adds: Vec<Entity> = p.changes.iter().map(|(_, e, _)| e.clone()).collect();
            let blocks = cx
                .doc
                .plan_faces_with(&adds, &without)
                .map_or(0, |f| f.blocks.len());
            CommandResult::Completed {
                output: ZoningPartsSetDone {
                    uids: p.changes.iter().map(|(_, _, u)| u.clone()).collect(),
                    blocks: u32::try_from(blocks).unwrap_or(u32::MAX),
                    revision: cx.doc.revision().to_string(),
                },
                warnings: p.warnings,
            }
        }
        Err(stop) => stop.into(),
    }
}

fn write_parts(
    cx: &mut ExecutionContext<'_>,
    input: ZoningPartsSet,
) -> CommandResult<ZoningPartsSetDone> {
    let checked = match check_parts(cx.doc, &input) {
        Ok(p) => p,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP_PARTS);
    let mut warnings = checked.warnings;
    if input.part.is_some() && !checked.changes.is_empty() {
        match open_plan(cx.doc, STEP_PARTS) {
            Ok(w) => warnings.extend(w),
            Err(stop) => return stop.into(),
        }
    }
    let without: Vec<Slot> = checked.changes.iter().map(|(s, _, _)| *s).collect();
    let adds: Vec<Entity> = checked.changes.iter().map(|(_, e, _)| e.clone()).collect();
    let blocks = cx
        .doc
        .plan_faces_with(&adds, &without)
        .map_or(0, |f| f.blocks.len());
    let mut uids = Vec::with_capacity(checked.changes.len());
    for (slot, entity, uid) in checked.changes {
        cx.doc.update(slot, entity);
        uids.push(uid);
    }
    CommandResult::Completed {
        output: ZoningPartsSetDone {
            uids,
            blocks: u32::try_from(blocks).unwrap_or(u32::MAX),
            revision: cx.doc.revision().to_string(),
        },
        warnings,
    }
}

/// The road values an object of the plan has, for a reader: its width, kind and turning circle.
pub fn road_values(e: &Entity) -> Option<(f64, ZoningRoadKind, Option<f64>)> {
    let width = road_width(e)?;
    let kind = e
        .base()
        .attrs
        .get(PLAN_ROAD_KIND)
        .and_then(|k| ZoningRoadKind::of_code(k))
        .unwrap_or_default();
    let turn = kentos_domain::plan_sources::attr_number(e, PLAN_ROAD_TURN);
    Some((width, kind, turn))
}

/// The objects' points a road's preview draws: its centre line's vertices.
pub fn centre_line(e: &Entity) -> Vec<Vec2> {
    match e {
        Entity::Polyline(p) => p.pts.clone(),
        Entity::Line(l) => vec![l.a, l.b],
        _ => Vec::new(),
    }
}

/// The plan's design the project has, if any (the tools' settings read it).
pub fn design_of(doc: &Document) -> Option<&PlanDesign> {
    doc.zoning_plan()
        .and_then(|z: &ZoningPlanData| z.design.as_ref())
}
