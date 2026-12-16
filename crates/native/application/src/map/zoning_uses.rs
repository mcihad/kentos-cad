//! `cad.zoning.areas.assign` v1 (Kullanım and Yapılaşma koşulu, docs/adr/9255 §12): blocks and areas of the zoning plan
//! given a use and building conditions, one undo step. The values are written in the object's fields of the profile
//! `imar-plani` (`Kullanim`, `Nizam`, `KatAdedi`, `Hmax`, `TAKS`, `KAKS`); a use is a code of the profile's list
//! (`plan-kullanim`, MPYY's legend names since 16 December 2026), and the object takes the use's MPYY area symbol at the
//! plan's level, so its fill is the regulation's colour: the project's kept choice for the level and use first
//! (docs/adr/5040), then KentOS's table (`catalog/v1/profiles/imar-plani-semboller.json`, docs/adr/4240). A use with
//! none takes the symbol away, so no colour of another use is left.
//!
//! An object is a decision area when it is a block or an area drawn by hand of the plan (`look.planPart`) or a polygon
//! of the profile's decision layer (a plan drawn before its roads). With a sign layer, an object given a condition
//! takes the sign of its kind when it has none bound yet, as İmar sembolü's Toplu places it; a sign already bound
//! follows the new values by itself (the domain's follower). The shared cases are
//! `fixtures/commands/v1/cad.zoning.areas.assign.json`.

use std::collections::HashSet;

use kentos_commands::{
    CommandResult, CommandWarning, Entity, FieldChoice, FieldDomain, PLAN_BUILDING_HEIGHT_MAX,
    PLAN_FAR_MAX, PLAN_SETBACK_MAX, PLAN_STOREYS_MAX, PlanPart, ZONING_PROFILE, ZONING_USE_DOMAIN,
    ZONING_USE_FIELD, ZoningAreasAssign, ZoningAreasAssigned, ZoningSymbolKind, builtin_profile,
    builtin_zoning_symbols,
};
use kentos_domain::{Document, Slot, Uuid};

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::zoning_roads::number_text;

/// The undo step's name when a use is given.
pub const STEP_USE: &str = "Kullanım";
/// The undo step's name when conditions alone are.
pub const STEP_CONDITIONS: &str = "Yapılaşma koşulu";
/// A plan's level when its boundary names none: an implementation plan.
const DEFAULT_LEVEL: &str = "uip";
/// The building orders' list.
const ORDER_DOMAIN: &str = "yapi-nizami";
/// The fields the conditions are written in.
pub const ORDER_FIELD: &str = "Nizam";
pub const FLOORS_FIELD: &str = "KatAdedi";
pub const HEIGHT_FIELD: &str = "Hmax";
pub const TAKS_FIELD: &str = "TAKS";
pub const KAKS_FIELD: &str = "KAKS";
pub const FRONT_FIELD: &str = "OnCekme";
pub const SIDE_FIELD: &str = "YanCekme";
pub const REAR_FIELD: &str = "ArkaCekme";

fn fail(code: &str, message: impl Into<String>, path: &str) -> Stop {
    Stop::failed(error(code, message.into(), Some(path.to_owned())))
}

/// A list of the profile, in its order: code and name.
fn domain(id: &str) -> Vec<FieldChoice> {
    builtin_profile(ZONING_PROFILE)
        .and_then(|p| p.domains.into_iter().find(|d| d.id == id))
        .and_then(|d| d.values)
        .unwrap_or_default()
}

/// The profile's uses, in its order: code and name.
pub fn uses() -> Vec<FieldChoice> {
    domain(ZONING_USE_DOMAIN)
}

/// The profile's building orders (`A` Ayrık, `I` İkiz, `B` Bitişik, `BL` Blok).
pub fn orders() -> Vec<FieldChoice> {
    domain(ORDER_DOMAIN)
}

/// A use as Kullanım offers it: its code, its name, the MPYY legend group it is drawn under and its fill colour
/// (`#RRGGBB`) at the plan's level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteUse {
    pub code: String,
    pub label: String,
    pub group: String,
    pub color: Option<String>,
}

