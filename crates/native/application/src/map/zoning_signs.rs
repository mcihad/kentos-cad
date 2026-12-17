//! `cad.zoning.symbols.place` v1 (İmar sembolü, docs/adr/9378): the zoning plan's building order and density signs as
//! bound symbols, one undo step “İmar sembolü”. Each sign is a point on the given layer with its kind's MPYY sign
//! (`ZoningSymbolKind::symbol`), its paper size and turn (`look.symbolPlace`, when given) and its decision area
//! (`look.symbolOf`): the point takes the area's attributes when it is written and every time the area changes
//! (symbol_follow.rs in the domain), and goes when the area goes.
//!
//! Without places each sign stands at its area's inner point (the pole of its largest part, the point farthest inside
//! it) moved by its kind's offset in sign sizes, so the five kinds of one area never cover one another. Without areas
//! every decision area of the profile's decision layer gets one, but an area a sign of this kind is bound to already
//! (toplu, `skipped`). The shared cases are `fixtures/commands/v1/cad.zoning.symbols.place.json`.

use std::collections::HashSet;

use kentos_commands::{
    CommandResult, CommandWarning, Entity, EntityBase, ObjectLook, PointEntity, SymbolPlace,
    SymbolSizeUnit, Vec2, ZONING_PROFILE, ZoningSymbolKind, ZoningSymbolsPlace,
    ZoningSymbolsPlacePlan, ZoningSymbolsPlaced, builtin_profile,
};
use kentos_domain::{Document, Slot, Uuid};

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::profiles::{Place, find, path_words};

/// The undo step's name.
pub const STEP: &str = "İmar sembolü";

/// The pole's precision, metres.
const POLE_PRECISION: f64 = 0.01;
/// The building order and density signs' circle on paper, mm (the system library's MPYY signs).
const CIRCLE_MM: f64 = 18.0;

fn fail(code: &str, message: impl Into<String>, path: Option<&str>) -> Stop {
    Stop::failed(error(code, message.into(), path.map(str::to_owned)))
}

/// What may be written.
struct Checked {
    entities: Vec<Entity>,
    areas: Vec<String>,
    skipped: u32,
    warnings: Vec<CommandWarning>,
}

/// The decision layer's id, or why there is none.
fn decision_layer(doc: &Document) -> Result<String, Stop> {
    class_layer(doc, "karar-alani")
}

/// The layer of the profile's class `id` (`karar-alani`, `yol-aksi`), or why there is none.
fn class_layer(doc: &Document, id: &str) -> Result<String, Stop> {
    let Some(p) = builtin_profile(ZONING_PROFILE) else {
        return Err(fail(
            codes::INVALID_INPUT,
            "İmar planı profili okunamadı.",
            None,
        ));
    };
    let Some(class) = p.classes.iter().find(|c| c.id == id) else {
        return Err(fail(
            codes::INVALID_INPUT,
            format!("İmar planı profilinde “{id}” sınıfı yok."),
            None,
        ));
    };
    match find(doc.layers().nodes(), &class.layer) {
        Place::Layer(id) => Ok(id),
        _ => Err(fail(
            codes::LAYER_NOT_FOUND,
            format!(
                "“{}” katmanı yok; {ZONING_PROFILE} profilini uygulayın (cad.profiles.apply).",
                path_words(&class.layer)
            ),
            None,
        )),
    }
}

/// Whether the area `e` holds the point `p` (its holes out): the zoning check's rule.
pub fn holds(e: &Entity, p: Vec2) -> bool {
    use kentos_geometry_core::ops::geoprocess::{Class, class_of};
    let at = kentos_geometry_core::vec2::Vec2::new(p.x, p.y);
    match class_of(&crate::geometry::shape(e)) {
        Class::Areas(areas) => areas
            .iter()
            .any(|a| kentos_geometry_core::geom::region::inside_area(a, at)),
        _ => false,
    }
}

/// The profile's decision layer's id, when the drawing has it (İmar sembolü's tool, Sembolleri bağla).
pub fn decision_layer_of(doc: &Document) -> Option<String> {
    decision_layer(doc).ok()
}

/// The profile's road axis layer's id, when the drawing has it (a road width's sign, docs/adr/9383).
pub fn road_layer_of(doc: &Document) -> Option<String> {
    class_layer(doc, "yol-aksi").ok()
}

