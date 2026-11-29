//! The dimension and span rows a commit checks (changes.rs re-exports it).

use super::*;

/// Validate the persisted cache against the bounded final source graph. This is the
/// shared pure wall/opening/row geometry, not a server edit, solver or identity allocator.
/// Appearance, text and manual row placement remain client-owned input.
#[allow(clippy::too_many_arguments)]
pub(super) async fn check_dimension_rows(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    sets: &[kentos_contracts::DimensionSet],
    previous: &[kentos_contracts::DimensionSet],
    scale: f64,
    full_recipe: bool,
    features: &[FeatureChange],
    tree: &[LayerNode],
) -> AppResult<()> {
    use kentos_contracts::{
        DimensionSetFace, DimensionSetOpenings, DimensionSetRow, DimensionStyle, Entity, EntityId,
        OpeningAnchor, SubPlace, SubRef,
    };
    use kentos_geometry_core::geom::{opening, wall};
    use kentos_geometry_core::ops::dimension_set::{self as core, Frame};
    use kentos_geometry_core::vec2::Vec2;
    if sets.is_empty() {
        return Ok(());
    }
    let ids: HashSet<Uuid> = sets
        .iter()
        .flat_map(|set| {
            set.sources()
                .into_iter()
                .map(|id| Uuid::from_bytes(id.0))
                .chain(
                    set.members
                        .iter()
                        .map(|member| Uuid::from_bytes(member.uid.0)),
                )
        })
        .collect();
    let records = current_copies(tx, access, &ids.into_iter().collect::<Vec<_>>()).await?;
    let hosts: Vec<String> = sets.iter().map(|set| set.wall.to_text()).collect();
    // The final opening state is needed too: a newly inserted opening may not
    // appear in the old recipe at all. UUID order is deterministic; coincident
    // jamb references are matched by their resolved point, not that order.
    let rows: Vec<FeatureRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {FEATURE_COLUMNS} from kentos.feature where tenant_id=$1 and project_id=$2 and kind='opening' and lower(cad_definition->>'host')=any($3) order by id"
    )))
    .bind(access.tenant)
    .bind(access.project)
    .bind(hosts)
    .fetch_all(&mut **tx)
    .await?;
    let mut by_host: HashMap<EntityId, Vec<(EntityId, kentos_contracts::OpeningFields)>> =
        HashMap::new();
    for row in rows {
        let record = record(row)?;
        let Entity::Opening(entity) = record.entity else {
            continue;
        };
        if let (Some(host), Some(uid)) = (
            EntityId::parse(&entity.opening.host),
            EntityId::parse(&record.id),
        ) {
            by_host
                .entry(host)
                .or_default()
                .push((uid, *entity.opening));
        }
    }
    let p = |point: kentos_contracts::Vec2| Vec2::new(point.x, point.y);
    let mid = |a: Vec2, b: Vec2| Vec2::new(a.x + (b.x - a.x) * 0.5, a.y + (b.y - a.y) * 0.5);
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 + 16. * f64::EPSILON * a.abs().max(b.abs());
    let same_point = |a: kentos_contracts::Vec2, b: Vec2| close(a.x, b.x) && close(a.y, b.y);
    let row = |row| match row {
        DimensionSetRow::Openings => core::Row::Openings,
        DimensionSetRow::Overall => core::Row::Overall,
        DimensionSetRow::Walls => core::Row::Walls,
        DimensionSetRow::Grids => core::Row::Grids,
    };
    let bits = |value: f64| if value == 0. { 0 } else { value.to_bits() };
    let geometric_key = |row: DimensionSetRow, a: Vec2, b: Vec2| {
        (row.name(), [bits(a.x), bits(a.y), bits(b.x), bits(b.y)])
    };
    let source_key = |row: DimensionSetRow, a: &SubRef, b: &SubRef| {
        serde_json::to_string(&(row, a, b)).expect("validated source references")
    };
    let previous: BTreeMap<_, _> = previous.iter().map(|set| (set.id, set)).collect();
    let written: HashMap<_, _> = features
        .iter()
        .enumerate()
        .filter_map(|(i, change)| {
            let id = match change {
                FeatureChange::Create { id, .. }
                | FeatureChange::Update { id, .. }
                | FeatureChange::Edit { id, .. }
                | FeatureChange::Delete { id } => id,
            };
            Some((Uuid::parse_str(id).ok()?, i))
        })
        .collect();
    for (i, set) in sets.iter().enumerate() {
        if set.span.is_some() {
            check_span_rows(
                tx,
                access,
                i,
                set,
                previous.get(&set.id).copied(),
                scale,
                full_recipe,
                &written,
                &records,
                tree,
            )
            .await?;
            continue;
        }
        let Some(record) = records.get(&Uuid::from_bytes(set.wall.0)) else {
            continue;
        };
        let Entity::Wall(entity) = &record.entity else {
            continue;
        };
        let w = &entity.wall;
        let n = w.pts.len();
        // The measured straight edge (docs/adr/0700); a source without one retains its last geometry.
        let edge = match set.edge {
            Some(edge) => edge as usize,
            None if !w.closed && n == 2 => 0,
            None => continue,
        };
        let pts: Vec<Vec2> = w.pts.iter().copied().map(p).collect();
        let bulges = w.bulges.clone().unwrap_or_else(|| vec![0.; n]);
        let spec = kentos_formats::walls::spec(w);
        let Ok(lines) = wall::lines(&pts, w.bulges.as_deref(), &spec) else {
            continue;
        };
        let part = match set.face {
            DimensionSetFace::Left => 0,
            DimensionSetFace::Right => lines.len().saturating_sub(1),
        };
        // A bevelled face has no vertex per path vertex: its places are not the path's.
        let Some(face) = lines.get(part).filter(|line| line.pts.len() == n) else {
            continue;
        };
        let Some((line, ends)) = core::edge_face(&face.pts, &bulges, w.closed, edge) else {
            continue;
        };
        if Frame::new(line).is_err() {
            continue;
        }
        let path = opening::wall_path(&pts, w.bulges.as_deref(), w.closed);
        let mut openings = Vec::new();
        let mut jambs_by_uid = HashMap::new();
        let mut frozen = false;
        let mut stale_source = false;
        if set.rows.contains(&DimensionSetRow::Openings) {
            let sources = by_host.get(&set.wall).map_or(&[][..], Vec::as_slice);
            if sources
                .iter()
                .any(|(_, source)| source.broken.is_some() || source.place.len() != 4)
            {
                continue;
            }
            if sources.len() > kentos_contracts::DIMENSION_SET_MEMBERS_MAX {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members"),
                    "Kaynağın açıklıkları otomatik ölçü segment sınırını aşıyor.",
                ));
            }
            for (uid, source) in sources {
                if source.broken.is_some() || source.place.len() != 4 {
                    frozen = true;
                    break;
                }
                let anchor = match source.anchor {
                    OpeningAnchor::Start => opening::Anchor::Start,
                    OpeningAnchor::Center => opening::Anchor::Center,
                    OpeningAnchor::End => opening::Anchor::End,
                };
                let (lo, hi) = opening::span(source.at, anchor, source.width);
                let Some(jambs) = path
                    .as_ref()
                    .and_then(|path| opening::jambs(path, &spec, lo, hi))
                else {
                    frozen = true;
                    break;
                };
                // A moved host requires its opening's own cache in the same
                // transaction; otherwise even correctly referenced dimensions
                // could follow stale jambs which only look healthy.
                if !source
                    .place
                    .iter()
                    .copied()
                    .zip(jambs)
                    .all(|(a, b)| same_point(a, b))
                {
                    stale_source = true;
                }
                // Another edge's opening belongs to that edge's chain.
                if !core::on_edge(line, &jambs, spec.width) {
                    continue;
                }
                jambs_by_uid.insert(*uid, jambs);
                openings.push(core::Opening {
                    source: openings.len() + 1,
                    jambs,
                });
            }
        }
        if frozen {
            continue;
        }
        let Ok(spans) = core::plan(
            line,
            part,
            ends,
            match set.face {
                DimensionSetFace::Left => core::Face::Left,
                DimensionSetFace::Right => core::Face::Right,
            },
            &openings,
            match set.openings {
                DimensionSetOpenings::Ends => core::Openings::Ends,
                DimensionSetOpenings::Centers => core::Openings::Centers,
            },
            &set.rows.iter().copied().map(row).collect::<Vec<_>>(),
            p(set.at),
            set.gap_mm * scale / 1000.,
            &set.row_places
                .iter()
                .map(|place| (row(place.row), p(place.at)))
                .collect::<Vec<_>>(),
        ) else {
            continue;
        };
        if stale_source {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].wall"),
                "Kaynak açıklığın pervazları güncel duvar geometrisiyle uyuşmuyor. Kaynak duvarı, açıklıklarını ve ölçü üyelerini aynı işlemde yeniden üretin.",
            ));
        }
        let resolve = |reference: &SubRef| -> Option<Vec2> {
            if reference.uid == set.wall {
                return match reference.place {
                    SubPlace::Vertex {
                        part: q,
                        ring: 0,
                        index,
                    } if q as usize == part && ends.contains(&(index as usize)) => {
                        Some(line[usize::from(index as usize == ends[1])])
                    }
                    _ => None,
                };
            }
            let jambs = jambs_by_uid.get(&reference.uid)?;
            match (&set.openings, reference.place) {
                (DimensionSetOpenings::Centers, SubPlace::Center) => {
                    Some(mid(mid(jambs[0], jambs[1]), mid(jambs[2], jambs[3])))
                }
                (
                    DimensionSetOpenings::Ends,
                    SubPlace::Vertex {
                        part: 0,
                        ring: 0,
                        index,
                    },
                ) if (set.face == DimensionSetFace::Left && [0, 2].contains(&index))
                    || (set.face == DimensionSetFace::Right && [1, 3].contains(&index)) =>
                {
                    Some(jambs[index as usize])
                }
                _ => None,
            }
        };
        let hidden: HashSet<_> = set
            .suppressed
            .iter()
            .filter_map(|segment| {
                Some(geometric_key(
                    segment.row,
                    resolve(&segment.a)?,
                    resolve(&segment.b)?,
                ))
            })
            .collect();
        let mut active = HashMap::new();
        let old: HashMap<_, _> = previous
            .get(&set.id)
            .into_iter()
            .flat_map(|old| &old.members)
            .map(|member| (source_key(member.row, &member.a, &member.b), member.uid))
            .collect();
        for (k, member) in set.members.iter().enumerate() {
            let Some((a, b)) = resolve(&member.a).zip(resolve(&member.b)) else {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members[{k}]"),
                    "Ölçü üyesi seçilen yüzün güncel duvar/açıklık kaynağını ölçmeli.",
                ));
            };
            let key = source_key(member.row, &member.a, &member.b);
            if old.get(&key).is_some_and(|uid| *uid != member.uid) {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members[{k}].uid"),
                    "Değişmeyen aktif kaynak çiftinin ölçü kimliği korunmalı.",
                ));
            }
            if active
                .insert(geometric_key(member.row, a, b), (k, member))
                .is_some()
            {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members[{k}]"),
                    "Aynı sıradaki kaynak aralığı birden fazla aktif üyeyle yinelenemez.",
                ));
            }
        }
        // A span measuring the same two places as one drawn before it, in the rows' order, is not drawn again: an edge
        // without openings has its openings row its whole length, the overall dimension once (the desktop's rule,
        // docs/adr/0695's 27 October addendum). What the user removed is not drawn, so the other row's stays.
        let mut drawn: Vec<[(usize, kentos_geometry_core::ops::subref::Place); 2]> = Vec::new();
        for span in spans {
            let row = match span.row {
                core::Row::Openings => DimensionSetRow::Openings,
                core::Row::Overall => DimensionSetRow::Overall,
                core::Row::Walls => DimensionSetRow::Walls,
                core::Row::Grids => DimensionSetRow::Grids,
            };
            let key = geometric_key(row, span.a.at, span.b.at);
            if hidden.contains(&key) && !active.contains_key(&key) {
                continue;
            }
            let places = [(span.a.source, span.a.place), (span.b.source, span.b.place)];
            if drawn.contains(&places) {
                continue;
            }
            drawn.push(places);
            let Some((k, member)) = active.remove(&key) else {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members"),
                    "Güncel kaynağın ölçü üyeliği eksik. Yeni ve kaldırılan açıklık aralıklarını tam tarifle aynı işlemde yeniden üretin.",
                ));
            };
            let Some(record) = records.get(&Uuid::from_bytes(member.uid.0)) else {
                continue;
            };
            let Entity::Dimension(d) = &record.entity else {
                continue;
            };
            let field = if !same_point(d.a, span.a.at) {
                Some("a")
            } else if !same_point(d.b, span.b.at) {
                Some("b")
            } else if !close(d.offset, span.offset) {
                Some("offset")
            } else if d.style != Some(DimensionStyle::Linear)
                || !d.angle.is_some_and(|a| close(a, span.angle))
                || d.c.is_some()
                || d.za.is_some()
                || d.zb.is_some()
            {
                Some("style")
            } else if !kentos_formats::dimension_spans::scales_agree(
                set,
                d,
                span.offset,
                Frame::new(line).map_or(0.0, |f| f.offset(span.at)),
                scale,
            ) {
                // The sheet scales' representations (docs/adr/0730 §5).
                Some("annotative")
            } else {
                None
            };
            let Some(field) = field else { continue };
            if !full_recipe {
                return Err(AppError::invalid_at(
                    "project.dimensionSets",
                    "Kaynak veya çizim ölçeği ölçü geometrisini değiştiriyor. Tam ölçü tarifini ve değişen üyelerini project.changes v2 ile aynı işlemde gönderin.",
                ));
            }
            let written = written.get(&Uuid::from_bytes(member.uid.0)).copied();
            let Some(written) = written else {
                return Err(AppError::invalid_at(
                    format!("project.dimensionSets[{i}].members[{k}].uid"),
                    "Güncel kaynağın veya çizim ölçeğinin değiştirdiği ölçü üyesi aynı işlemde yazılmalı.",
                ));
            };
            return Err(AppError::invalid_at(
                format!("features[{written}].entity.{field}"),
                "Ölçü geometrisi güncel kaynak ve sıra tarifiyle uyuşmuyor. Üyeleri tam tariften yeniden üretin.",
            ));
        }
        if !active.is_empty() {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].members"),
                "Kaynakta artık bulunmayan ölçü aralıkları aynı işlemde kaldırılmalı.",
            ));
        }
    }
    Ok(())
}