/// The uses that have an MPYY area symbol at `level`, in the legend's order (the library's), each with its group and
/// fill colour: what Kullanım offers. A use without one is written by its code (it takes no colour).
pub fn palette(doc: &Document, level: &str) -> Vec<PaletteUse> {
    let library = kentos_style_library::system::items();
    let mut out: Vec<(usize, PaletteUse)> = uses()
        .into_iter()
        .filter_map(|u| {
            let symbol = symbol_for(doc, level, &u.code)?;
            let (at, item) = library.iter().enumerate().find(|(_, i)| i.id() == symbol)?;
            let color = item
                .value()
                .get("symbol")
                .and_then(|s| s.get("layers"))
                .and_then(|l| l.as_array())
                .and_then(|layers| {
                    layers.iter().find_map(|l| {
                        (l.get("type")?.as_str()? == "simpleFill")
                            .then(|| l.get("color")?.as_str().map(str::to_owned))
                            .flatten()
                    })
                });
            let group = item.path().last().copied().unwrap_or_default().to_owned();
            Some((
                at,
                PaletteUse {
                    code: u.code,
                    label: u.label,
                    group,
                    color,
                },
            ))
        })
        .collect();
    out.sort_by_key(|(at, _)| *at);
    out.into_iter().map(|(_, u)| u).collect()
}

/// A plan boundary's level: its `Seviye`, when written.
fn level_of(e: &Entity) -> Option<String> {
    e.base()
        .attrs
        .get("Seviye")
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

/// The plan's level (`uip`, `nip` …): the first plan boundary's `Seviye` (a boundary part of the plan, else a polygon
/// of the profile's boundary layer), else an implementation plan's.
pub fn plan_level(doc: &Document) -> String {
    let parts = doc
        .entities()
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Boundary))
        .find_map(level_of);
    parts
        .or_else(|| {
            let layer = crate::zoning_roads::class_layer(doc, "plan-siniri")?;
            doc.layer_slots(&layer)
                .filter_map(|(_, s)| doc.get(s))
                .filter(|e| matches!(e, Entity::Polygon(_)))
                .find_map(level_of)
        })
        .unwrap_or_else(|| DEFAULT_LEVEL.to_owned())
}

/// The use's MPYY area symbol at `level`: the project's kept choice, else KentOS's table; none when neither has one.
pub fn symbol_for(doc: &Document, level: &str, usage: &str) -> Option<String> {
    let kept = doc.zoning_plan().and_then(|z| {
        z.symbols
            .iter()
            .find(|p| p.level == level && p.usage == usage)
            .map(|p| p.symbol.clone())
    });
    kept.or_else(|| {
        builtin_zoning_symbols()?
            .level(level)?
            .uses
            .iter()
            .find(|u| u.code == usage)
            .map(|u| u.symbol.clone())
    })
}

/// Whether the object is a decision area: a block or an area of the plan, or a polygon of the profile's decision layer.
pub fn is_decision(doc: &Document, e: &Entity) -> bool {
    if !matches!(e, Entity::Polygon(_)) {
        return false;
    }
    matches!(
        e.base().look.plan_part,
        Some(PlanPart::Block | PlanPart::Area)
    ) || crate::zoning_signs::decision_layer_of(doc).is_some_and(|layer| e.base().layer_id == layer)
}

/// The decision areas that may hold a point: the plan's blocks and areas, then the decision layer's polygons.
pub fn decision_slots(doc: &Document) -> Vec<Slot> {
    let mut out: Vec<Slot> = doc
        .plan_slots()
        .filter(|s| doc.get(*s).is_some_and(|e| is_decision(doc, e)))
        .collect();
    if let Some(layer) = crate::zoning_signs::decision_layer_of(doc) {
        let seen: HashSet<Slot> = out.iter().copied().collect();
        out.extend(
            doc.layer_slots(&layer)
                .map(|(_, s)| s)
                .filter(|s| !seen.contains(s))
                .filter(|s| doc.get(*s).is_some_and(|e| matches!(e, Entity::Polygon(_)))),
        );
    }
    out
}