/// The layer a sign of `kind` reads its objects on: the road axes' for a road width, else the decision areas'.
pub fn target_layer_of(doc: &Document, kind: ZoningSymbolKind) -> Option<String> {
    if kind.on_road() {
        road_layer_of(doc)
    } else {
        decision_layer_of(doc)
    }
}

/// How far `p` lies from a road axis (a line or a polyline, its arcs as chords); none for another object.
pub fn road_distance(e: &Entity, p: Vec2) -> Option<f64> {
    let pts = road_points(e)?;
    pts.windows(2)
        .map(|w| dist_to_segment(p, w[0], w[1]))
        .reduce(f64::min)
}

/// How far `p` lies from the segment `a`–`b`: the core's, on the contract's points.
fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let v = |q: Vec2| kentos_geometry_core::Vec2::new(q.x, q.y);
    kentos_geometry_core::geometry::dist_to_segment(v(p), v(a), v(b))
}

/// The direction of a road axis's piece nearest `p`, degrees turned upright ((−90°, 90°]); none for another object.
pub fn road_direction_near(e: &Entity, p: Vec2) -> Option<f64> {
    let pts: Vec<Vec2> = match e {
        Entity::Line(l) => vec![l.a, l.b],
        Entity::Polyline(pl) => pl.pts.iter().map(|q| Vec2 { x: q.x, y: q.y }).collect(),
        _ => return None,
    };
    let piece = pts
        .windows(2)
        .filter(|w| w[0].x != w[1].x || w[0].y != w[1].y)
        .min_by(|a, b| dist_to_segment(p, a[0], a[1]).total_cmp(&dist_to_segment(p, b[0], b[1])))?;
    let mut deg = kentos_num::atan2(piece[1].y - piece[0].y, piece[1].x - piece[0].x)
        * (180.0 / std::f64::consts::PI);
    if deg > 90.0 {
        deg -= 180.0;
    } else if deg <= -90.0 {
        deg += 180.0;
    }
    Some(deg)
}

/// Whether `e` on `layer` is an object a sign of `kind` reads: an area for the area kinds, a line or a polyline for a
/// road width.
pub fn is_target(e: &Entity, layer: &str, kind: ZoningSymbolKind) -> bool {
    e.base().layer_id == layer
        && if kind.on_road() {
            matches!(e, Entity::Line(_) | Entity::Polyline(_))
        } else {
            matches!(e, Entity::Polygon(_))
        }
}

/// A road axis's middle along its length and its direction there, degrees turned so a text along it reads upright
/// ((−90°, 90°]); its arcs taken as their chords. None for no length.
pub fn road_middle(e: &Entity) -> Option<(Vec2, f64)> {
    let pts = road_points(e)?;
    let total: f64 = pts
        .windows(2)
        .map(|w| kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y))
        .sum();
    road_at(&pts, total / 2.0)
}

/// The place a road's width sign stands, among the plan's road axes `others` (the road's own among them or not):
/// the middle of the longest piece between the road's ends and its crossings with the others, the first of equal
/// ones from its start, so the sign stands in a stretch of road and not on a junction; the angle as
/// [`road_middle`]'s.
pub fn road_sign_place(e: &Entity, others: &[Vec<Vec2>]) -> Option<(Vec2, f64)> {
    let pts = road_points(e)?;
    let mut along = vec![0.0];
    let mut run = 0.0;
    for w in pts.windows(2) {
        let d = kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y);
        for other in others {
            if other.as_slice() == pts.as_slice() {
                continue;
            }
            for o in other.windows(2) {
                let c = |q: Vec2| kentos_geometry_core::Vec2::new(q.x, q.y);
                if let Some(h) = kentos_geometry_core::geom::intersect::seg_seg(
                    c(w[0]),
                    c(w[1]),
                    c(o[0]),
                    c(o[1]),
                    0.0,
                ) {
                    along.push(run + d * h.t);
                }
            }
        }
        run += d;
    }
    along.push(run);
    along.sort_by(f64::total_cmp);
    let (from, to) = along.windows(2).map(|g| (g[0], g[1])).fold(
        None,
        |best: Option<(f64, f64)>, g| match best {
            Some(b) if b.1 - b.0 >= g.1 - g.0 => Some(b),
            _ => Some(g),
        },
    )?;
    road_at(&pts, (from + to) / 2.0)
}

