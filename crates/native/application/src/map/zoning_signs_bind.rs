//! `cad.zoning.symbols.bind` v1 (Sembolleri bağla, docs/adr/9378): zoning signs that hold their values themselves (an
//! NCZ plan's signs, read so; or placed before) bound to the decision area each stands in, one undo step. The sign's
//! values go into the area's empty fields (`replace`: over its own too), then the sign reads the area's
//! (`look.symbolOf`; the domain's follower keeps them). A sign in no decision area is left as it is and named.
//! The shared cases are `fixtures/commands/v1/cad.zoning.symbols.bind.json`.

use std::collections::{BTreeMap, HashSet};

use kentos_commands::{
    CommandResult, CommandWarning, Entity, ZONING_PROFILE, ZoningSymbolKind, ZoningSymbolsBind,
    ZoningSymbolsBound, builtin_profile,
};
use kentos_domain::{Document, Slot, Uuid};

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;

/// The undo step's name.
pub const STEP: &str = "Sembolleri bağla";

fn fail(code: &str, message: impl Into<String>, path: Option<&str>) -> Stop {
    Stop::failed(error(code, message.into(), path.map(str::to_owned)))
}

/// A use written as its name (an NCZ plan's `KONUT ALANI`) as the profile's code (`konut`); another word as it is.
fn use_code(value: &str) -> String {
    let fold = |s: &str| -> String {
        s.trim()
            .chars()
            .map(|c| match c {
                'İ' | 'I' | 'ı' => 'i',
                c => c,
            })
            .collect::<String>()
            .to_lowercase()
    };
    let wanted = fold(value);
    builtin_profile(ZONING_PROFILE)
        .and_then(|p| {
            p.domains
                .iter()
                .find(|d| d.id == "plan-kullanim")
                .and_then(|d| {
                    d.values
                        .iter()
                        .flatten()
                        .find(|v| fold(&v.code) == wanted || fold(&v.label) == wanted)
                        .map(|v| v.code.clone())
                })
        })
        .unwrap_or_else(|| value.trim().to_owned())
}

/// How near a road width's sign must stand to its road axis: half the road's width, at least the sign's 18 mm on paper.
fn road_reach(doc: &Document, axis: &Entity) -> f64 {
    let half = axis
        .base()
        .attrs
        .get("Genislik")
        .and_then(|w| w.trim().parse::<f64>().ok())
        .filter(|w| w.is_finite() && *w > 0.0)
        .map_or(0.0, |w| w / 2.0);
    half.max(18.0 * doc.settings().plot_scale / 1000.0)
}

/// Whether `e` is a zoning sign: a point with one of the MPYY building order and density signs.
pub fn is_zoning_sign(e: &Entity) -> bool {
    matches!(e, Entity::Point(_))
        && e.base()
            .symbol
            .as_deref()
            .is_some_and(|id| ZoningSymbolKind::of_symbol(id).is_some())
}

struct Checked {
    /// The decision areas (and road axes) whose values change.
    changes: Vec<(Slot, Entity)>,
    /// `build`: the decision areas made of function areas, their values filled (docs/adr/9384).
    built: Vec<Entity>,
    /// Each sign bound and its object: a drawing's slot, or a built area's place ([`built_slot`]).
    signs_to: Vec<(Slot, Slot)>,
    /// The objects' values after binding, by the same slots.
    values: BTreeMap<Slot, BTreeMap<String, String>>,
    taken: u32,
    bound: u32,
    unbound: Vec<String>,
    filled: u32,
    warnings: Vec<CommandWarning>,
}

/// The slot standing for the `k`-th built area until it is written: from the top of the slots down, which no drawing
/// reaches.
fn built_slot(k: usize) -> Slot {
    Slot(u32::MAX - k as u32)
}

/// The zoning profile's own layers (its plan boundaries, decisions, notes, road axes): never a function area.
fn profile_layers(doc: &Document) -> Vec<String> {
    let Some(p) = builtin_profile(ZONING_PROFILE) else {
        return Vec::new();
    };
    p.classes
        .iter()
        .filter_map(
            |c| match crate::profiles::find(doc.layers().nodes(), &c.layer) {
                crate::profiles::Place::Layer(id) => Some(id),
                _ => None,
            },
        )
        .collect()
}