/// One field's change: its name and what it becomes (none: taken away).
type FieldChange = (&'static str, Option<String>);

/// What may be written: each object's slot, what it becomes and its id; the signs; the project's use list when it grows.
struct Checked {
    changes: Vec<(Slot, Entity, String)>,
    symbols: Vec<Option<String>>,
    signs: Vec<Entity>,
    domains: Option<Vec<FieldDomain>>,
    step: &'static str,
    warnings: Vec<CommandWarning>,
}

/// The project's use list with the profile's uses it lacks, when it has the list and lacks `usage`.
fn grown_domains(doc: &Document, usage: &str) -> Option<Vec<FieldDomain>> {
    let mut domains = doc.settings().domains.clone();
    let d = domains.iter_mut().find(|d| d.id == ZONING_USE_DOMAIN)?;
    let values = d.values.get_or_insert_with(Vec::new);
    if values.iter().any(|v| v.code == usage) {
        return None;
    }
    let have: HashSet<String> = values.iter().map(|v| v.code.clone()).collect();
    values.extend(uses().into_iter().filter(|v| !have.contains(&v.code)));
    Some(domains)
}

/// A number condition checked: finite, above 0, at most `most`; as it is written in the field.
fn bounded(v: f64, most: f64, what: &str, path: &str) -> Result<String, Stop> {
    checks::finite(v, what, "Sonlu bir sayı verin.", path)?;
    if v <= 0.0 || v > most {
        return Err(fail(
            codes::INVALID_INPUT,
            format!(
                "{what} 0'dan büyük, en çok {} olmalı; verilen {}.",
                number_text(most),
                number_text(v)
            ),
            path,
        ));
    }
    Ok(number_text(v))
}

/// The field changes the input asks for, checked, in the profile's field order.
fn field_changes(input: &ZoningAreasAssign) -> Result<Vec<FieldChange>, Stop> {
    let mut out: Vec<FieldChange> = Vec::new();
    if let Some(usage) = &input.usage {
        let usage = usage.as_deref().map(str::trim);
        if let Some(code) = usage
            && !uses().iter().any(|v| v.code == code)
        {
            return Err(fail(
                codes::UNKNOWN_USE,
                format!(
                    "“{code}” imar planı profilinin kullanım listesinde yok; listedeki kodlardan birini verin (gelisme-konut, ticaret, ilkokul, park …)."
                ),
                "use",
            ));
        }
        out.push((ZONING_USE_FIELD, usage.map(str::to_owned)));
    }
    if let Some(order) = &input.order {
        let order = order.as_deref().map(str::trim);
        if let Some(code) = order
            && !orders().iter().any(|v| v.code == code)
        {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "“{code}” bir yapı nizamı değil; A (ayrık), I (ikiz), B (bitişik) ya da BL (blok) verin."
                ),
                "order",
            ));
        }
        out.push((ORDER_FIELD, order.map(str::to_owned)));
    }
    if let Some(floors) = input.floors {
        if let Some(n) = floors
            && (n == 0 || f64::from(n) > PLAN_STOREYS_MAX)
        {
            return Err(fail(
                codes::INVALID_INPUT,
                format!(
                    "Kat adedi 1 ile {} arasında bir tam sayı olmalı; verilen {n}.",
                    number_text(PLAN_STOREYS_MAX)
                ),
                "floors",
            ));
        }
        out.push((FLOORS_FIELD, floors.map(|n| n.to_string())));
    }
    if let Some(height) = input.height {
        let text = match height {
            Some(v) => Some(bounded(
                v,
                PLAN_BUILDING_HEIGHT_MAX,
                "Bina yüksekliği (Hmax, metre)",
                "height",
            )?),
            None => None,
        };
        out.push((HEIGHT_FIELD, text));
    }
    if let Some(taks) = input.taks {
        let text = match taks {
            Some(v) => Some(bounded(v, 1.0, "TAKS", "taks")?),
            None => None,
        };
        out.push((TAKS_FIELD, text));
    }
    if let Some(kaks) = input.kaks {
        let text = match kaks {
            Some(v) => Some(bounded(v, PLAN_FAR_MAX, "KAKS (emsal)", "kaks")?),
            None => None,
        };
        out.push((KAKS_FIELD, text));
    }
    for (value, field, what, path) in [
        (input.front, FRONT_FIELD, "Ön çekme", "front"),
        (input.side, SIDE_FIELD, "Yan çekme", "side"),
        (input.rear, REAR_FIELD, "Arka çekme", "rear"),
    ] {
        let Some(value) = value else { continue };
        let text = match value {
            Some(v) => {
                checks::finite(v, what, "Metre olarak sonlu bir sayı verin.", path)?;
                if !(0.0..=PLAN_SETBACK_MAX).contains(&v) {
                    return Err(fail(
                        codes::INVALID_INPUT,
                        format!(
                            "{what} 0 ile {} m arasında olmalı; verilen {}.",
                            number_text(PLAN_SETBACK_MAX),
                            number_text(v)
                        ),
                        path,
                    ));
                }
                Some(number_text(v))
            }
            None => None,
        };
        out.push((field, text));
    }
    Ok(out)
}

