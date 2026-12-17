//! `cad.zoning.analysis` v1 (Plan analizi, docs/adr/9255 §15): what a zoning plan gives, read from its decision areas
//! (the blocks and areas of the plan, and the polygons of the profile's decision layer) and written nowhere. The rules
//! are KentOS's table `catalog/v1/profiles/imar-plani-analiz.json`; the shared cases are
//! `fixtures/commands/v1/cad.zoning.analysis.json`.
//!
//! - **The plan's area** is its boundary's: a boundary part, else the polygons of the profile's boundary layer, else the
//!   decision areas' sum. A decision area counts when its centroid is within the boundary (`outside_plan` warns of the
//!   others). The roads are the plan's area the decision areas leave, with the areas of a road's use.
//! - **Population** (the plan reports' way, MPYY giving none): Σ area × KAKS × the use's share of dwellings (1; a mixed
//!   use 0,30, MPYY m.21/10) over the floor area a person is given; KAKS absent, TAKS × storeys (PAİY 5/6).
//! - **EK-2:** the column by the district's population (note 1), else the plan's own (a warning); required = people ×
//!   m² a person, provided = the areas of the row's uses.
//! - **Walking (MPYY m.12):** a dwellings' area is served when its centroid is within the distance of an area of the
//!   facility, as the crow flies; the share is by area.
//! - **DOP estimate:** the roads and AADHY m.14/2's uses over the plan's area; above 45 % (3194 m.18) it is over.

use std::collections::HashMap;

use kentos_commands::{
    AnalysisDop, AnalysisGreen, AnalysisGroupArea, AnalysisPopulation, AnalysisScope,
    AnalysisStandardRow, AnalysisStandards, AnalysisUseArea, AnalysisWalk, CommandResult,
    CommandWarning, Entity, PlanPart, PopulationBasis, WalkingMeasure, ZONING_USE_FIELD,
    ZoningAnalysis, ZoningAnalysisRules, ZoningAnalyzed, builtin_zoning_analysis_rules,
};
use kentos_domain::{Document, Slot};
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::centroid::shape_centroid;
use kentos_geometry_core::geom::intersect::closest_on_edge;
use kentos_geometry_core::geom::region::{inside_area, net_area, ring_edges};
use kentos_geometry_core::vec2::Vec2;

use crate::ExecutionContext;
use crate::checks::{self, Stop, error};
use crate::codes;
use crate::zoning_uses;

/// The most floor area a person may be given, m²: a larger number is taken for a mistake.
const PERSON_AREA_MAX: f64 = 1000.0;

fn fail(code: &str, message: impl Into<String>, path: Option<&str>) -> Stop {
    Stop::failed(error(code, message.into(), path.map(str::to_owned)))
}

/// A decision area as the analysis reads it.
struct Decision {
    uid: String,
    usage: String,
    area: f64,
    centroid: Option<Vec2>,
    far: Option<f64>,
    shapes: Vec<Area>,
}

/// A number field of an object, read as plans write it (a comma or a point).
fn number(e: &Entity, field: &str) -> Option<f64> {
    e.base()
        .attrs
        .get(field)
        .and_then(|v| v.trim().replace(',', ".").parse::<f64>().ok())
        .filter(|v| v.is_finite())
}

fn read(doc: &Document, slot: Slot, e: &Entity) -> Decision {
    let shapes = kentos_domain::plan_sources::areas_of(e);
    let area = shapes.iter().map(net_area).sum::<f64>();
    let far = number(e, zoning_uses::KAKS_FIELD).or_else(|| {
        Some(number(e, zoning_uses::TAKS_FIELD)? * number(e, zoning_uses::FLOORS_FIELD)?)
    });
    Decision {
        uid: doc.uid(slot).map(|u| u.to_string()).unwrap_or_default(),
        usage: e
            .base()
            .attrs
            .get(ZONING_USE_FIELD)
            .map(|v| v.trim().to_owned())
            .unwrap_or_default(),
        area,
        centroid: shape_centroid(&crate::geometry::shape(e)).map(|c| Vec2::new(c.x, c.y)),
        far,
        shapes,
    }
}

