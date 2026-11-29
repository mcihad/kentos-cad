//! A layer's pinned objects followed to their new rows (mod.rs re-exports it).

use super::*;

pub(super) fn follow_pins(
    doc: &Document,
    link: &SourceLink,
    objects: &[(Uuid, kentos_commands::Entity)],
    outside: &Outside,
) -> PinPlan {
    let bearers: Vec<(Uuid, &kentos_commands::Entity)> = doc
        .by_layer_with_uids(&link.layer)
        .filter(|(_, e)| !e.base().label_pins.is_empty())
        .collect();
    let mut plan = PinPlan {
        set: HashMap::new(),
        parked: link.parked.clone(),
        report: None,
        warnings: Vec::new(),
    };
    if bearers.is_empty() && link.parked.is_empty() {
        return plan;
    }
    let key = link.key.as_deref();
    let new: HashMap<Uuid, &kentos_commands::Entity> =
        objects.iter().map(|(u, e)| (*u, e)).collect();
    let value_of = |e: &kentos_commands::Entity| -> Option<String> {
        key.and_then(|k| e.base().attrs.get(k))
            .filter(|v| !v.is_empty())
            .cloned()
    };
    let mut by_key: HashMap<String, Vec<Uuid>> = HashMap::new();
    if key.is_some() {
        for (u, e) in objects {
            if let Some(v) = value_of(e) {
                by_key.entry(v).or_default().push(*u);
            }
        }
    }
    let repeated = by_key.values().any(|l| l.len() > 1);
    let mut kept = 0u32;
    let mut moves: Vec<Move> = Vec::new();
    let mut lost: Vec<(Uuid, PinLoss)> = Vec::new();
    // The objects whose row is outside the area now, and (without a key) whose row is gone.
    let mut parks: Vec<(Uuid, Option<String>)> = Vec::new();
    // An object whose pins are matched by geometry, with the key's value it held (docs/adr/0578 §2, 0636 §4).
    let mut orphans: Vec<(Uuid, Option<String>)> = Vec::new();
    for (uid, old) in &bearers {
        let old_value = value_of(old);
        let here = new.get(uid);
        let stays = match (here, key.is_some(), &old_value) {
            (Some(n), true, Some(v)) => value_of(n).as_ref() == Some(v),
            (Some(_), _, _) => true,
            (None, _, _) => false,
        };
        if stays {
            kept += 1;
            continue;
        }
        let target = old_value
            .as_ref()
            .and_then(|v| by_key.get(v).map(|l| (v, l)))
            .filter(|(_, l)| l.len() == 1)
            .map(|(v, l)| (l[0], v.clone()))
            .filter(|(t, _)| t != uid);
        match target {
            Some((to, v)) => moves.push(Move {
                from: *uid,
                to,
                key: Some(v),
                by: PinMatch::Key,
                distance: None,
            }),
            None if here.is_some() => lost.push((*uid, PinLoss::Rebound)),
            None if outside.contains_key(uid) => parks.push((*uid, old_value)),
            // No key, or a key the record cannot be found by (its value empty, or the value of more rows than
            // one): its geometry finds it.
            None if key.is_none()
                || old_value
                    .as_ref()
                    .is_none_or(|v| by_key.get(v).is_some_and(|l| l.len() > 1)) =>
            {
                orphans.push((*uid, old_value))
            }
            None => lost.push((*uid, PinLoss::Deleted)),
        }
    }
    // The pins of an object whose row is gone and cannot be found by a key follow its geometry, or the nearest feature
    // of its kind (docs/adr/0578 §2), to a row the layer has no object for: any such row when it held no key's value
    // (or there is no key); one of the same value when more rows than one hold its value (docs/adr/0636 §4).
    if !orphans.is_empty() {
        let present: HashSet<Uuid> = doc
            .by_layer_with_uids(&link.layer)
            .map(|(u, _)| u)
            .collect();
        let mut groups: Vec<Option<String>> = Vec::new();
        for (_, v) in &orphans {
            let g = if key.is_some() { v.clone() } else { None };
            if !groups.contains(&g) {
                groups.push(g);
            }
        }
        for group in groups {
            let fresh: Vec<(Uuid, pin_match::Feature)> = objects
                .iter()
                .filter(|(u, _)| !present.contains(u))
                .filter(|(_, e)| group.is_none() || value_of(e) == group)
                .filter_map(|(u, e)| match_feature(e).map(|f| (*u, f)))
                .collect();
            let members: Vec<Uuid> = orphans
                .iter()
                .filter(|(_, v)| key.is_none() || *v == group)
                .map(|(u, _)| *u)
                .collect();
            let olds: Vec<(Uuid, pin_match::Feature)> = members
                .iter()
                .filter_map(|u| {
                    bearers
                        .iter()
                        .find(|(b, _)| b == u)
                        .and_then(|(_, e)| match_feature(e))
                        .map(|f| (*u, f))
                })
                .collect();
            for u in &members {
                if !olds.iter().any(|(o, _)| o == u) {
                    lost.push((*u, PinLoss::Deleted));
                }
            }
            let found = pin_match::match_pins(
                &olds.iter().map(|(_, f)| f.clone()).collect::<Vec<_>>(),
                &fresh.iter().map(|(_, f)| f.clone()).collect::<Vec<_>>(),
                pin_match::TOLERANCE,
            );
            for ((from, _), f) in olds.iter().zip(found) {
                match f {
                    Found::Geometry(j) => moves.push(Move {
                        from: *from,
                        to: fresh[j].0,
                        key: None,
                        by: PinMatch::Geometry,
                        distance: None,
                    }),
                    Found::Nearest(j, d) => moves.push(Move {
                        from: *from,
                        to: fresh[j].0,
                        key: None,
                        by: PinMatch::Nearest,
                        distance: Some(d),
                    }),
                    Found::Ambiguous => lost.push((*from, PinLoss::Ambiguous)),
                    Found::None => lost.push((*from, PinLoss::Deleted)),
                }
            }
        }
    }
    let bearer_pins: HashMap<Uuid, &Vec<LabelPin>> = bearers
        .iter()
        .map(|(u, e)| (*u, &e.base().label_pins))
        .collect();
    let leaving: HashSet<Uuid> = moves
        .iter()
        .map(|m| m.from)
        .chain(parks.iter().map(|(u, _)| *u))
        .collect();
    let mut moved: Vec<PinMove> = Vec::new();
    for m in moves {
        // The row of the key keeps its own pins when it is not itself leaving.
        let taken = bearer_pins.contains_key(&m.to) && !leaving.contains(&m.to);
        if taken {
            lost.push((m.from, PinLoss::Taken));
        } else {
            plan.set.insert(m.to, bearer_pins[&m.from].clone());
            moved.push(PinMove {
                from: m.from.to_string(),
                to: m.to.to_string(),
                key: m.key,
                by: m.by,
                distance: m.distance,
            });
        }
    }
    // The pins parked before: back to a row that came into the area (by its id, else by its key's value), kept while
    // the row is still outside, lost with a row that is gone.
    let reparked: HashSet<Uuid> = parks.iter().map(|(u, _)| *u).collect();
    let mut carried: Vec<ParkedPin> = Vec::new();
    let mut restored: Vec<Uuid> = Vec::new();
    for p in &link.parked {
        let Ok(puid) = Uuid::parse_str(&p.uid) else {
            continue;
        };
        // The object came back (an undo) and left again: the new parking replaces the old.
        if reparked.contains(&puid) {
            continue;
        }
        let to = if new.contains_key(&puid) {
            Some(puid)
        } else {
            p.key
                .as_ref()
                .filter(|_| key.is_some())
                .and_then(|k| by_key.get(k))
                .filter(|l| l.len() == 1)
                .map(|l| l[0])
        };
        match to {
            Some(t) => {
                let holds = bearer_pins.get(&t).filter(|_| !leaving.contains(&t));
                if let Some(have) = holds {
                    // The object holds these very pins already (an undo brought it back): nothing to say.
                    if **have != p.pins {
                        lost.push((puid, PinLoss::Taken));
                    }
                } else if plan.set.get(&t).is_some_and(|v| !v.is_empty()) {
                    lost.push((puid, PinLoss::Taken));
                } else {
                    plan.set.insert(t, p.pins.clone());
                    restored.push(t);
                }
            }
            None if outside.contains_key(&puid) => carried.push(p.clone()),
            None => lost.push((puid, PinLoss::Deleted)),
        }
    }
    // A layer parks only so many: the rest are lost as outside.
    let room = MAX_PARKED.saturating_sub(carried.len());
    let mut parked_now: Vec<Uuid> = Vec::new();
    for (uid, value) in parks {
        if parked_now.len() >= room {
            lost.push((uid, PinLoss::Outside));
            continue;
        }
        carried.push(ParkedPin {
            uid: uid.to_string(),
            key: value,
            pins: bearer_pins[&uid].clone(),
        });
        parked_now.push(uid);
    }
    carried.sort_by(|a, b| a.uid.cmp(&b.uid));
    plan.parked = carried;
    // What an object that stays in the layer as another record holds is emptied, where nothing moved onto it.
    for uid in leaving.iter().chain(lost.iter().map(|(u, _)| u)) {
        if new.contains_key(uid) && !restored.contains(uid) {
            plan.set.entry(*uid).or_default();
        }
    }
    moved.sort_by(|a, b| a.from.cmp(&b.from));
    let mut lost: Vec<LostPin> = lost
        .into_iter()
        .map(|(u, reason)| LostPin {
            uid: u.to_string(),
            reason,
        })
        .collect();
    lost.sort_by(|a, b| a.uid.cmp(&b.uid));
    let mut parked_uids: Vec<String> = parked_now.iter().map(Uuid::to_string).collect();
    parked_uids.sort();
    let mut restored_uids: Vec<String> = restored.iter().map(Uuid::to_string).collect();
    restored_uids.sort();
    if !lost.is_empty() {
        let count = |r: PinLoss| lost.iter().filter(|l| l.reason == r).count();
        let mut parts = Vec::new();
        for (r, what) in [
            (PinLoss::Deleted, "satırı tabloda yok"),
            (
                PinLoss::Outside,
                "satırı katmanın alanının dışında (park yeri dolu)",
            ),
            (
                PinLoss::Rebound,
                "satır kimliği artık başka bir kayıt (anahtar değeri değişmiş)",
            ),
            (PinLoss::Taken, "anahtarının satırında zaten iğneler var"),
            (
                PinLoss::Ambiguous,
                "satırı belirsiz (aynı geometride ya da aynı uzaklıkta birden çok satır)",
            ),
        ] {
            if count(r) > 0 {
                parts.push(format!("{} nesnenin {what}", count(r)));
            }
        }
        plan.warnings.push(CommandWarning {
            code: codes::LABEL_PINS_LOST.into(),
            message: format!(
                "{}: etiket iğneleri korunamadı ({}); okumayı geri alırsanız dönerler.",
                link.table,
                parts.join("; ")
            ),
            path: Some("layer".into()),
        });
    }
    let by_key_moves = moved.iter().filter(|m| m.by == PinMatch::Key).count();
    if by_key_moves > 0 {
        plan.warnings.push(CommandWarning {
            code: codes::LABEL_PINS_MOVED.into(),
            message: format!(
                "{}: {} nesnenin etiket iğneleri “{}” anahtarının yeni satırına taşındı.",
                link.table,
                by_key_moves,
                key.unwrap_or_default()
            ),
            path: Some("layer".into()),
        });
    }
    let (geometry, nearest) = (
        moved.iter().filter(|m| m.by == PinMatch::Geometry).count(),
        moved.iter().filter(|m| m.by == PinMatch::Nearest).count(),
    );
    if geometry + nearest > 0 {
        plan.warnings.push(CommandWarning {
            code: codes::LABEL_PINS_MOVED.into(),
            message: format!(
                "{}: {} nesnenin etiket iğneleri anahtarsız eşlemeyle yeni satırlarına taşındı ({geometry} aynı geometri, {nearest} en yakın satır, en çok 0,05 m).",
                link.table,
                geometry + nearest
            ),
            path: Some("layer".into()),
        });
    }
    if !parked_uids.is_empty() {
        plan.warnings.push(CommandWarning {
            code: codes::LABEL_PINS_PARKED.into(),
            message: format!(
                "{}: {} nesnenin etiket iğneleri satırı alanın dışında kaldığı için park edildi; satır alana girince geri verilir.",
                link.table,
                parked_uids.len()
            ),
            path: Some("layer".into()),
        });
    }
    if !restored_uids.is_empty() {
        plan.warnings.push(CommandWarning {
            code: codes::LABEL_PINS_RESTORED.into(),
            message: format!(
                "{}: {} nesnenin park edilmiş etiket iğneleri geri verildi.",
                link.table,
                restored_uids.len()
            ),
            path: Some("layer".into()),
        });
    }
    if repeated {
        plan.warnings.push(CommandWarning {
            code: codes::KEY_NOT_UNIQUE.into(),
            message: format!(
                "{}: “{}” alanı tabloda tekrarlanıyor; o değerlerin satırlarına iğneler anahtarla değil, geometrileriyle taşınır.",
                link.table,
                key.unwrap_or_default()
            ),
            path: Some("layer".into()),
        });
    }
    plan.report = Some(SyncedPins {
        kept,
        moved,
        lost,
        parked: parked_uids,
        restored: restored_uids,
    });
    plan
}

/// How wide the band round a part is, as a share of the part's shorter side (docs/adr/0578 §1).
pub const BAND: f64 = 0.15;

/// The band round a part: the area grown on every side by [`BAND`] of its shorter side (a share, with no clamp: the
/// rule has no unit).
pub fn band_of(extent: &[f64; 4]) -> [f64; 4] {
    let width = BAND * (extent[2] - extent[0]).min(extent[3] - extent[1]);
    [
        extent[0] - width,
        extent[1] - width,
        extent[2] + width,
        extent[3] + width,
    ]
}

/// What reading the band round a bound layer's part needs, taken from the drawing so the read can run on a thread of its
/// own: the binding, the project's settings (the move into its system), the lasting ids the layer holds and what the
/// layer shows of its objects (its filter and its time; docs/adr/0636 §3).
pub struct BandJob {
    pub(super) link: SourceLink,
    pub(super) settings: kentos_commands::ProjectSettings,
    pub(super) held: HashSet<Uuid>,
    pub(super) filter: Option<kentos_commands::LayerFilter>,
    pub(super) time: Option<kentos_commands::LayerTime>,
    pub(super) names: HashMap<String, String>,
}