/// The sign kinds the conditions given call for: Yerleşim for the order, storeys or front and side setbacks, TAKS/KAKS
/// for either, Yençok for the height.
fn sign_kinds(input: &ZoningAreasAssign) -> Vec<ZoningSymbolKind> {
    let mut out = Vec::new();
    if matches!(input.order, Some(Some(_)))
        || matches!(input.floors, Some(Some(_)))
        || matches!(input.front, Some(Some(_)))
        || matches!(input.side, Some(Some(_)))
    {
        out.push(ZoningSymbolKind::Settlement);
    }
    if matches!(input.taks, Some(Some(_))) || matches!(input.kaks, Some(Some(_))) {
        out.push(ZoningSymbolKind::TaksKaks);
    }
    if matches!(input.height, Some(Some(_))) {
        out.push(ZoningSymbolKind::Height);
    }
    out
}

fn check(doc: &Document, input: &ZoningAreasAssign) -> Result<Checked, Stop> {
    checks::uids(&input.uids, "Kullanım ya da koşul verilecek ada yok.")?;
    let found = checks::named(doc, &input.uids)?;
    let fields = field_changes(input)?;
    if fields.is_empty() {
        return Err(fail(
            codes::NOTHING_TO_SET,
            "Ne kullanım ne yapılaşma koşulu verildi; use, order, floors, height, taks, kaks, front, side ya da rear'dan birini verin.",
            "uids",
        ));
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    let mut warnings = Vec::new();
    if let Some(layer) = &input.sign_layer_id {
        warnings.extend(checks::layer_at(doc, layer, "signLayerId")?);
    }
    let (open, locked) = checks::skip_locked(doc, found)?;
    warnings.extend(locked);
    let level = plan_level(doc);
    let usage = input.usage.as_ref().map(|u| u.as_deref().map(str::trim));
    let symbol = match usage {
        Some(Some(code)) => Some(symbol_for(doc, &level, code)),
        Some(None) => Some(None),
        None => None,
    };
    let kinds = sign_kinds(input);
    let mut changes = Vec::with_capacity(open.len());
    let mut symbols = Vec::with_capacity(open.len());
    let mut signs = Vec::new();
    for (at, slot, e, uid) in open {
        if !is_decision(doc, e) {
            return Err(fail(
                codes::NOT_A_DECISION,
                "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; kullanım ve koşul adaya verilir.",
                &format!("uids[{at}]"),
            ));
        }
        let mut next = e.clone();
        let base = next.base_mut();
        for (field, value) in &fields {
            match value {
                Some(v) => {
                    base.attrs.insert((*field).to_owned(), v.clone());
                }
                None => {
                    base.attrs.remove(*field);
                }
            }
        }
        if let Some(s) = &symbol {
            base.symbol = s.clone();
        }
        if let Some(layer) = &input.sign_layer_id
            && let Ok(id) = Uuid::parse_str(uid)
        {
            for kind in &kinds {
                if !crate::zoning_signs::has_sign(doc, id, *kind)
                    && let Some(sign) = crate::zoning_signs::sign_in(doc, &next, id, *kind, layer)
                {
                    signs.push(sign);
                }
            }
        }
        if next != *e {
            symbols.push(next.base().symbol.clone());
            changes.push((slot, next, uid.clone()));
        }
    }
    if matches!(usage, Some(Some(_))) && matches!(symbol, Some(None)) && !changes.is_empty() {
        warnings.push(CommandWarning {
            code: codes::USE_WITHOUT_SYMBOL.into(),
            message: format!(
                "Kullanımın planın kademesinde ({level}) MPYY alan sembolü yok; ada sembolsüz kaldı. Sembolünü Sembolü karardan ver'de seçebilirsiniz."
            ),
            path: Some("use".into()),
        });
    }
    let domains = match usage {
        Some(Some(code)) => grown_domains(doc, code),
        _ => None,
    };
    Ok(Checked {
        changes,
        symbols,
        signs,
        domains,
        step: if usage.is_some() {
            STEP_USE
        } else {
            STEP_CONDITIONS
        },
        warnings,
    })
}

/// Checks `input` against the document, writing nothing.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningAreasAssign) -> CommandResult<()> {
    checks::passed_with(check(cx.doc, input).map(|c| c.warnings))
}