/// The plan's boundary areas: its boundary parts, else the profile's boundary layer's polygons.
pub(crate) fn boundary(doc: &Document) -> Vec<Area> {
    let parts: Vec<Area> = doc
        .plan_slots()
        .filter_map(|s| doc.get(s))
        .filter(|e| e.base().look.plan_part == Some(PlanPart::Boundary))
        .flat_map(kentos_domain::plan_sources::areas_of)
        .collect();
    if !parts.is_empty() {
        return parts;
    }
    crate::zoning_roads::class_layer(doc, "plan-siniri")
        .map(|layer| {
            doc.layer_slots(&layer)
                .filter_map(|(_, s)| doc.get(s))
                .filter(|e| matches!(e, Entity::Polygon(_)))
                .flat_map(kentos_domain::plan_sources::areas_of)
                .collect()
        })
        .unwrap_or_default()
}

/// How far `p` is from the area, as the crow flies: 0 inside it.
fn distance_to(a: &Area, p: Vec2) -> f64 {
    if inside_area(a, p) {
        return 0.0;
    }
    std::iter::once(&a.outer)
        .chain(a.holes.iter())
        .flat_map(ring_edges)
        .map(|e| closest_on_edge(&e, p).d)
        .fold(f64::INFINITY, f64::min)
}

/// The analysis, or why there is none.
pub(crate) fn analyse(
    doc: &Document,
    input: &ZoningAnalysis,
) -> Result<(ZoningAnalyzed, Vec<CommandWarning>), Stop> {
    analyse_as(doc, input, None)
}

/// The whole plan's analysis now and with the decision area `uid` given the use `usage` (docs/adr/9255 §53): what
/// Kullanım's tag says of a block before it is painted. The same analysis, one area's use read otherwise; none when
/// the plan cannot be analysed.
pub fn what_if(doc: &Document, uid: &str, usage: &str) -> Option<(ZoningAnalyzed, ZoningAnalyzed)> {
    let input = ZoningAnalysis::default();
    let (now, _) = analyse_as(doc, &input, None).ok()?;
    let (then, _) = analyse_as(doc, &input, Some((uid, usage))).ok()?;
    Some((now, then))
}

