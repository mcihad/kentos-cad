//! The resolved edit checked (edit.rs re-exports it).

use super::*;

pub(super) fn check_resolved(doc: &Document, input: &EntitiesEdit) -> Result<Checked, Stop> {
    if input.changes.is_empty() {
        return Err(Stop::failed(error(
            codes::NO_CHANGES,
            "Yapılacak değişiklik verilmedi. En az bir değişiklik verin.".into(),
            Some("changes".into()),
        )));
    }
    for (i, change) in input.changes.iter().enumerate() {
        let (uid, field) = named(change);
        if !checks::is_uid_text(uid) {
            return Err(Stop::failed(error(
                codes::INVALID_UID,
                format!(
                    "“{uid}” geçerli bir nesne kimliği değil; kimlik küçük harfli, tireli bir UUID'dir (01925f3e-7c1a-7d2b-9e4f-0a1b2c3d4e5f gibi). Kimliği nesneyi oluşturan komutun çıktısından ya da çizimden alın."
                ),
                Some(format!("changes[{i}].{field}")),
            )));
        }
    }
    for (i, change) in input.changes.iter().enumerate() {
        if let Some(g) = geometry_of(change) {
            check_geometry(g, "changes", i, "değişikliğin")?;
        }
        if let EntityEdit::Add { line_weight, .. } = change {
            checks::line_weight(*line_weight, &format!("changes[{i}].lineWeight"))?;
        }
    }
    checks::revision(doc, input.expected_revision.as_deref())?;
    // Every id names an object, in order.
    let mut found: Vec<(Slot, &Entity)> = Vec::with_capacity(input.changes.len());
    for (i, change) in input.changes.iter().enumerate() {
        let (uid, field) = named(change);
        let at = Uuid::parse_str(uid)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .and_then(|slot| Some((slot, doc.get(slot)?)));
        let Some(at) = at else {
            return Err(Stop::failed(error(
                codes::ENTITY_NOT_FOUND,
                format!(
                    "“{uid}” kimlikli nesne çizimde yok: silinmiş ya da başka bir çizimin olabilir. Var olan bir nesnenin kimliğini verin."
                ),
                Some(format!("changes[{i}].{field}")),
            )));
        };
        found.push(at);
    }
    // An object changes once: an `add` may come from one that changes.
    let mut targets = HashSet::new();
    for (i, change) in input.changes.iter().enumerate() {
        if matches!(change, EntityEdit::Add { .. }) {
            continue;
        }
        if !targets.insert(found[i].0) {
            let (uid, _) = named(change);
            return Err(Stop::failed(error(
                codes::REPEATED_ENTITY,
                format!(
                    "“{uid}” kimlikli nesne birden çok değişiklikte değişiyor. Bir nesneye tek değişiklik verin."
                ),
                Some(format!("changes[{i}].uid")),
            )));
        }
    }
    // Nothing on a locked layer is changed or copied from.
    let layers = doc.layers();
    for (i, change) in input.changes.iter().enumerate() {
        let layer = &found[i].1.base().layer_id;
        if layers.is_locked(layer) {
            let name = layers
                .get(layer)
                .map_or(layer.as_str(), |n| n.name.as_str());
            let (_, field) = named(change);
            return Err(Stop::failed(error(
                codes::LAYER_LOCKED,
                format!(
                    "“{name}” katmanı kilitli; üzerindeki nesne düzenlenemez. Kilidi Katmanlar panelinden açın."
                ),
                Some(format!("changes[{i}].{field}")),
            )));
        }
    }
    // Tabloyu düzenle and Tabloyu güncelle write tables over tables (docs/adr/0184 §6).
    if matches!(
        input.operation,
        EditOperation::Table | EditOperation::TableUpdate
    ) {
        for (i, change) in input.changes.iter().enumerate() {
            let table = matches!(
                change,
                EntityEdit::Update {
                    geometry: EntityGeometry::Table { .. },
                    ..
                }
            ) && matches!(found[i].1, Entity::Table(_));
            if !table {
                return Err(Stop::failed(error(
                    codes::NOT_A_TABLE,
                    "Tablonun düzenlemesi yalnız tabloları değiştirir: her değişiklik bir tablonun yeni hâli olmalı (update, tablo geometrisi).".into(),
                    Some(format!("changes[{i}]")),
                )));
            }
        }
    }
    // A new object's own layer: known, a layer, not locked (a block's object exploded, docs/adr/0144).
    for (i, change) in input.changes.iter().enumerate() {
        if let EntityEdit::Add {
            layer_id: Some(layer),
            ..
        } = change
        {
            checks::layer_at(doc, layer, &format!("changes[{i}].layerId"))?;
        }
    }
    check_blocks(
        doc,
        input
            .changes
            .iter()
            .enumerate()
            .filter_map(|(i, c)| Some((i, geometry_of(c)?))),
        "changes",
    )?;
    // A text's and a dimension's style is the project's (docs/adr/0183 §9).
    check_styles(
        doc,
        input
            .changes
            .iter()
            .enumerate()
            .filter_map(|(i, c)| Some((i, geometry_of(c)?))),
        "changes",
    )?;
    let mut checked = Checked {
        ellipse_axes: Vec::new(),
        changed: Vec::new(),
        created: Vec::new(),
        removed: Vec::new(),
        warnings: Vec::new(),
        lineage: Vec::new(),
    };
    // The routes' measures of the objects the edit names, for what it writes (docs/adr/0224 §2); nothing to carry
    // when none has one. Zs are not carried: the geometry has them (docs/adr/9407 §3).
    let measured: Vec<Elevated> = found
        .iter()
        .flat_map(|(_, e)| elevation::measure_paths(e))
        .filter(|p| elevation::elevated(std::slice::from_ref(p)))
        .collect();
    // The polylines' widths alike, by the core's own rules (docs/adr/0258 §2).
    let wide: Vec<Widened> = found
        .iter()
        .filter_map(|(_, e)| widths::source(e))
        .collect();
    let how = if input.operation == EditOperation::Offset {
        Carry::Offset
    } else {
        Carry::Along
    };
    // The object keeps its own vertices, moved (a grip, Esnet, a typed
    // coordinate), or Ötele's copy has one for each of its source's: a
    // vertex takes the Z and the measure of the one in its place. Any other
    // edit cuts or reshapes: its measures are carried by where its vertices
    // lie, its Zs are the geometry's.
    let by_place = matches!(
        input.operation,
        EditOperation::Grip
            | EditOperation::Stretch
            | EditOperation::Properties
            | EditOperation::Offset
            | EditOperation::EdgeShift
    );
    let (mut lost, mut lost_m) = (0, 0);
    // The polylines whose widths an edit could not carry, each once (Patlat's pieces are one's).
    let mut lost_w = std::collections::BTreeSet::new();
    // Deliği doldur's area takes its hole's Zs, if it has any, from the core: its area keeps its own
    // (docs/adr/0173 §5), and a hole without them loses none.
    let keeps = input.operation == EditOperation::HoleFill;
    // Kenar genişliği writes the widths it gives, none among them (docs/adr/0288).
    let edge_width = input.operation == EditOperation::EdgeWidth;
    // Zs written with the geometry are written as they are (an operation's, Kot ver, Öznitelikler, a script):
    // `entity_of` already holds them. A geometry without them is in plan (docs/adr/9407 decision 11): an edit that
    // moved the object's own vertices keeps each one's Z, any other writes it without and says so. No Z is pasted
    // on afterwards. Measures written with it are written as they are too (docs/adr/0224 §2). Kot ver's geometry
    // is its Zs, all of them, a kind in a plane's none too: Kotu kaldır loses nothing (decision 20).
    let given = input.operation == EditOperation::Elevation;
    let mut separator_error = None;
    let mut elevate = |mut entity: Entity, from: &Entity, geometry: &EntityGeometry| -> Entity {
        if !given
            && !written(geometry)
            && elevation::holds_z(from)
            && !(by_place && elevation::keep(&mut entity, from))
            && !keeps
        {
            lost += 1;
        }
        if !written_m(geometry) && !measured.is_empty() {
            let before = elevation::measure_paths(from);
            let same = if by_place { before.as_slice() } else { &[] };
            if !elevation::carry_measures(&mut entity, &measured, same, how)
                && elevation::elevated(&before)
            {
                lost_m += 1;
            }
        }
        // Widths written with the geometry are written as they are (Öznitelikler, a script).
        if !written_w(geometry) && !wide.is_empty() && !edge_width {
            let before = widths::source(from);
            // Extend keeps the edge's stored start/end widths, including at
            // its new endpoint. An endpoint past the source is not width zero.
            let same = if by_place || input.operation == EditOperation::Extend {
                before.as_ref()
            } else {
                None
            };
            if !widths::carry(&mut entity, &wide, same, how) && before.is_some() {
                lost_w.insert(from.base().id);
            }
        }
        match crate::geometry::carry_space_separator(from, entity) {
            Ok(entity) => entity,
            Err(why) => {
                separator_error = Some(why);
                from.clone()
            }
        }
    };
    // An object written with vertices with Zs and vertices without is settled as the input chooses, or the edit asks
    // (docs/adr/9407 §4). Not when what it is made of mixed them already (data written before the rule, §6: the
    // drawing's check and Kot ver settle it): the object it comes from, or one the edit takes away, as a join takes its
    // other objects into the first. Patlat's pieces of a block are its definition's objects as they are: none is asked.
    let level = doc.settings().working_elevation();
    let mut mixing = crate::mixed_dimensions::Mixing::default();
    let joined_mixed = input
        .changes
        .iter()
        .zip(&found)
        .any(|(change, (_, e))| matches!(change, EntityEdit::Remove { .. }) && e.mixes_z());
    let mut settle = |mut entity: Entity, from: &Entity, uid: &str| -> Entity {
        if !joined_mixed
            && !matches!(from, Entity::Insert(_))
            && entity.mixes_z()
            && !from.mixes_z()
        {
            mixing.object(
                &mut entity,
                Some(uid.to_owned()),
                input.mixed_dimensions,
                level,
            );
        }
        entity
    };
    // Kır's pieces and Birleştir's joined object keep their look and symbol too (docs/adr/0296).
    let whole = matches!(
        input.operation,
        EditOperation::Break | EditOperation::Join | EditOperation::Reverse
    );
    // What the field policies read (docs/adr/0419): the pieces that carry their object's data (an
    // update, a kept-data replacement or new piece) with their object, and the removed objects.
    let mut pieces: Vec<(Piece, Slot)> = Vec::new();
    let mut gone: Vec<(Slot, std::collections::BTreeMap<String, String>)> = Vec::new();
    let mut before: std::collections::HashMap<Slot, std::collections::BTreeMap<String, String>> =
        std::collections::HashMap::new();
    for (change, (slot, entity)) in input.changes.iter().zip(found) {
        let base = entity.base();
        before.entry(slot).or_insert_with(|| base.attrs.clone());
        match change {
            EntityEdit::Update { .. } => pieces.push((Piece::Changed(checked.changed.len()), slot)),
            EntityEdit::Replace { keep_data, .. } if keep_data.unwrap_or(false) => {
                pieces.push((Piece::Changed(checked.changed.len()), slot));
            }
            EntityEdit::Add { keep_data, .. } if keep_data.unwrap_or(false) => {
                pieces.push((Piece::Created(checked.created.len()), slot));
            }
            EntityEdit::Remove { .. } => gone.push((slot, base.attrs.clone())),
            _ => {}
        }
        match change {
            EntityEdit::Update { uid, geometry } => {
                let mut next = entity_of(geometry, base.clone());
                // Placement geometry does not carry the instance's local data. A grip/property update of
                // the same definition must retain it; changing the definition uses its own replacement policy.
                if let (Entity::Insert(was), Entity::Insert(now)) = (entity, &mut next) {
                    if was.block == now.block {
                        now.attribute_places = was.attribute_places.clone();
                        now.parameters = was.parameters.clone();
                        now.clipping = was.clipping.clone();
                    }
                    now.arch = was.arch.clone();
                }
                // A text keeps its link (docs/adr/0175 §4); the document breaks
                // it when the text's place, text, height, turn or alignment changed.
                if let (Entity::Text(was), Entity::Text(now)) = (entity, &mut next) {
                    now.label_of = was.label_of;
                    now.label_scale = was.label_scale;
                    // It keeps its layout when the edit gives none (docs/adr/0324 §3); an empty one takes it away.
                    if let EntityGeometry::Text { layout: None, .. } = geometry {
                        now.paragraph.layout = was.paragraph.layout.clone();
                    }
                    // Its fields (docs/adr/0325 §2): the document keeps those the edit's letters did not touch.
                    now.paragraph.fields = was.paragraph.fields.clone();
                }
                // A leader keeps its tips' references, content blocks and style (docs/adr/0326); its arms when the edit
                // gives none, else each arm kept keeps what its tip follows.
                if let (Entity::Leader(was), Entity::Leader(now)) = (entity, &mut next) {
                    now.tip = was.tip.clone();
                    now.blocks = was.blocks.clone();
                    now.leader_style = was.leader_style.clone();
                    match geometry {
                        EntityGeometry::Leader { arms: None, .. } => now.arms = was.arms.clone(),
                        _ => {
                            for (arm, old) in now.arms.iter_mut().zip(&was.arms) {
                                arm.tip = old.tip.clone();
                            }
                        }
                    }
                }
                // A table keeps its cells' styles, formulas and fields when the edit gives none (docs/adr/0327), clipped
                // to its new rows and columns; a linked file's data when the edit's source names the same file.
                if let (Entity::Table(was), Entity::Table(now)) = (entity, &mut next) {
                    if let EntityGeometry::Table {
                        styles,
                        formulas,
                        fields,
                        table_style,
                        ..
                    } = geometry
                    {
                        if styles.is_none() {
                            now.styles = was.styles.clone();
                        }
                        // Its table style too (docs/adr/1127 §3); null takes it away.
                        if table_style.is_none() {
                            now.table_style = was.table_style.clone();
                        }
                        if formulas.is_none() {
                            now.formulas = was.formulas.clone();
                        }
                        if fields.is_none() {
                            now.fields = was.fields.clone();
                        }
                    }
                    let (n, m) = (now.rows.len(), now.columns.len());
                    now.clip_to(n, m);
                }
                // A dimension keeps its references when the edit names none (docs/adr/0249 §3): the
                // document lets a point go when the edit moved it, its object unchanged.
                if let (Entity::Dimension(was), Entity::Dimension(now)) = (entity, &mut next)
                    && now.refs.is_none()
                {
                    now.refs = was.refs.clone();
                }
                // A Kot keeps its level when the edit names none (docs/adr/0721 §2), an elevation mark still.
                if let (Entity::Dimension(was), Entity::Dimension(now)) = (entity, &mut next)
                    && now.level.is_none()
                    && now.style == Some(kentos_commands::DimensionStyle::Elevation)
                {
                    now.level = was.level.clone();
                }
                // An annotation keeps its scales (docs/adr/0323 §4): cad.annotations.scales changes them,
                // and one that cannot be annotative any more (a text given a curve) has none.
                if let Some(scales) = kentos_commands::annotative_of(entity)
                    && std::mem::discriminant(entity) == std::mem::discriminant(&next)
                    && kentos_commands::why_not_annotative(&next).is_none()
                    && let Some(field) = kentos_commands::annotative_field(&mut next)
                    && field.is_none()
                {
                    *field = Some(Box::new(scales.clone()));
                }
                checked.changed.push(Changed {
                    slot,
                    uid: uid.clone(),
                    entity: settle(elevate(next, entity, geometry), entity, uid),
                });
            }
            EntityEdit::Replace {
                uid,
                geometry,
                keep_data,
            } => checked.changed.push(Changed {
                slot,
                uid: uid.clone(),
                entity: settle(
                    elevate(
                        entity_of(
                            geometry,
                            inherited(base, slot.0, keep_data.unwrap_or(false), whole),
                        ),
                        entity,
                        geometry,
                    ),
                    entity,
                    uid,
                ),
            }),
            EntityEdit::Add {
                geometry,
                keep_data,
                layer_id,
                color,
                line_weight,
                attrs,
                label,
                ..
            } => {
                // What is given is the new object's own; the rest comes from `from` (docs/adr/0144).
                let mut own = inherited(base, 0, keep_data.unwrap_or(false), whole);
                if let Some(layer) = layer_id {
                    own.layer_id = layer.clone();
                }
                if let Some(color) = color {
                    own.color = Some(color.clone());
                }
                if let Some(weight) = line_weight {
                    own.line_weight = Some(*weight);
                }
                if let Some(attrs) = attrs {
                    own.attrs = attrs.clone();
                }
                if let Some(label) = label {
                    own.label = Some(label.clone());
                }
                let made = elevate(entity_of(geometry, own), entity, geometry);
                checked.created.push(settle(made, entity, named(change).0));
            }
            EntityEdit::Remove { uid } => checked.removed.push((slot, uid.clone())),
            EntityEdit::EllipseAxis { .. } => {
                return Err(Stop::failed(error(
                    codes::EDIT_NOT_APPLICABLE,
                    "Elips eksen isteği çözülemedi.".into(),
                    None,
                )));
            }
        }
    }
    if let Some(why) = separator_error {
        return Err(Stop::failed(error(
            codes::INVALID_SPACE_SEPARATOR,
            why,
            Some("changes".into()),
        )));
    }
    follow_policies(doc, input.operation, &mut checked, &pieces, &gone, &before);
    checked.lineage = lineage_of(doc, input.operation, &checked, &pieces, &gone);
    if lost > 0 {
        checked.warnings.push(CommandWarning {
            code: codes::ELEVATION_LOST.into(),
            message: format!("{lost} nesnenin kotu bu işlemde korunmadı."),
            path: Some("changes".into()),
        });
    }
    if lost_m > 0 {
        checked.warnings.push(CommandWarning {
            code: codes::MEASURE_LOST.into(),
            message: format!("{lost_m} nesnenin ölçüleri (M) bu işlemde korunmadı."),
            path: Some("changes".into()),
        });
    }
    if !lost_w.is_empty() {
        checked.warnings.push(CommandWarning {
            code: codes::WIDTHS_LOST.into(),
            message: format!(
                "{} çoklu çizginin genişliği bu işlemde korunmadı.",
                lost_w.len()
            ),
            path: Some("changes".into()),
        });
    }
    // The wildcard find/replace and property/style UI use this command rather
    // than cad.texts.edit. They must refuse the same unsupported explicit
    // Unicode result before the first write. Imports may retain bad source
    // content for inspection; this does not silently convert legacy text.
    if matches!(
        input.operation,
        EditOperation::ReplaceText | EditOperation::Properties
    ) {
        for change in &checked.changed {
            if let Entity::Text(t) = &change.entity {
                crate::texts_edit::profile_ready(doc, t)?;
            }
        }
    }
    // Last: every other refusal is the input's own fault, this one only the user can answer.
    mixing.refusal(level)?;
    checked.warnings.extend(mixing.warning());
    Ok(checked)
}

/// Where a piece of an edit is written: an object changed in place or a new one.
#[derive(Clone, Copy)]
pub(super) enum Piece {
    Changed(usize),
    Created(usize),
}
