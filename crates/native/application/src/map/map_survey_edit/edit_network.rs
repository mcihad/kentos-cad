//! The baselines', known points', network's and removal edits of Harita ölçü işi (map_survey_edit.rs sends them here; plan/bakim.md BK-40).

use super::*;

/// The baselines and known points read, the network and its independent sessions, an item removed.
#[allow(clippy::too_many_lines)]
pub(super) fn survey_network(
    doc: &Document,
    input: &MapSurveyEdit,
    now: MapSurvey,
    mut next: MapSurvey,
) -> Result<Change, Stop> {
    match &input.operation {
        Op::Baselines { campaign, file } => {
            if now.campaign(campaign).is_none() {
                return Err(unknown("arazi ölçümü", campaign, "operation.campaign"));
            }
            let (bytes, sha) = file_at(file, "operation.file")?;
            let (vectors, sessions, format, mut warnings) = read_baselines(&bytes)?;
            if now.baselines.len() + vectors.len() > kentos_commands::MAX_SURVEY_BASELINES {
                return Err(full("100 000 baz"));
            }
            let mut ids = Vec::new();
            let mut by_source: std::collections::HashMap<String, String> =
                std::collections::HashMap::new();
            for v in vectors {
                let id = next_survey_id(next.baselines.iter().map(|x| x.id.as_str()), "bz-");
                let b = SurveyBaseline {
                    id: id.clone(),
                    campaign: campaign.clone(),
                    file: Some(SurveyFile {
                        path: file.clone(),
                        revision: sha.clone(),
                        format,
                    }),
                    ..v
                };
                if let Some((field, why)) = baseline_numbers_problem(&b) {
                    return Err(value(
                        "operation.file",
                        format!(
                            "“{}” bazı ({}): {why}.",
                            b.source.clone().unwrap_or_default(),
                            field
                        ),
                    ));
                }
                by_source.insert(b.source.clone().unwrap_or_default(), id.clone());
                next.baselines.push(b);
                ids.push(id);
            }
            // docs/adr/4920: each GVX session kept as `bo-N`, its vectors and blocks by their new `bz-N`.
            if next.baseline_sessions.len() + sessions.len()
                > kentos_commands::MAX_BASELINE_SESSIONS
            {
                return Err(full("10 000 baz oturumu"));
            }
            for g in sessions {
                if g.vectors.len() > kentos_commands::MAX_SESSION_BASELINES {
                    return Err(value(
                        "operation.file",
                        format!(
                            "“{}” oturumunda {} baz var; bir oturumda en çok 100 baz alınır.",
                            g.id,
                            g.vectors.len()
                        ),
                    ));
                }
                let bz = |v: &String| by_source.get(v).cloned().unwrap_or_default();
                let id =
                    next_survey_id(next.baseline_sessions.iter().map(|x| x.id.as_str()), "bo-");
                next.baseline_sessions.push(SurveyBaselineSession {
                    id: id.clone(),
                    campaign: campaign.clone(),
                    name: g.id.clone(),
                    start: g.start.clone(),
                    end: g.end.clone(),
                    baselines: g.vectors.iter().map(bz).collect(),
                    blocks: g
                        .blocks
                        .iter()
                        .map(|(r, c, v)| CorrelationBlock {
                            row: bz(r),
                            col: bz(c),
                            r: *v,
                        })
                        .collect(),
                    file: Some(SurveyFile {
                        path: file.clone(),
                        revision: sha.clone(),
                        format,
                    }),
                });
                ids.push(id);
            }
            let first = ids.first().cloned();
            let mut c = Change {
                id: first,
                records: ids,
                ..Change::new(next, "Baz ekle")
            };
            c.warnings.append(&mut warnings);
            Ok(c)
        }
        Op::Baseline {
            campaign,
            from,
            to,
            d,
            covariance,
            start,
            end,
            solution,
            recipe,
        } => {
            if now.campaign(campaign).is_none() {
                return Err(unknown("arazi ölçümü", campaign, "operation.campaign"));
            }
            text(
                Some(from),
                SHORT,
                "operation.from",
                "Bazın başlangıç işareti",
            )?;
            text(Some(to), SHORT, "operation.to", "Bazın bitiş işareti")?;
            if from == to {
                return Err(value(
                    "operation.to",
                    "Bazın iki ucu aynı işaret olamaz.".into(),
                ));
            }
            time_ok(start.as_deref(), "operation.start")?;
            time_ok(end.as_deref(), "operation.end")?;
            if let (Some(a), Some(b)) = (
                start.as_deref().and_then(survey_time),
                end.as_deref().and_then(survey_time),
            ) && b < a
            {
                return Err(value(
                    "operation.end",
                    "Bitiş başlangıçtan önce olamaz.".into(),
                ));
            }
            text(
                recipe.as_deref(),
                kentos_commands::MOST_RECIPE_TEXT,
                "operation.recipe",
                "Yeniden işleme tarifi",
            )?;
            if now.baselines.len() >= kentos_commands::MAX_SURVEY_BASELINES {
                return Err(full("100 000 baz"));
            }
            let id = next_survey_id(now.baselines.iter().map(|x| x.id.as_str()), "bz-");
            let b = SurveyBaseline {
                id: id.clone(),
                campaign: campaign.clone(),
                from: from.clone(),
                to: to.clone(),
                d: *d,
                covariance: *covariance,
                start: start.clone(),
                end: end.clone(),
                solution: *solution,
                software: None,
                epochs: None,
                satellites: None,
                file: None,
                source: None,
                recipe: recipe.clone(),
                excluded: None,
                adjust: true,
            };
            if let Some((field, why)) = baseline_numbers_problem(&b) {
                return Err(value(&format!("operation.{field}"), format!("Baz: {why}.")));
            }
            next.baselines.push(b);
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Baz ekle")
            })
        }
        Op::Known {
            mark,
            lat,
            lon,
            height,
            srid,
            epoch,
            sigma,
            velocity,
            source,
        } => {
            text(Some(mark), SHORT, "operation.mark", "İşaretin adı")?;
            text(
                source.as_deref(),
                kentos_commands::MOST_REASON_TEXT,
                "operation.source",
                "Kaynak",
            )?;
            let k = SurveyKnown {
                id: next_survey_id(now.known.iter().map(|x| x.id.as_str()), "bn-"),
                mark: mark.clone(),
                lat: *lat,
                lon: *lon,
                height: *height,
                srid: *srid,
                epoch: *epoch,
                sigma: *sigma,
                velocity: *velocity,
                source: source.clone(),
                excluded: None,
            };
            if let Some((field, why)) = known_numbers_problem(&k) {
                return Err(value(
                    &format!("operation.{field}"),
                    format!("Bilinen nokta: {why}."),
                ));
            }
            frame_ok(*srid)?;
            if let Some(other) = now
                .known
                .iter()
                .find(|x| x.mark == *mark && x.excluded.is_none())
            {
                return Err(value(
                    "operation.mark",
                    format!(
                        "“{mark}” işaretinin dışlanmamış bilinen noktası var (“{}”); önce onu dışlayın.",
                        other.id
                    ),
                ));
            }
            if now.known.len() >= kentos_commands::MAX_SURVEY_KNOWN {
                return Err(full("10 000 bilinen nokta"));
            }
            let id = k.id.clone();
            next.known.push(k);
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Bilinen nokta ekle")
            })
        }
        Op::Network {
            campaign,
            scale,
            class,
            rules,
            hold,
            epoch,
            correlations,
            velocities,
            layer,
            ellipses,
        } => network(
            doc,
            &now,
            next,
            &MapSurveyNetwork {
                campaign: campaign.clone(),
                scale: *scale,
                class: class.clone(),
                rules: rules.clone(),
                hold: hold.clone(),
                epoch: *epoch,
                correlations: *correlations,
                velocities: *velocities,
            },
            layer.as_deref(),
            ellipses.as_ref(),
        ),
        Op::Regenerate {
            point,
            solutions,
            method,
        } => {
            let Some(old) = now.point(point) else {
                return Err(unknown("kabul edilen nokta", point, "operation.point"));
            };
            let slot = doc
                .slot_of(Uuid::from_bytes(old.uid.0))
                .filter(|_| present(doc, &old.uid));
            let Some((slot, entity)) = slot.and_then(|s| doc.get(s).map(|e| (s, e.clone()))) else {
                return Err(fail(
                    codes::ENTITY_NOT_FOUND,
                    format!(
                        "“{point}” noktasının nesnesi çizimde yok; geri alın ya da kaydı çıkarıp noktayı yeniden kabul edin."
                    ),
                    "operation.point",
                ));
            };
            let layer = entity.base().layer_id.clone();
            if old.result.method == AcceptMethod::Network && solutions.is_none() {
                return Err(value(
                    "operation.point",
                    format!(
                        "“{point}” ağ dengelemesiyle üretildi; ağı yeniden dengeleyip kabul edin ya da çözümlerini verin."
                    ),
                ));
            }
            let ids = solutions
                .clone()
                .unwrap_or_else(|| old.result.solutions.clone());
            let method = method.unwrap_or(if old.result.method == AcceptMethod::Network {
                if ids.len() == 1 {
                    AcceptMethod::Single
                } else {
                    AcceptMethod::Mean
                }
            } else {
                old.result.method
            });
            let mut reasons = point_why(doc, &now, old);
            // Nothing it rests on moved and nothing else is asked: the same point (judged by its inputs, not by
            // recomputing its numbers).
            if reasons.is_empty() && ids == old.result.solutions && method == old.result.method {
                return Err(nothing());
            }
            let mut result = compute(doc, &now, &old.mark, &ids, method, "operation.solutions")?;
            if ids != old.result.solutions {
                reasons.push(format!(
                    "Çözümler {} iken {} oldu.",
                    old.result.solutions.join(", "),
                    ids.join(", ")
                ));
            }
            if method != old.result.method {
                reasons.push(format!(
                    "Yöntem {} iken {} oldu.",
                    old.result.method.title(),
                    method.title()
                ));
            }
            if doc.layers().is_locked(&layer) {
                return Err(fail(
                    codes::LAYER_LOCKED,
                    format!(
                        "“{}” katmanı kilitli: nokta yeni yerine taşınamaz. Kilidi açın.",
                        doc.layers().path(&layer)
                    ),
                    "operation.point",
                ));
            }
            if old.history.len() >= kentos_commands::MAX_POINT_HISTORY {
                return Err(full("100 eski sonuç (bir noktanın)"));
            }
            result.revision = old.result.revision + 1;
            result.reasons = reasons;
            let mut moved = entity.clone();
            if let Entity::Point(pt) = &mut moved {
                pt.p = Vec2 {
                    x: result.x,
                    y: result.y,
                };
                pt.z = result.z;
                pt.base
                    .attrs
                    .insert("Revizyon".into(), result.revision.to_string());
                pt.base
                    .attrs
                    .insert("Yöntem".into(), result.method.title().into());
                pt.base.attrs.insert("Çözüm".into(), made_of(&result));
            }
            let revision = result.revision;
            if let Some(p) = next.points.iter_mut().find(|p| p.id == *point) {
                p.history.push(p.result.clone());
                p.result = result;
            }
            Ok(Change {
                id: Some(point.clone()),
                point_revision: Some(revision),
                updates: vec![(slot, moved)],
                ..Change::new(next, "Noktayı yeniden üret")
            })
        }
        Op::Independent { session } => {
            // docs/adr/5320: the session's (every session's) independent baselines in, its dependent ones out.
            let sessions: Vec<&kentos_commands::SurveyBaselineSession> = match session {
                Some(id) => vec![
                    now.baseline_sessions
                        .iter()
                        .find(|s| s.id == *id)
                        .ok_or_else(|| unknown("baz oturumu", id, "operation.session"))?,
                ],
                None => now.baseline_sessions.iter().collect(),
            };
            if sessions.is_empty() {
                return Err(fail(
                    codes::UNKNOWN_SURVEY_RECORD,
                    "GNSS arşivinde baz oturumu yok: oturumları GVX dosyasıyla okuyun.".into(),
                    "operation",
                ));
            }
            let mut changed = 0usize;
            for s in sessions {
                let (free, tied) = crate::map_survey_sessions::independent(&now, s);
                for b in next.baselines.iter_mut() {
                    let want = if free.contains(&b.id) {
                        true
                    } else if tied.contains(&b.id) {
                        false
                    } else {
                        continue;
                    };
                    if b.adjust != want {
                        b.adjust = want;
                        changed += 1;
                    }
                }
            }
            if changed == 0 {
                return Err(nothing());
            }
            Ok(Change {
                id: session.clone(),
                ..Change::new(next, "Bağımsız bazlar")
            })
        }
        Op::Remove { id } => {
            let at = "operation.id";
            let removed = if now.campaign(id).is_some() {
                let sessions: Vec<&str> = now
                    .sessions
                    .iter()
                    .filter(|s| s.campaign == *id)
                    .map(|s| s.id.as_str())
                    .collect();
                if let Some((s, p)) = used_by(&now, &sessions) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” kaydının “{s}” çözümü “{p}” noktasında; önce noktayı çıkarın ya da yeniden üretin."
                        ),
                        at,
                    ));
                }
                if let Some((b, a)) =
                    now.baselines
                        .iter()
                        .filter(|b| b.campaign == *id)
                        .find_map(|b| {
                            now.adjustments
                                .iter()
                                .find(|a| a.baselines.contains(&b.id))
                                .map(|a| (b.id.as_str(), a.id.as_str()))
                        })
                {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” kaydının “{b}” bazı “{a}” ağ dengelemesinde; önce dengelemeyi çıkarın."
                        ),
                        at,
                    ));
                }
                let count = |m: &MapSurvey| {
                    m.sessions.len()
                        + m.solutions.len()
                        + m.campaigns.len()
                        + m.baselines.len()
                        + m.baseline_sessions.len()
                };
                let before = count(&now);
                next.solutions
                    .retain(|s| !sessions.contains(&s.session.as_str()));
                next.sessions.retain(|s| s.campaign != *id);
                next.baselines.retain(|b| b.campaign != *id);
                next.baseline_sessions.retain(|s| s.campaign != *id);
                next.campaigns.retain(|c| c.id != *id);
                before - count(&next)
            } else if now.session(id).is_some() {
                if let Some((s, p)) = used_by(&now, &[id.as_str()]) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” kaydının “{s}” çözümü “{p}” noktasında; önce noktayı çıkarın ya da yeniden üretin."
                        ),
                        at,
                    ));
                }
                let before = now.sessions.len() + now.solutions.len();
                next.solutions.retain(|s| s.session != *id);
                next.sessions.retain(|s| s.id != *id);
                before - (next.sessions.len() + next.solutions.len())
            } else if now.solution(id).is_some() {
                if let Some(p) = now.point_using(id) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” çözümü “{}” noktasında; önce noktayı çıkarın ya da yeniden üretin.",
                            p.id
                        ),
                        at,
                    ));
                }
                next.solutions.retain(|s| s.id != *id);
                1
            } else if now.point(id).is_some() {
                if let Some(u) = now
                    .uses
                    .iter()
                    .find(|u| u.points.iter().any(|p| p.point == *id))
                {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” noktasına “{}” dayanan kaydı dayanıyor; önce onu çıkarın.",
                            u.id
                        ),
                        at,
                    ));
                }
                next.points.retain(|p| p.id != *id);
                1
            } else if now.uses.iter().any(|u| u.id == *id) {
                next.uses.retain(|u| u.id != *id);
                1
            } else if now.baseline(id).is_some() || now.known_point(id).is_some() {
                if let Some(a) = now
                    .adjustments
                    .iter()
                    .find(|a| a.baselines.contains(id) || a.known.contains(id))
                {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” kaydı “{}” ağ dengelemesinde; önce dengelemeyi çıkarın ya da kaydı dışlayın.",
                            a.id
                        ),
                        at,
                    ));
                }
                if let Some(s) = now.session_of(id) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” bazı “{}” baz oturumunda; önce oturumu çıkarın ya da bazı dışlayın.",
                            s.id
                        ),
                        at,
                    ));
                }
                next.baselines.retain(|b| b.id != *id);
                next.known.retain(|k| k.id != *id);
                1
            } else if now.baseline_session(id).is_some() {
                if let Some(a) = now.adjustments.iter().find(|a| a.sessions.contains(id)) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{id}” baz oturumu “{}” ağ dengelemesinde; önce dengelemeyi çıkarın.",
                            a.id
                        ),
                        at,
                    ));
                }
                next.baseline_sessions.retain(|s| s.id != *id);
                1
            } else if now.adjustment(id).is_some() {
                if let Some(p) = now.point_by(id) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{}” noktası “{id}” ağ dengelemesiyle üretildi; önce noktayı yeniden üretin ya da çıkarın.",
                            p.id
                        ),
                        at,
                    ));
                }
                next.adjustments.retain(|a| a.id != *id);
                1
            } else {
                return Err(unknown("kayıt", id, at));
            };
            Ok(Change {
                id: Some(id.clone()),
                removed: u32::try_from(removed).unwrap_or(u32::MAX),
                ..Change::new(next, "Arşivden çıkar")
            })
        }
        // The others' (check sends each operation to its own group).
        Op::Accept { .. }
        | Op::Adjust { .. }
        | Op::Campaign { .. }
        | Op::Exclude { .. }
        | Op::Include { .. }
        | Op::Session { .. }
        | Op::SetCampaign { .. }
        | Op::SetSession { .. }
        | Op::Solution { .. }
        | Op::Solve { .. }
        | Op::Tolerance { .. }
        | Op::Use { .. } => Err(fail(
            codes::INVALID_SURVEY_VALUE,
            "Ölçü işinin bu işlemi yanlış öbeğe gönderildi (programın kusuru); işlemi bildirin."
                .into(),
            "operation",
        )),
    }
}
