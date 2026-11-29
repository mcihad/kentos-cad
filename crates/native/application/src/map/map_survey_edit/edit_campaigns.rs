//! A campaign's and a session's edits of Harita ölçü işi (map_survey_edit.rs sends them here; plan/bakim.md BK-40).

use super::*;

/// A campaign's or a session's edit.
#[allow(clippy::too_many_lines)]
pub(super) fn survey_campaigns(
    doc: &Document,
    input: &MapSurveyEdit,
    now: MapSurvey,
    mut next: MapSurvey,
) -> Result<Change, Stop> {
    match &input.operation {
        Op::Campaign {
            name,
            work,
            operator,
            epoch,
            velocity,
        } => {
            text(Some(name), SHORT, "operation.name", "Arazi ölçümünün adı")?;
            work_ok(doc, work.as_deref())?;
            text(
                operator.as_deref(),
                SHORT,
                "operation.operator",
                "Operatörün adı",
            )?;
            epoch_ok(*epoch, "operation.epoch")?;
            grid_ok(velocity.as_ref(), "operation.velocity")?;
            if now.campaigns.len() >= kentos_commands::MAX_SURVEY_CAMPAIGNS {
                return Err(full("1000 arazi ölçümü"));
            }
            let id = next_survey_id(now.campaigns.iter().map(|c| c.id.as_str()), "kp-");
            next.campaigns.push(SurveyCampaign {
                id: id.clone(),
                name: name.clone(),
                work: work.clone(),
                operator: operator.clone(),
                epoch: *epoch,
                velocity: velocity.clone(),
            });
            Ok(Change {
                id: Some(id),
                ..Change::new(next, "Arazi ölçümü ekle")
            })
        }
        Op::SetCampaign {
            campaign,
            name,
            work,
            operator,
            epoch,
            velocity,
        } => {
            let Some(old) = now.campaign(campaign) else {
                return Err(unknown("arazi ölçümü", campaign, "operation.campaign"));
            };
            text(
                name.as_deref(),
                SHORT,
                "operation.name",
                "Arazi ölçümünün adı",
            )?;
            work_ok(doc, work.as_deref())?;
            text(
                operator.as_deref(),
                SHORT,
                "operation.operator",
                "Operatörün adı",
            )?;
            epoch_ok(*epoch, "operation.epoch")?;
            grid_ok(velocity.as_ref(), "operation.velocity")?;
            let mut c = old.clone();
            if let Some(v) = name {
                c.name = v.clone();
            }
            if work.is_some() {
                c.work = work.clone();
            }
            if operator.is_some() {
                c.operator = operator.clone();
            }
            if epoch.is_some() {
                c.epoch = *epoch;
            }
            if velocity.is_some() {
                c.velocity = velocity.clone();
            }
            if c == *old {
                return Err(nothing());
            }
            if let Some(slot) = next.campaigns.iter_mut().find(|x| x.id == *campaign) {
                *slot = c;
            }
            Ok(Change {
                id: Some(campaign.clone()),
                ..Change::new(next, "Arazi ölçümünü değiştir")
            })
        }
        Op::Session {
            campaign,
            mark,
            file,
            start,
            end,
            time_system,
            receiver,
            antenna,
            operator,
        } => {
            let (mut s, warnings) = new_session(
                &now,
                campaign,
                mark.as_ref(),
                file.as_ref(),
                start.as_ref(),
                end.as_ref(),
                *time_system,
                receiver.as_ref(),
                antenna.as_ref(),
                operator.as_ref(),
            )?;
            if now.sessions.len() >= kentos_commands::MAX_SURVEY_SESSIONS {
                return Err(full("10 000 oturum"));
            }
            s.id = next_survey_id(now.sessions.iter().map(|x| x.id.as_str()), "os-");
            let id = s.id.clone();
            let observations = u32::try_from(s.observations.len()).unwrap_or(u32::MAX);
            next.sessions.push(s);
            Ok(Change {
                id: Some(id),
                observations,
                warnings,
                ..Change::new(next, "GNSS oturumu ekle")
            })
        }
        Op::SetSession {
            session,
            mark,
            start,
            end,
            time_system,
            receiver,
            antenna,
            operator,
        } => {
            let Some(old) = now.session(session) else {
                return Err(unknown("oturum", session, "operation.session"));
            };
            text(mark.as_deref(), SHORT, "operation.mark", "İşaretin adı")?;
            text(
                operator.as_deref(),
                SHORT,
                "operation.operator",
                "Operatörün adı",
            )?;
            receiver_ok(receiver.as_ref())?;
            antenna_ok(antenna.as_ref())?;
            time_ok(start.as_deref(), "operation.start")?;
            time_ok(end.as_deref(), "operation.end")?;
            let mut s = old.clone();
            if let Some(m) = mark {
                s.mark = m.clone();
            }
            if start.is_some() {
                s.start = start.clone();
            }
            if end.is_some() {
                s.end = end.clone();
            }
            if time_system.is_some() {
                s.time_system = *time_system;
            }
            if receiver.is_some() {
                s.receiver = receiver.clone();
            }
            if antenna.is_some() {
                s.antenna = antenna.clone();
            }
            if operator.is_some() {
                s.operator = operator.clone();
            }
            if s == *old {
                return Err(nothing());
            }
            if s.mark != old.mark
                && let Some((_, p)) = used_by(&now, &[session.as_str()])
            {
                return Err(fail(
                    codes::SURVEY_IN_USE,
                    format!(
                        "“{session}” oturumunun çözümü “{p}” noktasında; oturumun işareti değişmez."
                    ),
                    "operation.mark",
                ));
            }
            if let (Some(a), Some(b)) = (
                s.start.as_deref().and_then(survey_time),
                s.end.as_deref().and_then(survey_time),
            ) && b < a
            {
                return Err(value(
                    "operation.end",
                    "Bitiş başlangıçtan önce olamaz.".into(),
                ));
            }
            if let Some(slot) = next.sessions.iter_mut().find(|x| x.id == *session) {
                *slot = s;
            }
            Ok(Change {
                id: Some(session.clone()),
                ..Change::new(next, "Oturumu değiştir")
            })
        }
        // The others' (check sends each operation to its own group).
        Op::Accept { .. }
        | Op::Adjust { .. }
        | Op::Baseline { .. }
        | Op::Baselines { .. }
        | Op::Exclude { .. }
        | Op::Include { .. }
        | Op::Independent { .. }
        | Op::Known { .. }
        | Op::Network { .. }
        | Op::Regenerate { .. }
        | Op::Remove { .. }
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