/// A road's axis points, a closed one's first again at its end.
fn road_points(e: &Entity) -> Option<Vec<Vec2>> {
    Some(match e {
        Entity::Line(l) => vec![l.a, l.b],
        Entity::Polyline(p) => {
            let mut v: Vec<Vec2> = p.pts.iter().map(|q| Vec2 { x: q.x, y: q.y }).collect();
            if p.closed
                && let Some(first) = v.first().copied()
            {
                v.push(first);
            }
            v
        }
        _ => return None,
    })
}

/// The point `along` metres along `pts` from its start and the direction there, read upright.
fn road_at(pts: &[Vec2], along: f64) -> Option<(Vec2, f64)> {
    let total: f64 = pts
        .windows(2)
        .map(|w| kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y))
        .sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let mut left = along;
    for w in pts.windows(2) {
        let d = kentos_num::hypot(w[1].x - w[0].x, w[1].y - w[0].y);
        if d > 0.0 && left <= d {
            let t = left / d;
            let at = Vec2 {
                x: w[0].x + (w[1].x - w[0].x) * t,
                y: w[0].y + (w[1].y - w[0].y) * t,
            };
            let mut deg = kentos_num::atan2(w[1].y - w[0].y, w[1].x - w[0].x)
                * (180.0 / std::f64::consts::PI);
            if deg > 90.0 {
                deg -= 180.0;
            } else if deg <= -90.0 {
                deg += 180.0;
            }
            return Some((at, deg));
        }
        left -= d;
    }
    None
}

/// A sign of `kind` bound to the area `area` (persistent id `uid`) on `layer`, as Toplu places one: at the area's
/// inner point moved by the kind's offset in the signs' circle, at the library's own size, saying the area's values.
/// None for an area with no inside. Kullanım and Yapılaşma koşulu place theirs so (docs/adr/9255 §12).
pub fn sign_in(
    doc: &Document,
    area: &Entity,
    uid: Uuid,
    kind: ZoningSymbolKind,
    layer: &str,
) -> Option<Entity> {
    let shape = crate::geometry::shape(area);
    let (pole, _) = kentos_geometry_core::ops::generate::pole::pole(&shape, POLE_PRECISION)?;
    let ground = CIRCLE_MM * doc.settings().plot_scale / 1000.0;
    let [dx, dy] = kind.offset();
    Some(Entity::Point(PointEntity {
        base: EntityBase {
            look: ObjectLook {
                symbol_of: Some(kentos_commands::EntityId(*uid.as_bytes())),
                ..ObjectLook::default()
            },
            id: 0,
            layer_id: layer.to_owned(),
            color: None,
            attrs: area.base().attrs.clone(),
            label: None,
            symbol: Some(kind.symbol().to_owned()),
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        },
        p: Vec2 {
            x: pole.x + dx * ground,
            y: pole.y + dy * ground,
        },
        z: None,
        parts: None,
    }))
}

/// How straight one road must run on from another to be the same road for its width sign: the cosine of 1°.
pub const STRAIGHT_ON: f64 = 0.999_847_695_156_391_2;