/// What execute would write now: the objects changed and their symbols; writes nothing (the signs are not named yet).
pub fn plan(
    cx: &ExecutionContext<'_>,
    input: &ZoningAreasAssign,
) -> CommandResult<ZoningAreasAssigned> {
    match check(cx.doc, input) {
        Ok(c) => CommandResult::Completed {
            output: ZoningAreasAssigned {
                uids: c.changes.iter().map(|(_, _, u)| u.clone()).collect(),
                symbols: c.symbols,
                signs: Vec::new(),
                revision: cx.doc.revision().to_string(),
            },
            warnings: c.warnings,
        },
        Err(stop) => stop.into(),
    }
}

/// Checks `input` again and writes the values and signs as one undo step.
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningAreasAssign,
) -> CommandResult<ZoningAreasAssigned> {
    crate::call::recorded(
        cx,
        kentos_commands::CAD_ZONING_AREAS_ASSIGN,
        kentos_commands::CAD_ZONING_AREAS_ASSIGN_VERSION,
        input,
        write,
    )
}

fn write(
    cx: &mut ExecutionContext<'_>,
    input: ZoningAreasAssign,
) -> CommandResult<ZoningAreasAssigned> {
    let c = match check(cx.doc, &input) {
        Ok(c) => c,
        Err(stop) => return stop.into(),
    };
    cx.doc.name_step(c.step);
    if let Some(domains) = c.domains
        && let Err(why) = cx.doc.set_domains(domains, c.step)
    {
        return Stop::failed(error(codes::INVALID_INPUT, why.0, Some("use".into()))).into();
    }
    let mut uids = Vec::with_capacity(c.changes.len());
    for (slot, entity, uid) in c.changes {
        cx.doc.update(slot, entity);
        uids.push(uid);
    }
    let signs = match cx.doc.add_many(c.signs, c.step) {
        Ok(slots) => slots
            .iter()
            .map(|s| cx.doc.uid(*s).map(|u| u.to_string()).unwrap_or_default())
            .collect(),
        Err(full) => {
            return Stop::failed(error(codes::SLOTS_EXHAUSTED, full.to_string(), None)).into();
        }
    };
    CommandResult::Completed {
        output: ZoningAreasAssigned {
            uids,
            symbols: c.symbols,
            signs,
            revision: cx.doc.revision().to_string(),
        },
        warnings: c.warnings,
    }
}
