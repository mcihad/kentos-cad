//! A row's edit written: a typed value or a choice turned into the command that writes it (casework,
//! dimension sets, elevations and every other field).

use super::*;

/// A kitchen run changed through `cad.casework.edit` (docs/adr/0727 §6): its refusal or warnings, said.
pub(super) fn casework_edit(
    model: &mut kentos_domain::Document,
    slot: Slot,
    edit: serde_json::Value,
) -> Vec<String> {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let Some(uid) = model.uid(slot) else {
        return Vec::new();
    };
    let input = serde_json::json!({
        "run": uid.to_string(),
        "edit": edit,
        "expectedRevision": model.revision().to_string(),
    });
    said(registry::run(
        &mut ExecutionContext::new(model),
        "cad.casework.edit",
        CallOp::Execute,
        input,
    ))
}

/// A command's answer as what the panel says: its warnings, or why it wrote nothing.
pub(super) fn said(
    answer: Result<serde_json::Value, kentos_native_application::registry::Unrun>,
) -> Vec<String> {
    match answer {
        Ok(value) if value["status"] == "completed" => value["warnings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w["message"].as_str().map(str::to_owned))
            .collect(),
        Ok(value) => vec![
            value["error"]["message"]
                .as_str()
                .unwrap_or("Mutfak dizisi değiştirilemedi; katman kilitlerini kontrol edin.")
                .into(),
        ],
        Err(error) => vec![error.message],
    }
}

/// Diziyi bırak and Dizinin tamamını sil.
pub(super) fn casework_action(
    model: &mut kentos_domain::Document,
    slot: Slot,
    action: &str,
) -> Vec<String> {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    match action {
        "release" => casework_edit(model, slot, serde_json::json!({"kind": "release"})),
        "delete" => {
            let Some((run, _)) = model.uid(slot).and_then(|uid| model.casework_member(uid)) else {
                return Vec::new();
            };
            let uids: Vec<String> = run.members.iter().map(|m| m.uid.to_text()).collect();
            let input =
                serde_json::json!({"uids": uids, "expectedRevision": model.revision().to_string()});
            said(registry::run(
                &mut ExecutionContext::new(model),
                "cad.entities.delete",
                CallOp::Execute,
                input,
            ))
        }
        _ => Vec::new(),
    }
}

/// A run's value picked: the object's module's width, door or kind (its other own value kept), or the recipe's.
pub(super) fn casework_value(
    model: &mut kentos_domain::Document,
    slot: Slot,
    field: &str,
    value: &str,
) -> Vec<String> {
    use serde_json::json;
    let Some((run, member)) = model.uid(slot).and_then(|uid| model.casework_member(uid)) else {
        return Vec::new();
    };
    let (recipe, module) = (run.recipe.clone(), member.index);
    let (own_width, own_hand) = match module {
        Some(k) => (
            rows::casework::own_width(&recipe, k),
            rows::casework::own_hand(&recipe, k),
        ),
        None => (None, None),
    };
    let edit = match (field, module) {
        ("width", Some(k)) => {
            let Ok(width) = value.parse::<f64>() else {
                return Vec::new();
            };
            // A cabinet wider than 0.60 m takes a double door: its hinge goes.
            let hand = own_hand.filter(|_| width <= kentos_commands::CASEWORK_APPLIANCE + 1e-9);
            json!({"kind": "module", "module": k, "width": width, "hand": hand})
        }
        ("hand", Some(k)) => {
            json!({"kind": "module", "module": k, "hand": value, "width": own_width})
        }
        ("holds", Some(k)) => {
            // An appliance (a dishwasher, an oven's cooktop) has no width or door of its own.
            let appliance =
                value == "dishwasher" || (value == "cooktop" && recipe.oven == Some(true));
            if appliance {
                json!({"kind": "module", "module": k, "holds": value})
            } else {
                json!({"kind": "module", "module": k, "holds": value, "width": own_width, "hand": own_hand})
            }
        }
        ("filler", _) => {
            let Some((leg, end)) = value.split_once('/') else {
                return Vec::new();
            };
            let Ok(leg) = leg.parse::<usize>() else {
                return Vec::new();
            };
            if leg >= recipe.path().len() - 1 {
                return Vec::new();
            }
            let mut next = recipe;
            let choice = match end {
                "auto" => None,
                "start" => Some(kentos_commands::CaseworkEnd::Start),
                "end" => Some(kentos_commands::CaseworkEnd::End),
                _ => return Vec::new(),
            };
            if next.filler_ends.len() <= leg {
                next.filler_ends.resize(leg + 1, None);
            }
            next.filler_ends[leg] = choice;
            while next.filler_ends.last() == Some(&None) {
                next.filler_ends.pop();
            }
            json!({"kind": "recipe", "recipe": next})
        }
        ("corner" | "fridge", _) => {
            let mut r = serde_json::to_value(&recipe).unwrap_or_default();
            r[field] = if value == "none" {
                serde_json::Value::Null
            } else {
                json!(value)
            };
            json!({"kind": "recipe", "recipe": r})
        }
        ("upper" | "oven", _) => {
            let mut r = serde_json::to_value(&recipe).unwrap_or_default();
            r[field] = json!(value == "true");
            json!({"kind": "recipe", "recipe": r})
        }
        _ => return Vec::new(),
    };
    casework_edit(model, slot, edit)
}

/// A member points at its recipe; the shared command owns all edits and undo.
pub(super) fn dimension_set_edit(
    model: &mut kentos_domain::Document,
    slot: Slot,
    operation: serde_json::Value,
) -> Vec<String> {
    use kentos_commands::CallOp;
    use kentos_native_application::{ExecutionContext, registry};
    let Some((set, _)) = model
        .uid(slot)
        .and_then(|uid| model.dimension_set_of_item(uid))
    else {
        return Vec::new();
    };
    let input = serde_json::json!({"id":set.id.to_string(),"operation":operation,"expectedRevision":model.revision().to_string()});
    match registry::run(
        &mut ExecutionContext::new(model),
        "cad.dimensionsets.edit",
        CallOp::Execute,
        input,
    ) {
        Ok(value) if value["status"] == "completed" => value["warnings"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|w| w["message"].as_str().map(str::to_owned))
            .collect(),
        Ok(value) => vec![
            value["error"]["message"]
                .as_str()
                .unwrap_or(
                    "Ölçü dizisi değiştirilemedi; kaynağı ve katman kilitlerini kontrol edin.",
                )
                .into(),
        ],
        Err(error) => vec![error.message],
    }
}

pub(super) fn dimension_set_action(
    model: &mut kentos_domain::Document,
    slot: Slot,
    action: &str,
) -> Vec<String> {
    use serde_json::json;
    let found = model
        .uid(slot)
        .and_then(|uid| model.dimension_set_of_item(uid));
    let row = found.map(|(set, index)| set.members[index].row.name());
    // A façade's or a space's row on or off, the rows kept in their order (docs/adr/0729 §7).
    let toggled = action.strip_prefix("toggle:").and_then(|name| {
        let (set, _) = found?;
        let order = ["openings", "walls", "grids", "overall"];
        let mut rows: Vec<&str> = order
            .iter()
            .copied()
            .filter(|r| set.rows.iter().any(|x| x.name() == *r))
            .collect();
        if rows.contains(&name) {
            rows.retain(|r| *r != name);
        } else {
            rows.push(name);
            rows.sort_by_key(|r| order.iter().position(|o| o == r));
        }
        Some(rows)
    });
    let operation = match action {
        _ if toggled.is_some() => json!({"kind":"set","rows":toggled}),
        "faces" | "core" => json!({"kind":"set","reference":action}),
        "left" | "right" => json!({"kind":"set","face":action}),
        "ends" | "centers" => json!({"kind":"set","openings":action}),
        "both" => json!({"kind":"set","rows":["openings","overall"]}),
        "openings" | "overall" => json!({"kind":"set","rows":[action]}),
        "rowText" => json!({"kind":"resetText","row":row}),
        "resetRows" | "restoreHidden" | "resetText" | "detach" | "delete" => json!({"kind":action}),
        _ => return Vec::new(),
    };
    dimension_set_edit(model, slot, operation)
}

/// `cad.entities.set`'s input for the objects in `slots`, nothing set yet.
pub(super) fn set_input(
    model: &kentos_domain::Document,
    slots: &[Slot],
    operation: PropertiesOperation,
) -> EntitiesSetProperties {
    EntitiesSetProperties {
        line_weight_default: false,
        line_pattern: None,
        line_type: None,
        line_type_scale: None,
        transparency: None,
        wipeout: None,
        uids: properties::uids_of(model, slots),
        layer_id: None,
        color: None,
        line_weight: None,
        symbol: None,
        attrs: None,
        label: None,
        operation,
        expected_revision: None,
        unlink: false,
        name_text: false,
        by_layer: false,
        blocks: false,
        attachments: None,
    }
}

/// A Kot cell's text into the drawing (docs/adr/0142): a number sets the
/// elevation of the vertices it stands for, an empty text clears it, and
/// anything else changes nothing. What to say:
/// the command's refusal.
pub(super) fn commit_elevation(
    model: &mut kentos_domain::Document,
    slots: &[Slot],
    spot: Spot,
    text: &str,
) -> Vec<String> {
    // Typed in the project's unit (docs/adr/0165 §2).
    let f = kentos_interaction::Format::of(model.settings());
    let Some(value) = elevation::parse_typed_in(text, f.length_unit_label()) else {
        return Vec::new();
    };
    let value = value.map(|z| f.to_metres(z));
    let change = match spot {
        Spot::Start => Change::End(0, value),
        Spot::End => Change::End(1, value),
        Spot::All => Change::Set(value),
    };
    properties::set_elevations(model, slots, change)
}

/// The object's own fire resistance class (docs/adr/8068), not its type's; none without one.
pub(super) fn own_fire_rating(
    model: &kentos_domain::Document,
    slot: kentos_domain::Slot,
) -> Option<kentos_commands::Declared> {
    use kentos_native_application::arch_performance::{Carried, fire_rating_of};
    let e = model.get(slot)?;
    fire_rating_of(model.settings(), e)
        .filter(|(_, c)| *c == Carried::Own)
        .map(|(d, _)| d.clone())
}

/// A length cell's text in metres. Only physical lengths take units and expressions; angles, paper
/// sizes and coordinates keep the plain number.
pub(super) fn length_in(f: &kentos_interaction::Format, text: &str) -> Option<f64> {
    kentos_geometry_core::tools::point_text::parse_length(text)
        .map(|value| value.metres(|v| f.to_metres(v)))
}

/// A cell's text into the drawing, as the web's editors take it; what they
/// do not take changes nothing. What to say: the command's refusal.
pub(super) fn commit(
    model: &mut kentos_domain::Document,
    field: &Field,
    text: &str,
) -> Vec<String> {
    let f = kentos_interaction::Format::of(model.settings());
    // Only physical architectural length cells opt in: angles, paper sizes and coordinates keep their own grammar.
    let length = |text: &str| length_in(&f, text);
    if let Field::TextHeight(slot) = field {
        let Some(height) = length(text).filter(|h| h.is_finite() && *h > 0.0) else {
            return vec![
                "Yazı yüksekliği sıfırdan büyük bir uzunluk olmalı (örnek: 2.5 mm).".into(),
            ];
        };
        return properties::set_text_heights(model, &[*slot], height);
    }
    if let Field::TextHeights(slots) = field {
        let Some(height) = length(text).filter(|h| h.is_finite() && *h > 0.0) else {
            return vec![
                "Yazı yüksekliği sıfırdan büyük bir uzunluk olmalı (örnek: 2.5 mm).".into(),
            ];
        };
        return properties::set_text_heights(model, slots, height);
    }
    if let Field::CaseworkDepth(slot) = field {
        let Some(recipe) = model
            .uid(*slot)
            .and_then(|uid| model.casework_member(uid))
            .map(|(run, _)| run.recipe.clone())
        else {
            return Vec::new();
        };
        return match length(text) {
            Some(depth) if depth.is_finite() => {
                let mut r = serde_json::to_value(&recipe).unwrap_or_default();
                r["depth"] = serde_json::json!(depth);
                casework_edit(
                    model,
                    *slot,
                    serde_json::json!({"kind": "recipe", "recipe": r}),
                )
            }
            _ => vec!["Tezgâhın derinliğini girin; örneğin 65 cm.".into()],
        };
    }
    if let Field::DimensionSetScales(slot) = field {
        return match kentos_interaction::wall_dimensions::sheet_scales(text) {
            Some(scales) => dimension_set_edit(model, *slot, serde_json::json!({"kind":"set","scales":scales})),
            None => vec!["Pafta ölçeklerini 1:100, 1:200 ya da 100 200 gibi yazın (1 ile 1000000 arası, en çok 32); kaldırmak için boş bırakın ya da Yok yazın.".into()],
        };
    }
    if let Field::DimensionSetGap(slot) = field {
        let typed = text.trim().strip_suffix("mm").unwrap_or(text.trim()).trim();
        return match kentos_geometry_core::tools::point_text::parse_number(typed) {
            Some(mm) if mm.is_finite() && mm > 0.0 && mm <= 1000.0 =>
                dimension_set_edit(model, *slot, serde_json::json!({"kind":"set","gapMm":mm})),
            _ => vec!["Kağıt üzerinde 0'dan büyük, en çok 1000 mm bir sıra aralığı girin; örneğin 7.5 mm.".into()],
        };
    }
    if let Field::DimensionOffset(slot) = field
        && let Some((set, index)) = model
            .uid(*slot)
            .and_then(|uid| model.dimension_set_of_item(uid))
    {
        let row = set.members[index].row.name();
        return match length(text) {
            Some(offset) if offset.is_finite() => dimension_set_edit(
                model,
                *slot,
                serde_json::json!({"kind":"rowOffset","row":row,"offset":offset}),
            ),
            _ => vec!["Bu sıranın duvar yüzüne uzaklığını girin; örneğin 40 cm.".into()],
        };
    }
    // An angle of an arc, an ellipse or a construction line, in degrees as it is shown.
    if let Field::Geometry(slot, coord @ (Coord::StartAngle | Coord::EndAngle | Coord::AxisAngle)) =
        field
    {
        let typed = kentos_interaction::trim_white(text);
        let typed = typed.strip_suffix('°').unwrap_or(typed).trim_end();
        let Some(turn) = kentos_geometry_core::tools::point_text::parse_number(typed)
            .filter(|n| n.is_finite())
            .map(|n| n.rem_euclid(360.0) * std::f64::consts::PI / 180.0)
        else {
            return vec![format!(
                "“{typed}” bir açı olarak okunamadı; derece olarak bir sayı yazın (45 ya da 22.5)."
            )];
        };
        let Some(mut e) = model.get(*slot).cloned() else {
            return Vec::new();
        };
        let (sin, cos) = kentos_num::sin_cos(turn);
        match (coord, &mut e) {
            (Coord::StartAngle, Entity::Arc(a)) => a.a0 = turn,
            (Coord::EndAngle, Entity::Arc(a)) => a.a1 = turn,
            (Coord::AxisAngle, Entity::Ellipse(el)) => {
                let long = kentos_num::hypot(el.major.x, el.major.y);
                (el.major.x, el.major.y) = (long * cos, long * sin);
            }
            (Coord::AxisAngle, Entity::Xline(x) | Entity::Ray(x)) => {
                let long = kentos_num::hypot(x.dir.x, x.dir.y);
                (x.dir.x, x.dir.y) = (long * cos, long * sin);
            }
            _ => return Vec::new(),
        }
        if let Entity::Arc(a) = &e
            && (a.a0 - a.a1).abs() < 1e-12
        {
            return vec!["Yayın iki ucu aynı açıda olamaz; başka bir açı yazın.".into()];
        }
        return properties::set_geometry(model, *slot, &e);
    }
    // A coordinate or a radius reads the whole text: a number in the project's unit, or with its own unit
    // (1200 mm); anything left over (12abc) is refused and changes nothing, rather than read as its first digits.
    if let Field::PointX(slot) | Field::PointY(slot) | Field::Geometry(slot, _) = field {
        let Some(n) = kentos_geometry_core::tools::point_text::parse_length(text)
            .map(|value| value.metres(|v| f.to_metres(v)))
            .filter(|n| n.is_finite())
        else {
            return vec![format!(
                "“{}” bir uzunluk olarak okunamadı; bir sayı yazın, gerekirse birimiyle (12,5 ya da 1200 mm).",
                kentos_interaction::trim_white(text)
            )];
        };
        let Some(mut e) = model.get(*slot).cloned() else {
            return Vec::new();
        };
        let set = |p: &mut kentos_commands::Vec2, east: bool| {
            if east { p.x = n } else { p.y = n }
        };
        let taken = match (field, &mut e) {
            (Field::PointX(_), Entity::Point(p)) => {
                p.p.x = n;
                true
            }
            (Field::PointY(_), Entity::Point(p)) => {
                p.p.y = n;
                true
            }
            (Field::Geometry(_, Coord::StartEast | Coord::StartNorth), Entity::Line(l)) => {
                set(
                    &mut l.a,
                    matches!(field, Field::Geometry(_, Coord::StartEast)),
                );
                true
            }
            (
                Field::Geometry(_, Coord::StartEast | Coord::StartNorth),
                Entity::Xline(x) | Entity::Ray(x),
            ) => {
                set(
                    &mut x.p,
                    matches!(field, Field::Geometry(_, Coord::StartEast)),
                );
                true
            }
            (Field::Geometry(_, Coord::EndEast | Coord::EndNorth), Entity::Line(l)) => {
                set(
                    &mut l.b,
                    matches!(field, Field::Geometry(_, Coord::EndEast)),
                );
                true
            }
            (Field::Geometry(_, Coord::CenterEast | Coord::CenterNorth), Entity::Circle(c)) => {
                set(
                    &mut c.c,
                    matches!(field, Field::Geometry(_, Coord::CenterEast)),
                );
                true
            }
            (Field::Geometry(_, Coord::CenterEast | Coord::CenterNorth), Entity::Arc(a)) => {
                set(
                    &mut a.c,
                    matches!(field, Field::Geometry(_, Coord::CenterEast)),
                );
                true
            }
            (Field::Geometry(_, Coord::CenterEast | Coord::CenterNorth), Entity::Ellipse(el)) => {
                set(
                    &mut el.c,
                    matches!(field, Field::Geometry(_, Coord::CenterEast)),
                );
                true
            }
            (Field::Geometry(_, Coord::Radius | Coord::MajorRadius | Coord::MinorRadius), _)
                if n <= 0.0 =>
            {
                return vec!["Yarıçap sıfırdan büyük olmalı.".into()];
            }
            (Field::Geometry(_, Coord::Radius), Entity::Circle(c)) => {
                c.r = n;
                true
            }
            (Field::Geometry(_, Coord::Radius), Entity::Arc(a)) => {
                a.r = n;
                true
            }
            // The other radius stays as it is; the long one is never the shorter.
            (
                Field::Geometry(_, coord @ (Coord::MajorRadius | Coord::MinorRadius)),
                Entity::Ellipse(el),
            ) => {
                let long = kentos_num::hypot(el.major.x, el.major.y);
                let short = long * el.ratio;
                let (to_long, to_short) = if *coord == Coord::MajorRadius {
                    (n, short)
                } else {
                    (long, n)
                };
                if to_short > to_long {
                    return vec![
                        "Küçük yarı eksen büyük yarı eksenden uzun olamaz; önce büyük olanı değiştirin."
                            .into(),
                    ];
                }
                (el.major.x, el.major.y) =
                    (el.major.x / long * to_long, el.major.y / long * to_long);
                el.ratio = to_short / to_long;
                true
            }
            _ => false,
        };
        if let Entity::Line(l) = &e
            && (l.a.x - l.b.x).abs() < 1e-12
            && (l.a.y - l.b.y).abs() < 1e-12
        {
            return vec!["Çizginin iki ucu aynı yere gelemez; başka bir değer yazın.".into()];
        }
        return if taken {
            properties::set_geometry(model, *slot, &e)
        } else {
            Vec::new()
        };
    }
    // The building's cells are apart (commit_building.rs): its elements' sizes and the architectural fields.
    if let Some(said) = commit_building::element(model, field, text, &f) {
        return said;
    }
    if let Some(said) = commit_building::arch_field(model, field, text, &f) {
        return said;
    }
    match field {
        Field::Elevation(slot, spot) => return commit_elevation(model, &[*slot], *spot, text),
        // Typed in the project's unit; emptied or 0, none (docs/adr/0258 §2).
        Field::PolylineWidth(slot) => {
            let t = kentos_interaction::trim_white(text);
            let n = if t.is_empty() { 0.0 } else { web_number(t) };
            return if n.is_finite() {
                properties::set_polyline_width(model, &[*slot], f.to_metres(n))
            } else {
                Vec::new()
            };
        }
        Field::Elevations(slots) => return commit_elevation(model, slots, Spot::All, text),
        // Any finite number: the command refuses one out of range and says why.
        Field::TextWidth(slots) => {
            let n = web_number(text);
            return if n.is_finite() {
                properties::set_text_width(model, slots, n)
            } else {
                Vec::new()
            };
        }
        // A box: emptied, none; a number, the command refuses one not over 0 (docs/adr/0182 §4).
        Field::AnnotativeScales(slots) => {
            return match kentos_interaction::annotative::parse_scales(text) {
                Ok(wanted) => kentos_interaction::annotative::set_scales(model, slots, &wanted),
                Err(words) => vec![words],
            };
        }
        Field::TextBox(slots) => {
            let t = kentos_interaction::trim_white(text);
            if t.is_empty() || t == "Kutusuz" {
                return properties::set_text_box(model, slots, None);
            }
            let n = web_number(t);
            return if n.is_finite() {
                properties::set_text_box(model, slots, Some(n))
            } else {
                Vec::new()
            };
        }
        Field::TextSpacing(slots) => {
            let n = web_number(text);
            return if n.is_finite() {
                properties::set_text_spacing(model, slots, n)
            } else {
                Vec::new()
            };
        }
        // The layout's numbers (docs/adr/0324 §3): the command refuses one out of range and says why.
        Field::TextIndent(slots)
        | Field::TextLeftIndent(slots)
        | Field::TextColumns(slots)
        | Field::TextColumnHeight(slots)
        | Field::TextColumnGap(slots) => {
            use kentos_interaction::text_layout as layout;
            let n = web_number(text);
            if !n.is_finite() {
                return Vec::new();
            }
            return match field {
                Field::TextIndent(_) => layout::set_indent(model, slots, n),
                Field::TextLeftIndent(_) => layout::set_left_indent(model, slots, n),
                Field::TextColumns(_) => {
                    layout::set_columns(model, slots, n.max(0.0).min(f64::from(u32::MAX)) as u32)
                }
                Field::TextColumnHeight(_) => layout::set_column_height(model, slots, n),
                _ => layout::set_column_gap(model, slots, n),
            };
        }
        Field::TextTabs(slots) => {
            return match kentos_interaction::text_layout::parse_tabs(text) {
                Ok(stops) => kentos_interaction::text_layout::set_tabs(model, slots, &stops),
                Err(words) => vec![words],
            };
        }
        Field::LeaderNote(slots) => {
            let note = kentos_interaction::trim_white(text);
            let to = (!note.is_empty()).then(|| note.to_owned());
            return properties::change_leaders(model, slots, |l| {
                (l.text != to).then(|| LeaderEntity {
                    text: to.clone(),
                    ..l.clone()
                })
            });
        }
        Field::LeaderHeight(slots) => {
            let n = f.to_metres(web_number(text));
            if !(n.is_finite() && n > 0.0) {
                return Vec::new();
            }
            return properties::change_leaders(model, slots, |l| {
                (l.height != n).then(|| LeaderEntity {
                    height: n,
                    ..l.clone()
                })
            });
        }
        Field::DimensionRound(slots) | Field::DimensionTolerance(slots, _) => {
            let n = f.to_metres(web_number(text));
            let empty = kentos_interaction::trim_white(text).is_empty();
            if !(empty || n.is_finite()) {
                return Vec::new();
            }
            let base = model
                .get(slots[0])
                .and_then(|e| match e {
                    Entity::Dimension(d) => d.look.options.as_deref().cloned(),
                    _ => None,
                })
                .unwrap_or_default();
            let mut options = base;
            match field {
                Field::DimensionRound(_) => options.round = (!empty && n > 0.0).then_some(n),
                Field::DimensionTolerance(_, upper) => {
                    let Some(t) = options.tolerance.as_mut() else {
                        return Vec::new();
                    };
                    let v = if empty { 0.0 } else { n };
                    if *upper {
                        t.upper = v;
                    } else {
                        t.lower = Some(v);
                    }
                }
                _ => {}
            }
            let options = (!options.is_empty()).then_some(options);
            return properties::edit_dimensions(model, slots, |uids| {
                kentos_commands::DimensionEdit::Options { uids, options }
            });
        }
        // Fark (docs/adr/0721 §2): the Kots' offset from the level they share; emptied or 0, none.
        Field::DimensionLevelOffset(slots) => {
            let id = slots.iter().find_map(|s| match model.get(*s) {
                Some(Entity::Dimension(d)) => d.level.as_ref().map(|l| l.id.clone()),
                _ => None,
            });
            let Some(id) = id else {
                return Vec::new();
            };
            // A length with its unit kept (−2 cm), else in the drawing's unit.
            let typed = kentos_interaction::trim_white(text);
            let n = if typed.is_empty() {
                Some(0.0)
            } else {
                length(typed)
            };
            let Some(n) =
                n.filter(|n| n.is_finite() && n.abs() <= kentos_commands::MAX_LEVEL_OFFSET)
            else {
                return vec![
                    "Farkı metre olarak bir sayıyla yazın (−0.02 gibi); en çok 1000 m.".into(),
                ];
            };
            let level = kentos_commands::DimensionLevel {
                id,
                offset: (n != 0.0).then_some(n),
            };
            return properties::edit_dimensions(model, slots, |uids| {
                kentos_commands::DimensionEdit::Level {
                    uids,
                    level: Some(level),
                }
            });
        }
        // A slope's and a Kot's elevations: a length with its unit kept in CAD (docs/adr/0721 §2).
        Field::DimensionZa(slots) | Field::DimensionZb(slots) => {
            let Some(n) = length(kentos_interaction::trim_white(text)).filter(|n| n.is_finite())
            else {
                return Vec::new();
            };
            let second = matches!(field, Field::DimensionZb(_));
            return properties::change_dimensions(model, slots, |d| {
                let z = if second { d.zb } else { d.za };
                (z != Some(n)).then(|| {
                    let mut d = d.clone();
                    *(if second { &mut d.zb } else { &mut d.za }) = Some(n);
                    d
                })
            });
        }
        Field::LeaderArrowSize(slots) => {
            let n = web_number(text);
            if !kentos_commands::leader_arrow_holds(n) {
                return Vec::new();
            }
            let size = (n != 1.0).then_some(n);
            return properties::change_leaders(model, slots, |l| {
                (l.arrow_size.unwrap_or(1.0) != n).then(|| LeaderEntity {
                    arrow_size: size,
                    ..l.clone()
                })
            });
        }
        Field::LeaderTurn(slots) => {
            let n = web_number(text);
            if !n.is_finite() {
                return Vec::new();
            }
            let turn = ((n % 360.0) + 360.0) % 360.0;
            return properties::change_leaders(model, slots, |l| {
                (l.rotation != turn).then(|| LeaderEntity {
                    rotation: turn,
                    ..l.clone()
                })
            });
        }
        _ => {}
    }
    if let Field::Attributes(slots, key) = field {
        // A bound zoning sign's values are its decision area's: the change goes there (docs/adr/9378).
        let slots = &read_from(model, slots);
        let mut input = set_input(model, slots, PropertiesOperation::Attributes);
        input.attrs = Some(BTreeMap::from([(key.clone(), Some(text.to_owned()))]));
        return properties::set_properties(model, input);
    }
    if let Field::Parameter(slot, name) = field {
        let Some(Entity::Insert(i)) = model.get(*slot) else {
            return Vec::new();
        };
        let Some(block) = model.block(i.block) else {
            return Vec::new();
        };
        let Some(p) = block
            .dynamic
            .as_ref()
            .and_then(|d| d.parameters.iter().find(|p| p.name() == name))
        else {
            return Vec::new();
        };
        let factor = kentos_native_application::blocks_insert::unit_factor(model, block);
        let Some(value) = rows::params::typed(p, text, f, factor) else {
            return vec![format!(
                "“{name}” için {} yazın.",
                match p {
                    kentos_commands::BlockParameter::Angle { .. } => {
                        format!("{} biriminde bir açı", f.angle_unit_label())
                    }
                    kentos_commands::BlockParameter::Linear { .. } => format!(
                        "{} biriminde bir uzunluk (ör. 900 mm)",
                        f.length_unit_label()
                    ),
                    _ => format!(
                        "yerel X, Y olarak iki uzunluk ({}; ör. 900 mm, 250 mm)",
                        f.length_unit_label()
                    ),
                }
            )];
        };
        return properties::set_parameters(
            model,
            *slot,
            Some(BTreeMap::from([(name.clone(), value)])),
            None,
        );
    }
    if let Field::Attribute(slot, key) = field {
        // A bound zoning sign's values are its decision area's: the change goes there (docs/adr/9378).
        let slot = &read_from(model, std::slice::from_ref(slot))
            .first()
            .copied()
            .unwrap_or(*slot);
        let Some(base) = model.get(*slot).map(Entity::base) else {
            return Vec::new();
        };
        // Keep the drawn number in step with the Ada and Parsel attribute, and a point's name with the attribute that
        // mirrors it (Nokta, Ad: its name's text follows, docs/adr/9314), in the same step.
        let follows = matches!(key.as_str(), "Parsel" | "Ada" | "Nokta" | "Ad")
            && base.label.is_some()
            && base.label.as_ref() == base.attrs.get(key);
        let mut input = set_input(model, &[*slot], PropertiesOperation::Attributes);
        input.attrs = Some(BTreeMap::from([(key.clone(), Some(text.to_owned()))]));
        input.label = follows.then(|| Some(text.to_owned()));
        return properties::set_properties(model, input);
    }
    let n = web_number(text);
    let finite = n.is_finite();
    let slot = match field {
        Field::PointX(s)
        | Field::PointY(s)
        | Field::Geometry(s, _)
        | Field::DimensionOffset(s)
        | Field::DimensionHeight(s)
        | Field::DimensionText(s)
        | Field::HatchAngle(s)
        | Field::HatchSpacing(s)
        | Field::HatchScale(s)
        | Field::Text(s)
        | Field::TextHeight(s)
        | Field::TextAngle(s)
        | Field::InsertX(s)
        | Field::InsertY(s)
        | Field::InsertScale(s)
        | Field::InsertYScale(s)
        | Field::InsertTurn(s)
        | Field::ImageX(s)
        | Field::ImageY(s)
        | Field::ImageWidth(s)
        | Field::ImageHeight(s)
        | Field::ImageTurn(s)
        | Field::ImageClear(s)
        | Field::Attribute(s, _) => *s,
        // Taken above; a data layer's row is the window's (`App::properties_event`).
        Field::WallWidth(_)
        | Field::WallOffset(_)
        | Field::WallHeight(_)
        | Field::CurtainSpacing(_)
        | Field::CurtainRows(_)
        | Field::CurtainFrame(_)
        | Field::CurtainPanel(_)
        | Field::CurtainFrames(_)
        | Field::OpeningWidth(_)
        | Field::OpeningAt(_)
        | Field::OpeningSwing(_)
        | Field::OpeningFrame(_)
        | Field::OpeningSill(_)
        | Field::OpeningHead(_)
        | Field::OpeningDepth(_)
        | Field::OpeningInset(_)
        | Field::OpeningNumber(_)
        | Field::OpeningBuild(..)
        | Field::SpaceNumber(_)
        | Field::SpaceName(_)
        | Field::SpaceUsage(_)
        | Field::SpaceEmsalBasis(_)
        | Field::SpaceHeight(_)
        | Field::SpaceFloorOffset(_)
        | Field::SpaceSuspended(_)
        | Field::SpaceFloor(_)
        | Field::SpaceWall(_)
        | Field::SpaceCeiling(_)
        | Field::SpaceBase(_)
        | Field::SpaceSill(_)
        | Field::SpaceStair(_)
        | Field::SpaceRailing(_)
        | Field::SlabThickness(_)
        | Field::SlabOffset(_)
        | Field::SlabEdgeWidth(_)
        | Field::SlabLayer(..)
        | Field::SlabMaterial(_)
        | Field::SlabSlope(_)
        | Field::SlabSlopeDirection(_)
        | Field::SlabCoveringName(_)
        | Field::Arch(..)
        | Field::Elevation(..)
        | Field::PolylineWidth(_)
        | Field::Elevations(_)
        | Field::TextWidth(_)
        | Field::TextHeights(_)
        | Field::TextBox(_)
        | Field::AnnotativeScales(_)
        | Field::TextSpacing(_)
        | Field::TextIndent(_)
        | Field::TextLeftIndent(_)
        | Field::TextTabs(_)
        | Field::TextColumns(_)
        | Field::TextColumnHeight(_)
        | Field::TextColumnGap(_)
        | Field::LeaderNote(_)
        | Field::LeaderHeight(_)
        | Field::LeaderTurn(_)
        | Field::LeaderArrowSize(_)
        | Field::Attributes(..)
        | Field::Parameter(..)
        | Field::DimensionZa(_)
        | Field::DimensionZb(_)
        | Field::DimensionRound(_)
        | Field::DimensionTolerance(..)
        | Field::DimensionLevelOffset(_) => return Vec::new(),
        Field::DimensionSetGap(_) | Field::DimensionSetScales(_) | Field::CaseworkDepth(_) => {
            return Vec::new();
        }
    };
    let Some(mut e) = model.get(slot).cloned() else {
        return Vec::new();
    };
    let taken = match (field, &mut e) {
        (Field::PointX(_), Entity::Point(p)) if finite => {
            p.p.x = f.to_metres(n);
            true
        }
        (Field::PointY(_), Entity::Point(p)) if finite => {
            p.p.y = f.to_metres(n);
            true
        }
        (Field::DimensionOffset(_), Entity::Dimension(d)) if finite => {
            d.offset = f.to_metres(n);
            true
        }
        (Field::DimensionHeight(_), Entity::Dimension(d)) if finite && n > 0.0 => {
            d.height = f.to_metres(n);
            true
        }
        (Field::DimensionText(_), Entity::Dimension(d)) => {
            let own = kentos_interaction::trim_white(text);
            d.text = (!own.is_empty()).then(|| own.to_owned());
            true
        }
        (Field::HatchAngle(_), Entity::Hatch(h)) if finite => {
            h.pattern.angle = n;
            true
        }
        (Field::HatchSpacing(_), Entity::Hatch(h)) if finite && n > 0.0 => {
            h.pattern.spacing = f.to_metres(n);
            true
        }
        // The pattern's paper scale: its millimetres n × N / 1000 metres each (docs/adr/0186 §7).
        (Field::HatchScale(_), Entity::Hatch(h))
            if finite && n > 0.0 && h.pattern.scale.is_some() =>
        {
            h.pattern.scale = Some(n * model.settings().plot_scale / 1000.0);
            true
        }

        // Trimmed, as the in-place editor stores it; an empty text is not taken.
        (Field::Text(_), Entity::Text(t)) => {
            let body = kentos_interaction::trim_white(text);
            if body.is_empty() {
                false
            } else {
                t.text = body.to_owned();
                true
            }
        }
        (Field::TextHeight(_), Entity::Text(t)) if finite && n > 0.0 => {
            t.height = f.to_metres(n);
            true
        }
        (Field::TextAngle(_), Entity::Text(t)) if finite => {
            t.rotation = ((n % 360.0) + 360.0) % 360.0;
            true
        }
        // A table's text height and turn (docs/adr/0184 §6): its cells keep their sizes.
        (Field::TextHeight(_), Entity::Table(t)) if finite && n > 0.0 => {
            t.height = f.to_metres(n);
            true
        }
        (Field::TextAngle(_), Entity::Table(t)) if finite => {
            t.rotation = ((n % 360.0) + 360.0) % 360.0;
            true
        }
        (Field::InsertX(_), Entity::Insert(i)) if finite => {
            i.p.x = f.to_metres(n);
            true
        }
        (Field::InsertY(_), Entity::Insert(i)) if finite => {
            i.p.y = f.to_metres(n);
            true
        }
        // Ölçek sets both factors of a uniform insert; X ölçeği the x one alone (docs/adr/0315 §3).
        (Field::InsertScale(_), Entity::Insert(i)) if finite && n > 0.0 => {
            i.scale = n;
            i.y_scale = i.y_scale.filter(|y| *y != n);
            true
        }
        (Field::InsertYScale(_), Entity::Insert(i)) if finite && n > 0.0 => {
            i.y_scale = (n != i.scale).then_some(n);
            true
        }
        (Field::InsertTurn(_), Entity::Insert(i)) if finite => {
            i.rotation = kentos_commands::blocks::turn_of(n);
            true
        }
        // A picture keeps its shape: its width sets its height and the other way round (docs/adr/0192 §4).
        (Field::ImageX(_), Entity::Image(i)) if finite => {
            i.image.p.x = f.to_metres(n);
            true
        }
        (Field::ImageY(_), Entity::Image(i)) if finite => {
            i.image.p.y = f.to_metres(n);
            true
        }
        (Field::ImageWidth(_), Entity::Image(i)) if finite && n > 0.0 => {
            let k = f.to_metres(n) / i.image.width;
            i.image.width *= k;
            i.image.height *= k;
            true
        }
        (Field::ImageHeight(_), Entity::Image(i)) if finite && n > 0.0 => {
            let k = f.to_metres(n) / i.image.height;
            i.image.width *= k;
            i.image.height *= k;
            true
        }
        (Field::ImageTurn(_), Entity::Image(i)) if finite => {
            i.image.rotation = kentos_commands::blocks::turn_of(n);
            true
        }
        (Field::ImageClear(_), Entity::Image(i)) if finite && (0.0..=90.0).contains(&n) => {
            i.image.opacity = (n > 0.0).then(|| 1.0 - n / 100.0);
            true
        }
        _ => false,
    };
    if !taken {
        return Vec::new();
    }
    properties::set_geometry(model, slot, &e)
}

/// The objects whose attributes `slots` show: a point whose symbol reads another object (a bound zoning sign,
/// docs/adr/9378) shows that object's, each once, in order; any other itself.
fn read_from(
    model: &kentos_domain::Document,
    slots: &[kentos_domain::Slot],
) -> Vec<kentos_domain::Slot> {
    let mut out: Vec<kentos_domain::Slot> = Vec::with_capacity(slots.len());
    for slot in slots {
        let target = model
            .get(*slot)
            .and_then(|e| e.base().look.symbol_of)
            .and_then(|of| model.slot_of(kentos_domain::Uuid::from_bytes(of.0)))
            .unwrap_or(*slot);
        if !out.contains(&target) {
            out.push(target);
        }
    }
    out
}
