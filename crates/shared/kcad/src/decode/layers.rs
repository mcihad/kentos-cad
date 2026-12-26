//! The layer tree read back: layers with their fields, choices, snapping and styles, and a point style.

use super::*;

// ── The layer tree (§6.5) ───────────────────────────────────────────────

pub(super) fn layer(r: &mut Reader<'_>, has: Features) -> Result<LayerNode, KcadError> {
    let (mut id, mut name, mut kind, mut style) = (None, None, None, None);
    let (mut locked, mut visible, mut children, mut expanded) = (None, None, None, None);
    let (mut snap, mut fields) = (None, None);
    let (mut plot, mut frozen) = (None, None);
    let (mut description, mut viewport_frozen) = (None, None);
    let mut derivation: Option<kentos_contracts::LayerDerivation> = None;
    let mut geometry: Option<kentos_contracts::LayerGeometry> = None;
    map(r, |r, key| {
        match key {
            "id" => id = Some(text(r)?),
            "name" => name = Some(text(r)?),
            "frozen" if has.frozen => {
                if !r.bool()? {
                    return Err(r.fail(
                        Code::BadValue,
                        "frozen yalnız true yazılır; çözülmüş katmanda alan yoktur",
                    ));
                }
                frozen = Some(true);
            }
            // The extension `kentos.layer-properties` (docs/adr/9507 §7).
            "description" if has.layer_properties => {
                let at = r.position();
                let words = text(r)?;
                if let Some(problem) = kentos_contracts::layer_description_problem(&words) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                description = Some(words);
            }
            "viewportFrozen" if has.layer_properties => {
                only_true(r, "viewportFrozen")?;
                viewport_frozen = Some(true);
            }
            // Schema 102 (docs/adr/0622 §5): what the layer holds.
            "geometry" if has.layer_geometry => {
                let at = r.position();
                geometry = Some(match text(r)?.as_str() {
                    "point" => kentos_contracts::LayerGeometry::Point,
                    "line" => kentos_contracts::LayerGeometry::Line,
                    "area" => kentos_contracts::LayerGeometry::Area,
                    "annotation" => kentos_contracts::LayerGeometry::Annotation,
                    other => {
                        return Err(r.fail_at(
                            Code::BadValue,
                            at,
                            &format!(
                                "katmanın türü “{other}” değil: point, line, area ya da annotation"
                            ),
                        ));
                    }
                });
            }
            "derivation" if has.derivations => {
                let at = r.position();
                let value = r.opaque()?;
                let read: kentos_contracts::LayerDerivation = serde_json::from_value(value.clone())
                    .map_err(|e| {
                        let words = e.to_string();
                        let code = if words.contains("unknown field") {
                            Code::UnknownField
                        } else {
                            Code::BadValue
                        };
                        r.fail_at(code, at, &format!("türetim kaydı okunamadı: {words}"))
                    })?;
                if serde_json::to_value(&read).ok().as_ref() != Some(&value) {
                    return Err(r.fail_at(
                        Code::BadValue,
                        at,
                        "türetim kaydı yazıcının biçiminde değil (boş bir alan yazılmış)",
                    ));
                }
                if let Some(problem) = kentos_contracts::derivation_problem(&read) {
                    return Err(r.fail_at(Code::BadValue, at, &problem));
                }
                derivation = Some(read);
            }
            "plot" if has.look => {
                if r.bool()? {
                    return Err(r.fail(
                        Code::BadValue,
                        "plot yalnız false yazılır; yazdırılan katmanda alan yoktur",
                    ));
                }
                plot = Some(false);
            }
            "snap" if has.layer_snap => snap = Some(layer_snap(r)?),
            "fields" if has.layer_fields => {
                fields = Some(layer_fields(
                    r,
                    has.field_rules,
                    has.field_kinds,
                    has.withheld_fields,
                )?)
            }
            "type" => {
                kind = Some(named(
                    r,
                    &[
                        ("group", LayerNodeType::Group),
                        ("layer", LayerNodeType::Layer),
                    ],
                )?)
            }
            "style" => style = Some(layer_style(r, has)?),
            "locked" => locked = Some(r.bool()?),
            "visible" => visible = Some(r.bool()?),
            "children" => children = Some(list(r, |r, _| layer(r, has))?),
            "expanded" => expanded = Some(r.bool()?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    if geometry.is_some() && kind == Some(LayerNodeType::Group) {
        return Err(r.fail(
            Code::BadValue,
            "grubun türü olmaz; nokta, çizgi, alan ya da açıklama yalnız katmanın türüdür",
        ));
    }
    if derivation.is_some() && kind == Some(LayerNodeType::Group) {
        return Err(r.fail(
            Code::BadValue,
            "grubun türetim kaydı olmaz; yalnız katmanın olur",
        ));
    }
    Ok(LayerNode {
        viewport_frozen,
        description,
        derivation,
        geometry,
        plot,
        frozen,
        id: required(r, id, "id")?,
        name: required(r, name, "name")?,
        kind: required(r, kind, "type")?,
        visible: required(r, visible, "visible")?,
        locked: required(r, locked, "locked")?,
        expanded: required(r, expanded, "expanded")?,
        style: required(r, style, "style")?,
        children: required(r, children, "children")?,
        snap: match (snap, kind) {
            (Some(_), Some(LayerNodeType::Group)) => {
                return Err(r.fail(
                    Code::BadValue,
                    "grubun keneti olmaz; kenet yalnız katmanındır",
                ));
            }
            (snap, _) => snap,
        },
        fields: match (fields, kind) {
            (Some(_), Some(LayerNodeType::Group)) => {
                return Err(r.fail(
                    Code::BadValue,
                    "grubun alanları olmaz; alanlar yalnız katmanındır",
                ));
            }
            (fields, _) => fields.unwrap_or_default(),
        },
    })
}

/// Schema 26's fields of a layer, checked whole
/// (`layer_fields_problem`): a list that is not empty, each field by its
/// kind's rules, no name twice.
pub(super) fn layer_fields(
    r: &mut Reader<'_>,
    ids: bool,
    wide: bool,
    withheld: bool,
) -> Result<Vec<LayerField>, KcadError> {
    let at = r.position();
    let all = list(r, |r, _| layer_field(r, ids, wide, withheld))?;
    match layer_fields_problem(&all) {
        Some(problem) => Err(r.fail_at(Code::BadValue, at, &problem)),
        None => Ok(all),
    }
}

/// A layer's field; `ids`: schema 72's stable `id` is read.
pub(super) fn layer_field(
    r: &mut Reader<'_>,
    ids: bool,
    wide: bool,
    withholds: bool,
) -> Result<LayerField, KcadError> {
    let mut id = None;
    let mut withheld = None;
    let (mut name, mut kind, mut alias, mut length, mut scale) = (None, None, None, None, None);
    let (mut min, mut max, mut values, mut default, mut must) = (None, None, None, None, None);
    let mut many = None;
    let (mut min_out, mut max_out, mut unit) = (None, None, None);
    let count = |r: &mut Reader<'_>| r.uint(u64::from(u32::MAX)).map(|n| n as u32);
    map(r, |r, key| {
        match key {
            "id" if ids => id = Some(text(r)?),
            "max" => max = Some(text(r)?),
            "min" => min = Some(text(r)?),
            // A date and time and a time of day are schema 72's, the kinds of docs/adr/0629 §2
            // schema 104's.
            "kind" => {
                let kinds: Vec<(&str, LayerFieldKind)> = LayerFieldKind::ALL
                    .into_iter()
                    .filter(|k| {
                        (ids || !matches!(k, LayerFieldKind::DateTime | LayerFieldKind::Time))
                            && (wide || !k.is_wide())
                    })
                    .map(|k| (k.name(), k))
                    .collect();
                kind = Some(named(r, &kinds)?)
            }
            "name" => name = Some(text(r)?),
            "alias" => alias = Some(text(r)?),
            "scale" => scale = Some(count(r)?),
            "length" => length = Some(count(r)?),
            "values" => values = Some(list(r, |r, _| field_choice(r, ids))?),
            "default" => default = Some(text(r)?),
            "required" => must = Some(r.bool()?),
            "multiple" if ids => many = Some(r.bool()?),
            // Schema 72: the range's left-out ends, the unit.
            "minExclusive" if ids => min_out = Some(r.bool()?),
            "maxExclusive" if ids => max_out = Some(r.bool()?),
            "unit" if ids => unit = Some(text(r)?),
            // Schema 107: its values do not leave the drawing.
            "withheld" if withholds => withheld = Some(r.bool()?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    if must == Some(false) || many == Some(false) {
        return Err(r.fail(
            Code::BadValue,
            "required ve multiple yalnız true yazılır; değilse yazılmaz",
        ));
    }
    if min_out == Some(false) || max_out == Some(false) {
        return Err(r.fail(
            Code::BadValue,
            "minExclusive ve maxExclusive yalnız true yazılır; değilse yazılmaz",
        ));
    }
    if withheld == Some(false) {
        return Err(r.fail(
            Code::BadValue,
            "withheld yalnız true yazılır; değilse yazılmaz",
        ));
    }
    Ok(LayerField {
        withheld: withheld == Some(true),
        id,
        name: required(r, name, "name")?,
        alias,
        kind: required(r, kind, "kind")?,
        length,
        scale,
        min,
        max,
        values,
        required: must == Some(true),
        default,
        multiple: many == Some(true),
        min_exclusive: min_out == Some(true),
        max_exclusive: max_out == Some(true),
        unit,
    })
}

/// A value of a field's list; `later`: schema 72's `retired` is read.
pub(super) fn field_choice(r: &mut Reader<'_>, later: bool) -> Result<FieldChoice, KcadError> {
    let (mut code, mut label, mut retired) = (None, None, None);
    let mut description = None;
    map(r, |r, key| {
        match key {
            "code" => code = Some(text(r)?),
            "label" => label = Some(text(r)?),
            "retired" if later => retired = Some(r.bool()?),
            // Schema 72: what it means.
            "description" if later => description = Some(text(r)?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    if retired == Some(false) {
        return Err(r.fail(
            Code::BadValue,
            "retired yalnız true yazılır; değilse yazılmaz",
        ));
    }
    Ok(FieldChoice {
        code: required(r, code, "code")?,
        label: required(r, label, "label")?,
        retired: retired == Some(true),
        description,
    })
}

/// A layer's own snapping (docs/adr/0163 §4): `off` (true only) or `kinds`.
pub(super) fn layer_snap(r: &mut Reader<'_>) -> Result<LayerSnap, KcadError> {
    let mut snap = LayerSnap::default();
    let mut off = None;
    map(r, |r, key| {
        match key {
            "off" => off = Some(r.bool()?),
            "kinds" => snap.kinds = Some(list(r, |r, _| text(r))?),
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    if off == Some(false) {
        return Err(r.fail(
            Code::BadValue,
            "off yalnız true yazılır; kenet kapalı değilse alan yazılmaz",
        ));
    }
    snap.off = off == Some(true);
    match snap.problem() {
        Some(problem) => Err(r.fail(Code::BadValue, &problem)),
        None => Ok(snap),
    }
}

/// A line type by its name (a layer style's, a dimension's lines'; §6.4).
pub(crate) fn line_type_named(r: &mut Reader<'_>) -> Result<LineType, KcadError> {
    named(
        r,
        &[
            ("continuous", LineType::Continuous),
            ("dashed", LineType::Dashed),
            ("dashdot", LineType::Dashdot),
            ("dotted", LineType::Dotted),
        ],
    )
}

/// A mark written only as `true`.
pub(crate) fn only_true(r: &mut Reader<'_>, name: &str) -> Result<(), KcadError> {
    match r.bool()? {
        true => Ok(()),
        false => Err(r.fail(
            Code::BadValue,
            &format!("{name} yalnız true yazılır; yoksa alan da yoktur"),
        )),
    }
}

pub(super) fn layer_style(r: &mut Reader<'_>, has: Features) -> Result<LayerStyle, KcadError> {
    let (mut fill, mut color, mut point_) = (None, None, None);
    let mut pattern = None;
    let (mut transparency, mut default) = (None, false);
    let (mut line_type, mut line_weight, mut pick_interior) = (None, None, None);
    map(r, |r, key| {
        match key {
            "fill" => fill = Some(text(r)?),
            "color" => color = Some(text(r)?),
            "point" => point_ = Some(point_style(r)?),
            "lineType" => line_type = Some(line_type_named(r)?),
            "linePattern" if has.patterns => pattern = Some(text(r)?),
            "lineWeight" => line_weight = Some(r.float()?),
            "pickInterior" => pick_interior = Some(r.bool()?),
            "transparency" if has.layer_properties => transparency = Some(r.float()?),
            "lineWeightDefault" if has.layer_properties => {
                only_true(r, "lineWeightDefault")?;
                default = true;
            }
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    let style = LayerStyle {
        line_weight_default: default,
        transparency,
        line_pattern: pattern,
        color: required(r, color, "color")?,
        line_type: required(r, line_type, "lineType")?,
        line_weight: required(r, line_weight, "lineWeight")?,
        fill,
        point: point_,
        pick_interior,
    };
    match kentos_contracts::layer_style_problem(&style) {
        Some(problem) => Err(r.fail(Code::BadValue, &problem)),
        None => Ok(style),
    }
}

pub(super) fn point_style(r: &mut Reader<'_>) -> Result<PointStyle, KcadError> {
    let (mut size, mut symbol) = (None, None);
    map(r, |r, key| {
        match key {
            "size" => size = Some(r.float()?),
            "symbol" => {
                symbol = Some(named(
                    r,
                    &[
                        ("ring", PointSymbol::Ring),
                        ("cross", PointSymbol::Cross),
                        ("triangle", PointSymbol::Triangle),
                    ],
                )?)
            }
            _ => return Err(unknown(r)),
        }
        Ok(())
    })?;
    Ok(PointStyle {
        symbol: required(r, symbol, "symbol")?,
        size: required(r, size, "size")?,
    })
}