/// Whether a layer is shown: it and every group above it open and not frozen; an unknown one is (the desktop's rule).
pub(super) fn layer_shown(tree: &[LayerNode], id: &str) -> bool {
    fn walk(nodes: &[LayerNode], id: &str, on: bool) -> Option<bool> {
        for n in nodes {
            let here = on && n.visible && n.frozen != Some(true);
            if n.id == id {
                return Some(here);
            }
            if let Some(found) = walk(&n.children, id, here) {
                return Some(found);
            }
        }
        None
    }
    walk(tree, id, true).unwrap_or(true)
}

/// A façade's or a space's members against the shared rule (docs/adr/0729 §8): its sources, every grid, the walls and
/// openings in its box and its sources' openings, as this transaction leaves them, planned as the desktop plans them
/// (`kentos_formats::dimension_spans`). Each planned interval has its member, an unchanged pair keeps its identity, a
/// member measures what the plan measures; a source that cannot be planned keeps its last geometry (a broken recipe).
#[allow(clippy::too_many_arguments)]
pub(super) async fn check_span_rows(
    tx: &mut Transaction<'static, Postgres>,
    access: &ProjectAccess,
    i: usize,
    set: &kentos_contracts::DimensionSet,
    previous: Option<&kentos_contracts::DimensionSet>,
    scale: f64,
    full_recipe: bool,
    written: &HashMap<Uuid, usize>,
    records: &HashMap<Uuid, kentos_contracts::FeatureRecord>,
    tree: &[LayerNode],
) -> AppResult<()> {
    use kentos_contracts::{DimensionSetSegment, DimensionStyle, Entity, EntityId, SubRef};
    use kentos_formats::dimension_spans as spans;
    let by_record = |id: EntityId| records.get(&Uuid::from_bytes(id.0)).map(|r| &r.entity);
    let Some(reach) = spans::reach(set, &by_record) else {
        return Ok(());
    };
    let sources: Vec<String> = set.sources().iter().map(|s| s.to_text()).collect();
    let rows: Vec<FeatureRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "select {FEATURE_COLUMNS} from kentos.feature where tenant_id=$1 and project_id=$2 and (kind='grid' \
         or (kind in ('wall','opening') and (geom is null or geom && public.st_makeenvelope($3,$4,$5,$6,srid))) \
         or (kind='opening' and lower(cad_definition->>'host')=any($7))) order by id"
    )))
    .bind(access.tenant)
    .bind(access.project)
    .bind(reach[0])
    .bind(reach[1])
    .bind(reach[2])
    .bind(reach[3])
    .bind(&sources)
    .fetch_all(&mut **tx)
    .await?;
    let found: Vec<(EntityId, kentos_contracts::FeatureRecord)> = rows
        .into_iter()
        .map(|row| {
            let r = record(row)?;
            let id = EntityId::parse(&r.id)
                .ok_or_else(|| AppError::invalid("Nesne kimliği UUID değil."))?;
            Ok((id, r))
        })
        .collect::<AppResult<_>>()?;
    let near: Vec<spans::Near<'_>> = found
        .iter()
        .map(|(id, r)| spans::Near {
            id: *id,
            entity: &r.entity,
            shown: layer_shown(tree, &r.entity.base().layer_id),
        })
        .collect();
    let find = |id: EntityId| {
        by_record(id).or_else(|| found.iter().find(|(f, _)| *f == id).map(|(_, r)| &r.entity))
    };
    let Ok(planned) = spans::plan(set, &find, &near, scale) else {
        return Ok(());
    };
    let reference = |point: &kentos_geometry_core::ops::dimension_set::Point| SubRef {
        uid: planned.sources[point.source],
        place: spans::contract_place(point.place),
        path: Vec::new(),
        broken: None,
    };
    let key = |segment: &DimensionSetSegment| {
        serde_json::to_string(segment).expect("finite source places")
    };
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 + 16. * f64::EPSILON * a.abs().max(b.abs());
    let at = |p: kentos_contracts::Vec2, q: kentos_geometry_core::vec2::Vec2| {
        close(p.x, q.x) && close(p.y, q.y)
    };
    let old: HashMap<String, EntityId> = previous
        .into_iter()
        .flat_map(|old| &old.members)
        .map(|m| (key(&m.segment()), m.uid))
        .collect();
    let mut members: HashMap<String, (usize, &kentos_contracts::DimensionSetMember)> =
        HashMap::new();
    for (k, member) in set.members.iter().enumerate() {
        let segment = member.segment();
        if old
            .get(&key(&segment))
            .is_some_and(|uid| *uid != member.uid)
        {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].members[{k}].uid"),
                "Değişmeyen aktif kaynak çiftinin ölçü kimliği korunmalı.",
            ));
        }
        if members.insert(key(&segment), (k, member)).is_some() {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].members[{k}]"),
                "Aynı sıradaki kaynak aralığı birden fazla aktif üyeyle yinelenemez.",
            ));
        }
    }
    for span in &planned.spans {
        let segment = DimensionSetSegment {
            row: spans::contract_row(span.row),
            a: reference(&span.a),
            b: reference(&span.b),
        };
        let Some((k, member)) = members.remove(&key(&segment)) else {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].members"),
                "Güncel kaynakların ölçü üyeliği eksik. Cephenin ya da mahalin ölçülerini tam tariften aynı işlemde yeniden üretin.",
            ));
        };
        let Some(Entity::Dimension(d)) = records
            .get(&Uuid::from_bytes(member.uid.0))
            .map(|r| &r.entity)
        else {
            continue;
        };
        let field = if !at(d.a, span.a.at) {
            Some("a")
        } else if !at(d.b, span.b.at) {
            Some("b")
        } else if !close(d.offset, span.offset) {
            Some("offset")
        } else if d.style != Some(DimensionStyle::Linear)
            || !d.angle.is_some_and(|a| close(a, span.angle))
            || d.c.is_some()
            || d.za.is_some()
            || d.zb.is_some()
        {
            Some("style")
        } else if !spans::scales_agree(
            set,
            d,
            span.offset,
            spans::row_delta(&planned, span.at),
            scale,
        ) {
            // The sheet scales' representations (docs/adr/0730 §5).
            Some("annotative")
        } else {
            None
        };
        let Some(field) = field else { continue };
        if !full_recipe {
            return Err(AppError::invalid_at(
                "project.dimensionSets",
                "Kaynak veya çizim ölçeği ölçü geometrisini değiştiriyor. Tam ölçü tarifini ve değişen üyelerini project.changes v2 ile aynı işlemde gönderin.",
            ));
        }
        let Some(w) = written.get(&Uuid::from_bytes(member.uid.0)).copied() else {
            return Err(AppError::invalid_at(
                format!("project.dimensionSets[{i}].members[{k}].uid"),
                "Güncel kaynağın veya çizim ölçeğinin değiştirdiği ölçü üyesi aynı işlemde yazılmalı.",
            ));
        };
        return Err(AppError::invalid_at(
            format!("features[{w}].entity.{field}"),
            "Ölçü geometrisi güncel kaynak ve sıra tarifiyle uyuşmuyor. Üyeleri tam tariften yeniden üretin.",
        ));
    }
    if !members.is_empty() {
        return Err(AppError::invalid_at(
            format!("project.dimensionSets[{i}].members"),
            "Kaynakta artık bulunmayan ölçü aralıkları aynı işlemde kaldırılmalı.",
        ));
    }
    Ok(())
}
