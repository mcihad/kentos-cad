//! The building's cells of Öznitelikler into the drawing: openings, rooms, slabs, curtain walls and walls, and the
//! architectural fields. They are arms of the cell's commit (commit.rs) kept apart, so that each function is read in
//! one sitting (plan/bakim.md BK-40); a field that is not a building's gives none and the commit goes on.

use super::commit::*;
use super::*;

/// An opening's, a room's, a slab's, a curtain wall's or a wall's cell written; none for any other field.
pub(super) fn element(
    model: &mut kentos_domain::Document,
    field: &Field,
    text: &str,
    f: &kentos_interaction::Format,
    cad: bool,
) -> Option<Vec<String>> {
    let length = |text: &str| length_in(f, cad, text);
    match field {
        Field::OpeningBuild(slot, which) => {
            use kentos_commands::{OpeningChange, OpeningsOperation};
            let change = if text.trim().is_empty() {
                OpeningChange {
                    unset: vec![*which],
                    ..Default::default()
                }
            } else {
                // A two-leaf slide's share (docs/adr/0807 §2): a fraction or a percentage, not a length.
                let n = if *which == kentos_commands::OpeningTypeField::Split {
                    let t = text.trim().trim_start_matches('%').replace(',', ".");
                    match t.parse::<f64>() {
                        Ok(v) if v > 1.0 || text.trim().starts_with('%') => Some(v / 100.0),
                        Ok(v) => Some(v),
                        Err(_) => None,
                    }
                } else {
                    length(text)
                };
                let Some(n) = n else {
                    return Some(vec![
                        if *which == kentos_commands::OpeningTypeField::Split {
                            "Bir pay girin; örneğin %60 veya 0.6.".into()
                        } else {
                            "Bir uzunluk girin; örneğin 10 cm veya 0.10 m.".into()
                        },
                    ]);
                };
                if !n.is_finite() {
                    return Some(Vec::new());
                }
                let Ok(b) = serde_json::from_value::<kentos_commands::OpeningBuild>(
                    serde_json::json!({ which.name(): n }),
                ) else {
                    return Some(Vec::new());
                };
                OpeningChange {
                    build: Some(Box::new(b)),
                    ..Default::default()
                }
            };
            return Some(properties::edit_opening(
                model,
                *slot,
                OpeningsOperation::Set(change),
            ));
        }
        Field::OpeningWidth(slot)
        | Field::OpeningAt(slot)
        | Field::OpeningSwing(slot)
        | Field::OpeningFrame(slot)
        | Field::OpeningSill(slot)
        | Field::OpeningHead(slot)
        | Field::OpeningDepth(slot)
        | Field::OpeningInset(slot)
        | Field::OpeningNumber(slot) => {
            use kentos_commands::{OpeningChange, OpeningsOperation};
            let blank = text.trim().is_empty();
            let op = match field {
                Field::OpeningNumber(_) => {
                    let n = kentos_interaction::trim_white(text);
                    OpeningsOperation::Set(OpeningChange {
                        number: Some((!n.is_empty()).then(|| n.to_owned())),
                        ..Default::default()
                    })
                }
                Field::OpeningFrame(_)
                | Field::OpeningSill(_)
                | Field::OpeningHead(_)
                | Field::OpeningSwing(_)
                | Field::OpeningInset(_)
                    if blank =>
                {
                    OpeningsOperation::Set(match field {
                        Field::OpeningFrame(_) => OpeningChange {
                            frame: Some(None),
                            ..Default::default()
                        },
                        Field::OpeningSill(_) => OpeningChange {
                            sill: Some(None),
                            ..Default::default()
                        },
                        Field::OpeningHead(_) => OpeningChange {
                            head: Some(None),
                            ..Default::default()
                        },
                        Field::OpeningInset(_) => OpeningChange {
                            inset: Some(None),
                            ..Default::default()
                        },
                        _ => OpeningChange {
                            swing: Some(None),
                            ..Default::default()
                        },
                    })
                }
                _ => {
                    let n = if matches!(field, Field::OpeningSwing(_)) {
                        web_number(text)
                    } else {
                        let Some(n) = length(text) else {
                            return Some(vec![
                                "Açıklık ölçüsü için bir uzunluk girin; örneğin 900 mm veya 90 cm."
                                    .into(),
                            ]);
                        };
                        n
                    };
                    if !n.is_finite() {
                        return Some(Vec::new());
                    }
                    match field {
                        Field::OpeningWidth(_) => OpeningsOperation::Set(OpeningChange {
                            width: Some(n),
                            ..Default::default()
                        }),
                        Field::OpeningAt(_) => OpeningsOperation::Move {
                            by: None,
                            at: Some(n),
                        },
                        Field::OpeningSwing(_) => OpeningsOperation::Set(OpeningChange {
                            swing: Some(Some(n)),
                            ..Default::default()
                        }),
                        Field::OpeningFrame(_) => OpeningsOperation::Set(OpeningChange {
                            frame: Some(Some(n)),
                            ..Default::default()
                        }),
                        Field::OpeningSill(_) => OpeningsOperation::Set(OpeningChange {
                            sill: Some(Some(n)),
                            ..Default::default()
                        }),
                        Field::OpeningDepth(_) => OpeningsOperation::Set(OpeningChange {
                            depth: Some(Some(n)),
                            ..Default::default()
                        }),
                        Field::OpeningInset(_) => OpeningsOperation::Set(OpeningChange {
                            inset: Some(Some(n)),
                            ..Default::default()
                        }),
                        _ => OpeningsOperation::Set(OpeningChange {
                            head: Some(Some(n)),
                            ..Default::default()
                        }),
                    }
                }
            };
            return Some(properties::edit_opening(model, *slot, op));
        }
        Field::SpaceEmsalBasis(slot) => {
            use kentos_commands::{SpaceChange, SpaceEmsal, SpacesOperation};
            let t = kentos_interaction::trim_white(text);
            let Some(Entity::Space(s)) = model.get(*slot) else {
                return Some(Vec::new());
            };
            // The state it counts as now, made its own with the basis; empty takes the basis away (an increase keeps
            // needing one: the command says so).
            let uid = model.uid(*slot).map(|u| u.to_string()).unwrap_or_default();
            let now = s.space.emsal.as_ref().map(|e| e.count).or_else(|| {
                model
                    .zoning_rooms()
                    .into_iter()
                    .find(|r| r.uid == uid)
                    .map(|r| r.count)
            });
            let Some(count) = now else {
                return Some(Vec::new());
            };
            let emsal = SpaceEmsal {
                count,
                basis: (!t.is_empty()).then(|| t.to_owned()),
            };
            if s.space.emsal.as_ref() == Some(&emsal) {
                return Some(Vec::new());
            }
            let change = SpaceChange {
                emsal: Some(Some(emsal)),
                ..Default::default()
            };
            return Some(properties::edit_space(
                model,
                *slot,
                SpacesOperation::Set(change),
            ));
        }
        Field::SpaceNumber(slot)
        | Field::SpaceName(slot)
        | Field::SpaceUsage(slot)
        | Field::SpaceHeight(slot)
        | Field::SpaceFloorOffset(slot)
        | Field::SpaceSuspended(slot)
        | Field::SpaceFloor(slot)
        | Field::SpaceWall(slot)
        | Field::SpaceCeiling(slot)
        | Field::SpaceBase(slot)
        | Field::SpaceSill(slot)
        | Field::SpaceStair(slot)
        | Field::SpaceRailing(slot) => {
            use kentos_commands::{SpaceChange, SpacesOperation};
            let t = kentos_interaction::trim_white(text);
            let words = (!t.is_empty()).then(|| t.to_owned());
            // With an asma tavan the inside height is its height: what is typed there moves it (docs/adr/8040 §3).
            let suspended = matches!(model.get(*slot), Some(Entity::Space(s)) if s.space.suspended_ceiling.is_some());
            let change = match field {
                Field::SpaceNumber(_) => SpaceChange {
                    number: Some(words),
                    ..Default::default()
                },
                Field::SpaceName(_) => SpaceChange {
                    name: Some(words),
                    ..Default::default()
                },
                Field::SpaceUsage(_) => SpaceChange {
                    usage: Some(words),
                    ..Default::default()
                },
                Field::SpaceFloor(_) => SpaceChange {
                    floor: Some(words),
                    ..Default::default()
                },
                Field::SpaceWall(_) => SpaceChange {
                    wall: Some(words),
                    ..Default::default()
                },
                Field::SpaceCeiling(_) => SpaceChange {
                    ceiling: Some(words),
                    ..Default::default()
                },
                Field::SpaceBase(_) => SpaceChange {
                    base: Some(words),
                    ..Default::default()
                },
                Field::SpaceSill(_) => SpaceChange {
                    sill: Some(words),
                    ..Default::default()
                },
                Field::SpaceStair(_) => SpaceChange {
                    stair: Some(words),
                    ..Default::default()
                },
                Field::SpaceRailing(_) => SpaceChange {
                    railing: Some(words),
                    ..Default::default()
                },
                Field::SpaceFloorOffset(_) if t.is_empty() => SpaceChange {
                    floor_offset: Some(None),
                    ..Default::default()
                },
                Field::SpaceSuspended(_)
                    if t.is_empty() || kentos_domain::room_names::fold(t) == "YOK" =>
                {
                    SpaceChange {
                        suspended_ceiling: Some(None),
                        ..Default::default()
                    }
                }
                _ if t.is_empty() => SpaceChange {
                    height: Some(None),
                    ..Default::default()
                },
                _ => {
                    let Some(n) = length(text) else {
                        return Some(vec![match field {
                            Field::SpaceFloorOffset(_) => {
                                "Döşeme kot farkı için bir uzunluk girin; örneğin -2 cm.".into()
                            }
                            Field::SpaceSuspended(_) => {
                                "Asma tavan için döşemeden bir yükseklik girin; örneğin 2.70 m. Kaldırmak için boş \
                                 bırakın."
                                    .into()
                            }
                            _ => "Mahal yüksekliği için bir uzunluk girin; örneğin 3000 mm veya 3 m.".into(),
                        }]);
                    };
                    if !n.is_finite() {
                        return Some(Vec::new());
                    }
                    match field {
                        Field::SpaceFloorOffset(_) => SpaceChange {
                            floor_offset: Some(Some(n)),
                            ..Default::default()
                        },
                        Field::SpaceSuspended(_) => SpaceChange {
                            suspended_ceiling: Some(Some(n)),
                            ..Default::default()
                        },
                        _ if suspended => SpaceChange {
                            suspended_ceiling: Some(Some(n)),
                            ..Default::default()
                        },
                        _ => SpaceChange {
                            height: Some(Some(n)),
                            ..Default::default()
                        },
                    }
                }
            };
            return Some(properties::edit_space(
                model,
                *slot,
                SpacesOperation::Set(change),
            ));
        }
        // A covering's name, its type kept (docs/adr/8070 §10).
        Field::SlabCoveringName(slot) => {
            use kentos_commands::{SlabChange, SlabsOperation};
            let Some(Entity::Slab(s)) = model.get(*slot) else {
                return Some(Vec::new());
            };
            let Some(c) = s.slab.covering.clone() else {
                return Some(Vec::new());
            };
            let t = kentos_interaction::trim_white(text);
            let change = SlabChange {
                covering: Some(Some(kentos_commands::Covering {
                    name: (!t.is_empty()).then(|| t.to_owned()),
                    ..c
                })),
                ..Default::default()
            };
            return Some(properties::edit_slab(
                model,
                *slot,
                SlabsOperation::Set(change),
            ));
        }
        // A slab's slope (docs/adr/8071 §6): its percent, or the direction it rises in; written as its arrow across it.
        Field::SlabSlope(slot) | Field::SlabSlopeDirection(slot) => {
            use kentos_commands::{SlabChange, SlabsOperation};
            let Some(Entity::Slab(s)) = model.get(*slot) else {
                return Some(Vec::new());
            };
            let t = kentos_interaction::trim_white(text)
                .trim_start_matches('%')
                .trim_end_matches('%')
                .replace(',', ".");
            let Ok(n) = t.trim().parse::<f64>() else {
                return Some(vec![match field {
                    Field::SlabSlope(_) => "Bir yüzde girin; örneğin 2 ya da %2 (0: yatay).".into(),
                    _ => "Bir yön girin; örneğin 90 (kuzeye doğru yükselir).".into(),
                }]);
            };
            if !n.is_finite() {
                return Some(Vec::new());
            }
            let old = s.slab.slope;
            let dir_now = old.map_or(0.0, |sl| {
                kentos_num::atan2(sl.to.y - sl.from.y, sl.to.x - sl.from.x)
            });
            let (dir, grade) = match field {
                Field::SlabSlope(_) => (dir_now, n / 100.0),
                _ => (f.angle_from_typed(n), old.map_or(0.0, |sl| sl.grade())),
            };
            let slope = if grade.abs() < 1e-12 {
                None
            } else {
                match kentos_native_application::slabs::slope_across(&s.slab.parts, dir, grade) {
                    Some(sl) => Some(sl),
                    None => return Some(vec!["Döşemenin bu yönde boyu yok.".into()]),
                }
            };
            let change = SlabChange {
                slope: Some(slope),
                ..Default::default()
            };
            return Some(properties::edit_slab(
                model,
                *slot,
                SlabsOperation::Set(change),
            ));
        }
        Field::SlabThickness(slot)
        | Field::SlabOffset(slot)
        | Field::SlabEdgeWidth(slot)
        | Field::SlabLayer(slot, ..)
        | Field::SlabMaterial(slot) => {
            use kentos_commands::{SlabChange, SlabsOperation};
            let change = if let Field::SlabMaterial(_) = field {
                let t = kentos_interaction::trim_white(text);
                SlabChange {
                    material: Some((!t.is_empty()).then(|| t.to_owned())),
                    ..Default::default()
                }
            } else {
                let Some(n) = length(text) else {
                    return Some(vec![
                        "Bir uzunluk girin; örneğin 15 cm ya da 0.15 m.".into(),
                    ]);
                };
                if !n.is_finite() {
                    return Some(Vec::new());
                }
                match field {
                    Field::SlabThickness(_) => SlabChange {
                        thickness: Some(n),
                        ..Default::default()
                    },
                    Field::SlabOffset(_) => SlabChange {
                        offset: Some(n),
                        ..Default::default()
                    },
                    // A layer's thickness (docs/adr/8040 §2); 0 takes it away.
                    Field::SlabLayer(_, over, k) => {
                        let Some(Entity::Slab(s)) = model.get(*slot) else {
                            return Some(Vec::new());
                        };
                        let mut layers = s.slab.layers.clone();
                        let list = if *over {
                            &mut layers.over
                        } else {
                            &mut layers.under
                        };
                        if *k >= list.len() {
                            return Some(Vec::new());
                        }
                        if n.abs() < 1e-9 {
                            list.remove(*k);
                        } else {
                            list[*k].thickness = n;
                        }
                        SlabChange {
                            layers: Some(layers),
                            ..Default::default()
                        }
                    }
                    _ => {
                        let Some(Entity::Slab(s)) = model.get(*slot) else {
                            return Some(Vec::new());
                        };
                        let Some(e) = &s.slab.edge else {
                            return Some(Vec::new());
                        };
                        SlabChange {
                            edge: Some(Some(kentos_commands::NewSlabEdge {
                                kind: e.kind,
                                width: Some(n),
                            })),
                            ..Default::default()
                        }
                    }
                }
            };
            return Some(properties::edit_slab(
                model,
                *slot,
                SlabsOperation::Set(change),
            ));
        }
        // A curtain wall's grid (docs/adr/8070 §7), changed whole through `cad.walls.edit`.
        Field::CurtainSpacing(slot)
        | Field::CurtainRows(slot)
        | Field::CurtainFrame(slot)
        | Field::CurtainPanel(slot)
        | Field::CurtainFrames(slot) => {
            let Some(Entity::Wall(w)) = model.get(*slot) else {
                return Some(Vec::new());
            };
            let Some(mut grid) = w.wall.curtain.clone() else {
                return Some(Vec::new());
            };
            let words = (!text.trim().is_empty()).then(|| text.trim().to_owned());
            match field {
                Field::CurtainPanel(_) => grid.panel = words,
                Field::CurtainFrames(_) => grid.frames = words,
                _ => {
                    let Some(n) = length(text).filter(|n| n.is_finite()) else {
                        return Some(vec![
                            "Giydirme cephenin ölçüsü için bir uzunluk girin; örneğin 1.50 m."
                                .into(),
                        ]);
                    };
                    match field {
                        Field::CurtainSpacing(_) => grid.spacing = n,
                        Field::CurtainRows(_) => grid.rows = n,
                        _ => grid.frame = Some(n),
                    }
                }
            }
            return Some(properties::edit_wall(
                model,
                *slot,
                kentos_commands::WallChange {
                    curtain: Some(Some(grid)),
                    ..Default::default()
                },
            ));
        }
        Field::WallWidth(slot) | Field::WallOffset(slot) | Field::WallHeight(slot) => {
            let height = matches!(field, Field::WallHeight(_));
            if height && text.trim().is_empty() {
                return Some(properties::edit_wall(
                    model,
                    *slot,
                    kentos_commands::WallChange {
                        height: Some(None),
                        ..Default::default()
                    },
                ));
            }
            let Some(n) = length(text) else {
                return Some(vec![
                    "Duvar ölçüsü için bir uzunluk girin; örneğin 250 mm veya 25 cm.".into(),
                ]);
            };
            if !n.is_finite() {
                return Some(Vec::new());
            }
            let change = match field {
                Field::WallWidth(_) => {
                    let change = kentos_commands::WallChange {
                        width: Some(n),
                        ..Default::default()
                    };
                    return Some(properties::edit_wall_kept(
                        model,
                        *slot,
                        change,
                        wall_parts::keep(),
                    ));
                }
                Field::WallOffset(_) => kentos_commands::WallChange {
                    offset: Some(n),
                    ..Default::default()
                },
                _ => kentos_commands::WallChange {
                    height: Some(Some(n)),
                    ..Default::default()
                },
            };
            return Some(properties::edit_wall(model, *slot, change));
        }
        _ => return None,
    }
}