/// Whether the road at `slot` runs on straight, end to end, from a road of the same width and kind that has its width
/// sign (bound to it, or among `signed`, the roads given one in this step), where no third road meets (docs/adr/9255
/// §36): it takes no second sign.
pub fn continues_a_signed_road(
    doc: &Document,
    slot: kentos_domain::Slot,
    signed: &std::collections::HashSet<Uuid>,
) -> bool {
    let Some(e) = doc.get(slot) else {
        return false;
    };
    let Some(values) = crate::zoning_roads::road_values(e) else {
        return false;
    };
    let axis = crate::zoning_roads::centre_line(e);
    if axis.len() < 2 {
        return false;
    }
    let others: Vec<(kentos_domain::Slot, &Entity, Vec<Vec2>)> = doc
        .plan_slots()
        .filter(|s| *s != slot)
        .filter_map(|s| {
            let o = doc.get(s)?;
            (o.base().look.plan_part == Some(kentos_commands::PlanPart::Road))
                .then(|| (s, o, crate::zoning_roads::centre_line(o)))
        })
        .collect();
    let unit = |a: Vec2, b: Vec2| {
        let l = kentos_num::hypot(b.x - a.x, b.y - a.y);
        (l > 0.0).then(|| ((b.x - a.x) / l, (b.y - a.y) / l))
    };
    let ends = [
        (axis[0], axis[1]),
        (axis[axis.len() - 1], axis[axis.len() - 2]),
    ];
    ends.iter().any(|&(p, next)| {
        let meeting: Vec<&(kentos_domain::Slot, &Entity, Vec<Vec2>)> = others
            .iter()
            .filter(|(_, _, o)| o.windows(2).any(|w| dist_to_segment(p, w[0], w[1]) <= 1e-9))
            .collect();
        let [(other_slot, other, o)] = meeting.as_slice() else {
            return false;
        };
        let continues_from = if o[0] == p {
            Some(o[1])
        } else if o[o.len() - 1] == p {
            Some(o[o.len() - 2])
        } else {
            None
        };
        let (Some(away), Some(d1)) = (continues_from, unit(p, next)) else {
            return false;
        };
        let Some(d2) = unit(p, away) else {
            return false;
        };
        let has_sign = doc
            .uid(*other_slot)
            .is_some_and(|u| signed.contains(&u) || !doc.bound_symbols(u).is_empty());
        d1.0 * d2.0 + d1.1 * d2.1 <= -STRAIGHT_ON
            && crate::zoning_roads::road_values(other).map(|v| (v.0, v.1))
                == Some((values.0, values.1))
            && has_sign
    })
}

/// A road's width sign bound to it (`uid`) on `layer`: in the road's longest stretch between crossings with the plan's
/// road axes `others` ([`road_sign_place`]), turned along it so its text reads upright (the library's own size), saying the road's values. None for a road without length.
pub fn road_sign(road: &Entity, others: &[Vec<Vec2>], uid: Uuid, layer: &str) -> Option<Entity> {
    let kind = ZoningSymbolKind::RoadWidth;
    let (at, deg) = road_sign_place(road, others)?;
    let paper = kentos_style_library::system::item(kind.symbol())
        .and_then(|i| i.value().get("symbol"))
        .and_then(|s| kentos_geometry_core::api::json::Json::parse(&s.to_string()).ok())
        .and_then(|s| kentos_style_core::style::placed::natural_size(&s))
        .unwrap_or(CIRCLE_MM);
    Some(Entity::Point(PointEntity {
        base: EntityBase {
            look: ObjectLook {
                // Its size written even level, so its turn can follow the road (road_sign_follow.rs).
                symbol_place: Some(SymbolPlace {
                    size: paper,
                    unit: SymbolSizeUnit::Paper,
                    angle: deg,
                }),
                symbol_of: Some(kentos_commands::EntityId(*uid.as_bytes())),
                ..ObjectLook::default()
            },
            id: 0,
            layer_id: layer.to_owned(),
            color: None,
            attrs: road.base().attrs.clone(),
            label: None,
            symbol: Some(kind.symbol().to_owned()),
            line_weight: None,
            label_pins: Vec::new(),
            attachments: Vec::new(),
        },
        p: at,
        z: None,
        parts: None,
    }))
}

/// Whether a sign of `kind` is bound to the object `uid`.
pub fn has_sign(doc: &Document, uid: Uuid, kind: ZoningSymbolKind) -> bool {
    doc.bound_symbols(uid).into_iter().any(|s| {
        doc.get(s)
            .and_then(|e| e.base().symbol.as_deref())
            .is_some_and(|id| id == kind.symbol())
    })
}