/// [`analyse`] with one decision area's use read as `usage` (by its persistent id).
fn analyse_as(
    doc: &Document,
    input: &ZoningAnalysis,
    over: Option<(&str, &str)>,
) -> Result<(ZoningAnalyzed, Vec<CommandWarning>), Stop> {
    let rules: ZoningAnalysisRules = builtin_zoning_analysis_rules().ok_or_else(|| {
        fail(
            codes::INVALID_INPUT,
            "Plan analizinin kuralları okunamadı.",
            None,
        )
    })?;
    let mut warnings = Vec::new();
    // The person's floor area and the district's population: given, else the plan's.
    let design = doc.zoning_plan().and_then(|z| z.design.clone());
    let person_area = match input.person_area {
        Some(v) => {
            checks::finite(
                v,
                "Kişi başına inşaat alanı",
                "m² olarak sonlu bir sayı verin.",
                "personArea",
            )?;
            if v <= 0.0 || v > PERSON_AREA_MAX {
                return Err(fail(
                    codes::INVALID_INPUT,
                    format!(
                        "Kişi başına inşaat alanı 0'dan büyük, en çok {} m² olmalı; verilen {}.",
                        crate::zoning_roads::number_text(PERSON_AREA_MAX),
                        crate::zoning_roads::number_text(v)
                    ),
                    Some("personArea"),
                ));
            }
            v
        }
        None => design
            .as_ref()
            .map_or(kentos_commands::PLAN_PERSON_AREA, |d| d.person_area),
    };
    if input.district_population == Some(0) {
        return Err(fail(
            codes::INVALID_INPUT,
            "İlçe nüfusu 0 olamaz; ilçenin projeksiyon nüfusunu verin ya da alanı boş bırakın.",
            Some("districtPopulation"),
        ));
    }
    let district = input
        .district_population
        .or_else(|| design.as_ref().and_then(|d| d.district_population));
    // Every decision area of the drawing, in its order; the facilities of the walking rows are among them.
    let every: Vec<Decision> = zoning_uses::decision_slots(doc)
        .into_iter()
        .filter_map(|s| doc.get(s).map(|e| read(doc, s, e)))
        .map(|mut d| {
            if let Some((uid, usage)) = over
                && d.uid == uid
            {
                d.usage = usage.to_owned();
            }
            d
        })
        .collect();
    let bounds = boundary(doc);
    // The areas analysed.
    let (scope, chosen, plan_area): (AnalysisScope, Vec<&Decision>, f64) = match &input.uids {
        Some(uids) => {
            checks::uids(uids, "Analiz edilecek ada yok.")?;
            let found = checks::named(doc, uids)?;
            let mut chosen = Vec::with_capacity(found.len());
            for (at, _, e, uid) in found {
                if !zoning_uses::is_decision(doc, e) {
                    return Err(fail(
                        codes::NOT_A_DECISION,
                        "Nesne imar planının bir adası, elle alanı ya da karar alanı değil; analiz karar alanlarını okur.",
                        Some(&format!("uids[{at}]")),
                    ));
                }
                if let Some(d) = every.iter().find(|d| d.uid == *uid) {
                    chosen.push(d);
                }
            }
            let area = chosen.iter().map(|d| d.area).sum();
            (AnalysisScope::Selection, chosen, area)
        }
        None => {
            if every.is_empty() {
                return Err(fail(
                    codes::NO_PLAN_AREAS,
                    "İmar planının karar alanı yok; önce yolları çizin ya da adalara kullanım verin.",
                    None,
                ));
            }
            if bounds.is_empty() {
                let area = every.iter().map(|d| d.area).sum();
                (AnalysisScope::Plan, every.iter().collect(), area)
            } else {
                let (inside, outside): (Vec<&Decision>, Vec<&Decision>) =
                    every.iter().partition(|d| {
                        d.centroid
                            .is_some_and(|c| bounds.iter().any(|b| inside_area(b, c)))
                    });
                if !outside.is_empty() {
                    warnings.push(CommandWarning {
                        code: codes::OUTSIDE_PLAN.into(),
                        message: format!(
                            "{} karar alanı plan sınırının dışında; hesaba katılmadı.",
                            outside.len()
                        ),
                        path: None,
                    });
                }
                (
                    AnalysisScope::Plan,
                    inside,
                    bounds.iter().map(net_area).sum(),
                )
            }
        }
    };
    let share = |a: f64| if plan_area > 0.0 { a / plan_area } else { 0.0 };
    // The areas by use.
    let mut by_use: HashMap<&str, (f64, u32)> = HashMap::new();
    for d in &chosen {
        let e = by_use.entry(d.usage.as_str()).or_default();
        e.0 += d.area;
        e.1 += 1;
    }
    let used = |code: &str| by_use.get(code).copied().unwrap_or_default();
    let labels: HashMap<String, String> = zoning_uses::uses()
        .into_iter()
        .map(|u| (u.code, u.label))
        .collect();
    let label = |code: &str| labels.get(code).cloned().unwrap_or_else(|| code.to_owned());
    // The roads: the plan's area the decision areas leave, and the areas of a road's use (whole plan only).
    let painted_roads: f64 = rules.roads.iter().map(|r| used(r).0).sum();
    let road_area = match scope {
        AnalysisScope::Plan if !bounds.is_empty() => {
            let decided: f64 = chosen.iter().map(|d| d.area).sum();
            Some((plan_area - decided).max(0.0) + painted_roads)
        }
        AnalysisScope::Plan => Some(painted_roads),
        AnalysisScope::Selection => None,
    };
    let mut groups = Vec::with_capacity(rules.groups.len());
    for g in &rules.groups {
        let mut uses = Vec::new();
        for code in &g.uses {
            let (area, areas) = if rules.roads.contains(code) && code == "yol" {
                match road_area {
                    Some(roads) => (roads, rules.roads.iter().map(|r| used(r).1).sum()),
                    None => used(code),
                }
            } else if rules.roads.contains(code) && road_area.is_some() {
                // A road's use other than yol is in the roads' row.
                continue;
            } else {
                used(code)
            };
            if area > 0.0 || areas > 0 {
                uses.push(AnalysisUseArea {
                    code: code.clone(),
                    label: label(code),
                    area,
                    share: share(area),
                    areas,
                });
            }
        }
        let area = uses.iter().map(|u| u.area).sum::<f64>();
        groups.push(AnalysisGroupArea {
            id: g.id.clone(),
            label: g.label.clone(),
            area,
            share: share(area),
            uses,
        });
    }
    let (none_area, none_count) = used("");
    let unassigned = AnalysisUseArea {
        code: String::new(),
        label: "Kullanımsız".to_owned(),
        area: none_area,
        share: share(none_area),
        areas: none_count,
    };
    // Population.
    let residential: HashMap<&str, f64> = rules
        .residential
        .iter()
        .map(|r| (r.usage.as_str(), r.share))
        .collect();
    let mut floor_area = 0.0;
    let mut residential_area = 0.0;
    let mut without_far = Vec::new();
    for d in &chosen {
        let Some(r) = residential.get(d.usage.as_str()).copied() else {
            continue;
        };
        residential_area += d.area * r;
        match d.far {
            Some(far) => floor_area += d.area * far * r,
            None => without_far.push(d.uid.clone()),
        }
    }
    if !without_far.is_empty() {
        warnings.push(CommandWarning {
            code: codes::FAR_MISSING.into(),
            message: format!(
                "{} konut alanının KAKS'ı (ya da TAKS'ı ve kat adedi) yok; nüfusa katılmadı.",
                without_far.len()
            ),
            path: None,
        });
    }
    let people = floor_area / person_area;
    let population = AnalysisPopulation {
        people,
        person_area,
        floor_area,
        residential_area,
        net_density: (residential_area > 0.0).then(|| people * 10_000.0 / residential_area),
        gross_density: (plan_area > 0.0).then(|| people * 10_000.0 / plan_area),
        without_far,
    };
    // EK-2's column: the district's population, else the plan's own.
    let (basis, by) = match district {
        Some(n) => (PopulationBasis::District, f64::from(n)),
        None => {
            warnings.push(CommandWarning {
                code: codes::DISTRICT_POPULATION_MISSING.into(),
                message: "İlçenin projeksiyon nüfusu verilmedi; EK-2'nin sütunu planın kendi nüfusuyla seçildi (açıklama 1 ilçe nüfusunu ister).".into(),
                path: Some("districtPopulation".into()),
            });
            (PopulationBasis::Plan, people)
        }
    };
    let column = rules
        .columns
        .iter()
        .position(|c| by >= f64::from(c.from) && c.to.is_none_or(|to| by <= f64::from(to)))
        .or_else(|| {
            // Between two columns (500.001–500.999): the next one.
            let next = rules.columns.iter().position(|c| f64::from(c.from) > by)?;
            warnings.push(CommandWarning {
                code: codes::STANDARDS_GAP.into(),
                message: format!(
                    "EK-2 bu nüfusa bir sütun vermiyor; {} sütunu alındı.",
                    rules.columns[next].label
                ),
                path: None,
            });
            Some(next)
        })
        .unwrap_or(0);
    let provided = |uses: &[String]| uses.iter().map(|u| used(u).0).sum::<f64>();
    let rows: Vec<AnalysisStandardRow> = rules
        .standards
        .iter()
        .map(|s| {
            let per_person = s.per_person.get(column).copied().unwrap_or_default();
            let required = people * per_person;
            let provided = provided(&s.uses);
            AnalysisStandardRow {
                id: s.id.clone(),
                label: s.label.clone(),
                per_person,
                required,
                provided,
                difference: provided - required,
            }
        })
        .collect();
    let standards = AnalysisStandards {
        column: rules
            .columns
            .get(column)
            .map(|c| c.label.clone())
            .unwrap_or_default(),
        population: by,
        basis,
        rows,
    };
    // Green.
    let standard_uses = |id: &str| {
        rules
            .standards
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.uses.clone())
            .unwrap_or_default()
    };
    let green_area = provided(&standard_uses(&rules.green.standard));
    let public_area = provided(&rules.green.public);
    let public_share = (green_area > 0.0).then(|| public_area / green_area);
    let green = AnalysisGreen {
        area: green_area,
        per_person: (people > 0.0).then(|| green_area / people),
        public_area,
        public_share,
        public_ok: public_share.map(|s| s >= rules.green.least),
        province_area: provided(&standard_uses(&rules.green.province)),
    };
    // Walking: the dwellings analysed against every facility of the plan.
    let homes: Vec<&Decision> = chosen
        .iter()
        .copied()
        .filter(|d| residential.contains_key(d.usage.as_str()))
        .collect();
    let home_area: f64 = homes.iter().map(|d| d.area).sum();
    // Along the roads when asked and the plan has some; else as the crow flies, said.
    let mut walking_measure = input.walking.unwrap_or_default();
    let network = match walking_measure {
        WalkingMeasure::Network => {
            let net = crate::zoning_walk::Network::of(&crate::zoning_layout::road_axes(doc));
            if net.is_none() {
                walking_measure = WalkingMeasure::Straight;
                warnings.push(CommandWarning {
                    code: codes::WALKING_NO_ROADS.into(),
                    message: "Planda yol yok; yürüme mesafeleri kuş uçuşu ölçüldü. Yol ağı üstünden ölçmek için yolları Yol ile çizin."
                        .into(),
                    path: Some("walking".into()),
                });
            }
            net
        }
        WalkingMeasure::Straight => None,
    };
    let walking = rules
        .walking
        .iter()
        .map(|w| {
            let facilities: Vec<&Decision> =
                every.iter().filter(|d| w.uses.contains(&d.usage)).collect();
            let mut served_area = 0.0;
            let mut unserved = Vec::new();
            for h in &homes {
                let near = h.centroid.is_some_and(|c| {
                    facilities.iter().flat_map(|f| f.shapes.iter()).any(|a| {
                        let d = match &network {
                            Some(net) => net.walk(c, a, distance_to),
                            None => distance_to(a, c),
                        };
                        d <= w.distance
                    })
                });
                if near {
                    served_area += h.area;
                } else {
                    unserved.push(h.uid.clone());
                }
            }
            AnalysisWalk {
                id: w.id.clone(),
                label: w.label.clone(),
                distance: w.distance,
                facilities: facilities.len() as u32,
                served: (home_area > 0.0).then(|| served_area / home_area),
                unserved,
            }
        })
        .collect();
    // DOP: the roads and AADHY m.14/2's uses (whole plan only).
    let dop = road_area
        .filter(|_| scope == AnalysisScope::Plan)
        .map(|roads| {
            let others: f64 = rules
                .dop
                .uses
                .iter()
                .filter(|u| !rules.roads.contains(u))
                .map(|u| used(u).0)
                .sum();
            let area = roads + others;
            let s = share(area);
            AnalysisDop {
                area,
                share: s,
                over: s > rules.dop.most,
            }
        });
    Ok((
        ZoningAnalyzed {
            scope,
            level: zoning_uses::plan_level(doc),
            plan_area,
            areas: chosen.len() as u32,
            groups,
            unassigned,
            road_share: road_area
                .filter(|_| scope == AnalysisScope::Plan)
                .map(share),
            population,
            standards,
            green,
            walking,
            walking_measure,
            dop,
            revision: doc.revision().to_string(),
        },
        warnings,
    ))
}

/// Checks `input` against the document.
pub fn validate(cx: &ExecutionContext<'_>, input: &ZoningAnalysis) -> CommandResult<()> {
    checks::passed_with(analyse(cx.doc, input).map(|(_, w)| w))
}

/// The analysis; reads only.
pub fn plan(cx: &ExecutionContext<'_>, input: &ZoningAnalysis) -> CommandResult<ZoningAnalyzed> {
    run(cx.doc, input)
}

/// The analysis; reads only (the panel calls it on its own drawing).
pub fn execute(
    cx: &mut ExecutionContext<'_>,
    input: ZoningAnalysis,
) -> CommandResult<ZoningAnalyzed> {
    run(cx.doc, &input)
}

/// [`plan`] over a document.
pub fn run(doc: &Document, input: &ZoningAnalysis) -> CommandResult<ZoningAnalyzed> {
    match analyse(doc, input) {
        Ok((output, warnings)) => CommandResult::Completed { output, warnings },
        Err(stop) => stop.into(),
    }
}