/// The smallest closed area of the drawing's other layers a function name's sign stands in (docs/adr/9384): an area,
/// or a closed polyline of straight edges; as the decision area it makes, with its size and its source.
fn function_area(
    doc: &Document,
    decision: &str,
    own: &[String],
    p: kentos_commands::Vec2,
) -> Option<(f64, Slot, Entity)> {
    doc.entities()
        .filter(|e| !own.iter().any(|l| *l == e.base().layer_id))
        .filter(|e| match e {
            Entity::Polygon(_) => true,
            Entity::Polyline(pl) => {
                pl.closed
                    && pl
                        .bulges
                        .as_ref()
                        .is_none_or(|b| b.iter().all(|x| *x == 0.0))
            }
            _ => false,
        })
        .filter_map(|e| {
            let area = decision_of(e, decision)?;
            if !crate::zoning_signs::holds(&area, p) {
                return None;
            }
            let size = kentos_geometry_core::entity::entity_area(&crate::geometry::shape(&area))?;
            (size > 0.0).then_some((size, Slot(e.base().id), area))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
}

/// A function area as a decision area: its ring and holes on the decision layer, nothing else of it.
fn decision_of(area: &Entity, layer: &str) -> Option<Entity> {
    let (Entity::Polygon(path) | Entity::Polyline(path)) = area else {
        return None;
    };
    let mut path = path.clone();
    // An area: its ring is closed by being one; a polyline's flag and widths go.
    path.closed = false;
    path.widths = None;
    path.base = kentos_commands::EntityBase {
        look: kentos_commands::ObjectLook::default(),
        id: 0,
        layer_id: layer.to_owned(),
        color: None,
        attrs: BTreeMap::new(),
        label: None,
        symbol: None,
        line_weight: None,
        label_pins: Vec::new(),
        attachments: Vec::new(),
    };
    Some(Entity::Polygon(path))
}

fn check(doc: &Document, input: &ZoningSymbolsBind) -> Result<Checked, Stop> {
    let layer = crate::zoning_signs::decision_layer_of(doc).ok_or_else(|| {
        fail(
            codes::LAYER_NOT_FOUND,
            "“İmar planı › Karar alanları” katmanı yok; imar-plani profilini uygulayın (cad.profiles.apply).",
            None,
        )
    })?;
    // The road axes a road width's sign binds to (docs/adr/9383); none without the layer.
    let roads: Vec<(Slot, &Entity)> = match crate::zoning_signs::road_layer_of(doc) {
        Some(road) => doc
            .entities()
            .filter(|e| crate::zoning_signs::is_target(e, &road, ZoningSymbolKind::RoadWidth))
            .map(|e| (Slot(e.base().id), e))
            .collect(),
        None => Vec::new(),
    };
    // The signs: given, or every unbound one.
    let signs: Vec<Slot> = match &input.uids {
        Some(uids) => {
            let mut seen = HashSet::new();
            let mut out = Vec::with_capacity(uids.len());
            for (i, uid) in uids.iter().enumerate() {
                let path = format!("uids[{i}]");
                if !seen.insert(uid.as_str()) {
                    return Err(fail(
                        codes::INVALID_INPUT,
                        format!("“{uid}” sembolü iki kez verildi."),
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
                let Some(slot) = Uuid::parse_str(uid).ok().and_then(|u| doc.slot_of(u)) else {
                    return Err(fail(
                        codes::ENTITY_NOT_FOUND,
                        format!("“{uid}” kimlikli nesne çizimde yok."),
                        Some(&path),
                    ));
                };
                if !doc.get(slot).is_some_and(is_zoning_sign) {
                    return Err(fail(
                        codes::NOT_A_ZONING_SIGN,
                        "Nesne imar sembolü değil: yalnız MPYY yapı düzeni ve yoğunluk işaretli noktalar bağlanır.",
                        Some(&path),
                    ));
                }
                out.push(slot);
            }
            out
        }
        None => doc
            .entities()
            .filter(|e| is_zoning_sign(e) && e.base().look.symbol_of.is_none())
            .map(|e| Slot(e.base().id))
            .collect(),
    };
    if signs.is_empty() {
        return Err(fail(
            codes::INVALID_INPUT,
            "Bağlanacak imar sembolü yok: çizimdeki imar sembolleri zaten bir karar alanına bağlı ya da hiç yok.",
            Some("uids"),
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    // The decision areas, the last drawn first (the one on top holds a sign on a shared edge).
    let areas: Vec<(Slot, &Entity)> = doc
        .entities()
        .filter(|e| e.base().layer_id == layer && matches!(e, Entity::Polygon(_)))
        .map(|e| (Slot(e.base().id), e))
        .collect();
    // `build`: a function name's sign in no decision area makes one of the closed area around it, once each.
    let mut built: Vec<Entity> = Vec::new();
    let mut sizes: Vec<f64> = Vec::new();
    let mut sources: Vec<Slot> = Vec::new();
    let own = if input.build {
        profile_layers(doc)
    } else {
        Vec::new()
    };
    if input.build {
        for slot in &signs {
            let Some(Entity::Point(point)) = doc.get(*slot) else {
                continue;
            };
            let named = point
                .base
                .symbol
                .as_deref()
                .and_then(ZoningSymbolKind::of_symbol)
                == Some(ZoningSymbolKind::FunctionName);
            if !named
                || areas
                    .iter()
                    .any(|(_, a)| crate::zoning_signs::holds(a, point.p))
            {
                continue;
            }
            let Some((size, at, area)) = function_area(doc, &layer, &own, point.p) else {
                continue;
            };
            if sources.contains(&at) {
                continue;
            }
            sources.push(at);
            sizes.push(size);
            built.push(area);
        }
        if !built.is_empty() {
            checks::layer_at(doc, &layer, "build")?;
        }
    }
    let built_areas: Vec<(Slot, Entity)> = built
        .iter()
        .enumerate()
        .map(|(k, e)| (built_slot(k), e.clone()))
        .collect();
    let mut warnings = Vec::new();
    let mut area_attrs: BTreeMap<Slot, BTreeMap<String, String>> = BTreeMap::new();
    let mut sign_area: Vec<(Slot, Slot)> = Vec::new();
    let mut unbound = Vec::new();
    let mut filled = 0u32;
    for (i, slot) in signs.iter().enumerate() {
        let Some(sign) = doc.get(*slot) else { continue };
        let Entity::Point(point) = sign else { continue };
        let kind = sign
            .base()
            .symbol
            .as_deref()
            .and_then(ZoningSymbolKind::of_symbol)
            .unwrap_or(ZoningSymbolKind::Settlement);
        // A road width's road axis: the nearest within its reach; another's decision area: the one it stands in.
        let held = if kind.on_road() {
            roads
                .iter()
                .filter_map(|(s, a)| {
                    let d = crate::zoning_signs::road_distance(a, point.p)?;
                    (d <= road_reach(doc, a)).then_some((d, (*s, *a)))
                })
                .min_by(|x, y| x.0.total_cmp(&y.0))
                .map(|(_, held)| held)
        } else {
            // A drawing's decision area, the last drawn first; else the smallest area built around it.
            areas
                .iter()
                .rev()
                .find(|(_, a)| crate::zoning_signs::holds(a, point.p))
                .map(|(s, a)| (*s, *a))
                .or_else(|| {
                    built_areas
                        .iter()
                        .enumerate()
                        .filter(|(_, (_, a))| crate::zoning_signs::holds(a, point.p))
                        .min_by(|(i, _), (j, _)| sizes[*i].total_cmp(&sizes[*j]))
                        .map(|(_, (s, a))| (*s, a))
                })
        };
        let Some((area_slot, area)) = held else {
            let uid = doc.uid(*slot).map(|u| u.to_string()).unwrap_or_default();
            warnings.push(CommandWarning {
                code: codes::SIGN_UNBOUND.into(),
                message: if kind.on_road() {
                    format!(
                        "{}. yol genişliği hiçbir yol aksının yanında değil; bağlanmadı, değeri kendisinde kaldı.",
                        i + 1
                    )
                } else {
                    format!(
                        "{}. imar sembolü hiçbir karar alanının içinde değil; bağlanmadı, değerleri kendisinde kaldı.",
                        i + 1
                    )
                },
                path: Some(format!("uids[{i}]")),
            });
            unbound.push(uid);
            continue;
        };
        let attrs = area_attrs
            .entry(area_slot)
            .or_insert_with(|| area.base().attrs.clone());
        for field in kind.bound_fields() {
            let Some(value) = sign
                .base()
                .attrs
                .get(*field)
                .map(|v| v.trim())
                .filter(|v| !v.is_empty())
            else {
                continue;
            };
            // A use by its name goes in as the profile's code.
            let coded;
            let value = if *field == "Kullanim" {
                coded = use_code(value);
                coded.as_str()
            } else {
                value
            };
            let own = attrs
                .get(*field)
                .map(|v| v.trim().to_owned())
                .unwrap_or_default();
            if own == value {
                continue;
            }
            if own.is_empty() || input.replace {
                attrs.insert((*field).to_owned(), value.to_owned());
                filled += 1;
            } else {
                warnings.push(CommandWarning {
                    code: codes::SIGN_VALUE_KEPT.into(),
                    message: format!(
                        "{}. imar sembolünün {field} değeri “{value}”, karar alanınınki “{own}”: alanınki korundu (üstüne yazmak için replace).",
                        i + 1
                    ),
                    path: Some(format!("uids[{i}]")),
                });
            }
        }
        sign_area.push((*slot, area_slot));
    }
    // Every layer written must be open.
    let mut layers: Vec<&str> = sign_area
        .iter()
        .flat_map(|(s, a)| [*s, *a])
        .filter_map(|s| doc.get(s).map(|e| e.base().layer_id.as_str()))
        .collect();
    layers.sort_unstable();
    layers.dedup();
    for id in layers {
        checks::layer_at(doc, id, "uids")?;
    }
    let mut changes: Vec<(Slot, Entity)> = Vec::new();
    for (slot, attrs) in &area_attrs {
        if let Some(area) = doc.get(*slot)
            && area.base().attrs != *attrs
        {
            let mut next = area.clone();
            next.base_mut().attrs = attrs.clone();
            changes.push((*slot, next));
        }
    }
    // The built areas take the values their signs gave them.
    for (k, area) in built.iter_mut().enumerate() {
        if let Some(attrs) = area_attrs.get(&built_slot(k)) {
            area.base_mut().attrs = attrs.clone();
        }
    }
    Ok(Checked {
        changes,
        built,
        taken: signs.len() as u32,
        bound: sign_area.len() as u32,
        signs_to: sign_area,
        values: area_attrs,
        unbound,
        filled,
        warnings,
    })
}

/// The signs bound: each reads its object (`symbolOf`) and says its values now; a built area by its written slot.
fn sign_changes(
    doc: &Document,
    c: &Checked,
    built: usize,
    written: &[Slot],
) -> Vec<(Slot, Entity)> {
    let real = |s: Slot| match (0..built).find(|k| built_slot(*k) == s) {
        Some(k) => written.get(k).copied(),
        None => Some(s),
    };
    let mut out = Vec::new();
    for (sign, area) in &c.signs_to {
        let (Some(e), Some(uid)) = (doc.get(*sign), real(*area).and_then(|s| doc.uid(s))) else {
            continue;
        };
        let mut next = e.clone();
        let b = next.base_mut();
        b.look.symbol_of = Some(kentos_commands::EntityId(*uid.as_bytes()));
        if let Some(attrs) = c.values.get(area) {
            b.attrs = attrs.clone();
        }
        out.push((*sign, next));
    }
    out
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningSymbolsBind) -> CommandResult<()> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: (),
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// What execute would do now: the counts and the unbound signs; nothing is written.
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningSymbolsBind,
) -> CommandResult<ZoningSymbolsBound> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningSymbolsBound {
                taken: c.taken,
                bound: c.bound,
                unbound: c.unbound,
                filled: c.filled,
                built: c.built.len() as u32,
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and binds the signs, the areas' values with them, as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSymbolsBind,
) -> CommandResult<ZoningSymbolsBound> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_SYMBOLS_BIND,
        kentos_commands::CAD_ZONING_SYMBOLS_BIND_VERSION,
        input,
        write_execute,
    )
}

fn write_execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningSymbolsBind,
) -> CommandResult<ZoningSymbolsBound> {
    let mut c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    let built = c.built.len() as u32;
    // The built areas first: the signs read their persistent ids (docs/adr/9384).
    let written = if c.built.is_empty() {
        Vec::new()
    } else {
        cx.doc.name_step(STEP);
        match cx.doc.add_many(std::mem::take(&mut c.built), STEP) {
            Ok(slots) => slots,
            Err(full) => {
                return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
            }
        }
    };
    let mut changes = std::mem::take(&mut c.changes);
    changes.extend(sign_changes(cx.doc, &c, built as usize, &written));
    if !changes.is_empty() {
        cx.doc.name_step(STEP);
        cx.doc.update_many(changes, STEP);
    }
    CommandResult::Completed {
        output: ZoningSymbolsBound {
            taken: c.taken,
            bound: c.bound,
            unbound: c.unbound,
            filled: c.filled,
            built,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