fn check(doc: &Document, input: &ZoningSymbolsPlace) -> Result<Checked, Stop> {
    let road = input.kind.on_road();
    let layer = if road {
        class_layer(doc, "yol-aksi")?
    } else {
        decision_layer(doc)?
    };
    let decision = |e: &Entity| is_target(e, &layer, input.kind);
    // The areas: given, or toplu.
    let mut skipped = 0u32;
    let areas: Vec<(Uuid, Slot)> = match &input.areas {
        Some(uids) => {
            let mut seen = HashSet::new();
            let mut out = Vec::with_capacity(uids.len());
            for (i, uid) in uids.iter().enumerate() {
                let path = format!("areas[{i}]");
                if !seen.insert(uid.as_str()) {
                    return Err(fail(
                        codes::INVALID_INPUT,
                        format!("“{uid}” alanı iki kez verildi."),
                        Some(&path),
                    ));
                }
                if !checks::is_uid_text(uid) {
                    return Err(fail(
                        codes::INVALID_UID,
                        format!(
                            "“{uid}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir."
                        ),
                        Some(&path),
                    ));
                }
                let Some((id, slot)) = Uuid::parse_str(uid)
                    .ok()
                    .and_then(|u| doc.slot_of(u).map(|s| (u, s)))
                else {
                    return Err(fail(
                        codes::ENTITY_NOT_FOUND,
                        format!("“{uid}” kimlikli nesne çizimde yok."),
                        Some(&path),
                    ));
                };
                if !doc.get(slot).is_some_and(decision) {
                    return Err(fail(
                        codes::NOT_A_DECISION,
                        if road {
                            "Nesne imar planının Yollar katmanında bir yol aksı (çizgi ya da çoklu çizgi) değil; yol genişliği yol akslarına konur."
                        } else {
                            "Nesne imar planının karar katmanında bir alan değil; sembol karar alanlarına verilir."
                        },
                        Some(&path),
                    ));
                }
                out.push((id, slot));
            }
            out
        }
        None => doc
            .entities()
            .filter(|e| decision(e))
            .filter_map(|e| {
                let slot = Slot(e.base().id);
                let uid = doc.uid(slot)?;
                if has_sign(doc, uid, input.kind) {
                    skipped += 1;
                    None
                } else {
                    Some((uid, slot))
                }
            })
            .collect(),
    };
    if areas.is_empty() {
        return Err(fail(
            codes::INVALID_INPUT,
            if input.areas.is_some() {
                "Sembolün konacağı karar alanı verilmedi.".to_owned()
            } else if road {
                "Yol genişliği konacak yol aksı yok: her yol aksında zaten var ya da çizimde yol aksı yok.".to_owned()
            } else {
                format!(
                    "{} sembolü konacak karar alanı yok: her karar alanında zaten var ya da çizimde karar alanı yok.",
                    input.kind.label()
                )
            },
            Some("areas"),
        ));
    }
    if let Some(at) = &input.at {
        if at.len() != areas.len() {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "Her alana bir yer verin: {} alan, {} yer.",
                    areas.len(),
                    at.len()
                ),
                Some("at"),
            ));
        }
        for (i, p) in at.iter().enumerate() {
            checks::point(*p, "Sembolün yerinin", &format!("at[{i}]"))?;
        }
    }
    if let Some(size) = input.size {
        checks::finite(
            size,
            "Sembolün boyu",
            "Boyu kâğıt milimetresi olarak sonlu bir sayıyla verin.",
            "size",
        )?;
        if !(size > 0.0 && size <= kentos_commands::MAX_SYMBOL_PAPER_MM) {
            return Err(fail(
                codes::INVALID_SYMBOL_SIZE,
                format!(
                    "Sembolün boyu 0'dan büyük ve en çok {} mm (kâğıtta) olmalı; {size} verildi.",
                    kentos_commands::MAX_SYMBOL_PAPER_MM
                ),
                Some("size"),
            ));
        }
    }
    if let Some(angle) = input.angle {
        checks::finite(
            angle,
            "Sembolün dönüşü",
            "Dönüşü derece olarak sonlu bir sayıyla verin.",
            "angle",
        )?;
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let mut warnings = checks::layer(doc, &input.layer_id)?;
    // The sign's own size when a turn alone is given: the library's (a text sign's is its text's).
    let paper = input.size.unwrap_or_else(|| {
        kentos_style_library::system::item(input.kind.symbol())
            .and_then(|i| i.value().get("symbol"))
            .and_then(|s| kentos_geometry_core::api::json::Json::parse(&s.to_string()).ok())
            .and_then(|s| kentos_style_core::style::placed::natural_size(&s))
            .unwrap_or(CIRCLE_MM)
    });
    // The offsets' unit on the ground: the given size, else the signs' circle (MPYY's 18 mm), so the kinds of one area
    // keep one layout.
    let ground = input.size.unwrap_or(CIRCLE_MM) * doc.settings().plot_scale / 1000.0;
    let placed = |angle: f64| {
        (input.size.is_some() || angle != 0.0).then_some(SymbolPlace {
            size: paper,
            unit: SymbolSizeUnit::Paper,
            angle,
        })
    };
    let mut entities = Vec::with_capacity(areas.len());
    for (i, (uid, slot)) in areas.iter().enumerate() {
        let Some(area) = doc.get(*slot) else { continue };
        let shape = crate::geometry::shape(area);
        // A road's sign at its middle, along it (docs/adr/9383).
        let middle = if road { road_middle(area) } else { None };
        if road && middle.is_none() && input.at.is_none() {
            return Err(fail(
                codes::NOT_A_DECISION,
                "Yol aksının uzunluğu yok; yol genişliği konamaz.",
                Some(&format!("areas[{i}]")),
            ));
        }
        let place = placed(
            input
                .angle
                .unwrap_or_else(|| middle.map_or(0.0, |(_, deg)| deg)),
        );
        let at = match input.at.as_ref().and_then(|a| a.get(i)) {
            Some(p) if road => *p,
            None if road => middle.map_or(Vec2 { x: 0.0, y: 0.0 }, |(at, _)| at),
            Some(p) => {
                if !holds(area, *p) {
                    warnings.push(CommandWarning {
                        code: codes::SYMBOL_OUTSIDE_AREA.into(),
                        message: format!(
                            "{}. sembolün yeri bağlı olduğu karar alanının dışında; yine kondu, İmar planı denetimi söyler.",
                            i + 1
                        ),
                        path: Some(format!("at[{i}]")),
                    });
                }
                *p
            }
            None => {
                let Some((pole, _)) =
                    kentos_geometry_core::ops::generate::pole::pole(&shape, POLE_PRECISION)
                else {
                    return Err(fail(
                        codes::NOT_A_DECISION,
                        "Karar alanının içi yok (alanı sıfır); sembol konamaz.",
                        Some(&format!("areas[{i}]")),
                    ));
                };
                let [dx, dy] = input.kind.offset();
                Vec2 {
                    x: pole.x + dx * ground,
                    y: pole.y + dy * ground,
                }
            }
        };
        entities.push(Entity::Point(PointEntity {
            base: EntityBase {
                look: ObjectLook {
                    symbol_place: place,
                    symbol_of: Some(kentos_commands::EntityId(*uid.as_bytes())),
                    ..ObjectLook::default()
                },
                id: 0,
                layer_id: input.layer_id.clone(),
                color: None,
                // The area's values as they are now; the domain keeps them its.
                attrs: area.base().attrs.clone(),
                label: None,
                symbol: Some(input.kind.symbol().to_owned()),
                line_weight: None,
                label_pins: Vec::new(),
                attachments: Vec::new(),
            },
            p: at,
            z: None,
            parts: None,
        }));
    }
    Ok(Checked {
        entities,
        areas: areas.iter().map(|(u, _)| u.to_string()).collect(),
        skipped,
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningSymbolsPlace) -> CommandResult<()> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: (),
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would write now; writes nothing.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningSymbolsPlace,
) -> CommandResult<ZoningSymbolsPlacePlan> {
    plan_in(cx.doc, input)
}

/// [`plan`] over a document (İmar sembolü's ghost).
pub fn plan_in(
    doc: &Document,
    input: &ZoningSymbolsPlace,
) -> CommandResult<ZoningSymbolsPlacePlan> {
    match check(doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningSymbolsPlacePlan {
                entities: c.entities,
                areas: c.areas,
                skipped: c.skipped,
                revision: doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the signs as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSymbolsPlace,
) -> CommandResult<ZoningSymbolsPlaced> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_SYMBOLS_PLACE,
        kentos_commands::CAD_ZONING_SYMBOLS_PLACE_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSymbolsPlace,
) -> CommandResult<ZoningSymbolsPlaced> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(STEP);
    let slots = match cx.doc.add_many(c.entities, STEP) {
        Ok(s) => s,
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    let uids = slots
        .iter()
        .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
        .collect();
    CommandResult::Completed {
        output: ZoningSymbolsPlaced {
            uids,
            ids: slots.iter().map(|s| s.0).collect(),
            areas: c.areas,
            skipped: c.skipped,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