/// An architectural field's cell written (the element's own values, its marks and tags); none for any other field.
pub(super) fn arch_field(
    model: &mut kentos_domain::Document,
    field: &Field,
    text: &str,
    f: &kentos_interaction::Format,
    cad: bool,
) -> Option<Vec<String>> {
    let length = |text: &str| length_in(f, cad, text);
    match field {
        Field::Arch(slot, ArchField::FireRating) => {
            let t = kentos_interaction::trim_white(text);
            // The basis it had stays (docs/adr/8124): Dayanak belgesi changes it.
            let basis = own_fire_rating(model, *slot)
                .map_or(kentos_commands::DeclaredBasis::Author, |d| d.basis);
            let fire = (!t.is_empty()).then(|| kentos_commands::Declared {
                value: t.to_owned(),
                basis,
            });
            return Some(properties::edit_performance(
                model,
                *slot,
                Some(fire),
                None,
                None,
                None,
            ));
        }
        Field::Arch(slot, ArchField::FireBasis) => {
            let Some(own) = own_fire_rating(model, *slot) else {
                return Some(vec!["Dayanak belgesi nesnenin kendi yangın dayanımınındır: önce Yangın dayanımı'nı yazın.".into()]);
            };
            let basis = match kentos_commands::DeclaredBasis::read(text) {
                Ok(b) => b,
                Err(why) => return Some(vec![why]),
            };
            if basis == own.basis {
                return Some(Vec::new());
            }
            let fire = Some(kentos_commands::Declared {
                value: own.value,
                basis,
            });
            return Some(properties::edit_performance(
                model,
                *slot,
                Some(fire),
                None,
                None,
                None,
            ));
        }
        Field::Arch(slot, ArchField::ShaftVent) => {
            // Its free area, m²; empty takes the vent away, a pressurised shaft staying pressurised (docs/adr/8135).
            let t = kentos_interaction::trim_white(text);
            let own = model
                .get(*slot)
                .and_then(kentos_native_application::arch_performance::shaft_vent_of)
                .cloned();
            let area = if t.is_empty() {
                None
            } else {
                let n = web_number(text);
                if !(n.is_finite() && n > 0.0) {
                    return Some(vec![
                        "Bacanın alanını m² olarak yazın; örneğin 0.12. Boş: baca yok.".into(),
                    ]);
                }
                Some(n)
            };
            if area == own.as_ref().and_then(|v| v.area) {
                return Some(Vec::new());
            }
            let pressurized = own.as_ref().is_some_and(|v| v.pressurized);
            let basis = own.map_or(kentos_commands::DeclaredBasis::Author, |v| v.basis);
            let vent =
                (area.is_some() || pressurized).then_some(kentos_commands::DeclaredShaftVent {
                    area,
                    pressurized,
                    basis,
                });
            return Some(properties::edit_shaft_vent(model, *slot, vent));
        }
        Field::Arch(slot, which @ (ArchField::MarkNumber | ArchField::MarkSize)) => {
            use kentos_commands::{ViewMarkChange, ViewMarksOperation};
            let t = kentos_interaction::trim_white(text);
            let c = if *which == ArchField::MarkNumber {
                ViewMarkChange {
                    mark: Some(t.to_owned()),
                    ..Default::default()
                }
            } else {
                let n = web_number(text);
                if !t.is_empty() && !n.is_finite() {
                    return Some(Vec::new());
                }
                ViewMarkChange {
                    size: Some((!t.is_empty()).then_some(n)),
                    ..Default::default()
                }
            };
            return Some(properties::edit_viewmark(
                model,
                *slot,
                ViewMarksOperation::Set(Box::new(c)),
            ));
        }
        Field::Arch(slot, which @ (ArchField::TagContent | ArchField::TagSize)) => {
            use kentos_commands::TagChange;
            let t = kentos_interaction::trim_white(text);
            let c = if *which == ArchField::TagContent {
                TagChange {
                    content: Some((!t.is_empty()).then(|| t.replace("\\n", "\n"))),
                    ..Default::default()
                }
            } else {
                let n = web_number(text);
                if !t.is_empty() && !n.is_finite() {
                    return Some(Vec::new());
                }
                TagChange {
                    size: Some((!t.is_empty()).then_some(n)),
                    ..Default::default()
                }
            };
            return Some(properties::edit_tag(model, *slot, c));
        }
        // A roof's thickness and its layers (docs/adr/8071 §8): a layer's thickness typed adds it in its place or sets
        // it, empty or 0 takes it away; its material typed, empty none; the thickness typed while it has no layers.
        Field::Arch(
            slot,
            which @ (ArchField::RoofThickness
            | ArchField::RoofLayer(_)
            | ArchField::RoofLayerMaterial(_)),
        ) => {
            use kentos_commands::{ArchChange, ArchOperation, RoofLayer, RoofLayerKind};
            let Some(kentos_commands::Entity::Roof(r)) = model.get(*slot) else {
                return Some(Vec::new());
            };
            let t = kentos_interaction::trim_white(text);
            let typed = || -> Result<Option<f64>, Vec<String>> {
                if t.is_empty() {
                    return Ok(None);
                }
                match length(text) {
                    Some(n) if n.is_finite() => Ok(Some(n)),
                    _ => Err(vec![
                        "Kalınlık için bir uzunluk girin; örneğin 3 cm ya da 0.03 m.".into(),
                    ]),
                }
            };
            let kind = |k: u8| RoofLayerKind::ALL.get(usize::from(k)).copied();
            let mut layers = r.roof.layers.clone();
            let c = match which {
                ArchField::RoofThickness => match typed() {
                    Ok(n) => ArchChange {
                        thickness: Some(n),
                        ..Default::default()
                    },
                    Err(e) => return Some(e),
                },
                ArchField::RoofLayer(k) => {
                    let Some(kind) = kind(*k) else {
                        return Some(Vec::new());
                    };
                    let n = match typed() {
                        Ok(n) => n.filter(|n| n.abs() >= 1e-9),
                        Err(e) => return Some(e),
                    };
                    match (layers.iter().position(|l| l.kind == kind), n) {
                        (Some(i), Some(n)) => layers[i].thickness = n,
                        (Some(i), None) => {
                            layers.remove(i);
                        }
                        // In its place top down, whatever the others are.
                        (None, Some(n)) => {
                            let at = layers
                                .iter()
                                .position(|l| l.kind > kind)
                                .unwrap_or(layers.len());
                            layers.insert(
                                at,
                                RoofLayer {
                                    kind,
                                    thickness: n,
                                    material: None,
                                },
                            );
                        }
                        (None, None) => return Some(Vec::new()),
                    }
                    ArchChange {
                        layers: Some(layers),
                        ..Default::default()
                    }
                }
                ArchField::RoofLayerMaterial(k) => {
                    let Some(l) =
                        kind(*k).and_then(|kind| layers.iter_mut().find(|l| l.kind == kind))
                    else {
                        return Some(Vec::new());
                    };
                    l.material = (!t.is_empty()).then(|| t.to_owned());
                    ArchChange {
                        layers: Some(layers),
                        ..Default::default()
                    }
                }
                _ => return Some(Vec::new()),
            };
            return Some(properties::edit_arch(
                model,
                *slot,
                ArchOperation::Set(Box::new(c)),
            ));
        }
        Field::Arch(slot, which) => {
            use kentos_commands::{ArchChange, ArchOperation};
            let t = kentos_interaction::trim_white(text);
            let words = (!t.is_empty()).then(|| t.to_owned());
            let physical = matches!(
                which,
                ArchField::Width
                    | ArchField::Depth
                    | ArchField::RiserHeight
                    | ArchField::Tread
                    | ArchField::Landing
                    | ArchField::Rise
                    | ArchField::Base
                    | ArchField::BaseOffset
                    | ArchField::Post
                    | ArchField::LegA
                    | ArchField::LegB
                    | ArchField::BeamHeight
                    | ArchField::BeamOffset
                    | ArchField::BeamBase
                    | ArchField::MemberRise
                    | ArchField::OwnHeight
                    | ArchField::RailingGap
                    | ArchField::Overhang
                    | ArchField::Gutter
                    | ArchField::SnowGuard
            );
            // A roof's part, typed as “0,5 × 0,6” (one length: square; a downpipe's diameter), what is after “·” left.
            if let ArchField::RoofPart(k) = which {
                let Some(kentos_commands::Entity::Roof(r)) = model.get(*slot) else {
                    return Some(Vec::new());
                };
                let mut parts = r.roof.parts.clone();
                let Some(part) = parts.get_mut(usize::from(*k)) else {
                    return Some(Vec::new());
                };
                let size = t.split('·').next().unwrap_or("").replace('Ø', "");
                let pieces: Vec<Option<f64>> = size
                    .split(['×', 'x', 'X', '*'])
                    .map(kentos_interaction::trim_white)
                    .filter(|p| !p.is_empty())
                    .map(|p| length(p).filter(|v| v.is_finite() && *v > 0.0))
                    .collect();
                let (w, d) = match pieces.as_slice() {
                    [Some(w)] => (*w, *w),
                    [Some(w), Some(d)] => (*w, *d),
                    _ => {
                        return Some(vec![
                            "Parçanın boyutunu “genişlik × derinlik” olarak yazın; örneğin 0,5 × 0,6 ya da 40 cm × 40 cm."
                                .into(),
                        ]);
                    }
                };
                part.width = w;
                part.depth = d;
                return Some(properties::edit_arch(
                    model,
                    *slot,
                    ArchOperation::Set(Box::new(ArchChange {
                        parts: Some(parts),
                        ..Default::default()
                    })),
                ));
            }
            // A roof's slope, “%33” or “33”: every sloping edge takes it, a gable end stays one.
            if *which == ArchField::RoofSlope {
                let n = web_number(t.trim_start_matches('%').trim());
                let Some(kentos_commands::Entity::Roof(r)) = model.get(*slot) else {
                    return Some(Vec::new());
                };
                if !(n.is_finite() && n > 0.0) {
                    return Some(vec![
                        "Eğimi yüzde olarak yazın; örneğin 33. Düz çatı için çatıyı yeniden çizin."
                            .into(),
                    ]);
                }
                let slopes = r.roof.slopes.iter().map(|s| s.map(|_| n)).collect();
                return Some(properties::edit_arch(
                    model,
                    *slot,
                    ArchOperation::Set(Box::new(ArchChange {
                        slopes: Some(slopes),
                        ..Default::default()
                    })),
                ));
            }
            let n = if physical && !t.is_empty() {
                let Some(n) = length(text) else {
                    return Some(vec![
                        "Mimari ölçü için bir uzunluk girin; örneğin 400 mm veya 40 cm.".into(),
                    ]);
                };
                n
            } else {
                web_number(text)
            };
            if !t.is_empty()
                && !n.is_finite()
                && !matches!(
                    which,
                    ArchField::Label
                        | ArchField::Tag
                        | ArchField::Type
                        | ArchField::Material
                        | ArchField::MemberName
                )
            {
                return Some(Vec::new());
            }
            let c = match which {
                ArchField::Label => match words {
                    Some(w) => ArchChange {
                        label: Some(w),
                        ..Default::default()
                    },
                    None => return Some(Vec::new()),
                },
                ArchField::Tag => ArchChange {
                    tag: Some(words),
                    ..Default::default()
                },
                ArchField::Type => ArchChange {
                    kind: Some(words),
                    ..Default::default()
                },
                ArchField::Material => ArchChange {
                    material: Some(words),
                    ..Default::default()
                },
                ArchField::BeamOffset => ArchChange {
                    offset: Some(words.map_or(0.0, |_| n)),
                    ..Default::default()
                },
                ArchField::BeamBase => ArchChange {
                    base_offset: Some(words.map(|_| n)),
                    ..Default::default()
                },
                // A sloped member's rise (docs/adr/8130); empty or 0: level.
                ArchField::MemberRise => ArchChange {
                    rise: Some(words.map_or(0.0, |_| n)),
                    ..Default::default()
                },
                // A column's own height; empty: its storey's (docs/adr/8070 §8).
                ArchField::OwnHeight => match words {
                    Some(_) => ArchChange {
                        height: Some(n),
                        ..Default::default()
                    },
                    None => ArchChange {
                        height_from_level: Some(true),
                        ..Default::default()
                    },
                },
                // A post's or a rail's name, its type kept (docs/adr/8070 §8).
                ArchField::MemberName => {
                    let member = match model.get(*slot) {
                        Some(kentos_commands::Entity::Column(c)) => c.column.member.clone(),
                        Some(kentos_commands::Entity::Beam(b)) => b.beam.member.clone(),
                        _ => None,
                    };
                    let Some(m) = member else {
                        return Some(Vec::new());
                    };
                    ArchChange {
                        member: Some(Some(kentos_commands::Member { name: words, ..m })),
                        ..Default::default()
                    }
                }
                ArchField::RailingGap => ArchChange {
                    gap: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Overhang => ArchChange {
                    overhang: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Gutter => ArchChange {
                    gutter: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::SnowGuard => ArchChange {
                    snow_guard: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::BubbleSize => ArchChange {
                    bubble_size: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Depth => ArchChange {
                    depth: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Landing => ArchChange {
                    landing: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Slope => ArchChange {
                    slope: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Base => ArchChange {
                    base: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::BaseOffset => ArchChange {
                    base_offset: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Post => ArchChange {
                    post: Some(words.map(|_| n)),
                    ..Default::default()
                },
                ArchField::Winders if words.is_none() => ArchChange {
                    winders: Some(None),
                    ..Default::default()
                },
                ArchField::Winders if n >= 1.0 && n.fract() == 0.0 => ArchChange {
                    winders: Some(Some(n as u32)),
                    ..Default::default()
                },
                ArchField::Winders => {
                    return Some(vec![
                        "Balansman basamağı 1 ya da daha büyük bir tam sayıdır; boş: sahanlık."
                            .into(),
                    ]);
                }
                ArchField::Ends => ArchChange {
                    ends: Some(words.map(|_| n).filter(|v| *v != 0.0)),
                    ..Default::default()
                },
                _ if words.is_none() => return Some(Vec::new()),
                // One leg typed, the other kept (docs/adr/0725 §3).
                ArchField::LegA | ArchField::LegB => {
                    let Some(kentos_commands::Entity::Column(c)) = model.get(*slot) else {
                        return Some(Vec::new());
                    };
                    let [a, b] = c
                        .column
                        .legs
                        .unwrap_or([c.column.depth() / 2.0, c.column.width / 2.0]);
                    ArchChange {
                        legs: Some(if *which == ArchField::LegA {
                            [n, b]
                        } else {
                            [a, n]
                        }),
                        ..Default::default()
                    }
                }
                ArchField::Width => ArchChange {
                    width: Some(n),
                    ..Default::default()
                },
                ArchField::Turn => ArchChange {
                    rotation: Some(n.to_radians()),
                    ..Default::default()
                },
                ArchField::Risers if n >= 0.0 && n.fract() == 0.0 => ArchChange {
                    risers: Some(n as u32),
                    ..Default::default()
                },
                ArchField::Risers => return Some(Vec::new()),
                ArchField::RiserHeight => ArchChange {
                    riser_height: Some(n),
                    ..Default::default()
                },
                ArchField::Tread => ArchChange {
                    tread: Some(n),
                    ..Default::default()
                },
                ArchField::Rise => ArchChange {
                    rise: Some(n),
                    ..Default::default()
                },
                ArchField::BeamHeight => ArchChange {
                    height: Some(n),
                    ..Default::default()
                },
                ArchField::TagContent
                | ArchField::TagSize
                | ArchField::MarkNumber
                | ArchField::MarkSize
                | ArchField::RoofSlope
                | ArchField::FireRating
                | ArchField::FireBasis
                | ArchField::ShaftVent
                | ArchField::RoofPart(_)
                | ArchField::RoofThickness
                | ArchField::RoofLayer(_)
                | ArchField::RoofLayerMaterial(_) => {
                    return Some(Vec::new());
                }
            };
            return Some(properties::edit_arch(
                model,
                *slot,
                ArchOperation::Set(Box::new(c)),
            ));
        }
        _ => return None,
    }
}
