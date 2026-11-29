//! A solution's edits of Harita ölçü işi (map_survey_edit.rs sends them here; plan/bakim.md BK-40).

use super::*;

/// A solution solved, set, left out, taken in, adjusted, accepted, used or held to a tolerance.
#[allow(clippy::too_many_lines)]
pub(super) fn survey_solutions(
    doc: &Document,
    input: &MapSurveyEdit,
    now: MapSurvey,
    mut next: MapSurvey,
) -> Result<Change, Stop> {
    match &input.operation {
        Op::Solve {
            session,
            srid,
            antenna_applied,
            epoch,
            from,
            to,
            fixes,
        } => {
            let Some(s) = now.session(session) else {
                return Err(unknown("oturum", session, "operation.session"));
            };
            frame_ok(*srid)?;
            applied_ok(*antenna_applied)?;
            epoch_ok(*epoch, "operation.epoch")?;
            let n = s.observations.len();
            if n == 0 {
                return Err(fail(
                    codes::NO_OBSERVATIONS,
                    format!(
                        "“{session}” oturumunda ham ölçüm yok; NMEA ya da GPX dosyasıyla eklenen oturum çözülür."
                    ),
                    "operation.session",
                ));
            }
            let a = from.unwrap_or(0) as usize;
            let b = to.map_or(n - 1, |t| t as usize);
            if a > b || b >= n {
                return Err(value(
                    "operation.to",
                    format!("Aralık oturumun 0–{} konumları içinde olmalı.", n - 1),
                ));
            }
            let taken: Vec<&GnssPoint> = s.observations[a..=b]
                .iter()
                .filter(|o| fixes.is_empty() || o.fix.as_ref().is_some_and(|f| fixes.contains(f)))
                .collect();
            if taken.is_empty() {
                return Err(fail(
                    codes::NO_OBSERVATIONS,
                    "Seçilen aralıkta ve fix'lerde ham ölçüm yok.".into(),
                    "operation.fixes",
                ));
            }
            // A position without an ellipsoidal height (GPX's `ele`, a GGA without its geoid separation) is left out;
            // none left is refused.
            let taken: Vec<&GnssPoint> = taken
                .into_iter()
                .filter(|o| o.ellipsoidal.is_some())
                .collect();
            if taken.is_empty() {
                return Err(fail(
                codes::NO_ELLIPSOIDAL_HEIGHT,
                "Seçilen ham ölçümlerin hiçbirinin elipsoit yüksekliği yok (GPX'in yüksekliğinin datumu bilinmez); başka aralık ya da fix seçin.".into(),
                "operation.from",
            ));
            }
            let (mut lat, mut lon, mut h) = (0.0, 0.0, 0.0);
            for o in &taken {
                lat += o.lat;
                lon += o.lon;
                h += o.ellipsoidal.unwrap_or(0.0);
            }
            let k = taken.len() as f64;
            let first_fix = taken[0].fix.clone();
            let fix = taken
                .iter()
                .all(|o| o.fix == first_fix)
                .then_some(first_fix)
                .flatten();
            let satellites = taken.iter().filter_map(|o| o.satellites).min();
            let hdop = taken
                .iter()
                .filter_map(|o| o.hdop)
                .fold(None, |m: Option<f64>, v| {
                    Some(m.map_or(v, |m| if v > m { v } else { m }))
                });
            if now.solutions.len() >= kentos_commands::MAX_SURVEY_SOLUTIONS {
                return Err(full("100 000 çözüm"));
            }
            let id = next_survey_id(now.solutions.iter().map(|x| x.id.as_str()), "cz-");
            next.solutions.push(SurveySolution {
                id: id.clone(),
                session: session.clone(),
                kind: SolutionKind::Receiver,
                lat: lat / k,
                lon: lon / k,
                height: h / k,
                srid: *srid,
                epoch: *epoch,
                antenna_applied: *antenna_applied,
                fix,
                epochs: Some(u32::try_from(taken.len()).unwrap_or(u32::MAX)),
                satellites,
                hdop,
                sigma: None,
                covariance: None,
                correction: None,
                age: None,
                report: None,
                recipe: None,
                from: Some(u32::try_from(a).unwrap_or(u32::MAX)),
                to: Some(u32::try_from(b).unwrap_or(u32::MAX)),
                fixes: fixes.clone(),
                excluded: None,
                adjust: false,
            });
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Alıcı çözümü")
            })
        }
        Op::Solution {
            session,
            kind,
            lat,
            lon,
            height,
            srid,
            antenna_applied,
            epoch,
            fix,
            epochs,
            satellites,
            hdop,
            sigma,
            covariance,
            correction,
            age,
            report,
            recipe,
        } => {
            if now.session(session).is_none() {
                return Err(unknown("oturum", session, "operation.session"));
            }
            frame_ok(*srid)?;
            text(fix.as_deref(), SHORT, "operation.fix", "Fix")?;
            text(
                correction.as_deref(),
                SHORT,
                "operation.correction",
                "Düzeltme kaynağı",
            )?;
            text(
                recipe.as_deref(),
                kentos_commands::MOST_RECIPE_TEXT,
                "operation.recipe",
                "Yeniden işleme tarifi",
            )?;
            let mut s = SurveySolution {
                id: String::new(),
                session: session.clone(),
                kind: *kind,
                lat: *lat,
                lon: *lon,
                height: *height,
                srid: *srid,
                epoch: *epoch,
                antenna_applied: *antenna_applied,
                fix: fix.clone(),
                epochs: *epochs,
                satellites: *satellites,
                hdop: *hdop,
                sigma: *sigma,
                covariance: *covariance,
                correction: correction.clone(),
                age: *age,
                report: None,
                recipe: recipe.clone(),
                from: None,
                to: None,
                fixes: Vec::new(),
                excluded: None,
                adjust: false,
            };
            if let Some((field, why)) = kentos_commands::solution_numbers_problem(&s) {
                return Err(value(
                    &format!("operation.{field}"),
                    format!("Çözüm: {why}."),
                ));
            }
            if let Some(path) = report {
                let (_, sha) = file_at(path, "operation.report")?;
                s.report = Some(SurveyFile {
                    path: path.clone(),
                    revision: sha,
                    format: SurveyFileFormat::Report,
                });
            }
            if now.solutions.len() >= kentos_commands::MAX_SURVEY_SOLUTIONS {
                return Err(full("100 000 çözüm"));
            }
            s.id = next_survey_id(now.solutions.iter().map(|x| x.id.as_str()), "cz-");
            let id = s.id.clone();
            next.solutions.push(s);
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Çözüm ekle")
            })
        }
        Op::Exclude { solution, reason }
            if solution.starts_with("bz-") || solution.starts_with("bn-") =>
        {
            text(
                Some(reason),
                kentos_commands::MOST_REASON_TEXT,
                "operation.reason",
                "Dışlama nedeni",
            )?;
            let was = match (now.baseline(solution), now.known_point(solution)) {
                (Some(b), _) => b.excluded.clone(),
                (_, Some(k)) => k.excluded.clone(),
                _ => {
                    return Err(unknown(
                        "baz ya da bilinen nokta",
                        solution,
                        "operation.solution",
                    ));
                }
            };
            if was.as_ref() == Some(reason) {
                return Err(nothing());
            }
            if let Some(b) = next.baselines.iter_mut().find(|x| x.id == *solution) {
                b.excluded = Some(reason.clone());
            }
            if let Some(k) = next.known.iter_mut().find(|x| x.id == *solution) {
                k.excluded = Some(reason.clone());
            }
            let label = if solution.starts_with("bz-") {
                "Bazı dışla"
            } else {
                "Bilinen noktayı dışla"
            };
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, label)
            })
        }
        Op::Include { solution } if solution.starts_with("bz-") || solution.starts_with("bn-") => {
            let was = match (now.baseline(solution), now.known_point(solution)) {
                (Some(b), _) => b.excluded.clone(),
                (_, Some(k)) => k.excluded.clone(),
                _ => {
                    return Err(unknown(
                        "baz ya da bilinen nokta",
                        solution,
                        "operation.solution",
                    ));
                }
            };
            if was.is_none() {
                return Err(nothing());
            }
            if let Some(k) = now.known_point(solution)
                && let Some(other) = now
                    .known
                    .iter()
                    .find(|x| x.mark == k.mark && x.excluded.is_none())
            {
                return Err(value(
                    "operation.solution",
                    format!(
                        "“{}” işaretinin dışlanmamış bilinen noktası var (“{}”); önce onu dışlayın.",
                        k.mark, other.id
                    ),
                ));
            }
            if let Some(b) = next.baselines.iter_mut().find(|x| x.id == *solution) {
                b.excluded = None;
            }
            if let Some(k) = next.known.iter_mut().find(|x| x.id == *solution) {
                k.excluded = None;
            }
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, "Dışlamayı kaldır")
            })
        }
        Op::Adjust { solution, adjust }
            if solution.starts_with("bz-") || solution.starts_with("bn-") =>
        {
            let Some(old) = now.baseline(solution) else {
                if now.known_point(solution).is_some() {
                    return Err(value(
                        "operation.solution",
                        format!(
                            "“{solution}” bilinen nokta; bilinen nokta hep dengelemeye girer, çıkarmak için dışlayın."
                        ),
                    ));
                }
                return Err(unknown("baz", solution, "operation.solution"));
            };
            if *adjust && old.excluded.is_some() {
                return Err(fail(
                    codes::SOLUTION_EXCLUDED,
                    format!(
                        "“{solution}” bazı dışlanmış; dengelemeye girmez. Önce dışlamayı kaldırın."
                    ),
                    "operation.adjust",
                ));
            }
            if old.adjust == *adjust {
                return Err(nothing());
            }
            if let Some(b) = next.baselines.iter_mut().find(|x| x.id == *solution) {
                b.adjust = *adjust;
            }
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, "Dengeleme seçimi")
            })
        }
        Op::Exclude { solution, reason } => {
            let Some(old) = now.solution(solution) else {
                return Err(unknown("çözüm", solution, "operation.solution"));
            };
            text(
                Some(reason),
                kentos_commands::MOST_REASON_TEXT,
                "operation.reason",
                "Dışlama nedeni",
            )?;
            if old.excluded.as_ref() == Some(reason) {
                return Err(nothing());
            }
            if let Some(s) = next.solutions.iter_mut().find(|x| x.id == *solution) {
                s.excluded = Some(reason.clone());
            }
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, "Çözümü dışla")
            })
        }
        Op::Include { solution } => {
            let Some(old) = now.solution(solution) else {
                return Err(unknown("çözüm", solution, "operation.solution"));
            };
            if old.excluded.is_none() {
                return Err(nothing());
            }
            if let Some(s) = next.solutions.iter_mut().find(|x| x.id == *solution) {
                s.excluded = None;
            }
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, "Dışlamayı kaldır")
            })
        }
        Op::Adjust { solution, adjust } => {
            let Some(old) = now.solution(solution) else {
                return Err(unknown("çözüm", solution, "operation.solution"));
            };
            if *adjust && old.excluded.is_some() {
                return Err(fail(
                    codes::SOLUTION_EXCLUDED,
                    format!(
                        "“{solution}” çözümü dışlanmış; dengelemeye girmez. Önce dışlamayı kaldırın."
                    ),
                    "operation.adjust",
                ));
            }
            if old.adjust == *adjust {
                return Err(nothing());
            }
            if let Some(s) = next.solutions.iter_mut().find(|x| x.id == *solution) {
                s.adjust = *adjust;
            }
            Ok(Change {
                id: Some(solution.clone()),
                ..Change::new(next, "Dengeleme seçimi")
            })
        }
        Op::Accept {
            mark,
            solutions,
            method,
            layer,
        } => {
            text(Some(mark), SHORT, "operation.mark", "İşaretin adı")?;
            if let Some(p) = now.points.iter().find(|p| p.mark == *mark) {
                return Err(fail(
                    codes::ALREADY_ACCEPTED,
                    format!(
                        "“{mark}” işaretinin kabul edilen noktası var (“{}”); Yeniden üret ile güncelleyin.",
                        p.id
                    ),
                    "operation.mark",
                ));
            }
            let method = method.unwrap_or(if solutions.len() == 1 {
                AcceptMethod::Single
            } else {
                AcceptMethod::Mean
            });
            let result = compute(doc, &now, mark, solutions, method, "operation.solutions")?;
            let layer = layer
                .clone()
                .unwrap_or_else(|| doc.layers().active().to_owned());
            layer_ok(
                doc,
                &layer,
                "operation.layer",
                "kabul edilen nokta kilitli katmana çizilmez.",
            )?;
            if now.points.len() >= kentos_commands::MAX_SURVEY_POINTS {
                return Err(full("10 000 kabul edilen nokta"));
            }
            let id = next_survey_id(now.points.iter().map(|x| x.id.as_str()), "kn-");
            let entity = point_entity(&layer, &result, mark, &id, &campaign_name(&now, &result));
            next.points.push(SurveyPoint {
                id: id.clone(),
                mark: mark.clone(),
                uid: EntityId([0; 16]),
                result,
                history: Vec::new(),
            });
            let at = next.points.len() - 1;
            Ok(Change {
                id: Some(id),
                point_revision: Some(1),
                adds: vec![(entity, at)],
                ..Change::new(next, "Noktayı kabul et")
            })
        }
        Op::Use {
            uids,
            points,
            operation,
        } => {
            text(Some(operation), SHORT, "operation.operation", "İşlem")?;
            if points.is_empty() {
                return Err(value(
                    "operation.points",
                    "Dayanan en az bir kabul edilen noktaya dayanır.".into(),
                ));
            }
            let mut revs = Vec::new();
            for (i, p) in points.iter().enumerate() {
                let at = format!("operation.points[{i}]");
                let Some(found) = now.point(p) else {
                    return Err(unknown("kabul edilen nokta", p, &at));
                };
                if points[..i].contains(p) {
                    return Err(value(&at, format!("“{p}” noktası iki kez verilmiş.")));
                }
                revs.push(PointRevision {
                    point: p.clone(),
                    revision: found.result.revision,
                });
            }
            if uids.is_empty() {
                return Err(fail(
                    codes::NO_ENTITIES,
                    "Dayanan nesne verilmedi. En az bir nesnenin kalıcı kimliğini verin.".into(),
                    "operation.uids",
                ));
            }
            let mut ids = Vec::new();
            for (i, u) in uids.iter().enumerate() {
                let at = format!("operation.uids[{i}]");
                if !checks::is_uid_text(u) {
                    return Err(fail(
                        codes::INVALID_UID,
                        format!("“{u}” geçerli bir nesne kimliği değil."),
                        &at,
                    ));
                }
                let Some(uuid) = Uuid::parse_str(u)
                    .ok()
                    .filter(|x| doc.slot_of(*x).is_some())
                else {
                    return Err(fail(
                        codes::ENTITY_NOT_FOUND,
                        format!("“{u}” kimlikli nesne çizimde yok."),
                        &at,
                    ));
                };
                let id = EntityId(*uuid.as_bytes());
                if let Some(other) = now.uses.iter().find(|x| x.uids.contains(&id)) {
                    return Err(fail(
                        codes::SURVEY_IN_USE,
                        format!(
                            "“{u}” nesnesi “{}” dayanan kaydında; önce o kaydı çıkarın.",
                            other.id
                        ),
                        &at,
                    ));
                }
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
            if now.uses.len() >= kentos_commands::MAX_SURVEY_USES {
                return Err(full("10 000 dayanan"));
            }
            let id = next_survey_id(now.uses.iter().map(|x| x.id.as_str()), "kb-");
            next.uses.push(SurveyUse {
                id: id.clone(),
                operation: operation.clone(),
                uids: ids,
                points: revs,
            });
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Dayanan kaydı")
            })
        }
        Op::Tolerance {
            horizontal,
            vertical,
            source,
        } => {
            // docs/adr/4920: the known points' place limits kept in the project, with their source.
            if horizontal.is_none() && vertical.is_none() && source.is_none() {
                if now.tolerance.is_none() {
                    return Err(nothing());
                }
                next.tolerance = None;
                return Ok(Change::new(next, "Kabul farkı sınırını kaldır"));
            }
            for (v, what, path) in [
                (horizontal, "Yatay", "operation.horizontal"),
                (vertical, "Düşey", "operation.vertical"),
            ] {
                if v.is_some_and(|v| !(v.is_finite() && v > 0.0)) {
                    return Err(value(
                        path,
                        format!("{what} sınır 0'dan büyük bir uzunluk olmalı (m)."),
                    ));
                }
            }
            if horizontal.is_none() && vertical.is_none() {
                return Err(value(
                    "operation.horizontal",
                    "Kabul farkı sınırı boş: yatay ya da düşey sınırı verin (m).".into(),
                ));
            }
            let Some(source) = source.clone() else {
                return Err(value(
                    "operation.source",
                    "Sınırın kaynağını yazın: yönetmeliğin maddesi ya da idarenin şartnamesi."
                        .into(),
                ));
            };
            text(
                Some(source.as_str()),
                kentos_commands::MOST_REASON_TEXT,
                "operation.source",
                "Sınırın kaynağı",
            )?;
            let t = SurveyTolerance {
                horizontal: *horizontal,
                vertical: *vertical,
                source,
            };
            if now.tolerance.as_ref() == Some(&t) {
                return Err(nothing());
            }
            next.tolerance = Some(t);
            Ok(Change::new(next, "Kabul farkı sınırı"))
        }
        // The others' (check sends each operation to its own group).
        Op::Baseline { .. }
        | Op::Baselines { .. }
        | Op::Campaign { .. }
        | Op::Independent { .. }
        | Op::Known { .. }
        | Op::Network { .. }
        | Op::Regenerate { .. }
        | Op::Remove { .. }
        | Op::Session { .. }
        | Op::SetCampaign { .. }
        | Op::SetSession { .. } => Err(fail(
            codes::INVALID_SURVEY_VALUE,
            "Ölçü işinin bu işlemi yanlış öbeğe gönderildi (programın kusuru); işlemi bildirin."
                .into(),
            "operation",
        )),
    }
}
